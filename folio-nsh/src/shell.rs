//! The app shell (`src/components/layout/app-shell.tsx`): a sidebar on wide
//! windows, a dock on narrow ones, the header and the page.

use nsh_base::{ButtonElement, button, theme};
use nsh_core::{
    element::{AnyElement, ElementRef, ImageAsset, LayoutCurve, LayoutTransition},
    prelude::*,
};

use crate::{
    accounts, activity, budgets, dock, finance, goals, import, insights, overview, settings,
    store::{self, Editor, Month, Page, Sheet, sidebar_open},
    sync_dialog, toasts, transaction_dialog,
    tour::{self, Targets},
    ui::{self, Variant, btn, hint, icon, icon_btn, muted, short, wide},
};

pub const NAV: [(&str, ImageAsset); 4] = [
    ("Overview", ui::GRID),
    ("Activity", ui::LIST),
    ("Budgets", ui::PIGGY),
    ("Insights", ui::CHART),
];

pub fn shell() -> impl IntoElement {
    let targets = Targets::new();
    let aside = element_ref();
    view()
        .flex_1()
        .flex_row()
        .child(when(wide, move || sidebar(targets, aside)))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(header(targets, aside))
                .child(
                    // While searching, a tap on a button works at once
                    // instead of only hiding the keyboard.
                    scroll().keyboard_taps(KeyboardTaps::Handled).flex_1().child(
                        view()
                            .items_center()
                            .pt_6()
                            .pb(|| dock::covered() + px(24.0))
                            .pl(left_gap)
                            .pr(right_gap)
                            .child(view().w_full().max_w(px(960.0)).child(dynamic(page))),
                    ),
                )
                .child(when(move || !wide(), move || dock::dock(targets))),
        )
        .child(transaction_dialog::transaction_dialog())
        .child(settings::settings_dialog())
        .child(import::import_dialog())
        .child(settings::restore_dialog())
        .child(settings::clear_dialog())
        .child(sync_dialog::sync_dialog())
        .child(accounts::accounts_dialog())
        .child(goals::goal_dialog())
        .child(tour::tour(targets))
        .child(toasts::toasts())
}

fn page() -> AnyElement {
    match store::page().get().0 {
        0 => overview::overview().into_element(),
        1 => activity::activity().into_element(),
        2 => budgets::budgets().into_element(),
        _ => insights::insights().into_element(),
    }
}

/// The page's margin at the left, clear of a phone's camera, which the
/// sidebar keeps off where there is one.
fn left_gap() -> Points {
    if wide() { px(32.0) } else { safe_area().left + px(16.0) }
}

fn right_gap() -> Points {
    safe_area().right + px(if wide() { 32.0 } else { 16.0 })
}

fn logo(named: impl Fn() -> bool + 'static) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .child(
            view()
                .size(px(32.0))
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .bg(move || theme().primary)
                .child(icon(ui::WALLET, 16.0, || theme().primary_foreground)),
        )
        .child(when(named, || text("Folio").font_family(ui::SERIF.family).text_xl()))
}

/// Folded, it shows only icons, whose names the pointer brings up.
fn sidebar(targets: Targets, aside: ElementRef) -> impl IntoElement {
    view()
        .element_ref(&aside)
        .test_id("sidebar")
        .w(|| safe_area().left + px(if sidebar_open() { 224.0 } else { 64.0 }))
        .overflow_hidden()
        .pl(|| safe_area().left + px(16.0))
        .pr_4()
        .pt(|| safe_area().top + px(if short() { 8.0 } else { 24.0 }))
        .pb(|| safe_area().bottom + px(if short() { 8.0 } else { 24.0 }))
        .border_r_1()
        .border_color(move || theme().border.opacity(0.8))
        .child(
            logo(sidebar_open)
                .px(|| px(if sidebar_open() { 8.0 } else { 0.0 }))
                .mb(|| px(if short() { 12.0 } else { 32.0 })),
        )
        // It scrolls if the window is too low for it. The room around the
        // buttons is for the ring of the one with the keyboard focus.
        .child(scroll().flex_1().min_h_0().m(px(-4.0)).child(view().p_1().gap_1().child(
            NAV.iter().enumerate().map(|(i, &(label, mark))| {
                let on = move || store::page().get().0 == i;
                let color = move || if on() { theme().foreground } else { muted() };
                rail_button(44.0)
                    .element_ref(&targets.sidebar[i])
                    .accessibility_label(label)
                    .tooltip(hint(move || label.into(), Placement::Right, || !sidebar_open()))
                    .gap_3()
                    .selected(on)
                    .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
                    .selected_style(|s| s.bg(move || theme().accent))
                    .on_press(move || store::page().set(Page(i)))
                    .child(icon(mark, 16.0, color))
                    .child(when(sidebar_open, move || {
                        text(label).text_sm().font_weight(FontWeight::MEDIUM).text_color(color)
                    }))
            }).collect::<Vec<_>>(),
        )))
        .child(
            view()
                .mt(|| px(if short() { 8.0 } else { 16.0 }))
                .pt(|| px(if short() { 8.0 } else { 16.0 }))
                .border_t_1()
                .border_color(move || theme().border.opacity(0.8))
                .child(account_button()),
        )
        .child(
            settings_button()
                .element_ref(&targets.sidebar_settings)
                .mt(|| px(if short() { 4.0 } else { 12.0 })),
        )
}

/// A row of the sidebar: its icon stays in the middle when it is folded.
fn rail_button(height: f32) -> ButtonElement {
    button()
        .h(move || px(if short() { 36.0 } else { height }))
        .flex_row()
        .items_center()
        .px(|| px(if sidebar_open() { 12.0 } else { 8.0 }))
        .rounded(px(12.0))
}

/// The account shown, which opens the accounts.
fn account_button() -> impl IntoElement {
    let name = || {
        store::ledger().with(|l| {
            let account = l.data.accounts.iter().find(|a| a.id == l.account());
            account.map_or("Main".to_owned(), |a| a.name.clone())
        })
    };
    rail_button(40.0)
        .test_id("account")
        .accessibility_label(move || Some(name().into()))
        .tooltip(hint(name, Placement::Right, || !sidebar_open()))
        .gap_2()
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .on_press(|| store::sheet().set(Sheet::Accounts))
        .child(icon(ui::WALLET, 16.0, || theme().foreground))
        .child(when(sidebar_open, move || {
            text(name).test_id("account-name").text_sm().truncate().flex_1().min_w_0()
        }))
        .child(when(sidebar_open, || icon(ui::CHEVRON_DOWN, 12.0, muted)))
}

fn settings_button() -> ButtonElement {
    rail_button(40.0)
        .accessibility_label("Settings")
        .tooltip(hint(|| "Settings".into(), Placement::Right, || !sidebar_open()))
        .gap_2()
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .on_press(open_settings)
        .child(icon(ui::SETTINGS, 16.0, muted))
        .child(when(sidebar_open, || text("Settings").text_sm().text_color(muted)))
}

fn open_settings() {
    store::sheet().set(Sheet::Settings);
}

fn header(targets: Targets, aside: ElementRef) -> impl IntoElement {
    let add = move || {
        btn(Variant::Primary)
            .element_ref(&targets.add)
            .h(px(36.0))
            .px_3()
            .rounded(px(8.0))
            .accessibility_label("Add transaction")
            .on_press(|| store::editor().set(Editor::Create))
            .child(icon(ui::PLUS, 16.0, || theme().primary_foreground))
            .child(when(|| window().width >= px(640.0), || text("Add transaction")))
    };
    view()
        .pt_safe_area_plus(px(12.0))
        .pb_3()
        .pl(left_gap)
        .pr(right_gap)
        .border_b_1()
        .border_color(move || theme().border.opacity(0.8))
        .items_center()
        .child(
            view()
                .w_full()
                .max_w(px(1024.0))
                .flex_row()
                .items_center()
                .justify_between()
                .child(when(wide, move || header_start(aside)).otherwise(|| logo(|| true)))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(add())
                        .child(when(move || !wide(), move || {
                            icon_btn(ui::SETTINGS, "Settings")
                                .element_ref(&targets.gear)
                                .on_press(open_settings)
                        })),
                ),
        )
        .child(when(move || !wide(), || {
            view().mt_2().items_center().child(month_switcher())
        }))
}

/// The sidebar's switch, which Android goes without, and the month.
fn header_start(aside: ElementRef) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .child(when(|| !cfg!(target_os = "android"), move || {
            when(sidebar_open, move || sidebar_switch(ui::PANEL_CLOSE, "Collapse sidebar", aside))
                .otherwise(move || sidebar_switch(ui::PANEL_OPEN, "Expand sidebar", aside))
        }))
        .child(month_switcher())
}

fn sidebar_switch(mark: ImageAsset, label: &'static str, aside: ElementRef) -> impl IntoElement {
    icon_btn(mark, label)
        .tooltip(hint(move || label.into(), Placement::Bottom, || true))
        .on_press(move || {
            if !untracked(reduce_motion) {
                aside.animate_layout(LayoutTransition::new(LayoutCurve::EaseInEaseOut, 300.0));
            }
            store::toggle_sidebar();
        })
}

fn month_switcher() -> impl IntoElement {
    let shift = |by: i32| {
        move || store::month().update(|m| *m = Month(finance::shift_month(&m.0, by)))
    };
    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(icon_btn(ui::CHEVRON_LEFT, "Previous month").on_press(shift(-1)))
        .child(
            text(|| finance::month_title(&store::month().get().0))
                .test_id("month")
                .font_family(ui::SERIF.family)
                .font_weight(FontWeight::MEDIUM)
                .text_lg()
                .text_center()
                .min_w(px(160.0)),
        )
        .child(icon_btn(ui::CHEVRON_RIGHT, "Next month").on_press(shift(1)))
}
