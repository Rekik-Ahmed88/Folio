//! The app's look: tokens, icons and the styled parts the pages share
//! (the web app's `src/components/ui`).

use nsh_base::{ButtonElement, SelectEvent, SelectItem, button, dialog, input, select, theme, tooltip};
use nsh_core::{
    element::{AdaptiveColor, FontAsset, Image, ImageAsset},
    prelude::*,
};

use crate::toasts;

pub const SERIF: FontAsset = asset!("fonts/Newsreader-Regular.ttf");

/// A color of `theme.json` that is the app's own (`income`, `hairline`, ...).
pub fn token(name: &str) -> AdaptiveColor {
    theme().color(name).unwrap_or(theme().foreground)
}

/// Tailwind classes, for what follows the window's width (`sm:`, `lg:`).
pub fn tw(classes: &'static str) -> Option<SharedString> {
    Some(classes.into())
}

/// Room for the sidebar (Tailwind's `md`).
pub fn wide() -> bool {
    window().width >= px(768.0)
}

/// A window as low as a phone on its side.
pub fn short() -> bool {
    window().height < px(480.0)
}

/// `color` as it is in the appearance shown, for the parts of a native field
/// that take one color.
pub fn shown(color: AdaptiveColor) -> Hsla {
    if dark() { color.dark } else { color.light }
}

pub fn muted() -> AdaptiveColor {
    theme().muted_foreground
}

macro_rules! icons {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(pub const $name: ImageAsset = asset!($file);)*
    };
}

icons! {
    ARROW_LEFT_RIGHT = "icons/arrow-left-right.svg",
    ARROW_UP_RIGHT = "icons/arrow-up-right.svg",
    CALENDAR = "icons/calendar.svg",
    CHART = "icons/chart-column.svg",
    CHECK = "icons/check.svg",
    CHEVRON_DOWN = "icons/chevron-down.svg",
    CHEVRON_LEFT = "icons/chevron-left.svg",
    CHEVRON_RIGHT = "icons/chevron-right.svg",
    COMPASS = "icons/compass.svg",
    DOWNLOAD = "icons/download.svg",
    ELLIPSIS = "icons/ellipsis.svg",
    FILE_JSON = "icons/file-json.svg",
    FILE_UP = "icons/file-up.svg",
    FOLD = "icons/fold.svg",
    FOLDER_OPEN = "icons/folder-open.svg",
    GRID = "icons/layout-grid.svg",
    KEY_ROUND = "icons/key-round.svg",
    KEYBOARD = "icons/keyboard.svg",
    LIST = "icons/list.svg",
    LOADER = "icons/loader-circle.svg",
    MOON = "icons/moon.svg",
    PANEL_CLOSE = "icons/panel-left-close.svg",
    PANEL_OPEN = "icons/panel-left-open.svg",
    PENCIL = "icons/pencil.svg",
    PIGGY = "icons/piggy-bank.svg",
    PLUS = "icons/plus.svg",
    REPEAT = "icons/repeat.svg",
    ROTATE_CCW = "icons/rotate-ccw.svg",
    SCAN_LINE = "icons/scan-line.svg",
    SEARCH = "icons/search.svg",
    SETTINGS = "icons/settings.svg",
    SUN = "icons/sun.svg",
    TARGET = "icons/target.svg",
    TRASH = "icons/trash-2.svg",
    UPLOAD = "icons/upload.svg",
    WALLET = "icons/wallet.svg",
    WIFI = "icons/wifi.svg",
    X = "icons/x.svg",
}

pub fn category_icon(id: &str) -> ImageAsset {
    match id {
        "salary" => asset!("icons/briefcase.svg"),
        "freelance" => asset!("icons/laptop.svg"),
        "investments" => asset!("icons/trending-up.svg"),
        "other-income" => asset!("icons/banknote.svg"),
        "housing" => asset!("icons/house.svg"),
        "groceries" => asset!("icons/shopping-basket.svg"),
        "dining" => asset!("icons/utensils.svg"),
        "transport" => asset!("icons/car.svg"),
        "utilities" => asset!("icons/zap.svg"),
        "health" => asset!("icons/heart-pulse.svg"),
        "entertainment" => asset!("icons/ticket.svg"),
        "shopping" => asset!("icons/shopping-bag.svg"),
        "subscriptions" => asset!("icons/repeat.svg"),
        "travel" => asset!("icons/plane.svg"),
        _ => asset!("icons/circle-dashed.svg"),
    }
}

pub fn icon(src: ImageAsset, size: f32, color: impl Fn() -> AdaptiveColor + 'static) -> Image {
    image(src).size(px(size)).tint_color(color)
}

/// The spinning circle of something that takes a while.
pub fn spinner(color: impl Fn() -> AdaptiveColor + 'static) -> Image {
    icon(LOADER, 16.0, color).animation(KeyframeAnimation::new(Keyframes::Spin))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Primary,
    Secondary,
    Outline,
    Ghost,
}

/// The web app's `Button`: 44 pt tall, sinking slightly when pressed.
pub fn btn(variant: Variant) -> ButtonElement {
    let base = button()
        .h(px(44.0))
        .px_4()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(px(12.0))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .transition()
        .duration(150.0)
        .active(|s| s.scale(0.96))
        .disabled_style(|s| s.opacity(0.4))
        .focus_visible(|s| s.ring(px(2.0)).ring_color(move || theme().ring.opacity(0.7)));
    match variant {
        Variant::Primary => base
            .bg(move || theme().primary)
            .text_color(move || theme().primary_foreground)
            .hover(|s| s.bg(move || theme().primary.opacity(0.9))),
        Variant::Secondary => base
            .bg(move || theme().secondary)
            .text_color(move || theme().secondary_foreground)
            .ring(px(1.0))
            .ring_color(|| token("hairline"))
            .hover(|s| s.bg(move || theme().accent)),
        Variant::Outline => base
            .text_color(move || theme().foreground)
            .ring(px(1.0))
            .ring_color(|| token("hairline"))
            .hover(|s| s.bg(move || theme().accent)),
        Variant::Ghost => base
            .text_color(move || theme().foreground)
            .hover(|s| s.bg(move || theme().accent)),
    }
}

/// A ghost button for what takes something away.
pub fn destructive(label: &'static str) -> ButtonElement {
    btn(Variant::Ghost).child(text(label).text_color(move || theme().destructive))
}

/// A square ghost button of one icon.
pub fn icon_btn(src: ImageAsset, label: &'static str) -> ButtonElement {
    btn(Variant::Ghost)
        .size(px(36.0))
        .px_0()
        .rounded(px(8.0))
        .accessibility_label(label)
        .child(icon(src, 16.0, || theme().foreground))
}

pub fn card() -> View {
    view()
        .rounded(px(24.0))
        .bg(move || theme().card)
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
}

pub fn card_header(title: &'static str, subtitle: &'static str) -> View {
    view()
        .gap_1()
        .child(text(title).text_sm().font_weight(FontWeight::MEDIUM))
        .child(text(subtitle).text_sm().text_color(muted))
}

/// A thin bar filled to `percent()` of its width.
pub fn bar(
    percent: impl Fn() -> f64 + 'static,
    color: impl Fn() -> AdaptiveColor + 'static,
) -> View {
    view()
        .h(px(6.0))
        .rounded_full()
        .overflow_hidden()
        .bg(move || theme().accent)
        .child(
            view()
                .h_full()
                .rounded_full()
                .bg(color)
                .w(move || relative((percent() / 100.0) as f32)),
        )
}

/// Brings a page section in: a fade and a 10 pt lift, `delay` ms after the
/// page opens (the web app's `folio-enter`).
pub fn enter(delay: f32, content: impl IntoElement) -> View {
    let shown = animated_value(0.0);
    shown.timing_with(
        1.0,
        Timing { delay_ms: delay, ..Timing::new(450.0, Easing::Bezier(0.22, 1.0, 0.36, 1.0)) },
    );
    view()
        .bind_opacity(&shown)
        .bind_translate_y(&shown.interpolate(&[0.0, 1.0], &[10.0, 0.0]))
        .child(content)
}

// ── Forms ───────────────────────────────────────────────────────────────────

pub fn field(label: &'static str, control: impl IntoElement) -> View {
    view()
        .gap_2()
        .child(text(label).text_sm().font_weight(FontWeight::MEDIUM))
        .child(control)
}

/// The web app's `Input`.
pub fn text_field() -> Input {
    input()
        .h(px(44.0))
        .w_full()
        .px_3()
        .rounded(px(12.0))
        .bg(move || theme().secondary)
        .text_sm()
        .text_color(move || theme().foreground)
        .placeholder_color(|| shown(muted().opacity(0.8)))
        .caret_color(|| shown(theme().foreground))
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
        .focus(|s| s.ring(px(2.0)).ring_color(move || theme().ring.opacity(0.7)))
}

/// The track of a row of [`segment`]s.
pub fn segments() -> View {
    view().flex_row().gap_1().p_1().rounded(px(16.0)).bg(move || theme().secondary)
}

/// One choice of a few, raised while `on()`.
pub fn segment(
    label: &'static str,
    on: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> ButtonElement {
    button()
        .items_center()
        .justify_center()
        .rounded(px(12.0))
        .selected(on)
        .on_press(on_press)
        .transition_colors()
        .duration(150.0)
        .selected_style(|s| {
            s.bg(move || theme().card).ring(px(1.0)).ring_color(|| token("hairline"))
        })
        .child(
            text(label)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || if on() { theme().foreground } else { muted() }),
        )
}

/// What opens a list or a calendar: the look of an input, `title` and an icon.
pub fn trigger(title: impl Fn() -> String + 'static, mark: ImageAsset) -> View {
    view()
        .h(px(44.0))
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .rounded(px(12.0))
        .bg(move || theme().secondary)
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
        .focus_visible(|s| s.ring(px(2.0)).ring_color(move || theme().ring.opacity(0.7)))
        .child(text(title).text_sm().truncate().flex_1())
        .child(icon(mark, 16.0, muted))
}

/// A field that picks one of `options` (id and title).
pub fn dropdown(
    label: &'static str,
    value: Signal<SharedString>,
    options: impl Fn() -> Vec<(SharedString, SharedString)> + 'static,
) -> impl IntoElement {
    let options = computed(options);
    let open = signal(false);
    let title = move || {
        options.with(|all| {
            all.iter()
                .find(|(id, _)| *id == value.get())
                .map(|(_, title)| title.to_string())
                .unwrap_or_default()
        })
    };
    select()
        .items(move || {
            options.with(|all| {
                all.iter()
                    .map(|(id, title)| SelectItem::new(id.clone(), title.clone()))
                    .collect::<Vec<_>>()
            })
        })
        .value(move || Some(value.get()))
        .on_change(move |next: &Option<SharedString>| {
            if let Some(next) = next {
                value.set(next.clone());
            }
        })
        .open(move || Some(open.get()))
        .on_open_change(move |event: &SelectEvent| {
            if let SelectEvent::OpenChange(now, _) = event {
                follow_popup(open, *now);
            }
        })
        .accessibility_label(label)
        .offset(px(4.0))
        .popup_class(POPUP)
        .popup_starting_class(POPUP_AWAY)
        .popup_ending_class(POPUP_AWAY)
        .backdrop_class("bg-black/50")
        .item_class("rounded-sm px-3 py-2.5 text-sm focus:bg-accent selected:font-medium")
        .trigger(trigger(title, CHEVRON_DOWN))
}

/// The list or calendar that is open, by the signal it opens with.
#[derive(Clone, Default)]
struct OpenPopup(Option<Signal<bool>>);

/// Opens or closes a list or calendar as nsh asks. It needs no keyboard, and
/// Android's Back closes it first: nsh hands Back to the dialog around it.
pub fn follow_popup(open: Signal<bool>, now: bool) {
    open.set(now);
    global::<OpenPopup>().set(OpenPopup(now.then_some(open)));
    if now {
        dismiss_keyboard();
    }
}

/// Closes the open list or calendar; false if there is none.
fn close_popup() -> bool {
    let popup = global::<OpenPopup>().get_untracked().0;
    global::<OpenPopup>().set(OpenPopup(None));
    // The signal is gone if its dialog closed with the list still open.
    popup.is_some_and(|open| open.try_set(false))
}

/// What the pointer resting on an element shows beside it, while `on()`.
pub fn hint(
    label: impl Fn() -> String + 'static,
    placement: Placement,
    on: impl Fn() -> bool + 'static,
) -> impl IntoTooltip {
    tooltip()
        .placement(placement)
        .offset(px(8.0))
        .disabled(move || !on())
        .app_class(tw("rounded-sm bg-popover px-2.5 py-1.5 ring-1 ring-hairline shadow-lg transition \
                duration-150"))
        .starting_class("opacity-0")
        .ending_class("opacity-0")
        .child(text(label).text_xs().text_color(move || theme().popover_foreground))
}

// ── Popups and dialogs ──────────────────────────────────────────────────────

/// The look of a list or menu that opens over the page.
pub const POPUP: &str = "rounded-md bg-popover p-1 text-popover-foreground ring-1 ring-hairline \
    shadow-lg transition duration-150";
/// That look as it comes and goes.
pub const POPUP_AWAY: &str = "opacity-0 scale-95";

/// A card over the dimmed page, `width` pt wide at most. A press beside it,
/// Escape and Android's Back call `on_close`.
pub fn modal(
    label: &'static str,
    width: f32,
    on_close: impl Fn() + Copy + 'static,
    content: View,
) -> impl IntoElement {
    let appear = motion().entering(
        MotionSpec::new(KeyframeTiming::new(200.0).easing(Easing::Bezier(0.22, 1.0, 0.36, 1.0)))
            .values(MotionChannel::Opacity, [0.0, 1.0])
            .values(MotionChannel::TranslateY, [10.0, 0.0])
            .values(MotionChannel::Scale, [0.97, 1.0]),
    );
    let card = content
        .bind_motion(&appear)
        .rounded(px(24.0))
        .bg(move || theme().popover)
        .text_color(move || theme().popover_foreground)
        .p_5()
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
        .shadow_2xl()
        .child(
            icon_btn(X, "Close").absolute().top(px(12.0)).right(px(12.0)).on_press(on_close),
        );
    let centered = view()
        .flex_grow(1.0)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .p_safe_area()
        .child(view().w_full().max_w(px(width + 32.0)).p_4().child(card));
    let back = move || {
        if !close_popup() {
            on_close();
        }
    };
    // `close_on_escape` would close it before `back` is asked.
    dialog().label(label).animation(ModalAnimation::Fade).close_on_escape(false).on_cancel(back).child(
        view()
            .flex_1()
            // The card gets the room above the keyboard and scrolls in it.
            .pb_keyboard()
            // A press on the dimmed page closes the dialog.
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .bg(move || theme().background.opacity(0.7))
                    .on_press(on_close),
            )
            .child(
                scroll()
                    .test_id("modal-scroll")
                    // A tap on a button works with the keyboard up, instead
                    // of only hiding it.
                    .keyboard_taps(KeyboardTaps::Handled)
                    .flex_1()
                    .child(centered),
            )
            .child(toasts::in_dialog()),
    )
}

pub fn modal_header(title: impl Into<SharedString>, description: impl Into<SharedString>) -> View {
    view()
        .gap_1()
        .pr_8()
        .child(
            text(title.into())
                .font_family(SERIF.family)
                .font_weight(FontWeight::MEDIUM)
                .text_xl(),
        )
        .child(text(description.into()).text_sm().text_color(muted))
}

/// Cancel and `action`: stacked on phones, at the right on wide windows.
pub fn modal_actions(on_cancel: impl Fn() + 'static, action: impl IntoElement) -> View {
    modal_choice("Cancel", on_cancel, action)
}

/// [`modal_actions`] with its own word for Cancel.
pub fn modal_choice(
    cancel: &'static str,
    on_cancel: impl Fn() + 'static,
    action: impl IntoElement,
) -> View {
    view()
        .app_class(tw("flex-col-reverse gap-2 sm:flex-row sm:justify-end"))
        .child(btn(Variant::Outline).on_press(on_cancel).child(text(cancel)))
        .child(action)
}
