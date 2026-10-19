mod commands;
mod db;
mod sync;

use tauri::Manager;
#[cfg_attr(target_os = "android", tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir")
                .to_string_lossy()
                .to_string();
            app.manage(commands::init_db(&app_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_data,
            commands::save_data,
            commands::export_file,
            commands::import_file,
            commands::qr_svg,
            sync::sync_host_open,
            sync::sync_host_wait,
            sync::sync_host_cancel,
            sync::sync_connect,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
