//! Pure ledger logic, ported from `src/lib/finance/{categories,format,stats,seed}.ts`.

use std::{borrow::Cow, collections::HashSet, sync::OnceLock};

use chrono::{Datelike, Local, NaiveDate};

use crate::db::{Account, Budget, Goal, Snapshot, Transaction};

// ── Categories ──────────────────────────────────────────────────────────────

pub type Category = (&'static str, &'static str);

pub const INCOME: [Category; 4] = [
    ("salary", "Salary"),
    ("freelance", "Freelance"),
    ("investments", "Investments"),
    ("other-income", "Other income"),
];

pub const EXPENSE: [Category; 11] = [
    ("housing", "Housing"),
    ("groceries", "Groceries"),
    ("dining", "Dining"),
    ("transport", "Transport"),
    ("utilities", "Utilities"),
    ("health", "Health"),
    ("entertainment", "Entertainment"),
    ("shopping", "Shopping"),
    ("subscriptions", "Subscriptions"),
    ("travel", "Travel"),
    ("other-expense", "Other"),
];

pub fn categories_for(kind: &str) -> &'static [Category] {
    if kind == "income" { &INCOME } else { &EXPENSE }
}

pub fn category_label(id: &str) -> &'static str {
    INCOME
        .iter()
        .chain(&EXPENSE)
        .find(|(c, _)| *c == id)
        .map_or("Other", |(_, label)| label)
}

// ── Formatting ──────────────────────────────────────────────────────────────

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December",
];

/// Whether an amount shows its cents.
#[derive(Clone, Copy, PartialEq)]
pub enum Cents {
    Always,
    Never,
    /// Only when there are any.
    Auto,
}

fn dollars(abs: f64, cents: Cents) -> String {
    let show = match cents {
        Cents::Always => true,
        Cents::Never => false,
        Cents::Auto => abs % 1.0 != 0.0,
    };
    // Rounded half away from zero, as `Intl.NumberFormat` does.
    let total = (abs * 100.0).round() as u64;
    let (whole, frac) = if show {
        (total / 100, total % 100)
    } else {
        (abs.round() as u64, 0)
    };
    let digits = whole.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if show {
        format!("${grouped}.{frac:02}")
    } else {
        format!("${grouped}")
    }
}

pub fn money(value: f64, cents: Cents) -> String {
    let text = dollars(value.abs(), cents);
    if value < 0.0 { format!("−{text}") } else { text }
}

pub fn money_signed(value: f64, cents: Cents) -> String {
    let text = money(value, cents);
    if value > 0.0 { format!("+{text}") } else { text }
}

/// The date tests run on, whenever they do.
pub static FIXED_TODAY: OnceLock<NaiveDate> = OnceLock::new();

pub fn today() -> NaiveDate {
    FIXED_TODAY.get().copied().unwrap_or_else(|| Local::now().date_naive())
}

pub fn month_key(date: NaiveDate) -> String {
    format!("{}-{:02}", date.year(), date.month())
}

fn parse_month(key: &str) -> (i32, u32) {
    let mut parts = key.split('-');
    let year = parts.next().and_then(|y| y.parse().ok()).unwrap_or(1970);
    let month = parts.next().and_then(|m| m.parse().ok()).unwrap_or(1);
    (year, month)
}

pub fn shift_month(key: &str, delta: i32) -> String {
    let (year, month) = parse_month(key);
    let index = year * 12 + month as i32 - 1 + delta;
    format!("{}-{:02}", index.div_euclid(12), index.rem_euclid(12) + 1)
}

pub fn month_name(key: &str) -> &'static str {
    MONTHS[(parse_month(key).1 as usize - 1).min(11)]
}

pub fn month_title(key: &str) -> String {
    format!("{} {}", month_name(key), parse_month(key).0)
}

pub fn month_short(key: &str) -> &'static str {
    &month_name(key)[..3]
}

pub fn percent(part: f64, whole: f64) -> f64 {
    if whole <= 0.0 { 0.0 } else { part / whole * 100.0 }
}

// ── Stats ───────────────────────────────────────────────────────────────────

pub fn total(txs: &[Transaction], month: &str, kind: &str) -> f64 {
    txs.iter()
        .filter(|t| t.date.starts_with(month) && t.kind == kind)
        .map(|t| t.amount)
        .sum()
}

pub fn balance(txs: &[Transaction], starting: f64) -> f64 {
    txs.iter().fold(starting, |sum, t| {
        if t.kind == "income" { sum + t.amount } else { sum - t.amount }
    })
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct MonthStats {
    pub income: f64,
    pub expense: f64,
    pub net: f64,
    pub savings_rate: f64,
    pub budget_total: f64,
    pub budget_remaining: f64,
    pub days_elapsed: u32,
    pub days_in_month: u32,
    /// Spending per day so far, and for the whole month at that pace.
    pub daily: f64,
    pub projected: f64,
    /// Spending by category, largest first, categories without any left out.
    pub by_category: Vec<(&'static str, &'static str, f64)>,
    /// The category that brought in the most, with its label.
    pub top_income: Option<(&'static str, f64)>,
}

impl MonthStats {
    pub fn spent_on(&self, category: &str) -> f64 {
        self.by_category.iter().find(|(id, _, _)| *id == category).map_or(0.0, |c| c.2)
    }
}

fn days_in(month: &str) -> u32 {
    let (year, month) = parse_month(month);
    NaiveDate::from_ymd_opt(year, month, 1).map_or(30, |d| d.num_days_in_month().into())
}

/// `month` in numbers, as of `today`.
pub fn month_stats(
    txs: &[Transaction],
    budgets: &[Budget],
    month: &str,
    today: NaiveDate,
) -> MonthStats {
    let income = total(txs, month, "income");
    let expense = total(txs, month, "expense");
    let by_category = |kind: &str| {
        let mut all: Vec<_> = categories_for(kind)
            .iter()
            .map(|&(id, label)| {
                let amount = txs
                    .iter()
                    .filter(|t| t.kind == kind && t.category == id && t.date.starts_with(month))
                    .map(|t| t.amount)
                    .sum::<f64>();
                (id, label, amount)
            })
            .filter(|(_, _, amount)| *amount > 0.0)
            .collect();
        all.sort_by(|a, b| b.2.total_cmp(&a.2));
        all
    };
    let budget_total = budgets.iter().map(|b| b.amount).sum::<f64>();
    let days_in_month = days_in(month);
    let days_elapsed = if month_key(today) == month { today.day() } else { days_in_month };
    let daily = expense / f64::from(days_elapsed);
    MonthStats {
        income,
        expense,
        net: income - expense,
        savings_rate: percent(income - expense, income),
        budget_total,
        budget_remaining: budget_total - expense,
        days_elapsed,
        days_in_month,
        daily,
        projected: daily * f64::from(days_in_month),
        by_category: by_category("expense"),
        top_income: by_category("income").first().map(|c| (c.1, c.2)),
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct MonthPoint {
    pub key: String,
    pub income: f64,
    pub expense: f64,
}

pub fn monthly_series(txs: &[Transaction], end: &str, count: i32) -> Vec<MonthPoint> {
    (0..count)
        .rev()
        .map(|back| {
            let key = shift_month(end, -back);
            MonthPoint {
                income: total(txs, &key, "income"),
                expense: total(txs, &key, "expense"),
                key,
            }
        })
        .collect()
}

/// Points along a smooth curve through `values` (one per unit of x), `steps`
/// per segment. It never leaves the range between two neighbours, so a chart
/// shows no income or spending that is not there: d3's `curveMonotoneX`,
/// which the web app draws with.
pub fn monotone(values: &[f64], steps: usize) -> Vec<(f64, f64)> {
    let n = values.len();
    if n < 2 {
        return values.iter().map(|&v| (0.0, v)).collect();
    }
    let slope: Vec<f64> = values.windows(2).map(|w| w[1] - w[0]).collect();
    let mut tangent = vec![0.0; n];
    for i in 1..n - 1 {
        let (a, b) = (slope[i - 1], slope[i]);
        if a * b > 0.0 {
            tangent[i] = 2.0 * a.signum() * a.abs().min(b.abs()).min((a + b).abs() / 4.0);
        }
    }
    tangent[0] = (3.0 * slope[0] - tangent[1]) / 2.0;
    tangent[n - 1] = (3.0 * slope[n - 2] - tangent[n - 2]) / 2.0;
    let mut points = Vec::with_capacity((n - 1) * steps + 1);
    for i in 0..n - 1 {
        for step in 0..steps {
            let t = step as f64 / steps as f64;
            let (t2, t3) = (t * t, t * t * t);
            let y = (2.0 * t3 - 3.0 * t2 + 1.0) * values[i]
                + (t3 - 2.0 * t2 + t) * tangent[i]
                + (3.0 * t2 - 2.0 * t3) * values[i + 1]
                + (t3 - t2) * tangent[i + 1];
            points.push((i as f64 + t, y));
        }
    }
    points.push(((n - 1) as f64, values[n - 1]));
    points
}

// ── Activity ────────────────────────────────────────────────────────────────

/// A transaction as the lists show it.
#[derive(Clone, PartialEq, Debug)]
pub struct Entry {
    pub id: String,
    pub category: String,
    pub note: String,
    /// Below zero for an expense.
    pub amount: f64,
    pub recurring: bool,
}

impl Entry {
    pub fn new(tx: &Transaction) -> Self {
        Entry {
            id: tx.id.clone(),
            category: tx.category.clone(),
            note: tx.note.clone(),
            amount: if tx.kind == "income" { tx.amount } else { -tx.amount },
            recurring: tx.recurring == Some(true),
        }
    }

    pub fn title(&self) -> String {
        if self.note.is_empty() { category_label(&self.category).into() } else { self.note.clone() }
    }

    /// What tells rows apart: an edited transaction gets a new row.
    pub fn key(&self) -> (String, String, String, u64, bool) {
        let Entry { id, category, note, amount, recurring } = self.clone();
        (id, category, note, amount.to_bits(), recurring)
    }
}

/// The transactions of one date.
#[derive(Clone, PartialEq, Debug)]
pub struct Day {
    pub date: String,
    pub net: f64,
    pub entries: Vec<Entry>,
}

/// The days of `month` with what matches: `kind` ("" for both) and `query`,
/// looked for in notes and category names. `txs` are in the ledger's order.
pub fn days(txs: &[Transaction], month: &str, kind: &str, query: &str) -> Vec<Day> {
    let query = query.trim().to_lowercase();
    let mut days: Vec<Day> = Vec::new();
    for tx in txs.iter().filter(|t| {
        t.date.starts_with(month)
            && (kind.is_empty() || t.kind == kind)
            && (query.is_empty()
                || t.note.to_lowercase().contains(&query)
                || category_label(&t.category).to_lowercase().contains(&query))
    }) {
        if days.last().is_none_or(|day| day.date != tx.date) {
            days.push(Day { date: tx.date.clone(), net: 0.0, entries: Vec::new() });
        }
        let day = days.last_mut().expect("a day was just added");
        let entry = Entry::new(tx);
        // Whole cents, so a sum does not show digits it only rounds to.
        day.net = ((day.net + entry.amount) * 100.0).round() / 100.0;
        day.entries.push(entry);
    }
    days
}

/// "Tuesday, Dec 22".
pub fn day_title(date: &str) -> String {
    date.parse::<NaiveDate>()
        .map_or_else(|_| date.to_owned(), |d| d.format("%A, %b %-d").to_string())
}

/// Newest first; ids break ties, as in the web app's store.
pub fn sort(txs: &mut [Transaction]) {
    txs.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
}

// ── Accounts ────────────────────────────────────────────────────────────────

/// The id of the demo's account, which every ledger starts with.
pub const MAIN: &str = "acc-main";

/// The transactions `account` shows: its own, and those of no account or of
/// one that is gone, which every account shows so that none is lost to sight.
pub fn in_account<'a>(data: &'a Snapshot, account: &str) -> Cow<'a, [Transaction]> {
    let exists = |id: &str| data.accounts.iter().any(|a| a.id == id);
    let shows =
        |t: &Transaction| t.account_id.as_deref().is_none_or(|id| id == account || !exists(id));
    if data.transactions.iter().all(shows) {
        return Cow::Borrowed(&data.transactions);
    }
    Cow::Owned(data.transactions.iter().filter(|t| shows(t)).cloned().collect())
}

// ── Recurring entries ───────────────────────────────────────────────────────

/// What the transactions marked "Recurring monthly" add to `month`: a copy of
/// each on the same day, unless the month has it already or has no such day.
/// A copy's id follows from its original's, so that two devices make the same
/// one and a sync does not double it.
pub fn recurring(txs: &[Transaction], month: &str) -> Vec<Transaction> {
    let mut new: Vec<Transaction> = Vec::new();
    for tx in txs.iter().filter(|t| t.recurring == Some(true)) {
        let date = format!("{month}-{}", tx.date.get(8..10).unwrap_or_default());
        if date.parse::<NaiveDate>().is_err() {
            continue;
        }
        let copy = Transaction { id: format!("{}@{month}", tx.id), date, recurring: None, ..tx.clone() };
        let same = |t: &Transaction| {
            t.id == copy.id
                || (t.date == copy.date
                    && t.category == copy.category
                    && t.amount == copy.amount
                    && t.note == copy.note)
        };
        if !txs.iter().chain(&new).any(same) {
            new.push(copy);
        }
    }
    new
}

// ── Sync ────────────────────────────────────────────────────────────────────

/// `local` with what only `remote` has, and how many entries that is. Where
/// both have an entry this device's stays, and deletes are not passed on, so
/// a merge never destroys anything on either side.
pub fn merged(local: &Snapshot, remote: Snapshot) -> (Snapshot, usize) {
    fn union<T: Clone>(local: &[T], remote: Vec<T>, key: fn(&T) -> &str) -> (Vec<T>, usize) {
        let seen: HashSet<&str> = local.iter().map(key).collect();
        let mut all = local.to_vec();
        all.extend(remote.into_iter().filter(|item| !seen.contains(key(item))));
        let added = all.len() - local.len();
        (all, added)
    }
    let (mut transactions, a) = union(&local.transactions, remote.transactions, |t| &t.id);
    let (accounts, b) = union(&local.accounts, remote.accounts, |a| &a.id);
    let (goals, c) = union(&local.goals, remote.goals, |g| &g.id);
    let (budgets, d) = union(&local.budgets, remote.budgets, |b| &b.category);
    sort(&mut transactions);
    let starting_balance = if local.starting_balance == 0.0 {
        remote.starting_balance
    } else {
        local.starting_balance
    };
    (Snapshot { accounts, transactions, budgets, goals, starting_balance }, a + b + c + d)
}

// ── Demo ledger ─────────────────────────────────────────────────────────────

/// day, kind, category, amount, note (`{}` is the month's name).
const TEMPLATE: [(u32, &str, &str, f64, &str); 21] = [
    (1, "income", "salary", 7400.0, "{} payroll"),
    (1, "expense", "housing", 2150.0, "Rent — {}"),
    (1, "expense", "utilities", 79.0, "Fiber internet"),
    (2, "expense", "utilities", 64.2, "Electric"),
    (3, "expense", "transport", 96.0, "Transit pass"),
    (4, "expense", "groceries", 142.8, "Weekly shop"),
    (6, "expense", "dining", 47.2, "Dinner"),
    (8, "expense", "shopping", 188.0, "Fall jacket"),
    (11, "expense", "groceries", 92.75, "Market on 5th"),
    (12, "expense", "health", 18.5, "Pharmacy"),
    (14, "expense", "entertainment", 64.0, "Theatre tickets"),
    (16, "expense", "dining", 112.0, "Birthday dinner"),
    (18, "expense", "groceries", 108.4, "Weekly shop"),
    (20, "expense", "subscriptions", 15.99, "Netflix"),
    (20, "expense", "subscriptions", 11.99, "Spotify"),
    (20, "expense", "subscriptions", 2.99, "iCloud"),
    (22, "expense", "dining", 31.8, "Lunch"),
    (24, "expense", "other-expense", 40.0, "Gift"),
    (26, "expense", "groceries", 84.2, "Corner grocer"),
    (28, "income", "freelance", 1200.0, "Freelance"),
    (30, "expense", "dining", 22.4, "Coffee"),
];

const BUDGETS: [(&str, f64); 11] = [
    ("housing", 2200.0),
    ("groceries", 550.0),
    ("dining", 320.0),
    ("transport", 180.0),
    ("utilities", 180.0),
    ("health", 120.0),
    ("entertainment", 150.0),
    ("shopping", 200.0),
    ("subscriptions", 80.0),
    ("travel", 250.0),
    ("other-expense", 80.0),
];

/// The demo ledger: this month up to `now`, and the two before it.
pub fn seed(now: NaiveDate) -> Snapshot {
    let current = month_key(now);
    let mut transactions = Vec::new();
    for offset in -2..=0 {
        let key = shift_month(&current, offset);
        for (day, kind, category, amount, note) in TEMPLATE {
            if offset == 0 && day > now.day() {
                continue;
            }
            transactions.push(Transaction {
                id: format!("{key}-{category}-{day}-{amount}"),
                kind: kind.into(),
                category: category.into(),
                amount,
                date: format!("{key}-{day:02}"),
                note: note.replace("{}", month_name(&key)),
                recurring: None,
                account_id: Some(MAIN.into()),
            });
        }
    }
    sort(&mut transactions);
    let goal = |id: &str, name: &str, target, current, deadline: Option<&str>| Goal {
        id: id.into(),
        name: name.into(),
        target_amount: target,
        current_amount: current,
        deadline: deadline.map(Into::into),
    };
    Snapshot {
        accounts: vec![Account {
            id: MAIN.into(),
            name: "Main".into(),
            account_type: "checking".into(),
        }],
        transactions,
        budgets: BUDGETS
            .iter()
            .map(|&(category, amount)| Budget { category: category.into(), amount })
            .collect(),
        goals: vec![
            goal("goal-emergency", "Emergency fund", 10000.0, 3200.0, None),
            goal("goal-vacation", "Vacation", 5000.0, 1800.0, Some("2026-08-01")),
        ],
        starting_balance: 18640.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_matches_the_web_app() {
        assert_eq!(money(1234.5, Cents::Auto), "$1,234.50");
        assert_eq!(money(1234.0, Cents::Auto), "$1,234");
        assert_eq!(money(0.0, Cents::Always), "$0.00");
        assert_eq!(money(-1234567.891, Cents::Always), "−$1,234,567.89");
        assert_eq!(money(999.6, Cents::Never), "$1,000");
        assert_eq!(money_signed(12.0, Cents::Auto), "+$12");
        assert_eq!(money_signed(-12.0, Cents::Auto), "−$12");
        assert_eq!(money_signed(0.0, Cents::Auto), "$0");
    }

    #[test]
    fn months_shift_across_years() {
        assert_eq!(shift_month("2026-01", -1), "2025-12");
        assert_eq!(shift_month("2026-12", 1), "2027-01");
        assert_eq!(shift_month("2026-03", -14), "2025-01");
        assert_eq!(month_title("2026-12"), "December 2026");
        assert_eq!(month_short("2026-09"), "Sep");
    }

    #[test]
    fn a_merge_only_adds() {
        let read = |json: &str| serde_json::from_str::<Snapshot>(json).unwrap();
        let local = read(
            r#"{"startingBalance": 100, "goals": [], "accounts": [{"id": "a", "name": "Mine", "type": "checking"}],
                "budgets": [{"category": "dining", "amount": 50}],
                "transactions": [{"id": "t1", "type": "expense", "category": "dining", "amount": 5, "date": "2026-12-02", "note": "mine"}]}"#,
        );
        // As the web app writes it: no `recurring`, `accountId` or `deadline`.
        let remote = r#"{"startingBalance": 900, "accounts": [{"id": "a", "name": "Theirs", "type": "checking"}],
                "goals": [{"id": "g", "name": "Trip", "targetAmount": 10, "currentAmount": 1}],
                "budgets": [{"category": "dining", "amount": 70}, {"category": "travel", "amount": 9}],
                "transactions": [{"id": "t1", "type": "expense", "category": "dining", "amount": 6, "date": "2026-12-02", "note": "theirs"},
                    {"id": "t2", "type": "income", "category": "salary", "amount": 7.5, "date": "2026-12-03", "note": ""}]}"#;
        let (all, added) = merged(&local, read(remote));
        assert_eq!(added, 3);
        let notes: Vec<_> = all.transactions.iter().map(|t| (&*t.id, &*t.note)).collect();
        assert_eq!(notes, [("t2", ""), ("t1", "mine")]);
        assert_eq!(all.accounts[0].name, "Mine");
        assert_eq!(all.budgets.iter().map(|b| b.amount).collect::<Vec<_>>(), [50.0, 9.0]);
        assert_eq!((all.starting_balance, all.goals.len()), (100.0, 1));
        assert_eq!(merged(&all, read(remote)).1, 0, "a second sync adds nothing");
        // This device's starting balance is unset: it takes the other's.
        let fresh = Snapshot { starting_balance: 0.0, ..local };
        assert_eq!(merged(&fresh, read(remote)).0.starting_balance, 900.0);
    }

    #[test]
    fn recurring_entries_are_posted_once_a_month() {
        let entry = |id: &str, date: &str, note: &str, recurring| Transaction {
            id: id.into(),
            kind: "expense".into(),
            category: "housing".into(),
            amount: 900.0,
            date: date.into(),
            note: note.into(),
            recurring,
            account_id: None,
        };
        let mut all = vec![
            entry("rent", "2026-11-05", "Rent", Some(true)),
            entry("late", "2026-10-31", "Fee", Some(true)),
            entry("once", "2026-11-06", "Repair", None),
        ];
        let new = recurring(&all, "2027-02");
        assert_eq!(new.len(), 1, "February has no 31st");
        assert_eq!((&*new[0].id, &*new[0].date), ("rent@2027-02", "2027-02-05"));
        assert_eq!(new[0].recurring, None, "a copy makes no copies");
        all.extend(new);
        assert!(recurring(&all, "2027-02").is_empty());
        // Changing the copy does not bring the original's back.
        all.last_mut().unwrap().amount = 950.0;
        assert!(recurring(&all, "2027-02").is_empty());
        // Marked again in a later month: still one copy.
        all.push(entry("rent-2", "2026-12-05", "Rent", Some(true)));
        assert_eq!(recurring(&all, "2027-03").iter().filter(|t| t.note == "Rent").count(), 1);
        // In their own month the originals stand for themselves.
        assert!(recurring(&all[..1], "2026-11").is_empty());
    }

    #[test]
    fn activity_is_grouped_and_filtered() {
        let ledger = seed(NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
        let days = |kind, query| super::days(&ledger.transactions, "2026-12", kind, query);
        let all = days("", "");
        assert_eq!(all[0].date, "2026-12-22");
        assert_eq!(day_title(&all[0].date), "Tuesday, Dec 22");
        let subscriptions = all.iter().find(|d| d.date == "2026-12-20").unwrap();
        assert_eq!((subscriptions.entries.len(), subscriptions.net), (3, -30.97));
        assert_eq!(all.last().unwrap().net, 7400.0 - 2150.0 - 79.0);

        let count = |found: &[Day]| found.iter().map(|d| d.entries.len()).sum::<usize>();
        assert_eq!(count(&days("income", "")), 1);
        assert_eq!(count(&days("expense", "")), count(&all) - 1);
        // By note, and by category name whatever the note.
        assert_eq!(count(&days("", " NETFLIX ")), 1);
        assert_eq!(count(&days("", "groceries")), 3);
        assert_eq!(count(&days("income", "groceries")), 0);
    }

    #[test]
    fn the_curve_never_leaves_its_neighbours_range() {
        let values = [0.0, 0.0, 0.0, 8600.0, 8600.0, 7400.0];
        let points = monotone(&values, 16);
        assert_eq!(points.len(), 5 * 16 + 1);
        for (x, y) in points {
            let i = (x as usize).min(values.len() - 2);
            let (low, high) = (values[i].min(values[i + 1]), values[i].max(values[i + 1]));
            assert!(y >= low - 1e-6 && y <= high + 1e-6, "{y} at {x}");
        }
        assert_eq!(monotone(&[5.0], 16), [(0.0, 5.0)]);
    }

    #[test]
    fn stats_of_a_complete_demo_month() {
        let ledger = seed(NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let stats = month_stats(&ledger.transactions, &ledger.budgets, "2026-11", today);
        assert_eq!((stats.days_elapsed, stats.days_in_month), (30, 30));
        assert!((stats.projected - stats.expense).abs() < 1e-6, "a past month is all there");
        assert_eq!(stats.top_income, Some(("Salary", 7400.0)));
        assert_eq!((stats.spent_on("housing"), stats.spent_on("travel")), (2150.0, 0.0));
        assert_eq!(stats.budget_total, 4310.0);
        let now = month_stats(&ledger.transactions, &ledger.budgets, "2026-12", today);
        assert_eq!((now.days_elapsed, now.days_in_month), (22, 31));
        assert!((now.projected - now.expense / 22.0 * 31.0).abs() < 1e-6);
        assert_eq!(stats.income, 8600.0);
        assert!((stats.expense - 3372.22).abs() < 1e-6, "{}", stats.expense);
        assert_eq!(stats.by_category[0], ("housing", "Housing", 2150.0));
        // Nothing dated after today is in the current month.
        assert!(ledger.transactions.iter().all(|t| t.date.as_str() <= "2026-12-22"));
        let series = monthly_series(&ledger.transactions, "2026-12", 6);
        assert_eq!(series.len(), 6);
        assert_eq!(series[0].key, "2026-07");
        assert_eq!(series[0].income, 0.0);
    }

    #[test]
    fn an_account_shows_its_own_entries_and_those_of_none() {
        let mut ledger = seed("2026-12-22".parse().unwrap());
        ledger.accounts.push(Account {
            id: "cash".into(),
            name: "Wallet".into(),
            account_type: "cash".into(),
        });
        ledger.transactions.truncate(4);
        for (tx, account) in ledger.transactions.iter_mut().zip([Some("cash"), None, Some("gone")]) {
            tx.account_id = account.map(Into::into);
        }
        let ids: Vec<_> = ledger.transactions.iter().map(|t| t.id.clone()).collect();
        let shown = |account| {
            in_account(&ledger, account).iter().map(|t| t.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(shown("cash"), ids[..3]);
        assert_eq!(shown(MAIN), ids[1..]);
    }
}
