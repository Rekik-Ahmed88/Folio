//! Picks the ledger to import: one of the exports Folio made, or any file with
//! the system's own picker. Android lets no app list the files of others.

use chrono::{Local, TimeZone};
use nsh_base::{button, theme};
use nsh_core::{
    file_dialog::FileFilter,
    picker::{FilePickRequest, PickedStatus},
    prelude::*,
};

use crate::{
    exports::{self, Export},
    store::{self, Sheet},
    toasts,
    ui::{self, Variant, btn, icon, modal, modal_actions, modal_header, muted, token},
};

pub fn import_dialog() -> impl IntoElement {
    when(|| store::sheet().get() == Sheet::Import, || {
        // None until they are looked up.
        let found = signal(None::<Vec<Export>>);
        let picked = signal(None::<Export>);
        spawn(async move {
            let exports = exports::list().await.unwrap_or_else(|error| {
                log::error!("exports not listed: {error}");
                Vec::new()
            });
            found.set(Some(exports));
        });
        let none = move || found.with(|f| f.as_ref().is_some_and(Vec::is_empty));
        let rows = move || found.get().unwrap_or_default();
        let content = view()
            .gap_4()
            .child(modal_header(
                "Import data",
                "Pick one of your exports. It replaces everything in this ledger.",
            ))
            .child(when(none, || {
                view().py_4().items_center().child(
                    text("No exports on this device yet.").text_sm().text_color(muted),
                )
            }))
            .child(when(move || !rows().is_empty(), move || {
                // The room around the rows is for the ring of the one with
                // the keyboard focus.
                scroll().max_h(px(272.0)).m(px(-4.0)).child(
                    view().p_1().gap_1().child(each(rows, Export::clone, move |export, _| {
                        row(export.get_untracked(), picked)
                    })),
                )
            }))
            .child(
                btn(Variant::Outline)
                    .on_press(browse)
                    .child(icon(ui::FOLDER_OPEN, 16.0, || theme().foreground))
                    .child(text("Browse files…")),
            )
            .child(modal_actions(
                close,
                btn(Variant::Primary)
                    .disabled(move || picked.with(Option::is_none))
                    .on_press(move || {
                        if let Some(export) = picked.get_untracked() {
                            import(async move { exports::read(export).await.map(Some) });
                        }
                    })
                    .child(text("Import")),
            ));
        modal("Import data", 448.0, close, content)
    })
}

fn close() {
    store::sheet().set(Sheet::Settings);
}

fn row(export: Export, picked: Signal<Option<Export>>) -> impl IntoElement {
    let this = export.clone();
    let on = computed(move || picked.with(|p| p.as_ref() == Some(&this)));
    let about = format!("{} · {}", when_written(export.written), size(export.bytes));
    let name = export.name.clone();
    button()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(12.0))
        .selected(on)
        .accessibility_label(format!("{name}, {about}"))
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .selected_style(|s| s.bg(move || theme().accent))
        .on_press(move || picked.set(Some(export.clone())))
        .child(icon(ui::FILE_JSON, 16.0, muted))
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(text(name).text_sm().truncate())
                .child(text(about).text_xs().text_color(muted)),
        )
        .child(
            icon(ui::CHECK, 14.0, || token("income"))
                .opacity(move || if on.get() { 1.0_f32 } else { 0.0 }),
        )
}

fn when_written(seconds: i64) -> String {
    let time = Local.timestamp_opt(seconds, 0).single();
    time.map(|t| t.format("%b %-d, %Y, %H:%M").to_string()).unwrap_or_default()
}

fn size(bytes: u64) -> String {
    if bytes < 1024 * 1024 {
        format!("{} KB", bytes.div_ceil(1024))
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Any file, with the system's picker.
fn browse() {
    let request = FilePickRequest::new(false, 1)
        .filter(FileFilter::new("JSON", ["json"]))
        .max_size(exports::MAX_BYTES);
    import(async move {
        let files = pick_files(request).await;
        let Some(file) = files.first() else {
            return Ok(None);
        };
        match file.status {
            PickedStatus::Read => {
                String::from_utf8(file.data.to_vec()).map(Some).map_err(|e| e.to_string())
            }
            _ => Err("the file could not be read".to_owned()),
        }
    });
}

/// Makes the text `read` gives, if any, the ledger. It goes on when the dialog
/// closes before it is done.
fn import(read: impl Future<Output = Result<Option<String>, String>> + 'static) {
    Owner::detached().run(|| {
        spawn(async move {
            let done = match read.await {
                Ok(None) => return,
                Ok(Some(text)) => store::import_json(&text),
                Err(error) => Err(error),
            };
            match done {
                Ok(()) => {
                    toasts::show("Data imported");
                    if store::sheet().get_untracked() == Sheet::Import {
                        close();
                    }
                }
                Err(error) => {
                    log::error!("not imported: {error}");
                    toasts::show("Import failed");
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn sizes_are_short() {
        assert_eq!(size(13), "1 KB");
        assert_eq!(size(14084), "14 KB");
        assert_eq!(size(3 * 1024 * 1024 / 2), "1.5 MB");
    }
}
