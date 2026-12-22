//! Folio on Native Shell: its four pages, the transaction dialog and
//! sync, with no webview and no JavaScript.

// The web app's own persistence code, compiled as it is.
#[path = "../../src-tauri/src/db.rs"]
pub mod db;
mod accounts;
mod activity;
mod budgets;
mod chart;
pub mod csv;
mod date_field;
mod dock;
mod edge_guard;
mod exports;
pub mod finance;
mod goals;
mod import;
mod insights;
mod overview;
pub mod scanner;
mod settings;
mod shell;
mod splash;
mod store;
pub mod sync;
mod sync_dialog;
mod toasts;
mod tour;
mod transaction_dialog;
mod ui;

use nsh_base::theme;
use nsh_core::{element::desktop::window as app_window, prelude::*};

#[native_module("folio/native")]
fn native(registry: &mut Registry) {
    registry.assets(assets!());
    registry.register::<App>();
}

#[cfg(target_os = "android")]
#[native_components(android)]
fn components(components: &nsh::Components) {
    scanner::register(components);
    edge_guard::register(components);
}

#[component]
pub fn App() -> impl IntoElement {
    settings::restore_theme();
    let content = || {
        view()
            .flex_1()
            .bg(move || theme().background)
            .text_color(move || theme().foreground)
            .child(splash::behind_splash(shell::shell()))
    };
    app_window()
        .id("main")
        .title("Folio Preview")
        .default_size(size(px(1100.0), px(800.0)))
        .content(content)
}
