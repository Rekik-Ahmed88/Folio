//! The dialog that adds or edits a transaction (`src/components/finance/transaction-dialog.tsx`).

use chrono::NaiveDate;
use nsh_base::{
    CalendarEntry, CalendarItemKind, DateTime, PickedDate, checkbox, date_picker, theme,
};
use nsh_core::prelude::*;

use crate::{
    db::Transaction,
    finance,
    store::{self, Editor},
    toasts,
    ui::{
        self, POPUP_AWAY, Variant, btn, dropdown, field, icon, modal, modal_actions, modal_header,
        muted, segment, segments, text_field, trigger,
    },
};

/// The amount typed, in dollars and whole cents: `None` unless above zero.
pub fn parse_amount(typed: &str) -> Option<f64> {
    let amount: f64 = typed.trim().replace(',', "").parse().ok()?;
    let cents = (amount * 100.0).round() / 100.0;
    (cents.is_finite() && cents > 0.0).then_some(cents)
}

pub fn transaction_dialog() -> impl IntoElement {
    when(|| store::editor().with(|e| !matches!(e, Editor::Closed)), || {
        let editing = match store::editor().get_untracked() {
            Editor::Edit(tx) => Some(tx),
            _ => None,
        };
        let title = if editing.is_some() { "Edit transaction" } else { "Add transaction" };
        modal(title, 448.0, close, form(title, editing.as_deref()))
    })
}

fn close() {
    store::editor().set(Editor::Closed);
}

fn form(title: &'static str, editing: Option<&Transaction>) -> View {
    let kind = signal(match editing {
        Some(tx) if tx.kind == "income" => "income",
        _ => "expense",
    });
    let amount = signal(editing.map(|tx| tx.amount.to_string()).unwrap_or_default());
    let category = signal(SharedString::from(
        editing.map_or("groceries".to_owned(), |tx| tx.category.clone()),
    ));
    let date = signal(
        editing.and_then(|tx| tx.date.parse::<NaiveDate>().ok()).unwrap_or_else(finance::today),
    );
    let note = signal(editing.map(|tx| tx.note.clone()).unwrap_or_default());
    let account = signal(SharedString::from(
        store::ledger().with_untracked(|l| {
            // The account shown, for a new entry and for one of no account.
            let own = editing.and_then(|tx| tx.account_id.as_deref());
            let own = own.filter(|id| l.data.accounts.iter().any(|a| a.id == *id));
            own.unwrap_or(l.account()).to_owned()
        }),
    ));
    let recurring = signal(editing.is_some_and(|tx| tx.recurring == Some(true)));
    let id = stored(editing.map(|tx| tx.id.clone()));

    let set_kind = move |next: &'static str| {
        kind.set(next);
        let options = finance::categories_for(next);
        if !options.iter().any(|(id, _)| *id == &*category.get_untracked()) {
            category.set(options[0].0.into());
        }
    };
    let submit = move || {
        let Some(amount) = parse_amount(&amount.get_untracked()) else {
            toasts::show("Enter an amount greater than zero.");
            return;
        };
        let id = id.with(|id| id.clone());
        let update = id.is_some();
        let tx = Transaction {
            id: id.unwrap_or_else(store::new_id),
            kind: kind.get_untracked().into(),
            category: category.get_untracked().to_string(),
            amount,
            date: date.get_untracked().format("%Y-%m-%d").to_string(),
            note: note.get_untracked().trim().to_owned(),
            recurring: recurring.get_untracked().then_some(true),
            account_id: Some(account.get_untracked().to_string()),
        };
        if update {
            toasts::saved(store::update_transaction(tx), "Transaction updated");
        } else {
            toasts::saved(store::add_transactions(vec![tx]), "Transaction added");
        }
        close();
    };

    view()
        .gap_4()
        .child(modal_header(
            title,
            if editing.is_some() {
                "Adjust the details of this entry."
            } else {
                "Log income or an expense. Amounts stay on this device."
            },
        ))
        .child(segments().child([("expense", "Expense"), ("income", "Income")].map(|(k, label)| {
            segment(label, move || kind.get() == k, move || set_kind(k)).flex_1().h(px(40.0))
        })))
        .child(field(
            "Amount",
            view()
                .child(
                    text_field()
                        .value(amount)
                        .on_change(move |t: &str| amount.set(t.to_owned()))
                        .on_submit(move |_: &str| submit())
                        .keyboard_type(KeyboardType::Decimal)
                        .placeholder("0.00")
                        .label("Amount")
                        .auto_focus(true)
                        .tabular_nums()
                        .pl(px(28.0)),
                )
                .child(
                    view()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(12.0))
                        .justify_center()
                        .child(text("$").text_sm().text_color(muted)),
                ),
        ))
        .child(
            view()
                .flex_row()
                .gap_3()
                .child(
                    field(
                        "Category",
                        dropdown("Category", category, move || {
                            finance::categories_for(kind.get())
                                .iter()
                                .map(|(id, label)| ((*id).into(), (*label).into()))
                                .collect()
                        }),
                    )
                    .flex_1()
                    .min_w_0(),
                )
                .child(field("Date", date_field(date)).flex_1().min_w_0()),
        )
        .child(field(
            "Note",
            text_field()
                .value(note)
                .on_change(move |t: &str| note.set(t.to_owned()))
                .on_submit(move |_: &str| submit())
                .placeholder("Optional")
                .label("Note"),
        ))
        .child(field(
            "Account",
            dropdown("Account", account, || {
                store::ledger().with(|l| {
                    l.data
                        .accounts
                        .iter()
                        .map(|a| (a.id.clone().into(), a.name.clone().into()))
                        .collect()
                })
            }),
        ))
        .child(
            checkbox()
                .checked(recurring)
                .on_change(move |on: &bool| recurring.set(*on))
                .flex_row()
                .items_center()
                .gap_2()
                .indicator_class(
                    "size-4 items-center justify-center rounded-[4px] border border-muted-foreground/60 \
                     checked:bg-primary checked:border-primary",
                )
                .indicator(when(recurring, || {
                    icon(ui::CHECK, 12.0, || theme().primary_foreground)
                }))
                .child(text("Recurring monthly").text_sm()),
        )
        .child(modal_actions(
            close,
            btn(Variant::Primary)
                .test_id("transaction-submit")
                .on_press(submit)
                .child(text(if editing.is_some() { "Save" } else { "Add" })),
        ))
}

fn date_field(date: Signal<NaiveDate>) -> impl IntoElement {
    date_picker()
        .value(move || DateTime::Single(date.get().and_hms_opt(0, 0, 0)))
        .on_change(move |picked: &PickedDate| {
            if let Some(next) = picked.value.start() {
                date.set(next.date());
            }
        })
        .accessibility_label("Date")
        .offset(px(4.0))
        .popup_class("rounded-md bg-popover p-3 text-popover-foreground ring-1 ring-hairline shadow-lg transition duration-150")
        .popup_starting_class(POPUP_AWAY)
        .popup_ending_class(POPUP_AWAY)
        .backdrop_class("bg-black/50")
        .header_class("flex-row items-center justify-between pb-2")
        .row_class("flex-row justify-between")
        .item_class(
            "h-9 min-w-9 items-center justify-center rounded-sm text-sm hover:bg-accent \
             focus-visible:ring-2 focus-visible:ring-ring selected:bg-primary \
             selected:text-primary-foreground data-outside:text-muted-foreground",
        )
        .render_item(|entry: &CalendarEntry| calendar_label(entry))
        .trigger(trigger(
            move || date.get().format("%b %-d, %Y").to_string(),
            ui::CALENDAR,
        ))
}

/// What the calendar writes on an item. nsh's own labels are bare numbers,
/// for the weekdays and the month too.
fn calendar_text(kind: CalendarItemKind, value: i32) -> String {
    let index = usize::try_from(value).unwrap_or_default();
    let name = match kind {
        CalendarItemKind::Weekday => ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].get(index),
        CalendarItemKind::MonthToggle | CalendarItemKind::Month => [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ]
        .get(index.wrapping_sub(1)),
        CalendarItemKind::Previous => Some(&"‹"),
        CalendarItemKind::Next => Some(&"›"),
        _ => None,
    };
    name.map_or_else(|| value.to_string(), |name| (*name).to_owned())
}

fn calendar_label(entry: &CalendarEntry) -> impl IntoElement + use<> {
    let label = text(calendar_text(entry.kind, entry.value));
    match entry.kind {
        CalendarItemKind::Weekday => label.text_xs().text_color(muted),
        CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle => {
            label.font_weight(FontWeight::MEDIUM)
        }
        _ => label,
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarItemKind, calendar_text, parse_amount};

    #[test]
    fn the_calendar_names_months_and_weekdays() {
        assert_eq!(calendar_text(CalendarItemKind::MonthToggle, 12), "Dec");
        assert_eq!(calendar_text(CalendarItemKind::Month, 1), "Jan");
        assert_eq!(calendar_text(CalendarItemKind::Weekday, 0), "Su");
        assert_eq!(calendar_text(CalendarItemKind::Day, 22), "22");
        assert_eq!(calendar_text(CalendarItemKind::YearToggle, 2026), "2026");
    }

    #[test]
    fn amounts_are_positive_whole_cents() {
        assert_eq!(parse_amount("42.50"), Some(42.5));
        assert_eq!(parse_amount(" 1,234.567 "), Some(1234.57));
        for bad in ["", "abc", "0", "-5", "0.001", "NaN", "inf"] {
            assert_eq!(parse_amount(bad), None, "{bad}");
        }
    }
}
