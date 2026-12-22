//! The ledgers the user exported: written where they choose on the desktops,
//! and to Downloads on Android, for which nsh has no save dialog. Import lists
//! those that are still there.

use std::io::Read;

/// A larger file is no ledger.
pub const MAX_BYTES: u64 = 50 * 1024 * 1024;

/// An exported file.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Export {
    pub name: String,
    pub bytes: u64,
    /// When it was written, in seconds since 1970.
    pub written: i64,
    file: FileId,
}

/// The number `MediaStore` knows the file by.
#[cfg(target_os = "android")]
type FileId = i64;
#[cfg(not(target_os = "android"))]
type FileId = std::path::PathBuf;

/// Reads a whole file, unless it is too large for a ledger.
fn read_text(file: std::fs::File) -> std::io::Result<String> {
    let mut text = String::new();
    if file.take(MAX_BYTES + 1).read_to_string(&mut text)? as u64 > MAX_BYTES {
        return Err(std::io::Error::other("too large for a ledger"));
    }
    Ok(text)
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use std::{path::PathBuf, time::UNIX_EPOCH};

    use nsh_core::{
        element::{blocking, pick_save_path},
        file_dialog::{FileFilter, SaveDialog},
    };

    use super::{Export, read_text};
    use crate::store;

    /// The setting with the paths of the exports, newest first.
    const PATHS: &str = "exports";
    const KEPT: usize = 50;

    fn paths() -> Vec<PathBuf> {
        store::recall(PATHS).and_then(|p| serde_json::from_str(&p).ok()).unwrap_or_default()
    }

    /// Saves `text` as a JSON file: what to tell the user, none when they
    /// cancelled.
    pub async fn save(name: String, text: String) -> Result<Option<&'static str>, String> {
        let dialog = SaveDialog::new().file_name(name).filter(FileFilter::new("JSON", ["json"]));
        let Some(path) = pick_save_path(dialog).await? else {
            return Ok(None);
        };
        let to = path.clone();
        let written = blocking(move || std::fs::write(to, text)).await;
        written.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let mut all = paths();
        all.retain(|p| *p != path);
        all.insert(0, path);
        all.truncate(KEPT);
        if let Ok(all) = serde_json::to_string(&all) {
            store::remember(PATHS, &all);
        }
        Ok(Some("Data exported"))
    }

    /// The exports still where they were written, newest first.
    pub async fn list() -> Result<Vec<Export>, String> {
        let paths = paths();
        let found = blocking(move || {
            let mut found: Vec<Export> = paths.into_iter().filter_map(look).collect();
            found.sort_by_key(|e| std::cmp::Reverse(e.written));
            found
        });
        found.await.map_err(|e| e.to_string())
    }

    fn look(path: PathBuf) -> Option<Export> {
        let about = path.metadata().ok().filter(|m| m.is_file())?;
        let written = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(Export {
            name: path.file_name()?.to_string_lossy().into_owned(),
            bytes: about.len(),
            written: written.as_secs().try_into().ok()?,
            file: path,
        })
    }

    pub async fn read(export: Export) -> Result<String, String> {
        let read = blocking(move || std::fs::File::open(export.file).and_then(read_text)).await;
        read.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    }
}
#[cfg(not(target_os = "android"))]
pub use desktop::{list, read, save};

#[cfg(target_os = "android")]
pub use android::{list, read, save};

#[cfg(target_os = "android")]
mod android {
    use std::{fs::File, io::Write, os::fd::FromRawFd};

    use nsh_core::element::blocking;

    use nsh::jni::{
        JNIEnv,
        errors::{Error, Result},
        objects::{JObject, JString, JValue},
    };

    use super::{Export, read_text};

    /// More are not listed.
    const LISTED: usize = 50;

    /// Saves `text` as a JSON file: what to tell the user.
    pub async fn save(name: String, text: String) -> std::result::Result<Option<&'static str>, String> {
        blocking(move || to_downloads(&name, &text)).await.map_err(|e| e.to_string())??;
        Ok(Some("Data exported to Downloads"))
    }

    /// The exports in Downloads, newest first. Without a permission Android
    /// shows an app only its own files, and none from before a reinstall.
    pub async fn list() -> std::result::Result<Vec<Export>, String> {
        blocking(|| nsh::with_env(query).map_err(|e| e.to_string())).await.map_err(|e| e.to_string())?
    }

    pub async fn read(export: Export) -> std::result::Result<String, String> {
        let text = blocking(move || {
            nsh::with_env(|env| {
                let resolver = resolver(env)?;
                let downloads = downloads(env)?;
                let uri = env
                    .call_static_method(
                        "android/content/ContentUris",
                        "withAppendedId",
                        "(Landroid/net/Uri;J)Landroid/net/Uri;",
                        &[JValue::Object(&downloads), JValue::Long(export.file)],
                    )?
                    .l()?;
                Ok(open(env, &resolver, &uri, "r").map(read_text))
            })
            .and_then(|file| file)
            .map_err(|e: Error| e.to_string())?
            .map_err(|e| e.to_string())
        });
        text.await.map_err(|e| e.to_string())?
    }

    fn query(env: &mut JNIEnv<'_>) -> Result<Vec<Export>> {
        let resolver = resolver(env)?;
        let downloads = downloads(env)?;
        let columns = ["_id", "_display_name", "_size", "date_modified"];
        let null = JObject::null();
        let projection = env.new_object_array(columns.len() as i32, "java/lang/String", &null)?;
        for (i, column) in columns.into_iter().enumerate() {
            let column = env.new_string(column)?;
            env.set_object_array_element(&projection, i as i32, column)?;
        }
        let selection = env.new_string("_display_name LIKE '%.json'")?;
        let order = env.new_string("date_modified DESC, _id DESC")?;
        let cursor = env
            .call_method(
                &resolver,
                "query",
                "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;\
                 Ljava/lang/String;)Landroid/database/Cursor;",
                &[
                    JValue::Object(&downloads),
                    JValue::Object(&projection),
                    JValue::Object(&selection),
                    JValue::Object(&null),
                    JValue::Object(&order),
                ],
            )?
            .l()?;
        if cursor.is_null() {
            return Err(Error::NullPtr("list of Downloads"));
        }
        let mut found = Vec::new();
        while found.len() < LISTED && env.call_method(&cursor, "moveToNext", "()Z", &[])?.z()? {
            let mut number = |column: i32| -> Result<i64> {
                env.call_method(&cursor, "getLong", "(I)J", &[JValue::Int(column)])?.j()
            };
            let (file, bytes, written) = (number(0)?, number(2)?, number(3)?);
            let name = env
                .call_method(&cursor, "getString", "(I)Ljava/lang/String;", &[JValue::Int(1)])?
                .l()?;
            let name = JString::from(name);
            let text = env.get_string(&name)?.into();
            env.delete_local_ref(name)?;
            found.push(Export { name: text, bytes: bytes.max(0) as u64, written, file });
        }
        env.call_method(&cursor, "close", "()V", &[])?;
        Ok(found)
    }

    fn resolver<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>> {
        // SAFETY: nsh sets it before any code of the app runs, to a global
        // reference that it never deletes.
        let context = unsafe { JObject::from_raw(ndk_context::android_context().context().cast()) };
        env.call_method(&context, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()
    }

    /// The `Uri` of the phone's Downloads.
    fn downloads<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>> {
        env.get_static_field(
            "android/provider/MediaStore$Downloads",
            "EXTERNAL_CONTENT_URI",
            "Landroid/net/Uri;",
        )?
        .l()
    }

    /// Adds a file to the phone's Downloads through `MediaStore`, which asks
    /// for no permission (Android 10 and later). A name that is taken gets a
    /// number.
    fn to_downloads(name: &str, text: &str) -> std::result::Result<(), String> {
        nsh::with_env(|env| {
            let resolver = resolver(env)?;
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
        let downloads = downloads(env)?;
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
        let mut file = open(env, resolver, uri, "w")?;
        Ok(file.write_all(text.as_bytes()).and_then(|()| file.sync_all()))
    }

    fn open(
        env: &mut JNIEnv<'_>,
        resolver: &JObject<'_>,
        uri: &JObject<'_>,
        mode: &str,
    ) -> Result<File> {
        let mode = env.new_string(mode)?;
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
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
