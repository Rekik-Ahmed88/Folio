//! What covers the window while the app starts
//! (`src/components/layout/splash-screen.tsx`).

use std::time::Duration;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::{
    tour,
    ui::{self, SERIF, icon, muted, token},
};

/// How long the mark stays before it fades away.
const SHOW: Duration = Duration::from_millis(1500);
const EXIT: Duration = Duration::from_millis(450);

const EASE: Easing = Easing::Bezier(0.25, 0.1, 0.25, 1.0);
const EASE_ENTER: Easing = Easing::Bezier(0.22, 1.0, 0.36, 1.0);
const EASE_EXIT: Easing = Easing::Bezier(0.4, 0.0, 1.0, 1.0);

/// How long the page then takes to fade in.
const REVEAL: Duration = Duration::from_millis(300);

/// `page` behind the splash, fading in once it is gone.
///
/// The page is drawn from the start and a cover over it fades out: a page that
/// faded in itself would first be drawn, which takes a while on a first start,
/// just when it should show, and would stay hidden without its animation.
pub fn behind_splash(page: impl IntoElement) -> impl IntoElement {
    let covered = signal(true);
    let cover = animated_value(1.0);
    set_timeout(SHOW + EXIT, move || {
        fade(cover, 0.0, REVEAL.as_millis() as f32, EASE);
        tour::start_once();
    });
    set_timeout(SHOW + EXIT + REVEAL, move || covered.set(false));
    view().flex_1().child(page).child(when(
        move || covered.get(),
        move || {
            view()
                .test_id("splash")
                .accessibility_elements_hidden(true)
                .absolute()
                .inset_0()
                .items_center()
                .justify_center()
                .bg(move || theme().background)
                .bind_opacity(&cover)
                .child(splash())
        },
    ))
}

/// Moves `value`, at once when the user asks for less motion.
fn fade(value: AnimatedValue, to: f32, ms: f32, easing: Easing) {
    if untracked(reduce_motion) {
        value.set(to);
    } else {
        value.timing(to, ms, easing);
    }
}

fn splash() -> impl IntoElement {
    let content = motion().entering(
        MotionSpec::new(KeyframeTiming::new(300.0).easing(EASE))
            .values(MotionChannel::Opacity, [0.0, 1.0]),
    );
    set_timeout(SHOW, move || {
        content.play(
            MotionSpec::new(KeyframeTiming::new(400.0).easing(EASE_EXIT))
                .values(MotionChannel::Opacity, [1.0, 0.0])
                .values(MotionChannel::Scale, [1.0, 1.06]),
        );
    });
    let word = motion().entering(
        MotionSpec::new(KeyframeTiming::new(550.0).easing(EASE_ENTER).delay(260.0))
            .values(MotionChannel::Opacity, [0.0, 1.0])
            .values(MotionChannel::TranslateY, [8.0, 0.0]),
    );
    view()
        .items_center()
        .gap_4()
        .bind_motion(&content)
        .child(mark())
        .child(
            text("Folio")
                .font_family(SERIF.family)
                .text_sm()
                .text_color(muted)
                .bind_motion(&word),
        )
        .child(track())
}

/// The app's icon, a sheet with a folded corner, over a slow glow.
fn mark() -> impl IntoElement {
    let enter = motion().entering(
        MotionSpec::new(KeyframeTiming::new(750.0).easing(EASE_ENTER))
            .track(
                MotionChannel::Opacity,
                [Keyframe::new(0.0), Keyframe::at(0.6, 1.0), Keyframe::new(1.0)],
            )
            .track(
                MotionChannel::Scale,
                [Keyframe::new(0.86), Keyframe::at(0.6, 1.03), Keyframe::new(1.0)],
            ),
    );
    let glow = motion().entering(
        MotionSpec::new(
            KeyframeTiming::new(3200.0).easing(Easing::EaseInOut).delay(400.0).iterations(None),
        )
        .values(MotionChannel::Opacity, [0.5, 1.0, 0.5])
        .values(MotionChannel::Scale, [1.0, 1.12, 1.0]),
    );
    view()
        .size(px(64.0))
        .bind_motion(&enter)
        .child(
            view()
                .app_class(ui::tw("absolute inset-0 rounded-2xl bg-income/20 blur-xl"))
                .bind_motion(&glow),
        )
        .child(view().absolute().inset_0().rounded(px(16.0)).bg(move || theme().card))
        .child(
            view()
                .absolute()
                .left(px(16.0))
                .top(px(12.0))
                .w(px(32.0))
                .h(px(40.0))
                .rounded(px(5.0))
                .bg(move || theme().foreground),
        )
        .child(
            icon(ui::FOLD, 10.0, || token("income")).absolute().left(px(38.0)).top(px(12.0)),
        )
}

/// The bar that fills while the splash shows.
fn track() -> impl IntoElement {
    let enter = motion().entering(
        MotionSpec::new(KeyframeTiming::new(300.0).easing(EASE).delay(150.0))
            .values(MotionChannel::Opacity, [0.0, 1.0]),
    );
    let fill = motion().entering(
        MotionSpec::new(KeyframeTiming::new(1300.0).easing(EASE_ENTER).delay(150.0))
            .values(MotionChannel::TranslateX, [-96.0, 0.0]),
    );
    view()
        .w(px(96.0))
        .h(px(2.0))
        .rounded_full()
        .overflow_hidden()
        .bg(move || theme().accent)
        .bind_motion(&enter)
        .child(
            view()
                .size_full()
                .rounded_full()
                .bg(move || theme().foreground.opacity(0.6))
                .bind_motion(&fill),
        )
}
