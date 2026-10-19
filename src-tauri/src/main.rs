#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Work around a WebKitGTK DMABUF compositing bug (seen on AMD GPUs) that
    // flashes a stale frame for one frame when dialogs or menus open/close.
    // Must be set before the webview is created; ignored on other platforms.
    #[cfg(target_os = "linux")]
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");

    folio_lib::run()
}
