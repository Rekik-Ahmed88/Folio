//! A camera view that reads a QR code (`src/components/sync/qr-scanner.tsx`).
//!
//! nsh has no camera preview, so on Android the app registers a native
//! component of its own (`android` below). The desktops have none yet: there
//! the code is typed, or shown to the phone.

use std::sync::atomic::AtomicBool;

use nsh_core::prelude::*;

use crate::ui::muted;

/// The component's name, and what tests find it by.
pub const NAME: &str = "folio.qr-scanner";

/// Whether there is a scanner here (tests turn it on and play the camera).
pub static AVAILABLE: AtomicBool = AtomicBool::new(cfg!(target_os = "android"));

/// Whether the user lets the app use the camera, asking the first time.
pub async fn allowed() -> bool {
    #[cfg(target_os = "android")]
    {
        use nsh::permissions::{Permission, request};
        match request(&["android.permission.CAMERA"]).await {
            Ok(answers) => answers.first() == Some(&Permission::Granted),
            Err(error) => {
                log::warn!("camera permission not asked: {error}");
                false
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    true
}

/// The camera's picture. Calls `on_found` with the first QR code's text, or
/// `on_error` when the camera does not open.
pub fn view(on_found: impl Fn(&str) + 'static, on_error: impl Fn(&str) + 'static) -> View {
    let landscape = || window().width > window().height;
    let camera = native(NAME)
        .test_id(NAME)
        .on_native_event(move |event: &NativeEvent| {
            let data = event.data.as_str().unwrap_or_default();
            match &*event.name {
                "found" => on_found(data),
                "error" => on_error(data),
                _ => {}
            }
        })
        // The camera's picture is 4:3, or 3:4 upright. The square around it
        // shows its middle.
        .w(move || relative(if landscape() { 4.0 / 3.0 } else { 1.0 }))
        .aspect_ratio(move || if landscape() { 4.0 / 3.0 } else { 0.75_f32 })
        .flex_shrink_0();
    nsh_core::prelude::view()
        .gap_2()
        .items_center()
        .child(
            nsh_core::prelude::view()
                .w_full()
                .aspect_ratio(1.0)
                .items_center()
                .justify_center()
                .overflow_hidden()
                .rounded(px(16.0))
                .bg(black())
                .label("Camera")
                .child(camera),
        )
        .child(
            text("Point the camera at the pairing code on the other device.")
                .text_xs()
                .text_center()
                .text_color(muted),
        )
}

#[cfg(target_os = "android")]
pub use android::register;

/// The preview in a `TextureView`, its frames decoded on a thread of their
/// own. It uses `android.hardware.Camera`, the older of Android's two camera
/// APIs: the newer one calls back through abstract classes, which would need
/// Java code in the app.
#[cfg(target_os = "android")]
mod android {
    use std::{
        rc::Rc,
        sync::{
            Arc, Mutex,
            atomic::{AtomicBool, Ordering},
            mpsc,
        },
        thread,
        time::Duration,
    };

    use nsh::{
        ComponentContext, Components, NativeComponent,
        jni::{
            JNIEnv,
            errors::Result,
            objects::{GlobalRef, JByteArray, JObject, JObjectArray, JValue},
        },
        proxy::{self, Proxy},
    };
    use nsh_core::JsonValue;

    /// Time between two frames looked at.
    const PAUSE: Duration = Duration::from_millis(80);
    const FRAME_TIMEOUT: Duration = Duration::from_millis(500);
    /// Frames missed in a row before the camera counts as lost.
    const LOST: u32 = 8;
    const OPEN_ATTEMPTS: u32 = 10;
    /// Wide enough for a code across the room, small enough to decode fast.
    const MAX_WIDTH: i32 = 1600;

    pub fn register(components: &Components) {
        components.register(
            super::NAME,
            Rc::new(|context: ComponentContext| -> Box<dyn NativeComponent> {
                let made = context.with_env(|env| Scanner::new(env, &context));
                match made {
                    Ok(scanner) => Box::new(scanner),
                    Err(error) => {
                        log::error!("no camera view: {error}");
                        context.emit("error", "The camera could not be opened".into());
                        Box::new(Empty(empty_view(&context)))
                    }
                }
            }),
        );
    }

    /// Stands in for a view that could not be made.
    struct Empty(GlobalRef);

    impl NativeComponent for Empty {
        fn view(&self) -> &GlobalRef {
            &self.0
        }

        fn set_prop(&mut self, _: &mut JNIEnv<'_>, _: &str, _: Option<&JsonValue>) {}
    }

    fn empty_view(context: &ComponentContext) -> GlobalRef {
        context
            .with_env(|env| {
                let view = env.new_object(
                    "android/view/View",
                    "(Landroid/content/Context;)V",
                    &[JValue::Object(context.android_context())],
                )?;
                env.new_global_ref(view)
            })
            .expect("Android makes an empty view")
    }

    struct Scanner {
        view: GlobalRef,
        /// The camera of the surface there is now.
        running: Arc<Mutex<Option<Running>>>,
        /// Java calls it as long as the view lives.
        _surfaces: Proxy,
    }

    /// Ends its camera thread when dropped.
    struct Running(Arc<AtomicBool>);

    impl Drop for Running {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    impl Scanner {
        fn new(env: &mut JNIEnv<'_>, context: &ComponentContext) -> Result<Self> {
            let view = env.new_object(
                "android/view/TextureView",
                "(Landroid/content/Context;)V",
                &[JValue::Object(context.android_context())],
            )?;
            let running = Arc::new(Mutex::new(None));
            let surfaces = proxy::implement(
                env,
                &["android.view.TextureView$SurfaceTextureListener"],
                {
                    let (running, context) = (running.clone(), context.clone());
                    move |env, method, args| surface_event(env, method, args, &running, &context)
                },
            )?;
            env.call_method(
                &view,
                "setSurfaceTextureListener",
                "(Landroid/view/TextureView$SurfaceTextureListener;)V",
                &[JValue::Object(surfaces.as_obj())],
            )?;
            Ok(Scanner { view: env.new_global_ref(view)?, running, _surfaces: surfaces })
        }
    }

    impl NativeComponent for Scanner {
        fn view(&self) -> &GlobalRef {
            &self.view
        }

        fn set_prop(&mut self, _: &mut JNIEnv<'_>, _: &str, _: Option<&JsonValue>) {}

        fn destroy(&mut self, _: &mut JNIEnv<'_>) {
            stop(&self.running);
        }
    }

    fn stop(running: &Mutex<Option<Running>>) {
        *running.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// The view got or lost the surface the camera draws on (on the UI
    /// thread). It loses it too while the app is in the background.
    fn surface_event(
        env: &mut JNIEnv<'_>,
        method: &str,
        args: &JObjectArray<'_>,
        running: &Mutex<Option<Running>>,
        context: &ComponentContext,
    ) -> Result<Option<GlobalRef>> {
        match method {
            "onSurfaceTextureAvailable" => {
                let surface = env.get_object_array_element(args, 0)?;
                let surface = env.new_global_ref(surface)?;
                let stopped = Arc::new(AtomicBool::new(false));
                let camera = Running(stopped.clone());
                *running.lock().unwrap_or_else(|e| e.into_inner()) = Some(camera);
                let context = context.clone();
                thread::spawn(move || run(&context, &surface, &stopped));
                Ok(None)
            }
            "onSurfaceTextureDestroyed" => {
                stop(running);
                // `false`: the camera thread releases the surface, after the
                // camera that draws on it.
                let no = env.new_object("java/lang/Boolean", "(Z)V", &[JValue::Bool(0)])?;
                Ok(Some(env.new_global_ref(no)?))
            }
            _ => Ok(None),
        }
    }

    /// One camera at a time: the thread of an earlier view may still hold it.
    static CAMERA: Mutex<()> = Mutex::new(());

    /// The camera thread, until a code is found or `stopped`.
    fn run(context: &ComponentContext, surface: &GlobalRef, stopped: &AtomicBool) {
        let _camera = CAMERA.lock().unwrap_or_else(|e| e.into_inner());
        let found = scan(context, surface, stopped);
        let released =
            context.with_env(|env| env.call_method(surface, "release", "()V", &[]).map(drop));
        if let Err(error) = released {
            log::warn!("camera surface not released: {error}");
        }
        if stopped.load(Ordering::SeqCst) {
            return;
        }
        match found {
            Ok(Some(text)) => context.emit("found", text.into()),
            Ok(None) => {}
            Err(error) => {
                log::error!("camera: {error}");
                context.emit("error", "The camera could not be opened".into());
            }
        }
    }

    fn scan(
        context: &ComponentContext,
        surface: &GlobalRef,
        stopped: &AtomicBool,
    ) -> Result<Option<String>> {
        let mut attempt = 0;
        let camera = loop {
            if stopped.load(Ordering::SeqCst) {
                return Ok(None);
            }
            // Another app may be letting go of it.
            match context.with_env(|env| Camera::open(env, context)) {
                Ok(camera) => break camera,
                Err(error) if attempt == OPEN_ATTEMPTS => return Err(error),
                Err(_) => attempt += 1,
            }
            thread::sleep(Duration::from_millis(200));
        };
        let found = context.with_env(|env| camera.start(env, surface)).and_then(|(w, h)| {
            log::info!("camera: {w}x{h}");
            camera.read(context, (w, h), stopped)
        });
        // Whatever happened, so that others can use it.
        let closed = context.with_env(|env| {
            let _ = env.call_method(&camera.object, "stopPreview", "()V", &[]);
            let _ = env.exception_clear();
            env.call_method(&camera.object, "release", "()V", &[]).map(drop)
        });
        if let Err(error) = closed {
            log::warn!("camera not released: {error}");
        }
        found
    }

    struct Camera {
        object: GlobalRef,
        /// Clockwise degrees that make its picture upright on the display.
        rotation: i32,
    }

    impl Camera {
        /// The rear camera, or the first one of a device without.
        fn open(env: &mut JNIEnv<'_>, context: &ComponentContext) -> Result<Self> {
            const CLASS: &str = "android/hardware/Camera";
            const INFO: &str = "android/hardware/Camera$CameraInfo";
            let count = env.call_static_method(CLASS, "getNumberOfCameras", "()I", &[])?.i()?;
            let info = env.new_object(INFO, "()V", &[])?;
            // From the last to the first, so that without a rear camera the
            // first is what stays.
            let mut chosen = (0, true, 0);
            for id in (0..count).rev() {
                env.call_static_method(
                    CLASS,
                    "getCameraInfo",
                    "(ILandroid/hardware/Camera$CameraInfo;)V",
                    &[JValue::Int(id), JValue::Object(&info)],
                )?;
                let front = env.get_field(&info, "facing", "I")?.i()? == 1;
                let angle = env.get_field(&info, "orientation", "I")?.i()?;
                if !front || chosen.1 {
                    chosen = (id, front, angle);
                }
            }
            let (id, front, angle) = chosen;
            let display = display_rotation(env, context.android_context())?;
            let rotation = if front {
                (360 - (angle + display) % 360) % 360
            } else {
                (angle - display + 360) % 360
            };
            let object = env
                .call_static_method(
                    CLASS,
                    "open",
                    "(I)Landroid/hardware/Camera;",
                    &[JValue::Int(id)],
                )?
                .l()?;
            Ok(Camera { object: env.new_global_ref(object)?, rotation })
        }

        /// Shows the picture on `surface`; its frames' width and height.
        fn start(&self, env: &mut JNIEnv<'_>, surface: &GlobalRef) -> Result<(i32, i32)> {
            let params = env
                .call_method(
                    &self.object,
                    "getParameters",
                    "()Landroid/hardware/Camera$Parameters;",
                    &[],
                )?
                .l()?;
            let (width, height) = preview_size(env, &params)?;
            env.call_method(
                &params,
                "setPreviewSize",
                "(II)V",
                &[JValue::Int(width), JValue::Int(height)],
            )?;
            // Focuses by itself where the camera can.
            let modes = env
                .call_method(&params, "getSupportedFocusModes", "()Ljava/util/List;", &[])?
                .l()?;
            let mode = env.new_string("continuous-picture")?;
            let listed = !modes.is_null()
                && env
                    .call_method(
                        &modes,
                        "contains",
                        "(Ljava/lang/Object;)Z",
                        &[JValue::Object(&mode)],
                    )?
                    .z()?;
            if listed {
                env.call_method(
                    &params,
                    "setFocusMode",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&mode)],
                )?;
            }
            env.call_method(
                &self.object,
                "setParameters",
                "(Landroid/hardware/Camera$Parameters;)V",
                &[JValue::Object(&params)],
            )?;
            env.call_method(
                &self.object,
                "setDisplayOrientation",
                "(I)V",
                &[JValue::Int(self.rotation)],
            )?;
            env.call_method(
                &self.object,
                "setPreviewTexture",
                "(Landroid/graphics/SurfaceTexture;)V",
                &[JValue::Object(surface)],
            )?;
            env.call_method(&self.object, "startPreview", "()V", &[])?;
            Ok((width, height))
        }

        /// Looks at one frame after the other until one holds a code.
        fn read(
            &self,
            context: &ComponentContext,
            (width, height): (i32, i32),
            stopped: &AtomicBool,
        ) -> Result<Option<String>> {
            let (width, height) = (width as usize, height as usize);
            let (frames, frame) = mpsc::channel::<Vec<i8>>();
            let callback = context.with_env(|env| {
                proxy::implement(
                    env,
                    &["android.hardware.Camera$PreviewCallback"],
                    move |env, _, args| {
                        let data = env.get_object_array_element(args, 0)?;
                        if !data.is_null() {
                            // NV21 starts with the brightness of each pixel,
                            // which is all the decoder needs.
                            let mut luma = vec![0_i8; width * height];
                            env.get_byte_array_region(JByteArray::from(data), 0, &mut luma)?;
                            let _ = frames.send(luma);
                        }
                        Ok(None)
                    },
                )
            })?;
            let mut missed = 0;
            while !stopped.load(Ordering::SeqCst) {
                context.with_env(|env| {
                    env.call_method(
                        &self.object,
                        "setOneShotPreviewCallback",
                        "(Landroid/hardware/Camera$PreviewCallback;)V",
                        &[JValue::Object(callback.as_obj())],
                    )
                    .map(drop)
                })?;
                match frame.recv_timeout(FRAME_TIMEOUT) {
                    Ok(luma) => {
                        missed = 0;
                        if let Some(text) = decode(width, height, &luma) {
                            return Ok(Some(text));
                        }
                    }
                    Err(_) if missed == LOST => {
                        return Err(nsh::jni::errors::Error::NullPtr("camera frame"));
                    }
                    Err(_) => missed += 1,
                }
                thread::sleep(PAUSE);
            }
            Ok(None)
        }
    }

    /// The text of the first QR code in a picture of `width` × `height`
    /// brightness values.
    fn decode(width: usize, height: usize, luma: &[i8]) -> Option<String> {
        let mut picture = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| {
            luma[y * width + x] as u8
        });
        picture.detect_grids().iter().find_map(|grid| grid.decode().ok()).map(|(_, text)| text)
    }

    /// The largest 4:3 preview up to [`MAX_WIDTH`]. Every Android camera has
    /// 640 × 480.
    fn preview_size(env: &mut JNIEnv<'_>, params: &JObject<'_>) -> Result<(i32, i32)> {
        let sizes = env
            .call_method(params, "getSupportedPreviewSizes", "()Ljava/util/List;", &[])?
            .l()?;
        let count = env.call_method(&sizes, "size", "()I", &[])?.i()?;
        let mut best = (640, 480);
        for i in 0..count {
            let size =
                env.call_method(&sizes, "get", "(I)Ljava/lang/Object;", &[JValue::Int(i)])?.l()?;
            let width = env.get_field(&size, "width", "I")?.i()?;
            let height = env.get_field(&size, "height", "I")?.i()?;
            env.delete_local_ref(size)?;
            if width * 3 == height * 4 && width <= MAX_WIDTH && width > best.0 {
                best = (width, height);
            }
        }
        Ok(best)
    }

    /// Degrees the display is turned from the device's natural orientation.
    fn display_rotation(env: &mut JNIEnv<'_>, context: &GlobalRef) -> Result<i32> {
        let service = env.new_string("window")?;
        let manager = env
            .call_method(
                context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service)],
            )?
            .l()?;
        let display = env
            .call_method(&manager, "getDefaultDisplay", "()Landroid/view/Display;", &[])?
            .l()?;
        Ok(env.call_method(&display, "getRotation", "()I", &[])?.i()? * 90)
    }
}
