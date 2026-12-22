//! What a user does, on the real nsh engine without a window. No data folder
//! is configured, so every test starts from the demo ledger in memory, as it
//! is on December 22, 2026.

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, atomic::Ordering},
    time::Duration,
};

use chrono::NaiveDate;
use folio::{db::Snapshot, finance, scanner, sync};
use nsh_core::{
    picker::PickedFile,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{DragOptions, Headless};

const GONE: Duration = Duration::from_secs(5);

fn start(width: f32, height: f32) -> Headless {
    open(width, height, None)
}

/// Opens the app, on the ledger in the folder `data` if any, and waits until
/// the splash screen is gone.
fn open(width: f32, height: f32, data: Option<&Path>) -> Headless {
    finance::FIXED_TODAY.get_or_init(|| NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
    let config = EngineConfig {
        viewport: Size::new(px(width), px(height)),
        data_dir: data.map(Path::to_owned),
        ..EngineConfig::new(Root::of::<folio::App>())
    };
    let mut app = Headless::start(config).unwrap();
    app.wait_for("id:splash").unwrap();
    app.wait_for_gone("id:splash", GONE).unwrap();
    app.wait_for("Cash flow").unwrap();
    app
}

/// Where a view is in the window: left, top, width, height.
fn place(app: &Headless, selector: &str) -> [f32; 4] {
    let id = app.screen().id(selector).unwrap();
    let node = app.screen().layout_nodes().into_iter().find(|n| n.id == id).unwrap();
    let b = node.bounds;
    [b.origin.x, b.origin.y, b.size.width, b.size.height].map(f32::from)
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
fn back_closes_an_open_list_or_calendar_before_its_dialog() {
    let mut app = start(400.0, 860.0);
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    for (field, inside) in [("label:Category", "Travel"), ("label:Date", "Mo")] {
        app.press(field).unwrap();
        app.wait_for(inside).unwrap();
        app.back().unwrap();
        app.wait_for_gone(inside, GONE).unwrap();
        app.wait_for("role:dialog[Add transaction]").unwrap();
    }
    // A choice closes the list, and nothing is left for Back to close first.
    app.press("label:Category").unwrap();
    app.press("Health").unwrap();
    app.wait_for_gone("Travel", GONE).unwrap();
    app.back().unwrap();
    app.wait_for_gone("role:dialog[Add transaction]", GONE).unwrap();
}

#[test]
fn a_message_stays_above_the_keyboard() {
    let mut app = start(400.0, 860.0);
    app.press("role:button[Add transaction]").unwrap();
    app.wait_for("role:dialog[Add transaction]").unwrap();
    app.set_environment("keyboard", |e| e.keyboard_height = px(320.0)).unwrap();
    app.press("role:button[Add]").unwrap();
    let message = "Enter an amount greater than zero.";
    app.wait_for(message).unwrap();
    // The page has it too, under the dialog's.
    let ends: Vec<f32> = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|node| node.text.as_ref().is_some_and(|t| &*t.text.text == message))
        .map(|node| f32::from(node.bounds.origin.y + node.bounds.size.height))
        .collect();
    assert!(!ends.is_empty() && ends.iter().all(|end| *end < 860.0 - 320.0), "{ends:?}");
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
    app.wait_for("Monthly envelope").unwrap();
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

// ── Budgets and Insights ────────────────────────────────────────────────────

#[test]
fn a_budget_is_changed() {
    let mut app = start(390.0, 844.0);
    app.press("role:button[Budgets]").unwrap();
    app.wait_for("$1,084.38 left across categories.").unwrap();
    assert_eq!(shown(&app, "envelope"), "$3,225.62 of $4,310");
    assert_eq!(shown(&app, "budget-groceries"), "$206.05 remaining");
    let mut change = |to: &str| {
        app.press("role:button[Edit Groceries budget]").unwrap();
        app.wait_for("label:Groceries budget").unwrap();
        app.clear("label:Groceries budget").unwrap();
        app.type_text("label:Groceries budget", to).unwrap();
        app.press("role:button[Save]").unwrap();
    };
    change("300.50");
    app.wait_for("Groceries budget saved").unwrap();
    app.wait_for_gone("role:button[Save]", GONE).unwrap();
    assert_eq!(shown(&app, "budget-groceries"), "$43.45 over");
    assert_eq!(shown(&app, "envelope"), "$3,225.62 of $4,061");
    // The Overview follows.
    app.press("role:button[Overview]").unwrap();
    app.wait_for("$835").unwrap();
}

#[test]
fn a_budget_that_is_no_amount_is_refused() {
    let mut app = start(1100.0, 800.0);
    app.press("role:button[Budgets]").unwrap();
    app.press("role:button[Edit Travel budget]").unwrap();
    app.clear("label:Travel budget").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Enter a valid budget.").unwrap();
    // One category at a time, and leaving changes nothing.
    app.press("role:button[Edit Health budget]").unwrap();
    app.wait_for("label:Health budget").unwrap();
    app.wait_for_gone("label:Travel budget", GONE).unwrap();
    app.press("role:button[Cancel]").unwrap();
    assert_eq!(shown(&app, "budget-travel"), "$250 remaining");
    // Zero takes the budget away.
    app.press("role:button[Edit Travel budget]").unwrap();
    app.clear("label:Travel budget").unwrap();
    app.type_text("label:Travel budget", "0").unwrap();
    app.submit("label:Travel budget").unwrap();
    app.wait_for("Travel budget saved").unwrap();
    assert_eq!(shown(&app, "budget-travel"), "No budget set");
}

/// With a category's form open, nothing is cut off at a phone's width.
#[test]
fn the_budget_form_fits_a_phone() {
    let mut app = start(360.0, 780.0);
    app.press("role:button[Budgets]").unwrap();
    app.press("role:button[Edit Subscriptions budget]").unwrap();
    app.wait_for("role:button[Cancel]").unwrap();
    for node in app.screen().layout_nodes() {
        let right = node.bounds.origin.x + node.bounds.size.width;
        assert!(right <= px(360.5), "{:?} {:?}", node.test_id, node.bounds);
    }
}

#[test]
fn insights_compare_the_months() {
    let mut app = start(1100.0, 800.0);
    app.press("role:button[Insights]").unwrap();
    // 3,225.62 spent in 22 of 31 days, of 4,310.
    for line in [
        "56%",
        "Above a healthy 20% line",
        "$147",
        "22 of 31 days elapsed",
        "$4,545",
        "On pace to exceed the envelope",
        "Housing",
        "$2,150 · 67% of spend",
        "Salary",
        "$7,400 · 100% of income",
    ] {
        app.wait_for(line).unwrap();
    }
    assert_eq!(shown(&app, "income-delta"), "−$1,200");
    assert_eq!(shown(&app, "spending-delta"), "−$146.60");
    app.press("role:button[Next month]").unwrap();
    for line in ["Needs income this month", "31 of 31 days elapsed", "No expenses yet.", "No income yet."] {
        app.wait_for(line).unwrap();
    }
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

#[test]
fn a_tap_on_a_chart_shows_the_month_until_the_next_one() {
    let mut app = start(390.0, 844.0);
    for page in ["Overview", "Insights"] {
        app.press(&format!("role:button[{page}]")).unwrap();
        // The middle of the chart: a month before the first entry.
        app.press("id:months").unwrap();
        app.wait_for("In $0").unwrap();
        app.wait_for("Out $0").unwrap();
        app.press("id:months").unwrap();
        app.wait_for_gone("In $0", GONE).unwrap();
    }
}

// ── Settings ────────────────────────────────────────────────────────────────

fn settings(width: f32) -> Headless {
    let mut app = start(width, 844.0);
    app.press("role:button[Settings]").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();
    app
}

/// A path of this run and test that has no file yet.
fn scratch(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("folio-{}-{name}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn an_export_brings_a_cleared_ledger_back() {
    let path = scratch("round-trip");
    let mut app = settings(1100.0);
    app.on_pick_save_path(Some(path.clone())).unwrap();
    app.press("role:button[Export data]").unwrap();
    app.wait_for("Data exported").unwrap();
    let file = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let saved: Snapshot = serde_json::from_slice(&file).unwrap();
    assert_eq!((saved.transactions.len(), saved.goals.len()), (59, 2));

    app.press("role:button[Clear all data]").unwrap();
    app.wait_for("role:dialog[Clear this ledger?]").unwrap();
    app.press("role:button[Keep data]").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();
    assert_eq!(shown(&app, "balance"), "$33,269.94");
    app.press("role:button[Clear all data]").unwrap();
    app.press("role:button[Clear]").unwrap();
    app.wait_for("Ledger cleared").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();
    assert_eq!(shown(&app, "balance"), "$0.00");
    app.wait_for_gone("Emergency fund", GONE).unwrap();

    app.on_pick(move |_| {
        vec![PickedFile::new("folio.json", "application/json", file.clone().into())]
    });
    app.press("role:button[Import data]").unwrap();
    app.press("role:button[Browse files…]").unwrap();
    app.wait_for("Data imported").unwrap();
    assert_eq!(shown(&app, "balance"), "$33,269.94");
    app.wait_for("Emergency fund").unwrap();
}

#[test]
fn an_export_is_picked_from_the_list() {
    let (dir, path) = (scratch("list-data"), scratch("list"));
    let mut app = open(390.0, 844.0, Some(&dir));
    app.press("role:button[Skip tour]").unwrap();
    app.wait_for_gone("role:dialog[Folio tour]", GONE).unwrap();
    app.press("role:button[Settings]").unwrap();
    app.press("role:button[Import data]").unwrap();
    app.wait_for("No exports on this device yet.").unwrap();
    app.press("role:button[Cancel]").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();

    app.on_pick_save_path(Some(path.clone())).unwrap();
    app.press("role:button[Export data]").unwrap();
    app.wait_for("Data exported").unwrap();
    app.press("role:button[Clear all data]").unwrap();
    app.press("role:button[Clear]").unwrap();
    app.wait_for("Ledger cleared").unwrap();
    assert_eq!(shown(&app, "balance"), "$0.00");

    let name = path.file_name().unwrap().to_str().unwrap().to_owned();
    app.press("role:button[Import data]").unwrap();
    app.wait_for(&name).unwrap();
    // Picking a file changes nothing yet.
    app.press(&name).unwrap();
    assert_eq!(shown(&app, "balance"), "$0.00");
    app.press("role:button[Import]").unwrap();
    app.wait_for("Data imported").unwrap();
    app.wait_for("role:dialog[Settings]").unwrap();
    assert_eq!(shown(&app, "balance"), "$33,269.94");

    // A file that is gone is not offered.
    std::fs::remove_file(&path).unwrap();
    app.press("role:button[Import data]").unwrap();
    app.wait_for("No exports on this device yet.").unwrap();
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_is_no_ledger_changes_nothing() {
    let mut app = settings(390.0);
    app.on_pick(|_| {
        vec![PickedFile::new("x.json", "application/json", br#"{"transactions":[]}"#.to_vec().into())]
    });
    app.press("role:button[Import data]").unwrap();
    app.press("role:button[Browse files…]").unwrap();
    app.wait_for("Import failed").unwrap();
    assert_eq!(shown(&app, "balance"), "$33,269.94");
}

#[test]
fn a_cancelled_export_says_nothing() {
    let mut app = settings(1100.0);
    app.on_pick_save_path(None).unwrap();
    app.press("role:button[Export data]").unwrap();
    app.wait_for_gone("Data exported", GONE).unwrap();
    app.wait_for_gone("Export failed", GONE).unwrap();
}

#[test]
fn an_export_that_cannot_be_written_says_so() {
    let mut app = settings(1100.0);
    app.on_pick_save_path(Some(scratch("no-folder").join("it.json"))).unwrap();
    app.press("role:button[Export data]").unwrap();
    app.wait_for("Export failed").unwrap();
}

#[test]
fn restoring_the_demo_keeps_the_budgets() {
    let mut app = start(1100.0, 800.0);
    app.press("role:button[Budgets]").unwrap();
    app.press("role:button[Edit Travel budget]").unwrap();
    app.clear("label:Travel budget").unwrap();
    app.type_text("label:Travel budget", "999").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Travel budget saved").unwrap();
    app.press("role:button[Activity]").unwrap();
    pick(&mut app, "Netflix", "Delete");
    app.press("role:button[Delete]").unwrap();
    app.wait_for("Transaction deleted").unwrap();
    app.press("role:button[Settings]").unwrap();
    app.press("role:button[Restore demo]").unwrap();
    app.wait_for("role:dialog[Restore demo ledger?]").unwrap();
    app.press("role:button[Restore]").unwrap();
    app.wait_for("Demo ledger restored").unwrap();
    app.wait_for("−$15.99").unwrap();
    app.press("role:button[Close]").unwrap();
    app.press("role:button[Budgets]").unwrap();
    assert_eq!(shown(&app, "budget-travel"), "$999 remaining");
}

// ── Accounts ────────────────────────────────────────────────────────────────

fn add_account(app: &mut Headless, name: &str) {
    app.wait_for("role:dialog[Accounts]").unwrap();
    app.type_text("label:Name", name).unwrap();
    app.press("role:button[Create]").unwrap();
    app.wait_for("Account created").unwrap();
}

#[test]
fn an_account_shows_only_its_own_transactions() {
    let mut app = start(1100.0, 800.0);
    assert_eq!(shown(&app, "account-name"), "Main");
    app.press("id:account").unwrap();
    app.press("role:button[Create]").unwrap();
    app.wait_for("Enter an account name").unwrap();
    app.press("label:Type").unwrap();
    app.press("Cash").unwrap();
    add_account(&mut app, "Wallet");
    app.press("role:button[Wallet (cash)]").unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Accounts]", GONE).unwrap();
    assert_eq!(shown(&app, "account-name"), "Wallet");
    app.wait_for("Nothing posted this month yet.").unwrap();

    // A new entry goes to the account shown.
    app.press("role:button[Add transaction] >> nth=0").unwrap();
    app.type_text("label:Amount", "12").unwrap();
    app.type_text("label:Note", "Kiosk").unwrap();
    app.press("role:button[Add]").unwrap();
    app.wait_for("Kiosk").unwrap();
    app.press("role:button[Budgets]").unwrap();
    assert_eq!(shown(&app, "envelope"), "$12 of $4,310");
    app.press("role:button[Activity]").unwrap();
    app.wait_for("Kiosk").unwrap();
    app.wait_for_gone("Netflix", GONE).unwrap();
    app.press("id:account").unwrap();
    app.press("role:button[Main (checking)]").unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for("Netflix").unwrap();
    app.wait_for_gone("Kiosk", GONE).unwrap();

    // Without its account the entry shows in the one that is left.
    app.press("id:account").unwrap();
    app.press("role:button[Delete Wallet]").unwrap();
    app.wait_for("Delete Wallet?").unwrap();
    app.press("role:button[Cancel]").unwrap();
    app.press("role:button[Delete Wallet]").unwrap();
    app.press("role:button[Delete]").unwrap();
    app.wait_for("Account deleted").unwrap();
    app.wait_for_gone("role:button[Delete Main]", GONE).unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for("Kiosk").unwrap();
    app.wait_for("Netflix").unwrap();
}

#[test]
fn an_account_is_renamed_and_deleted_on_a_phone() {
    let mut app = settings(390.0);
    app.press("role:button[Switch account]").unwrap();
    add_account(&mut app, "Saving");
    app.press("role:button[Edit Saving]").unwrap();
    app.wait_for("Edit \"Saving\"").unwrap();
    app.clear("label:Name").unwrap();
    app.type_text("label:Name", "Rainy day").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Account updated").unwrap();
    app.press("role:button[Rainy day (checking)]").unwrap();
    app.press("role:button[Edit Rainy day]").unwrap();
    // An empty account goes at once, and Main is shown again.
    app.press("role:button[Delete this account]").unwrap();
    app.wait_for("Account deleted").unwrap();
    app.wait_for("Add a new account to track.").unwrap();
    app.wait_for_gone("Rainy day (checking)", GONE).unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for("Netflix").unwrap();
}

#[test]
fn an_imported_ledger_with_other_accounts_shows() {
    let file = r#"{"startingBalance":0,"budgets":[],"goals":[],
        "accounts":[{"id":"bank","name":"Bank","type":"checking"},{"id":"cash","name":"Wallet","type":"cash"}],
        "transactions":[
        {"id":"1","type":"income","category":"salary","amount":50,"date":"2026-12-01","note":"Pay","accountId":"bank"},
        {"id":"2","type":"expense","category":"dining","amount":5,"date":"2026-12-02","note":"Bun","accountId":"cash"}]}"#;
    let mut app = settings(1100.0);
    app.on_pick(|_| {
        vec![PickedFile::new("x.json", "application/json", file.as_bytes().to_vec().into())]
    });
    app.press("role:button[Import data]").unwrap();
    app.press("role:button[Browse files…]").unwrap();
    app.wait_for("Data imported").unwrap();
    assert_eq!(shown(&app, "account-name"), "Bank");
    assert_eq!(shown(&app, "balance"), "$50.00");
    // The demo comes back in its own account, which is then shown.
    app.press("role:button[Restore demo]").unwrap();
    app.press("role:button[Restore]").unwrap();
    app.wait_for("Demo ledger restored").unwrap();
    assert_eq!(shown(&app, "account-name"), "Main");
    assert_eq!(shown(&app, "balance"), "$33,269.94");
}

// ── Savings goals ───────────────────────────────────────────────────────────

#[test]
fn a_goal_is_added_changed_and_deleted() {
    let mut app = start(390.0, 844.0);
    app.press("role:button[Add goal]").unwrap();
    app.wait_for("role:dialog[Add goal]").unwrap();
    app.type_text("label:Name", "Bike").unwrap();
    for target in ["", "0", "soon"] {
        app.clear("label:Target").unwrap();
        app.type_text("label:Target", target).unwrap();
        app.press("role:button[Create]").unwrap();
        app.wait_for("Enter a valid goal name and target amount").unwrap();
    }
    app.clear("label:Target").unwrap();
    app.type_text("label:Target", "1,200").unwrap();
    app.type_text("label:Current", "-5").unwrap();
    app.press("role:button[Create]").unwrap();
    app.wait_for("Enter what you have saved so far, or leave it empty").unwrap();
    app.clear("label:Current").unwrap();
    app.press("role:button[Create]").unwrap();
    app.wait_for("Goal created").unwrap();
    app.wait_for("$0 / $1,200").unwrap();

    app.press("role:button[Bike, $0 / $1,200]").unwrap();
    app.wait_for("Edit \"Bike\"").unwrap();
    app.clear("label:Current").unwrap();
    app.type_text("label:Current", "300.50").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Goal updated").unwrap();
    app.press("role:button[Bike, $300.50 / $1,200]").unwrap();
    app.press("role:button[Delete]").unwrap();
    app.wait_for("Goal deleted").unwrap();
    app.wait_for_gone("Bike", GONE).unwrap();
    app.wait_for("Emergency fund").unwrap();
}

#[test]
fn a_deadline_is_kept_cleared_and_picked() {
    let mut app = start(1100.0, 800.0);
    let vacation = "role:button[Vacation, $1,800 / $5,000]";
    app.press(vacation).unwrap();
    app.wait_for("Aug 1, 2026").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Goal updated").unwrap();
    app.wait_for("Due 2026-08-01").unwrap();

    app.press(vacation).unwrap();
    app.press("label:Deadline").unwrap();
    app.press("20").unwrap();
    app.wait_for("Aug 20, 2026").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("Due 2026-08-20").unwrap();

    app.press(vacation).unwrap();
    app.press("role:button[Clear deadline]").unwrap();
    app.wait_for("Pick a date").unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for_gone("Due 2026-08-20", GONE).unwrap();
}

#[test]
fn the_sidebar_folds_to_its_icons() {
    let mut app = start(1100.0, 800.0);
    assert_eq!(place(&app, "id:sidebar")[2], 224.0);
    app.press("role:button[Collapse sidebar]").unwrap();
    app.wait_for("role:button[Expand sidebar]").unwrap();
    app.wait_for_gone("id:account-name", GONE).unwrap();
    assert_eq!(place(&app, "id:sidebar")[2], 64.0);
    // The buttons keep their names, and work.
    app.press("role:button[Budgets]").unwrap();
    app.wait_for("Monthly envelope").unwrap();
    app.press("id:account").unwrap();
    app.wait_for("role:dialog[Accounts]").unwrap();
    app.press("role:button[Close]").unwrap();
    app.wait_for_gone("role:dialog[Accounts]", GONE).unwrap();
    app.press("role:button[Expand sidebar]").unwrap();
    app.wait_for("id:account-name").unwrap();
    assert_eq!(place(&app, "id:sidebar")[2], 224.0);
}

/// A phone on its side: 384 pt high, with its bars and its camera.
#[test]
fn the_sidebar_fits_a_phone_on_its_side() {
    let mut app = start(832.0, 384.0);
    app.set_environment("a phone's bars", |e| {
        e.safe_area.top = px(24.0);
        e.safe_area.bottom = px(16.0);
        e.safe_area.left = px(30.0);
    })
    .unwrap();
    let mut above = 24.0;
    for name in ["Overview", "Activity", "Budgets", "Insights", "Main", "Settings"] {
        let [left, top, _, height] = place(&app, &format!("role:button[{name}]"));
        assert!(top >= above && left >= 30.0, "{name} at {left}, {top}, under {above}");
        above = top + height;
    }
    assert!(above <= 384.0 - 16.0, "ends at {above}");
}

#[test]
fn a_folded_sidebar_names_what_the_pointer_rests_on() {
    let mut app = start(1100.0, 800.0);
    app.set_environment("a desktop", |e| {
        e.os = Os::Linux;
        e.idiom = Idiom::Desktop;
    })
    .unwrap();
    app.press("role:button[Collapse sidebar]").unwrap();
    app.wait_for("role:button[Expand sidebar]").unwrap();
    assert!(!app.shows("Insights"));
    app.hover("role:button[Insights]").unwrap();
    app.wait_for("text:Insights").unwrap();
}

/// Starts the tour from Settings.
fn tour(width: f32) -> Headless {
    let mut app = settings(width);
    app.press("role:button[Take the tour]").unwrap();
    app.wait_for("role:dialog[Folio tour]").unwrap();
    app.wait_for_gone("role:dialog[Settings]", GONE).unwrap();
    app
}

/// Waits until the tour's frame is 6 pt around the button `target`.
fn framed(app: &mut Headless, target: &str) {
    app.wait_for("id:tour-frame").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    let [x, y, w, h] = place(app, "id:tour-frame");
    let [left, top, width, height] = place(app, &format!("role:button[{target}]"));
    assert_eq!([x + 6.0, y + 6.0, w - 12.0, h - 12.0], [left, top, width, height], "{target}");
}

#[test]
fn the_tour_points_at_each_part_and_ends() {
    for width in [1100.0, 390.0] {
        let mut app = tour(width);
        assert_eq!(shown(&app, "tour-title"), "Welcome to Folio");
        let names = ["Overview", "Activity", "Budgets", "Insights", "Add transaction", "Settings"];
        for (i, name) in names.into_iter().enumerate() {
            app.press("role:button[Next]").unwrap();
            app.wait_for(&format!("{} / 8", i + 2)).unwrap();
            framed(&mut app, name);
        }
        app.press("role:button[Back]").unwrap();
        app.wait_for("6 / 8").unwrap();
        framed(&mut app, "Add transaction");
        app.press("role:button[Next]").unwrap();
        app.press("role:button[Next]").unwrap();
        app.wait_for("You're all set").unwrap();
        app.wait_for_gone("id:tour-frame", GONE).unwrap();
        app.press("role:button[Start using Folio]").unwrap();
        app.wait_for_gone("role:dialog[Folio tour]", GONE).unwrap();
    }
}

#[test]
fn the_tour_follows_the_window_and_can_be_skipped() {
    let mut app = tour(1100.0);
    app.press("role:button[Next]").unwrap();
    framed(&mut app, "Overview");
    // The sidebar makes way for the dock.
    app.set_viewport(Size::new(px(400.0), px(800.0))).unwrap();
    app.wait_for_gone("id:sidebar", GONE).unwrap();
    framed(&mut app, "Overview");
    app.set_viewport(Size::new(px(1000.0), px(900.0))).unwrap();
    app.wait_for("id:sidebar").unwrap();
    framed(&mut app, "Overview");
    for _ in 0..5 {
        app.press("role:button[Next]").unwrap();
    }
    framed(&mut app, "Settings");
    app.set_viewport(Size::new(px(1000.0), px(700.0))).unwrap();
    framed(&mut app, "Settings");
    app.press("role:button[Skip tour]").unwrap();
    app.wait_for_gone("role:dialog[Folio tour]", GONE).unwrap();
    // It starts over.
    app.press("role:button[Settings]").unwrap();
    app.press("role:button[Take the tour]").unwrap();
    app.wait_for("1 / 8").unwrap();
    app.back().unwrap();
    app.wait_for_gone("role:dialog[Folio tour]", GONE).unwrap();
}

#[test]
fn a_restart_remembers_the_tour_the_sidebar_and_the_theme() {
    let dir = scratch("restart");
    let mut app = open(1100.0, 800.0, Some(&dir));
    // Left halfway, the tour comes back.
    app.wait_for("1 / 8").unwrap();
    app.press("role:button[Next]").unwrap();
    app.wait_for("2 / 8").unwrap();
    drop(app);
    let mut app = open(1100.0, 800.0, Some(&dir));
    app.wait_for("1 / 8").unwrap();
    app.press("role:button[Skip tour]").unwrap();
    app.wait_for_gone("role:dialog[Folio tour]", GONE).unwrap();
    app.press("role:button[Collapse sidebar]").unwrap();
    app.wait_for("role:button[Expand sidebar]").unwrap();
    app.press("role:button[Settings]").unwrap();
    app.press("role:button[Light mode]").unwrap();
    app.wait_for("role:button[Dark mode]").unwrap();
    drop(app);
    let mut app = open(1100.0, 800.0, Some(&dir));
    app.wait(Duration::from_millis(500)).unwrap();
    assert_eq!(app.screen().count("role:dialog[Folio tour]").unwrap(), 0);
    assert_eq!(place(&app, "id:sidebar")[2], 64.0);
    app.press("role:button[Settings]").unwrap();
    app.wait_for("role:button[Dark mode]").unwrap();
    drop(app);
    // Windows keeps the folder while anything in it is still open.
    let _ = std::fs::remove_dir_all(dir);
}

// ── The floating dock ───────────────────────────────────────────────────────

/// Swipes along the dock by `by` pt.
fn swipe(app: &mut Headless, by: f32) {
    app.drag("id:dock", Point::new(px(by), px(0.0)), DragOptions::default()).unwrap();
}

#[test]
fn a_swipe_along_the_dock_changes_the_page() {
    let mut app = start(390.0, 844.0);
    // A page's part is 88.5 pt wide.
    swipe(&mut app, 180.0);
    app.wait_for("Monthly envelope").unwrap();
    assert!(app.screen().selected("role:button[Budgets]").unwrap());
    // A flick goes to the page beside it.
    swipe(&mut app, -30.0);
    app.wait_for("label:Search transactions").unwrap();
    swipe(&mut app, 30.0);
    app.wait_for("Monthly envelope").unwrap();
    // Past the end there is nothing more.
    swipe(&mut app, 170.0);
    app.wait_for_gone("Monthly envelope", GONE).unwrap();
    assert!(app.screen().selected("role:button[Insights]").unwrap());
    swipe(&mut app, 50.0);
    assert!(app.screen().selected("role:button[Insights]").unwrap());
    // Taps still work.
    app.press("role:button[Overview]").unwrap();
    app.wait_for("Cash flow").unwrap();
    swipe(&mut app, -100.0);
    assert!(app.screen().selected("role:button[Overview]").unwrap());
}

#[test]
fn the_end_of_a_page_scrolls_clear_of_the_dock() {
    let mut app = start(390.0, 844.0);
    app.set_environment("a gesture bar", |e| e.safe_area.bottom = px(24.0)).unwrap();
    let [x, y, w, h] = place(&app, "id:dock");
    assert_eq!([x, y + h, w], [12.0, 844.0 - 24.0 - 12.0, 366.0]);
    app.scroll("Cash flow", px(5000.0)).unwrap();
    let [_, top, _, height] = place(&app, "Vacation");
    assert!(top + height < y, "{top} + {height} is under {y}");
}
