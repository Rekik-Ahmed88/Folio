//! The Settings dialog (`src/components/layout/settings-dialog.tsx`): the
//! entries whose features are ported.

use nsh_core::{element::ImageAsset, platform::Appearance, prelude::*};

use crate::{
    store::{self, Sheet},
    ui::{self, SERIF, Variant, btn, icon, modal, muted},
};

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
                    .child(when(dark, || entry(ui::SUN, "Light mode", toggle_theme))
                        .otherwise(|| entry(ui::MOON, "Dark mode", toggle_theme)))
                    .child(entry(ui::ARROW_LEFT_RIGHT, "Sync", || {
                        store::sheet().set(Sheet::Sync);
                    })),
            )
            .child(
                text("Stays on this device. Nothing is uploaded.").text_xs().text_color(muted),
            );
        modal("Settings", 448.0, close, content)
    })
}

fn close() {
    store::sheet().set(Sheet::Closed);
}

fn entry(mark: ImageAsset, label: &'static str, on_press: impl Fn() + 'static) -> impl IntoElement {
    btn(Variant::Ghost)
        .justify_start()
        .on_press(on_press)
        .child(icon(mark, 16.0, || nsh_base::theme().foreground))
        .child(text(label))
}

fn toggle_theme() {
    let next = if untracked(dark) { Appearance::Light } else { Appearance::Dark };
    set_color_scheme(next);
}
