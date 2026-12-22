//! The Settings dialog (`src/components/layout/settings-dialog.tsx`): the
//! entries whose features are ported.

use nsh_base::theme;
use nsh_core::{
    element::{AdaptiveColor, ImageAsset},
    file_dialog::FileFilter,
    picker::{FilePickRequest, PickedStatus},
    platform::Appearance,
    prelude::*,
};

use crate::{
    export, finance,
    store::{self, Sheet},
    toasts, tour,
    ui::{self, SERIF, Variant, btn, icon, modal, modal_choice, modal_header, muted},
};

/// A larger file is no ledger.
const MAX_LEDGER_BYTES: u64 = 50 * 1024 * 1024;

pub fn restore_dialog() -> impl IntoElement {
    question(
        Sheet::Restore,
        "Restore demo ledger?",
        "Your current transactions will be replaced with the sample data. Budgets and goals are \
         kept.",
        ["Cancel", "Restore"],
        || toasts::saved(store::restore_demo(), "Demo ledger restored"),
    )
}

pub fn clear_dialog() -> impl IntoElement {
    question(
        Sheet::Clear,
        "Clear this ledger?",
        "Every transaction and savings goal on this device will be removed. Budgets stay, \
         amounts reset to the defaults.",
        ["Keep data", "Clear"],
        || toasts::saved(store::clear(), "Ledger cleared"),
    )
}

pub fn settings_dialog() -> impl IntoElement {
    when(|| store::sheet().get() == Sheet::Settings, || {
        let content = view()
            .gap_4()
            .child(
                text("Settings").font_family(SERIF.family).font_weight(FontWeight::MEDIUM).text_xl(),
            )
            .child(
                view()
                    .gap_1()
                    .child(entry(ui::COMPASS, "Take the tour", || {
                        close();
                        tour::start();
                    }))
                    .child(when(dark, || entry(ui::SUN, "Light mode", toggle_theme))
                        .otherwise(|| entry(ui::MOON, "Dark mode", toggle_theme)))
                    .child(entry(ui::DOWNLOAD, "Export data", export_data))
                    .child(entry(ui::UPLOAD, "Import data", import_data))
                    .child(entry(ui::ARROW_LEFT_RIGHT, "Sync", || open(Sheet::Sync)))
                    .child(entry(ui::WALLET, "Switch account", || open(Sheet::Accounts)))
                    .child(entry(ui::ROTATE_CCW, "Restore demo", || open(Sheet::Restore)))
                    .child(colored_entry(
                        ui::TRASH,
                        "Clear all data",
                        || theme().destructive,
                        || open(Sheet::Clear),
                    )),
            )
            .child(
                text("Stays on this device. Nothing is uploaded.").text_xs().text_color(muted),
            );
        modal("Settings", 448.0, close, content)
    })
}

fn close() {
    open(Sheet::Closed);
}

fn open(sheet: Sheet) {
    store::sheet().set(sheet);
}

fn entry(mark: ImageAsset, label: &'static str, on_press: impl Fn() + 'static) -> impl IntoElement {
    colored_entry(mark, label, || theme().foreground, on_press)
}

fn colored_entry(
    mark: ImageAsset,
    label: &'static str,
    color: fn() -> AdaptiveColor,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    btn(Variant::Ghost)
        .justify_start()
        .on_press(on_press)
        .child(icon(mark, 16.0, color))
        .child(text(label).text_color(color))
}

/// Asks before `act`, then goes back to Settings either way.
fn question(
    sheet: Sheet,
    title: &'static str,
    description: &'static str,
    [keep, go]: [&'static str; 2],
    act: fn(),
) -> impl IntoElement {
    when(move || store::sheet().get() == sheet, move || {
        let back = || open(Sheet::Settings);
        let go = btn(Variant::Primary)
            .on_press(move || {
                act();
                back();
            })
            .child(text(go));
        let content = view()
            .gap_4()
            .child(modal_header(title, description))
            .child(modal_choice(keep, back, go));
        modal(title, 448.0, back, content)
    })
}

// The two below go on when Settings closes before they are done.

fn export_data() {
    let name = format!("folio-export-{}.json", finance::today().format("%Y-%m-%d"));
    Owner::detached().run(|| {
        spawn(async move {
            let saved = match store::export_json() {
                Ok(text) => export::save(name, text).await,
                Err(error) => Err(error),
            };
            match saved {
                Ok(Some(done)) => toasts::show(done),
                Ok(None) => {}
                Err(error) => {
                    log::error!("not exported: {error}");
                    toasts::show("Export failed");
                }
            }
        });
    });
}

fn import_data() {
    let request = FilePickRequest::new(false, 1)
        .filter(FileFilter::new("JSON", ["json"]))
        .max_size(MAX_LEDGER_BYTES);
    Owner::detached().run(|| {
        spawn(async move {
            let files = pick_files(request).await;
            let Some(file) = files.first() else {
                return;
            };
            let read = match file.status {
                PickedStatus::Read => std::str::from_utf8(&file.data).map_err(|e| e.to_string()),
                _ => Err("the file could not be read".to_owned()),
            };
            match read.and_then(store::import_json) {
                Ok(()) => toasts::show("Data imported"),
                Err(error) => {
                    log::error!("not imported: {error}");
                    toasts::show("Import failed");
                }
            }
        });
    });
}

fn toggle_theme() {
    let light = untracked(dark);
    store::remember("theme", if light { "light" } else { "dark" });
    set_color_scheme(if light { Appearance::Light } else { Appearance::Dark });
}

/// Shows the theme picked last: dark until the light one was, as the web app.
pub fn restore_theme() {
    let light = store::recall("theme").as_deref() == Some("light");
    set_color_scheme(if light { Appearance::Light } else { Appearance::Dark });
}
