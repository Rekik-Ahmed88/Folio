//! Transactions from a bank's CSV export, ported from
//! `src/lib/finance/csv.ts`. Unlike there, a comma inside quotes does not
//! start a new column.

use chrono::NaiveDate;

use crate::{db::Transaction, store::new_id};

fn category(name: &str) -> Option<&'static str> {
    Some(match name {
        "housing" | "rent" | "mortgage" => "housing",
        "groceries" | "grocery" | "food" => "groceries",
        "dining" | "restaurant" | "eating" => "dining",
        "transport" | "transportation" | "gas" | "car" => "transport",
        "utilities" | "utility" | "electric" | "water" | "internet" => "utilities",
        "health" | "medical" | "doctor" => "health",
        "entertainment" | "fun" | "movies" => "entertainment",
        "shopping" | "clothes" | "clothing" => "shopping",
        "subscriptions" | "subscription" => "subscriptions",
        "travel" | "vacation" => "travel",
        "salary" | "paycheck" => "salary",
        "freelance" => "freelance",
        "investments" | "investment" | "interest" => "investments",
        _ => return None,
    })
}

/// The cells of a line, trimmed and without their quotes.
fn cells(line: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let cell = cells.last_mut().expect("there is always a cell");
        match c {
            // Two quotes inside quotes are one quote.
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.trim().is_empty() => quoted = true,
            ',' if !quoted => cells.push(String::new()),
            c => cell.push(c),
        }
    }
    cells.iter().map(|cell| cell.trim().to_owned()).collect()
}

/// `2026-12-22`, `12/22/2026` (month first) or `22-12-2026` (day first).
fn date(raw: &str) -> Option<String> {
    let date = ["%Y-%m-%d", "%m/%d/%Y", "%d-%m-%Y"]
        .iter()
        .find_map(|format| NaiveDate::parse_from_str(raw, format).ok())
        .filter(|date| (1000..=9999).contains(&chrono::Datelike::year(date)))?;
    Some(date.format("%Y-%m-%d").to_string())
}

/// The number `raw` starts with, whatever currency follows it.
fn amount(raw: &str) -> Option<f64> {
    let raw: String = raw.chars().filter(|c| !matches!(c, '$' | ',')).collect();
    let raw = raw.trim();
    let end = raw.find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+')).unwrap_or(raw.len());
    raw[..end].parse().ok()
}

/// The rows of `text` that have a date and an amount: below zero for an
/// expense. None without a header naming both columns.
pub fn parse(text: &str) -> Vec<Transaction> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header: Vec<String> =
        cells(lines.next().unwrap_or_default()).iter().map(|h| h.to_lowercase()).collect();
    let column = |names: &[&str]| header.iter().position(|h| names.contains(&h.as_str()));
    let (Some(date_at), Some(amount_at)) = (column(&["date"]), column(&["amount"])) else {
        return Vec::new();
    };
    let note_at = column(&["description", "payee", "memo", "note"]);
    let category_at = column(&["category"]);
    lines
        .filter_map(|line| {
            let cells = cells(line);
            let cell = |at: Option<usize>| at.and_then(|at| cells.get(at)).map_or("", String::as_str);
            let amount = amount(cell(Some(amount_at)))?;
            let (kind, other) =
                if amount < 0.0 { ("expense", "other-expense") } else { ("income", "other-income") };
            Some(Transaction {
                id: new_id(),
                kind: kind.into(),
                category: category(&cell(category_at).to_lowercase()).unwrap_or(other).into(),
                amount: (amount * 100.0).round().abs() / 100.0,
                date: date(cell(Some(date_at)))?,
                note: cell(note_at).into(),
                recurring: None,
                account_id: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse;

    fn rows(text: &str) -> Vec<(String, String, String, f64, String)> {
        parse(text).into_iter().map(|t| (t.date, t.kind, t.category, t.amount, t.note)).collect()
    }

    fn row(date: &str, kind: &str, category: &str, amount: f64, note: &str) -> (String, String, String, f64, String) {
        (date.into(), kind.into(), category.into(), amount, note.into())
    }

    #[test]
    fn reads_dates_amounts_and_categories() {
        let text = "\u{feff}Date,Description,Amount,Category\r\n\
            2026-12-01,Pay,\"$7,400.00\",Paycheck\r\n\
            12/3/2026,\"Bakery, corner\",-4.505,food\r\n\
            \r\n\
            4-12-2026,\"The \"\"Inn\"\"\",-20 USD,\r\n";
        assert_eq!(
            rows(text),
            [
                row("2026-12-01", "income", "salary", 7400.0, "Pay"),
                row("2026-12-03", "expense", "groceries", 4.51, "Bakery, corner"),
                row("2026-12-04", "expense", "other-expense", 20.0, "The \"Inn\""),
            ]
        );
    }

    #[test]
    fn leaves_out_what_it_cannot_read() {
        let text = "date,amount\n2026-02-30,5\nsoon,5\n2026-02-03,five\n2026-02-03\n2026-02-03,5\n";
        assert_eq!(rows(text), [row("2026-02-03", "income", "other-income", 5.0, "")]);
        for unusable in ["", "date,amount", "day,amount\n2026-02-03,5", "date,sum\n2026-02-03,5"] {
            assert!(parse(unusable).is_empty(), "{unusable}");
        }
    }
}
