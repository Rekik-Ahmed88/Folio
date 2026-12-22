//! App state, and its persistence (`db.rs`).

use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    rc::Rc,
};

use nsh_core::prelude::*;
use rusqlite::Connection;

use crate::{
    db::{self, Account, Budget, Goal, Snapshot, Transaction},
    finance,
};

/// The ledger, and the database it is saved to (none in headless tests).
#[derive(Clone)]
pub struct Ledger {
    pub data: Rc<Snapshot>,
    /// The account picked last. It may be gone: see [`Ledger::account`].
    account: String,
    conn: Option<Rc<Connection>>,
}

impl Ledger {
    /// The id of the account shown: the one picked, or the first when that one
    /// is gone (deleted, or not in an imported ledger).
    pub fn account(&self) -> &str {
        let accounts = &self.data.accounts;
        accounts
            .iter()
            .find(|a| a.id == self.account)
            .or(accounts.first())
            .map_or(&self.account, |a| &a.id)
    }

    /// The transactions of the account shown.
    pub fn shown(&self) -> Cow<'_, [Transaction]> {
        finance::in_account(&self.data, self.account())
    }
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
            account: conn.as_ref().and_then(|c| setting(c, "account")).unwrap_or_default(),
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
    if cfg!(target_os = "android") && let Some(old) = earlier_ledger(&dir) {
        // If this fails, nothing is saved, and the next start tries again.
        adopt(&old, &path).map_err(|e| format!("the earlier ledger was not taken over: {e}"))?;
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    db::init(&conn).map_err(|e| e.to_string())?;
    Ok(Some(conn))
}

/// Where the first Folio, a Tauri app with the same id, kept its ledger on
/// Android: in the app's own folder, of which `dir` is `files/nsh/<id>`.
fn earlier_ledger(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().nth(3).map(|root| root.join("folio.db"))
}

/// Copies the ledger `old`, if there is one, to `new`, unless that exists. The
/// old one stays as it was.
fn adopt(old: &Path, new: &Path) -> Result<(), String> {
    if new.exists() || !old.exists() {
        return Ok(());
    }
    // Under another name until it is whole, in case the app is stopped.
    let part = new.with_extension("part");
    if part.exists() {
        std::fs::remove_file(&part).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(old).map_err(|e| e.to_string())?;
    conn.execute("VACUUM INTO ?", [part.to_string_lossy()]).map_err(|e| e.to_string())?;
    std::fs::rename(&part, new).map_err(|e| e.to_string())?;
    log::info!("took over the ledger of the earlier app");
    Ok(())
}

fn setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM settings WHERE key = ?", [key], |r| r.get(0)).ok()
}

/// Whether there is a database, so that [`remember`] lasts.
pub fn remembers() -> bool {
    ledger().with_untracked(|l| l.conn.is_some())
}

/// Keeps `value` for the next starts.
pub fn remember(key: &str, value: &str) {
    let Some(conn) = ledger().get_untracked().conn else {
        return;
    };
    let saved =
        conn.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)", [key, value]);
    if let Err(error) = saved {
        log::error!("the setting {key} was not saved: {error}");
    }
}

/// The value kept for `key`.
pub fn recall(key: &str) -> Option<String> {
    ledger().with_untracked(|l| l.conn.as_ref().and_then(|c| setting(c, key)))
}

/// Whether the user has a ledger here. The earliest versions did not note it,
/// so entries count too.
fn initialized(conn: &Connection) -> bool {
    setting(conn, "initialized").as_deref() == Some("1")
        || conn
            .query_row("SELECT EXISTS (SELECT 1 FROM transactions)", [], |r| r.get(0))
            .unwrap_or(false)
        || db::load_snapshot(conn).is_ok_and(|data| data.starting_balance != 0.0)
}

pub fn ledger() -> Signal<Ledger> {
    global::<Ledger>()
}

/// Changes a copy of the ledger and saves it.
fn change(edit: impl FnOnce(&mut Snapshot)) -> Result<(), String> {
    let old = ledger().get_untracked().data;
    let mut data = Snapshot {
        accounts: old.accounts.clone(),
        transactions: old.transactions.clone(),
        budgets: old.budgets.clone(),
        goals: old.goals.clone(),
        starting_balance: old.starting_balance,
    };
    edit(&mut data);
    finance::sort(&mut data.transactions);
    replace(data)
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
    change(|data| data.transactions.extend(new))
}

/// Replaces the transaction that has `tx`'s id.
pub fn update_transaction(tx: Transaction) -> Result<(), String> {
    change(|data| {
        if let Some(old) = data.transactions.iter_mut().find(|t| t.id == tx.id) {
            *old = tx;
        }
    })
}

pub fn delete_transaction(id: &str) -> Result<(), String> {
    change(|data| data.transactions.retain(|t| t.id != id))
}

/// Plans `amount` a month for `category`.
pub fn set_budget(category: &str, amount: f64) -> Result<(), String> {
    change(|data| match data.budgets.iter_mut().find(|b| b.category == category) {
        Some(budget) => budget.amount = amount,
        None => data.budgets.push(Budget { category: category.into(), amount }),
    })
}

/// Adds `goal`, or replaces the one that has its id.
pub fn save_goal(goal: Goal) -> Result<(), String> {
    change(|data| match data.goals.iter_mut().find(|g| g.id == goal.id) {
        Some(old) => *old = goal,
        None => data.goals.push(goal),
    })
}

pub fn delete_goal(id: &str) -> Result<(), String> {
    change(|data| data.goals.retain(|g| g.id != id))
}

/// Shows the account `id` from now on, also after a restart.
pub fn select_account(id: &str) {
    remember("account", id);
    ledger().update(|l| l.account = id.to_owned());
}

/// Adds `account`, or replaces the one that has its id.
pub fn save_account(account: Account) -> Result<(), String> {
    change(|data| match data.accounts.iter_mut().find(|a| a.id == account.id) {
        Some(old) => *old = account,
        None => data.accounts.push(account),
    })
}

/// Removes the account `id`, but not its transactions, nor the last account.
pub fn delete_account(id: &str) -> Result<(), String> {
    change(|data| {
        if data.accounts.len() > 1 {
            data.accounts.retain(|a| a.id != id);
        }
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
    let mut demo = finance::seed(finance::today());
    let saved = change(|data| {
        data.transactions = demo.transactions;
        data.starting_balance = demo.starting_balance;
        demo.accounts.retain(|a| data.accounts.iter().all(|b| b.id != a.id));
        data.accounts.append(&mut demo.accounts);
    });
    // Where the demo's transactions are.
    select_account(finance::MAIN);
    saved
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

/// What the goal dialog is open for.
#[derive(Clone, Default)]
pub enum GoalEditor {
    #[default]
    Closed,
    Create,
    Edit(Rc<Goal>),
}

pub fn goal_editor() -> Signal<GoalEditor> {
    global::<GoalEditor>()
}

/// The dialog that is open from the Settings button.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Sheet {
    #[default]
    Closed,
    Settings,
    Sync,
    Accounts,
    Import,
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

/// Whether the sidebar shows names beside its icons. Remembered.
#[derive(Clone, Copy, PartialEq)]
pub struct Sidebar(pub bool);

impl Default for Sidebar {
    fn default() -> Self {
        Sidebar(recall("sidebar").as_deref() != Some("collapsed"))
    }
}

pub fn sidebar_open() -> bool {
    global::<Sidebar>().get().0
}

pub fn toggle_sidebar() {
    let open = !untracked(sidebar_open);
    remember("sidebar", if open { "expanded" } else { "collapsed" });
    global::<Sidebar>().set(Sidebar(open));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("folio-store-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entries(path: &Path) -> usize {
        db::load_snapshot(&Connection::open(path).unwrap()).unwrap().transactions.len()
    }

    #[test]
    fn the_earlier_ledger_is_taken_over_once() {
        let root = scratch("adopt");
        let dir = root.join("files/nsh/com.folio.app");
        std::fs::create_dir_all(&dir).unwrap();
        let (old, new) = (earlier_ledger(&dir).unwrap(), dir.join("folio.db"));
        assert_eq!(old, root.join("folio.db"));

        // None there: a fresh install.
        adopt(&old, &new).unwrap();
        assert!(!new.exists());

        let conn = Connection::open(&old).unwrap();
        db::init(&conn).unwrap();
        let mut data = finance::seed(finance::today());
        db::save_snapshot(&conn, &data).unwrap();
        // What an update that was stopped left behind.
        std::fs::write(dir.join("folio.part"), "half").unwrap();
        adopt(&old, &new).unwrap();
        assert_eq!(entries(&new), data.transactions.len());
        assert!(initialized(&Connection::open(&new).unwrap()));

        // Later starts leave the new ledger alone, and the old one stays.
        data.transactions.clear();
        db::save_snapshot(&Connection::open(&new).unwrap(), &data).unwrap();
        adopt(&old, &new).unwrap();
        assert_eq!(entries(&new), 0);
        assert!(entries(&old) > 0);
        // Windows deletes no open file.
        drop(conn);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_ledger_without_the_mark_is_still_one() {
        let conn = Connection::open_in_memory().unwrap();
        db::init(&conn).unwrap();
        assert!(!initialized(&conn));
        let mut data = finance::seed(finance::today());
        data.starting_balance = 0.0;
        db::save_snapshot(&conn, &data).unwrap();
        conn.execute("DELETE FROM settings WHERE key = 'initialized'", []).unwrap();
        assert!(initialized(&conn));
        // No entries, but a balance.
        (data.transactions, data.starting_balance) = (Vec::new(), 5.0);
        db::save_snapshot(&conn, &data).unwrap();
        conn.execute("DELETE FROM settings WHERE key = 'initialized'", []).unwrap();
        assert!(initialized(&conn));
    }
}
