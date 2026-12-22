//! The navigation of narrow windows: a bar that floats over the page, with a
//! pill on the page shown. A swipe along the bar moves the pill, and the page
//! it is let go on opens.

use nsh_base::{button, theme};
use nsh_core::{Haptic, PanActivation, TouchEvent, TouchPhase, prelude::*};

use crate::{
    edge_guard::edge_guard,
    shell::NAV,
    store::{self, Page},
    tour::Targets,
    ui::{icon, muted, token, tw, wide},
};

const HEIGHT: f32 = 60.0;
/// Between the bar and the pill in it.
const INSET: f32 = 6.0;
/// Between the bar and the window's edges.
const MARGIN: f32 = 12.0;
const MAX_WIDTH: f32 = 440.0;
/// The speed, in points per second, from which a swipe too short to reach the
/// next page goes there all the same.
const FLICK: f32 = 300.0;
const LAST: usize = NAV.len() - 1;

/// What the bar covers at the bottom of a narrow window.
pub fn covered() -> Points {
    if wide() { px(0.0) } else { safe_area().bottom + px(MARGIN + HEIGHT) }
}

fn width() -> f32 {
    let insets = safe_area();
    let room = f32::from(window().width - insets.left - insets.right);
    (room - 2.0 * MARGIN).min(MAX_WIDTH)
}

/// The width of one page's part of the bar.
fn slot() -> f32 {
    (width() - 2.0 * INSET) / NAV.len() as f32
}

/// The page whose part is at `x`.
fn page_at(x: f32, slot: f32) -> usize {
    (x / slot).round().clamp(0.0, LAST as f32) as usize
}

pub fn dock(targets: Targets) -> impl IntoElement {
    let slot = computed(slot);
    // Where the pill is, from the first page's part.
    let x = animated_value(untracked(|| store::page().get().0 as f32 * slot.get()));
    let settle = move |page: usize| {
        let to = page as f32 * slot.get_untracked();
        if untracked(reduce_motion) {
            x.set(to);
        } else {
            x.spring(to, Spring::new(300.0).damping_ratio(0.85));
        }
    };
    // It follows the page, however that changed, and sticks to its part when
    // the window changes.
    let last_slot = stored(slot.get_untracked());
    effect(move || {
        let (page, slot) = (store::page().get().0, slot.get());
        if last_slot.replace(slot) == slot {
            settle(page);
        } else {
            x.set(page as f32 * slot);
        }
    });

    // The page under the pill during a swipe.
    let passing = signal(None::<usize>);
    let from = stored(None::<f32>);
    let lit = move || passing.get().unwrap_or(store::page().get().0);

    let buttons = NAV.iter().enumerate().map(|(i, &(label, mark))| {
        let color = move || if lit() == i { theme().foreground } else { muted() };
        button()
            .element_ref(&targets.dock[i])
            .flex_1()
            .h_full()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .rounded_full()
            .selected(move || store::page().get().0 == i)
            .on_press(move || store::page().set(Page(i)))
            .child(icon(mark, 16.0, color))
            .child(text(label).text_xs().font_weight(FontWeight::MEDIUM).text_color(color))
    });
    let bar = view()
        .test_id("dock")
        .w(|| px(width()))
        .h(px(HEIGHT))
        .p(px(INSET))
        .flex_row()
        .rounded_full()
        .bg(move || theme().popover)
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
        .shadow_lg()
        .pan_activation(PanActivation { active_offset_x: Some(px(8.0)), ..Default::default() })
        .pan_values(Some(&x), None)
        .on_pan_start(move |pan: &PanEvent| {
            from.replace(Some(f32::from(pan.origin.x)));
        })
        .on_touch(move |touch: &TouchEvent| {
            let (Some(from), TouchPhase::Move) = (from.get(), touch.phase) else {
                return;
            };
            let Some(finger) = touch.points.first() else {
                return;
            };
            let slot = slot.get_untracked();
            let page = store::page().get_untracked().0;
            let over = page_at(page as f32 * slot + f32::from(finger.page.x) - from, slot);
            // Only phones have it: the desktops log that they do not.
            if cfg!(target_os = "android") && over != untracked(lit) {
                haptic(Haptic::Selection);
            }
            passing.set(Some(over));
        })
        .on_pan_end(move |pan: &PanEvent| {
            from.replace(None);
            passing.set(None);
            let slot = slot.get_untracked();
            let page = store::page().get_untracked().0;
            let end = (page as f32 * slot + f32::from(pan.translation.x))
                .clamp(0.0, LAST as f32 * slot);
            // The value went on past the ends, where the pill stopped.
            x.set(end);
            let next = match page_at(end, slot) {
                _ if pan.cancelled => page,
                over if over == page && pan.velocity_x > FLICK => (page + 1).min(LAST),
                over if over == page && pan.velocity_x < -FLICK => page.saturating_sub(1),
                over => over,
            };
            if next == page {
                settle(page);
            } else {
                store::page().set(Page(next));
            }
        })
        .child(dynamic(move || pill(x, slot.get())))
        .children(buttons);
    view()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .items_center()
        .pt_6()
        .pb(|| safe_area().bottom + px(MARGIN))
        .pointer_events(PointerEvents::BoxNone)
        // The page fades out behind the bar.
        .child(
            view()
                .app_class(tw("absolute inset-0 bg-linear-to-t from-background to-transparent"))
                .pointer_events(PointerEvents::None),
        )
        .child(
            view()
                .w_full()
                .items_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(edge_guard(HEIGHT))
                .child(bar),
        )
}

fn pill(x: AnimatedValue, slot: f32) -> impl IntoElement {
    let end = LAST as f32 * slot;
    view()
        .test_id("dock-pill")
        .absolute()
        .left(px(INSET))
        .top(px(INSET))
        .w(px(slot))
        .h(px(HEIGHT - 2.0 * INSET))
        .rounded_full()
        .bg(move || theme().accent)
        .bind_translate_x(&x.interpolate(&[0.0, end], &[0.0, end]))
}
