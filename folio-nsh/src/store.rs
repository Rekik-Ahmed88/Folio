//! App state, and its persistence through the web app's own `db.rs`.

use std::rc::Rc;

use nsh_core::prelude::*;
use rusqlite::Connection;

use crate::{
    db::{self, Budget, Snapshot, Transaction},
    finance,
};

/// The ledger, and the database it is saved to (none in headless tests).
#[derive(Clone)]
pub struct Ledger {
    pub data: Rc<Snapshot>,
    conn: Option<Rc<Connection>>,
}

impl Default for Ledger {
    fn default() -> Self {
        let conn = open().unwrap_or_else(|error| {
            log::error!("ledger not opened, changes stay in memory: {error}");
            None
        });
        let saved = conn.as_ref().filter(|c| initialized(c)).and_then(|c| {
            let mut data = db::load_snapshot(c)
                .inspect_err(|error| log::error!("ledger not read: {error}"))
                .ok()?;
            post_recurring(c, &mut data);
            Some(data)
        });
        Ledger {
            // Fresh install: the demo ledger, written with the first change.
            data: Rc::new(saved.unwrap_or_else(|| finance::seed(finance::today()))),
            conn: conn.map(Rc::new),
        }
    }
}

/// Adds this month's recurring entries that are not there yet.
fn post_recurring(conn: &Connection, data: &mut Snapshot) {
    let new = finance::recurring(&data.transactions, &finance::month_key(finance::today()));
    if new.is_empty() {
        return;
    }
    data.transactions.extend(new);
    finance::sort(&mut data.transactions);
    if let Err(error) = db::save_snapshot(conn, data) {
        log::error!("recurring entries not saved: {error}");
    }
}

fn open() -> Result<Option<Connection>, String> {
    let Some(dir) = nsh_core::data_dir() else {
        return Ok(None);
    };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = db::db_path(&dir.to_string_lossy());
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    db::init(&conn).map_err(|e| e.to_string())?;
    Ok(Some(conn))
}

fn initialized(conn: &Connection) -> bool {
    conn.query_row("SELECT value FROM settings WHERE key = 'initialized'", [], |r| {
        r.get::<_, String>(0)
    })
    .is_ok_and(|v| v == "1")
}

pub fn ledger() -> Signal<Ledger> {
    global::<Ledger>()
}

/// Changes the transactions and saves the ledger.
fn change(edit: impl FnOnce(&mut Vec<Transaction>)) -> Result<(), String> {
    let data = ledger().get_untracked().data;
    let mut transactions = data.transactions.clone();
    edit(&mut transactions);
    finance::sort(&mut transactions);
    replace(Snapshot {
        transactions,
        accounts: data.accounts.clone(),
        budgets: data.budgets.clone(),
        goals: data.goals.clone(),
        starting_balance: data.starting_balance,
    })
}

/// Makes `data` the ledger and saves it. It is kept in memory even when
/// saving fails, which the caller tells the user.
fn replace(data: Snapshot) -> Result<(), String> {
    let data = Rc::new(data);
    let conn = ledger().get_untracked().conn;
    let saved = conn
        .as_ref()
        .map_or(Ok(()), |c| db::save_snapshot(c, &data).map_err(|e| e.to_string()));
    ledger().update(|l| l.data = data);
    saved
}

pub fn add_transactions(new: Vec<Transaction>) -> Result<(), String> {
    change(|all| all.extend(new))
}

/// Replaces the transaction that has `tx`'s id.
pub fn update_transaction(tx: Transaction) -> Result<(), String> {
    change(|all| {
        if let Some(old) = all.iter_mut().find(|t| t.id == tx.id) {
            *old = tx;
        }
    })
}

pub fn delete_transaction(id: &str) -> Result<(), String> {
    change(|all| all.retain(|t| t.id != id))
}

/// Plans `amount` a month for `category`.
pub fn set_budget(category: &str, amount: f64) -> Result<(), String> {
    let data = ledger().get_untracked().data;
    let mut budgets = data.budgets.clone();
    match budgets.iter_mut().find(|b| b.category == category) {
        Some(budget) => budget.amount = amount,
        None => budgets.push(Budget { category: category.into(), amount }),
    }
    replace(Snapshot {
        budgets,
        transactions: data.transactions.clone(),
        accounts: data.accounts.clone(),
        goals: data.goals.clone(),
        starting_balance: data.starting_balance,
    })
}

/// The ledger as the file an export writes, which the web app reads too.
pub fn export_json() -> Result<String, String> {
    ledger().with_untracked(|l| serde_json::to_string_pretty(&*l.data)).map_err(|e| e.to_string())
}

/// Makes an exported ledger, this app's or the web app's, the ledger. When it
/// cannot be read or saved, the ledger stays as it was.
pub fn import_json(text: &str) -> Result<(), String> {
    let mut data: Snapshot =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    if let Some(conn) = ledger().get_untracked().conn {
        db::save_snapshot(&conn, &data).map_err(|e| e.to_string())?;
        data = db::load_snapshot(&conn).map_err(|e| e.to_string())?;
    }
    finance::sort(&mut data.transactions);
    ledger().update(|l| l.data = Rc::new(data));
    Ok(())
}

/// Replaces the transactions, and the balance they start from, with the
/// demo's. The web app replaces the budgets and goals too, although its dialog
/// says that they are kept.
pub fn restore_demo() -> Result<(), String> {
    let data = ledger().get_untracked().data;
    let demo = finance::seed(finance::today());
    let mut accounts = data.accounts.clone();
    accounts.extend(demo.accounts.into_iter().filter(|a| data.accounts.iter().all(|b| b.id != a.id)));
    replace(Snapshot {
        accounts,
        transactions: demo.transactions,
        budgets: data.budgets.clone(),
        goals: data.goals.clone(),
        starting_balance: demo.starting_balance,
    })
}

/// Leaves an empty ledger with the default budgets.
pub fn clear() -> Result<(), String> {
    let demo = finance::seed(finance::today());
    replace(Snapshot {
        transactions: Vec::new(),
        goals: Vec::new(),
        starting_balance: 0.0,
        accounts: demo.accounts,
        budgets: demo.budgets,
    })
}

/// The ledger as another device gets it.
pub fn snapshot_json() -> Result<String, String> {
    ledger().with_untracked(|l| serde_json::to_string(&*l.data)).map_err(|e| e.to_string())
}

/// Adds what only the other device has, from its snapshot. How many entries
/// that is, and whether the ledger was saved; an error when it is no snapshot.
pub fn merge_json(remote: &str) -> Result<(usize, Result<(), String>), String> {
    let remote = serde_json::from_str(remote).map_err(|error| {
        log::error!("sync: not a ledger: {error}");
        "The other device sent data Folio can't read".to_owned()
    })?;
    let local = ledger().get_untracked().data;
    let (merged, added) = finance::merged(&local, remote);
    Ok((added, replace(merged)))
}

pub fn new_id() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("the system has randomness");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The month shown.
#[derive(Clone, PartialEq)]
pub struct Month(pub String);

impl Default for Month {
    fn default() -> Self {
        Month(finance::month_key(finance::today()))
    }
}

pub fn month() -> Signal<Month> {
    global::<Month>()
}

/// What the transaction dialog is open for.
#[derive(Clone, Default)]
pub enum Editor {
    #[default]
    Closed,
    Create,
    Edit(Rc<Transaction>),
}

pub fn editor() -> Signal<Editor> {
    global::<Editor>()
}

/// Opens the dialog to edit the transaction `id`.
pub fn edit(id: &str) {
    let found = ledger().with_untracked(|l| l.data.transactions.iter().find(|t| t.id == id).cloned());
    if let Some(tx) = found {
        editor().set(Editor::Edit(Rc::new(tx)));
    }
}

/// The dialog that is open from the Settings button.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Sheet {
    #[default]
    Closed,
    Settings,
    Sync,
    /// Asks before the demo replaces the ledger.
    Restore,
    /// Asks before the ledger is emptied.
    Clear,
}

pub fn sheet() -> Signal<Sheet> {
    global::<Sheet>()
}

/// The page shown, by its place in the navigation.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Page(pub usize);

pub fn page() -> Signal<Page> {
    global::<Page>()
}
