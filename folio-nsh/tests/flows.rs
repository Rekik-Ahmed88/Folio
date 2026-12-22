//! What a user does, on the real nsh engine without a window. No data folder
//! is configured, so every test starts from the demo ledger in memory.

use std::{
    sync::{Mutex, MutexGuard, atomic::Ordering},
    time::Duration,
};

use folio_nsh::{db::Snapshot, scanner, sync};
use nsh_core::{picker::PickedFile, prelude::*};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const GONE: Duration = Duration::from_secs(5);

fn start(width: f32, height: f32) -> Headless {
    let config = EngineConfig {
        viewport: Size::new(px(width), px(height)),
        ..EngineConfig::new(Root::of::<folio_nsh::App>())
    };
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Cash flow").unwrap();
    app
}

fn shown(app: &Headless, id: &str) -> String {
    app.screen()
        .layout_nodes()
        .into_iter()
        .find(|node| node.test_id.as_deref() == Some(id))
        .and_then(|node| node.text)
        .unwrap()
        .text
        .text
        .to_string()
}

fn dollars(text: &str) -> f64 {
    let number: String = text.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    number.parse().unwrap()
}

#[test]
fn adding_an_expense_updates_the_balance() {
    let mut app = start(1100.0, 800.0);
    let before = dollars(&shown(&app, "balance"));
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    app.type_text("label:Amount", "1,042.50").unwrap();
    app.type_text("label:Note", "Prototype test").unwrap();
    app.press("role:button[Add]").unwrap();
    app.wait_for_gone("role:dialog[Add transaction]", GONE).unwrap();
    app.wait_for("Transaction added").unwrap();
    let after = dollars(&shown(&app, "balance"));
    assert!((before - after - 1042.5).abs() < 0.005, "{before} then {after}");
    app.wait_for("Prototype test").unwrap();
    app.wait_for("−$1,042.50").unwrap();
}

#[test]
fn income_switches_the_categories() {
    let mut app = start(1100.0, 800.0);
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("Groceries").unwrap();
    app.press("role:button[Income]").unwrap();
    app.wait_for("Salary").unwrap();
    app.type_text("label:Amount", "10").unwrap();
    app.submit("label:Amount").unwrap();
    app.wait_for("Transaction added").unwrap();
    app.wait_for("+$10").unwrap();
}

#[test]
fn an_empty_amount_keeps_the_dialog_open() {
    let mut app = start(1100.0, 800.0);
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    app.press("role:button[Add]").unwrap();
    app.wait_for("Enter an amount greater than zero.").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    app.press("role:button[Cancel]").unwrap();
    app.wait_for_gone("role:dialog[Add transaction]", GONE).unwrap();
}

#[test]
fn months_change_the_page_and_an_empty_one_says_so() {
    let mut app = start(1100.0, 800.0);
    let month = shown(&app, "month");
    app.press("role:button[Next month]").unwrap();
    app.wait_for("Nothing posted this month yet.").unwrap();
    assert_ne!(shown(&app, "month"), month);
    app.press("role:button[Previous month]").unwrap();
    app.wait_for_gone("Nothing posted this month yet.", GONE).unwrap();
    assert_eq!(shown(&app, "month"), month);
}

#[test]
fn a_phone_gets_the_dock_and_the_whole_dialog() {
    let mut app = start(390.0, 844.0);
    app.press("role:button[Budgets]").unwrap();
    app.wait_for("Not part of this prototype.").unwrap();
    app.press("role:button[Overview]").unwrap();
    app.wait_for("Cash flow").unwrap();
    app.press("role:button[Add transaction]").unwrap();
    app.type_text("label:Amount", "5").unwrap();
    app.press("role:button[Add]").unwrap();
    app.wait_for("Transaction added").unwrap();
}

/// Nothing that floats (toasts, the dialog) takes room from the page.
#[test]
fn the_page_fills_the_window() {
    for (width, page) in [(390.0, 390.0 - 32.0), (1100.0, 1100.0 - 224.0 - 64.0)] {
        let app = start(width, 844.0);
        let nodes = app.screen().layout_nodes();
        let section = nodes.iter().find(|n| n.test_id.as_deref() == Some("cash-flow-row")).unwrap();
        assert_eq!(section.bounds.size.width, px(page), "in a window {width} wide");
    }
}

/// With the keyboard up, the form scrolls until its last button is above it.
#[test]
fn the_keyboard_leaves_the_whole_form_reachable() {
    // A Galaxy S25 Ultra and its number pad.
    let (window, keyboard) = (832.0, 359.0);
    let mut app = start(384.0, window);
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    app.set_environment("keyboard up", |e| e.keyboard_height = px(keyboard)).unwrap();
    app.scroll("label:Note", px(2000.0)).unwrap();
    let nodes = app.screen().layout_nodes();
    let find = |id: &str| nodes.iter().find(|n| n.test_id.as_deref() == Some(id)).unwrap();
    let view = find("modal-scroll").bounds;
    let button = find("transaction-submit").bounds;
    let bottom = button.origin.y + button.size.height;
    assert!(view.origin.y + view.size.height <= px(window - keyboard), "{view:?}");
    assert!(bottom <= px(window - keyboard), "{button:?}");
}

fn activity(width: f32) -> Headless {
    let mut app = start(width, 844.0);
    app.press("role:button[Activity]").unwrap();
    app.wait_for("Weekly shop").unwrap();
    app
}

/// Searches for `query`, which one transaction matches, and picks `action`
/// in its menu.
fn pick(app: &mut Headless, query: &str, action: &str) {
    app.clear("label:Search transactions").unwrap();
    app.type_text("label:Search transactions", query).unwrap();
    app.wait_for_gone("Weekly shop", GONE).unwrap();
    app.press("label:Transaction actions").unwrap();
    app.wait_for(action).unwrap();
    app.press(action).unwrap();
}

#[test]
fn activity_is_searched_and_filtered() {
    let mut app = activity(1100.0);
    app.wait_for("Tuesday, Dec 22").unwrap();
    app.press("role:button[Income]").unwrap();
    app.wait_for_gone("Weekly shop", GONE).unwrap();
    app.wait_for("December payroll").unwrap();
    app.type_text("label:Search transactions", "netflix").unwrap();
    app.wait_for("Nothing matches those filters.").unwrap();
    app.press("role:button[All]").unwrap();
    app.wait_for("−$15.99").unwrap();
}

#[test]
fn a_transaction_is_edited() {
    let mut app = activity(390.0);
    pick(&mut app, "Netflix", "Edit");
    app.wait_for("role:dialog[Edit transaction]").unwrap();
    app.clear("label:Amount").unwrap();
    app.type_text("label:Amount", "17.99").unwrap();
    app.clear("label:Note").unwrap();
    app.type_text("label:Note", "Netflix Premium").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Transaction updated").unwrap();
    // The row follows, there and on the overview.
    app.wait_for("Netflix Premium").unwrap();
    app.wait_for("−$17.99").unwrap();
    app.press("role:button[Overview]").unwrap();
    app.wait_for("Netflix Premium").unwrap();
    let balance = 33_269.94 - 2.0;
    assert!((dollars(&shown(&app, "balance")) - balance).abs() < 0.005);
}

#[test]
fn a_transaction_is_deleted_once_confirmed() {
    let mut app = activity(390.0);
    pick(&mut app, "Netflix", "Delete");
    app.wait_for("Netflix · $15.99 will be removed.").unwrap();
    app.press("role:button[Cancel]").unwrap();
    app.wait_for_gone("role:dialog[Delete this transaction?]", GONE).unwrap();
    app.wait_for("−$15.99").unwrap();
    pick(&mut app, "Netflix", "Delete");
    app.wait_for("role:dialog[Delete this transaction?]").unwrap();
    app.press("role:button[Delete]").unwrap();
    app.wait_for("Transaction deleted").unwrap();
    app.wait_for("Nothing matches those filters.").unwrap();
}

#[test]
fn a_csv_file_is_previewed_then_imported() {
    let file = |text: &str| PickedFile::new("bank.csv", "text/csv", text.as_bytes().to_vec().into());
    let bank = file("date,description,amount,category\n2026-12-21,Corner cafe,-6.25,dining\n");
    let empty = file("no,columns\n1,2\n");
    let mut files = vec![bank, empty];
    let mut app = activity(1100.0);
    app.on_pick(move |_| files.pop().into_iter().collect());
    app.press("role:button[Import CSV]").unwrap();
    app.wait_for("No valid transactions found in CSV").unwrap();
    app.press("role:button[Import CSV]").unwrap();
    app.wait_for("Import 1 transactions").unwrap();
    app.wait_for("2026-12-21 — Corner cafe").unwrap();
    app.press("role:button[Import]").unwrap();
    app.wait_for("Imported 1 transactions").unwrap();
    app.wait_for("Monday, Dec 21").unwrap();
    // The third pick is cancelled: nothing opens.
    app.press("role:button[Import CSV]").unwrap();
    app.wait_for_gone("Import 1 transactions", GONE).unwrap();
}

// ── Sync ────────────────────────────────────────────────────────────────────

/// Discovery has one fixed port, so one pairing at a time.
static PAIRING: Mutex<()> = Mutex::new(());

fn pairing() -> MutexGuard<'static, ()> {
    PAIRING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Another device's ledger, as the Tauri app writes it.
fn other_ledger() -> String {
    r#"{"startingBalance":5,"accounts":[],"goals":[],"budgets":[],"transactions":[
        {"id":"other-1","type":"expense","category":"dining","amount":12.5,"date":"2026-12-21","note":"From the other device"}]}"#
        .into()
}

fn sync_dialog(width: f32, choice: &str) -> Headless {
    let mut app = start(width, 844.0);
    app.press("role:button[Settings]").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();
    app.press("role:button[Sync]").unwrap();
    app.wait_for("role:dialog[Sync devices]").unwrap();
    app.press(choice).unwrap();
    app
}

#[test]
fn a_shown_code_pairs_and_merges_both_ways() {
    let _pairing = pairing();
    let mut app = sync_dialog(390.0, "role:button[Create a pairing code]");
    app.wait_for("Waiting for the other device…").unwrap();
    app.wait_for("label:Pairing QR code").unwrap();
    let code = shown(&app, "pairing-code");
    let ours = std::thread::spawn(move || sync::connect(&code, other_ledger()));
    app.wait_for("Synced — 1 new entry").unwrap();
    app.wait_for_gone("role:dialog[Sync devices]", GONE).unwrap();
    app.wait_for("From the other device").unwrap();
    let ours: Snapshot = serde_json::from_str(&ours.join().unwrap().unwrap()).unwrap();
    assert!(ours.transactions.iter().any(|t| t.note == "Weekly shop"));
}

#[test]
fn leaving_the_code_ends_the_session() {
    let _pairing = pairing();
    let mut app = sync_dialog(390.0, "role:button[Create a pairing code]");
    app.wait_for("Waiting for the other device…").unwrap();
    app.press("role:button[Cancel]").unwrap();
    // Straight back in: another session, with another code.
    app.press("role:button[Create a pairing code]").unwrap();
    app.wait_for("Waiting for the other device…").unwrap();
    let code = shown(&app, "pairing-code");
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Sync devices]", GONE).unwrap();
    assert!(sync::connect(&code, other_ledger()).is_err(), "nobody is hosting any more");
    assert!(sync::Host::open().is_ok(), "the port is free again");
}

#[test]
fn a_typed_code_pairs() {
    let _pairing = pairing();
    let host = sync::Host::open().unwrap();
    let code = host.code().to_lowercase();
    let mut app = sync_dialog(1100.0, "role:button[Enter a pairing code]");
    app.wait_for("label:Pairing code").unwrap();
    app.type_text("label:Pairing code", &code[..7]).unwrap();
    assert!(!app.screen().enabled("role:button[Connect]").unwrap());
    app.type_text("label:Pairing code", &code[7..]).unwrap();
    assert!(app.screen().enabled("role:button[Connect]").unwrap());
    let theirs = std::thread::spawn(move || host.wait(&other_ledger(), Duration::from_secs(20)));
    app.press("role:button[Connect]").unwrap();
    app.wait_for("Synced — 1 new entry").unwrap();
    app.wait_for("From the other device").unwrap();
    assert!(theirs.join().unwrap().unwrap().contains("Weekly shop"));
}

#[test]
fn a_code_nobody_shows_says_so_and_can_be_retried() {
    let _pairing = pairing();
    let mut app = sync_dialog(390.0, "role:button[Enter a pairing code]");
    app.type_text("label:Pairing code", "K7M2QP4X").unwrap();
    app.press("role:button[Connect]").unwrap();
    // Without a network the message is the system's own.
    let told = ["No device found — make sure the other device is showing a pairing code", "Network error"];
    app.wait_until("the reason", GONE, |screen| {
        let nodes = screen.layout_nodes();
        nodes.iter().filter_map(|n| n.text.as_ref()).any(|t| told.iter().any(|m| t.text.text.contains(m)))
    })
    .unwrap();
    app.wait_for("role:dialog[Sync devices]").unwrap();
    assert!(app.screen().enabled("role:button[Connect]").unwrap());
}

#[test]
fn a_scanned_code_connects_at_once() {
    let _pairing = pairing();
    scanner::AVAILABLE.store(true, Ordering::Relaxed);
    let camera = format!("id:{}", scanner::NAME);
    let host = sync::Host::open().unwrap();
    let code = sync::format_code(host.code());
    let mut app = sync_dialog(390.0, "role:button[Enter a pairing code]");
    app.press("role:button[Scan QR]").unwrap();
    app.wait_for("role:button[Stop camera]").unwrap();
    app.native_event(&camera, "found", "https://example.com".into()).unwrap();
    app.wait_for("That doesn't look like a Folio pairing code").unwrap();
    app.press("role:button[Scan QR]").unwrap();
    let theirs = std::thread::spawn(move || host.wait(&other_ledger(), Duration::from_secs(20)));
    app.native_event(&camera, "found", code.into()).unwrap();
    app.wait_for("Synced — 1 new entry").unwrap();
    app.wait_for_gone("role:dialog[Sync devices]", GONE).unwrap();
    assert!(theirs.join().unwrap().is_ok());
}
