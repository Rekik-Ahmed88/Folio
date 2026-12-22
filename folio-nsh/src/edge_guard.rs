//! Keeps Android's Back gesture, a swipe in from the side of the screen, off
//! what is itself swiped sideways there.

use nsh_core::prelude::*;

const NAME: &str = "folio.edge-guard";

/// A part of the window, `height` pt tall and as wide as the window, whose
/// swipes are the app's. Android grants an app at most 200 pt of each side.
pub fn edge_guard(height: f32) -> impl IntoElement {
    when(
        || cfg!(target_os = "android"),
        move || {
            native(NAME)
                .prop("size", move || {
                    serde_json::json!([f32::from(window().width), height])
                })
                .absolute()
                .left_0()
                .right_0()
                .h(px(height))
                .pointer_events(PointerEvents::None)
        },
    )
}

#[cfg(target_os = "android")]
pub use android::register;

#[cfg(target_os = "android")]
mod android {
    use std::rc::Rc;

    use nsh::{
        ComponentContext, Components, NativeComponent,
        jni::{
            JNIEnv,
            errors::Result,
            objects::{GlobalRef, JValue},
        },
    };
    use nsh_core::JsonValue;

    pub fn register(components: &Components) {
        components.register(
            super::NAME,
            Rc::new(|context: ComponentContext| -> Box<dyn NativeComponent> {
                let guard = context
                    .with_env(|env| Guard::new(env, &context))
                    .expect("Android makes an empty view");
                Box::new(guard)
            }),
        );
    }

    /// An empty view that has the system leave its area alone.
    struct Guard {
        view: GlobalRef,
        /// Pixels per point.
        density: f32,
    }

    impl Guard {
        fn new(env: &mut JNIEnv<'_>, context: &ComponentContext) -> Result<Self> {
            let context = context.android_context();
            let view = env.new_object(
                "android/view/View",
                "(Landroid/content/Context;)V",
                &[JValue::Object(context)],
            )?;
            let resources = env
                .call_method(context, "getResources", "()Landroid/content/res/Resources;", &[])?
                .l()?;
            let metrics = env
                .call_method(
                    &resources,
                    "getDisplayMetrics",
                    "()Landroid/util/DisplayMetrics;",
                    &[],
                )?
                .l()?;
            let density = env.get_field(&metrics, "density", "F")?.f()?;
            Ok(Guard { view: env.new_global_ref(view)?, density })
        }

        /// Asks for `width` by `height` pt from the view's corner.
        fn exclude(&self, env: &mut JNIEnv<'_>, width: f64, height: f64) -> Result<()> {
            let pixels = |points: f64| JValue::Int((points * f64::from(self.density)) as i32);
            let rect = env.new_object(
                "android/graphics/Rect",
                "(IIII)V",
                &[JValue::Int(0), JValue::Int(0), pixels(width), pixels(height)],
            )?;
            let rects = env
                .call_static_method(
                    "java/util/Collections",
                    "singletonList",
                    "(Ljava/lang/Object;)Ljava/util/List;",
                    &[JValue::Object(&rect)],
                )?
                .l()?;
            env.call_method(
                &self.view,
                "setSystemGestureExclusionRects",
                "(Ljava/util/List;)V",
                &[JValue::Object(&rects)],
            )?;
            Ok(())
        }
    }

    impl NativeComponent for Guard {
        fn view(&self) -> &GlobalRef {
            &self.view
        }

        fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
            let side = |i: usize| value.and_then(|v| v.get(i)).and_then(JsonValue::as_f64);
            let ("size", Some(width), Some(height)) = (name, side(0), side(1)) else {
                return;
            };
            if let Err(error) = self.exclude(env, width, height) {
                // Android 9 and older have neither the method nor the gesture.
                let _ = env.exception_clear();
                log::warn!("the side gestures were not turned off: {error}");
            }
        }
    }
}
