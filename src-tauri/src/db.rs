//! SQLite persistence for the ledger.
//!
//! The structs here mirror the frontend's `FinanceSnapshot` exactly (camelCase
//! JSON), so `save_data`/`load_data` round-trip without a translation layer.
//! `init` also migrates databases created by older versions of the app.

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub category: String,
    pub amount: f64,
    pub date: String,
    #[serde(default)]
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurring: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Budget {
    pub category: String,
    pub amount: f64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub target_amount: f64,
    pub current_amount: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    pub accounts: Vec<Account>,
    pub transactions: Vec<Transaction>,
    pub budgets: Vec<Budget>,
    pub goals: Vec<Goal>,
    #[serde(rename = "startingBalance")]
    pub starting_balance: f64,
}

pub fn db_path(app_dir: &str) -> PathBuf {
    PathBuf::from(app_dir).join("folio.db")
}

/// Add a column if it doesn't exist yet (SQLite has no `IF NOT EXISTS` for
/// columns, so an existing "duplicate column" error is expected and ignored).
fn add_column(db: &Connection, sql: &str) -> Result<(), rusqlite::Error> {
    match db.execute(sql, []) {
        Ok(_) => Ok(()),
        Err(e) if e.to_string().contains("duplicate column") => Ok(()),
        Err(e) => Err(e),
    }
}

pub fn init(db: &Connection) -> Result<(), rusqlite::Error> {
    db.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            type TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS transactions (
            id TEXT PRIMARY KEY,
            account_id TEXT,
            description TEXT NOT NULL DEFAULT '',
            amount REAL NOT NULL,
            date TEXT NOT NULL,
            category TEXT NOT NULL,
            type TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            recurring INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS budgets (
            id TEXT PRIMARY KEY,
            category TEXT NOT NULL,
            amount REAL NOT NULL,
            month TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS goals (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            target_amount REAL NOT NULL,
            current_amount REAL NOT NULL,
            deadline TEXT
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        "#,
    )?;

    // Migrate databases created before these columns existed.
    add_column(db, "ALTER TABLE transactions ADD COLUMN type TEXT NOT NULL DEFAULT ''")?;
    add_column(db, "ALTER TABLE transactions ADD COLUMN note TEXT NOT NULL DEFAULT ''")?;
    add_column(db, "ALTER TABLE transactions ADD COLUMN recurring INTEGER NOT NULL DEFAULT 0")?;
    add_column(db, "ALTER TABLE goals ADD COLUMN deadline TEXT")?;

    // Seed default account if none exists (first run only; afterwards the
    // frontend's snapshot is the source of truth and overwrites this).
    let count: i64 = db.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
    if count == 0 {
        db.execute(
            "INSERT INTO accounts (id, name, type) VALUES (?, ?, ?)",
            params!["main", "Main account", "checking"],
        )?;
    }
    Ok(())
}

pub fn load_snapshot(db: &Connection) -> Result<Snapshot, rusqlite::Error> {
    let mut accounts = Vec::new();
    let mut stmt = db.prepare("SELECT id, name, type FROM accounts")?;
    for row in stmt.query_map([], |r| {
        Ok(Account {
            id: r.get(0)?,
            name: r.get(1)?,
            account_type: r.get(2)?,
        })
    })? {
        accounts.push(row?);
    }

    // Legacy rows (written before `type`/`note` existed) fall back to an
    // income/expense inference from the category and to `description`.
    let mut transactions = Vec::new();
    let mut stmt = db.prepare(
        r#"SELECT id,
                  COALESCE(NULLIF(type, ''),
                       CASE WHEN category IN ('salary', 'freelance', 'investments', 'other-income')
                            THEN 'income' ELSE 'expense' END),
                  category, amount, date,
                  COALESCE(NULLIF(note, ''), description),
                  recurring,
                  account_id
           FROM transactions
           ORDER BY date DESC, id DESC"#,
    )?;
    for row in stmt.query_map([], |r| {
        let recurring: i64 = r.get(6)?;
        Ok(Transaction {
            id: r.get(0)?,
            kind: r.get(1)?,
            category: r.get(2)?,
            amount: r.get(3)?,
            date: r.get(4)?,
            note: r.get(5)?,
            recurring: (recurring != 0).then_some(true),
            account_id: r.get::<_, Option<String>>(7)?.filter(|s| !s.is_empty()),
        })
    })? {
        transactions.push(row?);
    }

    // One budget per category (legacy tables could hold one row per month).
    let mut budgets = Vec::new();
    let mut stmt = db.prepare(
        "SELECT category, amount FROM budgets WHERE rowid IN (SELECT MAX(rowid) FROM budgets GROUP BY category)",
    )?;
    for row in stmt.query_map([], |r| {
        Ok(Budget {
            category: r.get(0)?,
            amount: r.get(1)?,
        })
    })? {
        budgets.push(row?);
    }

    let mut goals = Vec::new();
    let mut stmt =
        db.prepare("SELECT id, name, target_amount, current_amount, deadline FROM goals")?;
    for row in stmt.query_map([], |r| {
        Ok(Goal {
            id: r.get(0)?,
            name: r.get(1)?,
            target_amount: r.get(2)?,
            current_amount: r.get(3)?,
            deadline: r.get(4)?,
        })
    })? {
        goals.push(row?);
    }

    let starting_balance: f64 = db
        .query_row(
            "SELECT value FROM settings WHERE key = 'starting_balance'",
            [],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);

    Ok(Snapshot {
        accounts,
        transactions,
        budgets,
        goals,
        starting_balance,
    })
}

pub fn save_snapshot(db: &Connection, snap: &Snapshot) -> Result<(), rusqlite::Error> {
    let tx = db.unchecked_transaction()?;

    tx.execute("DELETE FROM transactions", [])?;
    for t in &snap.transactions {
        tx.execute(
            "INSERT INTO transactions (id, account_id, description, amount, date, category, type, note, recurring)
             VALUES (?, ?, '', ?, ?, ?, ?, ?, ?)",
            params![
                t.id,
                t.account_id,
                t.amount,
                t.date,
                t.category,
                t.kind,
                t.note,
                t.recurring.unwrap_or(false) as i64,
            ],
        )?;
    }

    tx.execute("DELETE FROM accounts", [])?;
    for a in &snap.accounts {
        tx.execute(
            "INSERT INTO accounts (id, name, type) VALUES (?, ?, ?)",
            params![a.id, a.name, a.account_type],
        )?;
    }

    tx.execute("DELETE FROM budgets", [])?;
    for b in &snap.budgets {
        tx.execute(
            "INSERT OR REPLACE INTO budgets (id, category, amount, month) VALUES (?, ?, ?, '')",
            params![b.category, b.category, b.amount],
        )?;
    }

    tx.execute("DELETE FROM goals", [])?;
    for g in &snap.goals {
        tx.execute(
            "INSERT INTO goals (id, name, target_amount, current_amount, deadline)
             VALUES (?, ?, ?, ?, ?)",
            params![g.id, g.name, g.target_amount, g.current_amount, g.deadline],
        )?;
    }

    tx.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('starting_balance', ?)",
        params![snap.starting_balance.to_string()],
    )?;
    // Marks the database as written at least once, so the frontend knows on
    // first run whether to show the in-memory demo seeds.
    tx.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('initialized', '1')",
        [],
    )?;

    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontend_snapshot_round_trips() {
        // Exactly what the frontend sends through `save_data`.
        let json = r#"{
            "transactions": [
                {"id":"t1","type":"expense","category":"groceries","amount":42.5,
                 "date":"2026-10-01","note":"Weekly shop","recurring":false,"accountId":"acc-main"},
                {"id":"t2","type":"income","category":"salary","amount":7400,
                 "date":"2026-10-01","note":""}
            ],
            "budgets": [{"category":"housing","amount":2150}],
            "startingBalance": 18640,
            "goals": [{"id":"g1","name":"Emergency","targetAmount":10000,
                       "currentAmount":3200,"deadline":"2027-01-01"}],
            "accounts": [{"id":"acc-main","name":"Main","type":"checking"}]
        }"#;

        let snap: Snapshot = serde_json::from_str(json).expect("frontend JSON must deserialize");
        let out = serde_json::to_value(&snap).expect("serialize");

        assert_eq!(out["transactions"][0]["type"], "expense");
        assert_eq!(out["transactions"][0]["accountId"], "acc-main");
        assert_eq!(out["transactions"][0]["note"], "Weekly shop");
        assert_eq!(out["budgets"][0]["amount"], 2150.0);
        assert_eq!(out["goals"][0]["targetAmount"], 10000.0);
        assert_eq!(out["accounts"][0]["type"], "checking");
        // Optional fields stay absent when not provided.
        assert!(out["transactions"][1].get("accountId").is_none());
        assert!(out["transactions"][1].get("recurring").is_none());
    }

    #[test]
    fn legacy_database_migrates_on_init() {
        let db = Connection::open_in_memory().expect("open");
        db.execute_batch(
            r#"
            CREATE TABLE accounts (id TEXT PRIMARY KEY, name TEXT NOT NULL, type TEXT NOT NULL);
            CREATE TABLE transactions (id TEXT PRIMARY KEY, account_id TEXT NOT NULL,
                description TEXT NOT NULL, amount REAL NOT NULL, date TEXT NOT NULL, category TEXT NOT NULL);
            CREATE TABLE budgets (id TEXT PRIMARY KEY, category TEXT NOT NULL,
                amount REAL NOT NULL, month TEXT NOT NULL);
            CREATE TABLE goals (id TEXT PRIMARY KEY, name TEXT NOT NULL,
                target_amount REAL NOT NULL, current_amount REAL NOT NULL);
            CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            INSERT INTO transactions VALUES ('t-exp','acc-main','Old rent note',1200,'2026-09-01','housing');
            INSERT INTO transactions VALUES ('t-inc','acc-main','Payroll',7400,'2026-09-01','salary');
            INSERT INTO budgets VALUES ('b1','housing',2000,'2026-09');
            INSERT INTO budgets VALUES ('b2','housing',2100,'2026-10');
            INSERT INTO goals VALUES ('g1','Vacation',5000,1000);
            "#,
        )
        .expect("seed legacy schema");

        init(&db).expect("migrate");
        let snap = load_snapshot(&db).expect("load");

        // type inferred from the category, description mapped to note.
        assert_eq!(snap.transactions[0].kind, "income");
        assert_eq!(snap.transactions[1].kind, "expense");
        assert_eq!(snap.transactions[1].note, "Old rent note");
        // Goals load the name column (regression: it used to read the id).
        assert_eq!(snap.goals[0].name, "Vacation");
        assert_eq!(snap.goals[0].deadline, None);
        // One budget per category, newest row wins.
        assert_eq!(snap.budgets.len(), 1);
        assert_eq!(snap.budgets[0].amount, 2100.0);

        // Saving the migrated snapshot in the new shape round-trips.
        save_snapshot(&db, &snap).expect("save");
        let again = load_snapshot(&db).expect("reload");
        assert_eq!(again.transactions.len(), 2);
        assert_eq!(again.transactions[1].note, "Old rent note");
        assert_eq!(again.goals[0].deadline, None);
    }
}
