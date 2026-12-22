//! The app shell (`src/components/layout/app-shell.tsx`): a sidebar on wide
//! windows, a dock on narrow ones, the header and the page.

use nsh_base::{ButtonElement, button, theme};
use nsh_core::{
    element::{AnyElement, ImageAsset},
    prelude::*,
};

use crate::{
    accounts, activity, budgets, finance, goals, insights, overview, settings,
    store::{self, Editor, Month, Page, Sheet},
    sync_dialog, toasts, transaction_dialog,
    ui::{self, Variant, btn, icon, icon_btn, muted},
};

const NAV: [(&str, ImageAsset); 4] = [
    ("Overview", ui::GRID),
    ("Activity", ui::LIST),
    ("Budgets", ui::PIGGY),
    ("Insights", ui::CHART),
];

/// Room for the sidebar (Tailwind's `md`).
fn wide() -> bool {
    window().width >= px(768.0)
}

pub fn shell() -> impl IntoElement {
    view()
        .flex_1()
        .flex_row()
        .child(when(wide, sidebar))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(header())
                .child(
                    // While searching, a tap on a button works at once
                    // instead of only hiding the keyboard.
                    scroll().keyboard_taps(KeyboardTaps::Handled).flex_1().child(
                        view()
                            .items_center()
                            .py_6()
                            .px(move || px(if wide() { 32.0 } else { 16.0 }))
                            .child(view().w_full().max_w(px(960.0)).child(dynamic(page))),
                    ),
                )
                .child(when(move || !wide(), dock)),
        )
        .child(transaction_dialog::transaction_dialog())
        .child(settings::settings_dialog())
        .child(settings::restore_dialog())
        .child(settings::clear_dialog())
        .child(sync_dialog::sync_dialog())
        .child(accounts::accounts_dialog())
        .child(goals::goal_dialog())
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

fn logo() -> impl IntoElement {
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
        .child(text("Folio").font_family(ui::SERIF.family).text_xl())
}

fn sidebar() -> impl IntoElement {
    view()
        .w(px(224.0))
        .px_4()
        .py_6()
        .border_r_1()
        .border_color(move || theme().border.opacity(0.8))
        .child(view().px_2().mb_8().child(logo()))
        .child(view().flex_1().gap_1().child(
            NAV.iter().enumerate().map(|(i, &(label, mark))| {
                let on = move || store::page().get().0 == i;
                let color = move || if on() { theme().foreground } else { muted() };
                button()
                    .h(px(44.0))
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .rounded(px(12.0))
                    .selected(on)
                    .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
                    .selected_style(|s| s.bg(move || theme().accent))
                    .on_press(move || store::page().set(Page(i)))
                    .child(icon(mark, 16.0, color))
                    .child(text(label).text_sm().font_weight(FontWeight::MEDIUM).text_color(color))
            }).collect::<Vec<_>>(),
        ))
        .child(
            view()
                .mt_4()
                .pt_4()
                .border_t_1()
                .border_color(move || theme().border.opacity(0.8))
                .child(account_button()),
        )
        .child(settings_button().mt_3())
}

/// The account shown, which opens the accounts.
fn account_button() -> impl IntoElement {
    let name = || {
        store::ledger().with(|l| {
            let account = l.data.accounts.iter().find(|a| a.id == l.account());
            account.map_or("Main".to_owned(), |a| a.name.clone())
        })
    };
    button()
        .test_id("account")
        .h(px(40.0))
        .flex_row()
        .items_center()
        .gap_2()
        .px_3()
        .rounded(px(12.0))
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .on_press(|| store::sheet().set(Sheet::Accounts))
        .child(icon(ui::WALLET, 16.0, || theme().foreground))
        .child(text(name).test_id("account-name").text_sm().truncate().flex_1().min_w_0())
        .child(icon(ui::CHEVRON_DOWN, 12.0, muted))
}

fn settings_button() -> ButtonElement {
    button()
        .h(px(40.0))
        .flex_row()
        .items_center()
        .gap_2()
        .px_3()
        .rounded(px(12.0))
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .on_press(open_settings)
        .child(icon(ui::SETTINGS, 16.0, muted))
        .child(text("Settings").text_sm().text_color(muted))
}

fn open_settings() {
    store::sheet().set(Sheet::Settings);
}

fn dock() -> impl IntoElement {
    view()
        .flex_row()
        .px_2()
        .pt_1()
        .pb_safe_area_plus(px(8.0))
        .border_t_1()
        .border_color(move || theme().border.opacity(0.8))
        .child(
            NAV.iter().enumerate().map(|(i, &(label, mark))| {
                let on = move || store::page().get().0 == i;
                let color = move || if on() { theme().foreground } else { muted() };
                button()
                    .flex_1()
                    .h(px(48.0))
                    .items_center()
                    .justify_center()
                    .gap(px(2.0))
                    .selected(on)
                    .on_press(move || store::page().set(Page(i)))
                    .child(icon(mark, 16.0, color))
                    .child(text(label).text_xs().font_weight(FontWeight::MEDIUM).text_color(color))
            }).collect::<Vec<_>>(),
        )
}

fn header() -> impl IntoElement {
    let add = || {
        btn(Variant::Primary)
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
        .px(move || px(if wide() { 32.0 } else { 16.0 }))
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
                .child(when(wide, month_switcher).otherwise(logo))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(add())
                        .child(when(move || !wide(), || {
                            icon_btn(ui::SETTINGS, "Settings").on_press(open_settings)
                        })),
                ),
        )
        .child(when(move || !wide(), || {
            view().mt_2().items_center().child(month_switcher())
        }))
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
