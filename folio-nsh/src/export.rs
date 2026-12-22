//! Writes an export where the user finds it: where they choose on the
//! desktops, in Downloads on Android, for which nsh has no save dialog.

/// Saves `text` as a JSON file: what to tell the user, none when they
/// cancelled.
#[cfg(not(target_os = "android"))]
pub async fn save(name: String, text: String) -> Result<Option<&'static str>, String> {
    use nsh_core::{
        element::{blocking, pick_save_path},
        file_dialog::{FileFilter, SaveDialog},
    };
    let dialog = SaveDialog::new().file_name(name).filter(FileFilter::new("JSON", ["json"]));
    let Some(path) = pick_save_path(dialog).await? else {
        return Ok(None);
    };
    let written = blocking(move || std::fs::write(path, text)).await;
    written.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    Ok(Some("Data exported"))
}

#[cfg(target_os = "android")]
pub async fn save(name: String, text: String) -> Result<Option<&'static str>, String> {
    let written = nsh_core::element::blocking(move || android::to_downloads(&name, &text)).await;
    written.map_err(|e| e.to_string())??;
    Ok(Some("Data exported to Downloads"))
}

#[cfg(target_os = "android")]
mod android {
    use std::{fs::File, io::Write, os::fd::FromRawFd};

    use nsh::jni::{
        JNIEnv,
        errors::{Error, Result},
        objects::{JObject, JValue},
    };

    /// Adds a file to the phone's Downloads through `MediaStore`, which asks
    /// for no permission (Android 10 and later). A name that is taken gets a
    /// number.
    pub fn to_downloads(name: &str, text: &str) -> std::result::Result<(), String> {
        nsh::with_env(|env| {
            // SAFETY: nsh sets it before any code of the app runs, to a global
            // reference that it never deletes.
            let context = unsafe { JObject::from_raw(ndk_context::android_context().context().cast()) };
            let resolver = env
                .call_method(
                    &context,
                    "getContentResolver",
                    "()Landroid/content/ContentResolver;",
                    &[],
                )?
                .l()?;
            let uri = insert(env, &resolver, name)?;
            let written = write(env, &resolver, &uri, text);
            if !matches!(written, Ok(Ok(()))) {
                // No half a file stays behind.
                let _ = env.exception_clear();
                env.call_method(
                    &resolver,
                    "delete",
                    "(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I",
                    &[
                        JValue::Object(&uri),
                        JValue::Object(&JObject::null()),
                        JValue::Object(&JObject::null()),
                    ],
                )?;
            }
            written
        })
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    /// The `Uri` of a new file in Downloads.
    fn insert<'a>(env: &mut JNIEnv<'a>, resolver: &JObject<'_>, name: &str) -> Result<JObject<'a>> {
        let values = env.new_object("android/content/ContentValues", "()V", &[])?;
        for (key, value) in [("_display_name", name), ("mime_type", "application/json")] {
            let (key, value) = (env.new_string(key)?, env.new_string(value)?);
            env.call_method(
                &values,
                "put",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        let downloads = env
            .get_static_field(
                "android/provider/MediaStore$Downloads",
                "EXTERNAL_CONTENT_URI",
                "Landroid/net/Uri;",
            )?
            .l()?;
        let uri = env
            .call_method(
                resolver,
                "insert",
                "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
                &[JValue::Object(&downloads), JValue::Object(&values)],
            )?
            .l()?;
        if uri.is_null() { Err(Error::NullPtr("new file in Downloads")) } else { Ok(uri) }
    }

    fn write(
        env: &mut JNIEnv<'_>,
        resolver: &JObject<'_>,
        uri: &JObject<'_>,
        text: &str,
    ) -> Result<std::io::Result<()>> {
        let mode = env.new_string("w")?;
        let file = env
            .call_method(
                resolver,
                "openFileDescriptor",
                "(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;",
                &[JValue::Object(uri), JValue::Object(&mode)],
            )?
            .l()?;
        let fd = env.call_method(&file, "detachFd", "()I", &[])?.i()?;
        // SAFETY: detached, so this is the descriptor's only owner.
        let mut file = unsafe { File::from_raw_fd(fd) };
        Ok(file.write_all(text.as_bytes()).and_then(|()| file.sync_all()))
    }
}
