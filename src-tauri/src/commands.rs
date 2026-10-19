use qrcode::QrCode;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::fs;
use std::sync::Mutex;

use crate::db::{self, Snapshot};

pub struct DbState {
    pub conn: Mutex<Connection>,
}

pub fn init_db(app_dir: &str) -> DbState {
    let path = db::db_path(app_dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let conn = Connection::open(&path).expect("failed to open database");
    db::init(&conn).expect("failed to init database");
    DbState {
        conn: Mutex::new(conn),
    }
}

fn with_db<T, F>(state: &DbState, f: F) -> Result<T, String>
where
    F: FnOnce(&Connection) -> Result<T, rusqlite::Error>,
{
    let db = state.conn.lock().map_err(|e| e.to_string())?;
    f(&db).map_err(|e| e.to_string())
}

// ── Data ────────────────────────────────────────────────────────────────────

/// Loads the ledger. The extra `initialized` field tells the frontend
/// whether the database has ever been written (false on a fresh install,
/// which keeps the in-memory demo seeds for the first run).
#[tauri::command]
pub fn load_data(state: tauri::State<DbState>) -> Result<Value, String> {
    with_db(&state, |db| {
        let snap = db::load_snapshot(db)?;
        let initialized: bool = db
            .query_row(
                "SELECT value FROM settings WHERE key = 'initialized'",
                [],
                |r| r.get::<_, String>(0),
            )
            .map(|v| v == "1")
            .unwrap_or(false)
            || !snap.transactions.is_empty()
            || snap.starting_balance != 0.0;
        let mut value = json!(snap);
        value["initialized"] = json!(initialized);
        Ok(value)
    })
}

#[tauri::command]
pub fn save_data(state: tauri::State<DbState>, snapshot: Value) -> Result<(), String> {
    let snap: Snapshot = serde_json::from_value(snapshot).map_err(|e| e.to_string())?;
    with_db(&state, |db| db::save_snapshot(db, &snap))
}

// ── File I/O ────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn export_file(state: tauri::State<DbState>, path: String) -> Result<String, String> {
    let snap = with_db(&state, |db| db::load_snapshot(db))?;
    let json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
pub fn import_file(state: tauri::State<DbState>, path: String) -> Result<(), String> {
    let json = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let snap: Snapshot = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    with_db(&state, |db| db::save_snapshot(db, &snap))
}

// ── QR rendering ────────────────────────────────────────────────────────────

/// Renders the pairing code as a standalone SVG for the sync dialog.
#[tauri::command]
pub fn qr_svg(text: String) -> Result<String, String> {
    let qr = QrCode::new(&text).map_err(|e| e.to_string())?;
    Ok(qr
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(176, 176)
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_svg_renders_scalable_svg() {
        let svg = qr_svg("K7M2-QP4X".into()).expect("render");
        assert!(svg.contains("<svg"));
        assert!(svg.contains("viewBox"));
        assert!(svg.contains("width"));
    }
}
