//! The Activity page (`src/components/activity/activity-page.tsx`): a month's
//! transactions by day, with search, filters, edit, delete and CSV import.

use std::rc::Rc;

use nsh_base::{MenuPresentation, menu, menu_item, theme};
use nsh_core::{
    element::{AdaptiveColor, ImageAsset},
    file_dialog::FileFilter,
    overlay::Align,
    picker::{FilePickRequest, PickedStatus},
    prelude::*,
};

use crate::{
    csv,
    db::Transaction,
    finance::{self, Cents, Day, Entry},
    store, toasts,
    ui::{
        self, Variant, btn, card, enter, icon, modal, modal_actions, modal_header, muted, segment,
        segments, text_field, token, tw,
    },
};

/// What the filter shows: the kind of transaction, none for all.
const FILTERS: [(&str, &str); 3] = [("", "All"), ("expense", "Expenses"), ("income", "Income")];

/// A larger file is no list of transactions.
const MAX_CSV_BYTES: u64 = 20 * 1024 * 1024;

/// How many rows the import dialog shows.
const PREVIEW: usize = 5;

/// What a CSV file held, until the user imports it.
#[derive(Clone)]
struct Found(Rc<Vec<Transaction>>);

impl PartialEq for Found {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

type Import = Signal<Option<Found>>;

pub fn activity() -> impl IntoElement {
    let query = signal(String::new());
    let kind = signal("");
    let deleting = signal(None::<Entry>);
    let import: Import = signal(None);
    let days = computed(move || {
        let month = store::month().get().0;
        store::ledger().with(|l| {
            query.with(|q| finance::days(&l.data.transactions, &month, kind.get(), q))
        })
    });
    view()
        .gap_5()
        .child(text("Activity").font_family(ui::SERIF.family).text_2xl())
        .child(enter(0.0, tools(query, kind, import)))
        .child(
            when(move || days.with(Vec::is_empty), move || {
                empty(move || query.with(|q| !q.is_empty()) || !kind.get().is_empty())
            })
            .otherwise(move || {
                enter(
                    60.0,
                    view()
                        .gap_6()
                        .child(each(days, |d| d.date.clone(), move |day, _| section(day, deleting))),
                )
            }),
        )
        .child(delete_dialog(deleting))
        .child(import_dialog(import))
}

/// Search, the filter and the import button.
fn tools(query: Signal<String>, kind: Signal<&'static str>, import: Import) -> impl IntoElement {
    view()
        .app_class(tw("flex-col gap-3 sm:flex-row sm:items-center"))
        .child(
            view()
                .min_w_0()
                .app_class(tw("sm:flex-1"))
                .child(
                    text_field()
                        .value(query)
                        .on_change(move |t: &str| query.set(t.to_owned()))
                        .placeholder("Search notes or categories")
                        .label("Search transactions")
                        .pl(px(36.0)),
                )
                .child(
                    view()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(12.0))
                        .justify_center()
                        .pointer_events(PointerEvents::None)
                        .child(icon(ui::SEARCH, 16.0, muted)),
                ),
        )
        .child(segments().child(FILTERS.map(|(id, label)| {
            segment(label, move || kind.get() == id, move || kind.set(id)).h(px(36.0)).px_3()
        })))
        .child(
            btn(Variant::Outline)
                .h(px(36.0))
                .px_3()
                .rounded(px(8.0))
                .on_press(move || pick_csv(import))
                .child(icon(ui::FILE_UP, 16.0, || theme().foreground))
                .child(text("Import CSV")),
        )
}

fn empty(filtered: impl Fn() -> bool + 'static) -> impl IntoElement {
    card()
        .items_center()
        .gap_3()
        .px_5()
        .py(px(64.0))
        .child(text("No activity this month").font_family(ui::SERIF.family).text_xl())
        .child(
            text(move || {
                if filtered() {
                    "Nothing matches those filters."
                } else {
                    "Start the month by logging a payment or a bit of income."
                }
            })
            .text_sm()
            .text_center()
            .text_color(muted)
            .max_w(px(384.0)),
        )
        .child(
            btn(Variant::Primary)
                .on_press(|| store::editor().set(store::Editor::Create))
                .child(icon(ui::PLUS, 16.0, || theme().primary_foreground))
                .child(text("Add transaction")),
        )
}

fn section(day: ReadSignal<Day>, deleting: Signal<Option<Entry>>) -> impl IntoElement {
    let net = move || day.with(|d| d.net);
    view()
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_baseline()
                .justify_between()
                .px_1()
                .child(
                    text(move || day.with(|d| finance::day_title(&d.date)))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted),
                )
                .child(
                    text(move || finance::money_signed(net(), Cents::Auto))
                        .text_xs()
                        .tabular_nums()
                        .text_color(move || if net() >= 0.0 { token("income") } else { muted() }),
                ),
        )
        .child(card().overflow_hidden().child(each(
            move || day.with(|d| d.entries.clone()),
            Entry::key,
            move |entry, index| row(entry.get_untracked(), index, deleting),
        )))
}

fn row(
    entry: Entry,
    index: ReadSignal<usize>,
    deleting: Signal<Option<Entry>>,
) -> impl IntoElement {
    let income = entry.amount > 0.0;
    let body = view()
        .flex_1()
        .min_w_0()
        .child(text(entry.title()).text_sm().font_weight(FontWeight::MEDIUM).truncate())
        .when(entry.recurring, |body| {
            body.child(icon(ui::REPEAT, 12.0, muted).label("Recurring monthly"))
        })
        .child(view().mt(px(2.0)).flex_row().child(badge(&entry.category, income)));
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_4()
        .py_3()
        .border_color(move || theme().border)
        .border_t(move || px(if index.get() == 0 { 0.0 } else { 1.0 }))
        .child(
            view()
                .size(px(40.0))
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(move || theme().secondary)
                .child(icon(ui::category_icon(&entry.category), 16.0, muted)),
        )
        .child(body)
        .child(
            text(finance::money_signed(entry.amount, Cents::Auto))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(move || if income { token("income") } else { theme().foreground }),
        )
        .child(actions(entry, deleting))
}

fn badge(category: &str, income: bool) -> impl IntoElement {
    let pill = view().rounded_full().px(px(10.0)).py(px(2.0));
    let label = text(finance::category_label(category)).text_xs().font_weight(FontWeight::MEDIUM);
    if income {
        pill.bg(|| token("income").opacity(0.15)).child(label.text_color(|| token("income")))
    } else {
        pill.ring(px(1.0)).ring_color(|| token("hairline")).child(label.text_color(muted))
    }
}

/// The row's "…" menu.
fn actions(entry: Entry, deleting: Signal<Option<Entry>>) -> impl IntoElement {
    let item = |mark: ImageAsset, label: &'static str, color: fn() -> AdaptiveColor| {
        menu_item()
            .flex_row()
            .items_center()
            .gap_2()
            .rounded(px(8.0))
            .px_2()
            .py_2()
            .child(icon(mark, 16.0, color))
            .child(text(label).text_sm().text_color(color))
    };
    let id = entry.id.clone();
    menu()
        .presentation(MenuPresentation::Popover)
        .align(Align::End)
        .offset(px(6.0))
        .margin(px(8.0))
        .popup_class(ui::POPUP)
        .popup_style(|s| s.min_w(px(160.0)))
        .popup_starting_class(ui::POPUP_AWAY)
        .popup_ending_class(ui::POPUP_AWAY)
        .trigger(
            view()
                .size(px(36.0))
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .hover(|s| s.bg(move || theme().accent))
                .label("Transaction actions")
                .child(icon(ui::ELLIPSIS, 16.0, || theme().foreground)),
        )
        .child(
            item(ui::PENCIL, "Edit", || theme().popover_foreground)
                .focus(|s| s.bg(move || theme().accent))
                .on_select(move || store::edit(&id)),
        )
        .child(
            item(ui::TRASH, "Delete", || theme().destructive)
                .destructive(true)
                .focus(|s| s.bg(move || theme().destructive.opacity(0.1)))
                .on_select(move || deleting.set(Some(entry.clone()))),
        )
}

fn delete_dialog(deleting: Signal<Option<Entry>>) -> impl IntoElement {
    let close = move || deleting.set(None);
    when(move || deleting.with(Option::is_some), move || {
        let entry = deleting.get_untracked();
        let what = entry.as_ref().map(|e| {
            format!("{} · {} will be removed.", e.title(), finance::money(e.amount.abs(), Cents::Auto))
        });
        let delete = move || {
            if let Some(entry) = &entry {
                toasts::saved(store::delete_transaction(&entry.id), "Transaction deleted");
            }
            close();
        };
        let title = "Delete this transaction?";
        let content = view()
            .gap_4()
            .child(modal_header(title, what.unwrap_or_default()))
            .child(modal_actions(
                close,
                btn(Variant::Primary).on_press(delete).child(text("Delete")),
            ));
        modal(title, 448.0, close, content)
    })
}

// ── CSV import ──────────────────────────────────────────────────────────────

fn pick_csv(import: Import) {
    let request = FilePickRequest::new(false, 1)
        .filter(FileFilter::new("CSV", ["csv"]))
        .max_size(MAX_CSV_BYTES);
    spawn(async move {
        let files = pick_files(request).await;
        let Some(file) = files.first() else {
            return;
        };
        if file.status != PickedStatus::Read {
            toasts::show("Failed to read CSV file");
            return;
        }
        let found = csv::parse(&String::from_utf8_lossy(&file.data));
        if found.is_empty() {
            toasts::show("No valid transactions found in CSV");
        } else {
            import.set(Some(Found(Rc::new(found))));
        }
    });
}

fn import_dialog(import: Import) -> impl IntoElement {
    let close = move || import.set(None);
    when(move || import.with(Option::is_some), move || {
        let found = import.get_untracked().map(|f| f.0).unwrap_or_default();
        let title = format!("Import {} transactions", found.len());
        let rows = found
            .iter()
            .take(PREVIEW)
            .map(|t| {
                let entry = Entry::new(t);
                view()
                    .flex_row()
                    .justify_between()
                    .gap_3()
                    .child(
                        text(format!("{} — {}", t.date, entry.title()))
                            .text_sm()
                            .truncate()
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(
                        text(finance::money_signed(entry.amount, Cents::Auto))
                            .text_sm()
                            .tabular_nums(),
                    )
            })
            .collect::<Vec<_>>();
        let add = move || {
            let count = found.len();
            toasts::saved(
                store::add_transactions(found.to_vec()),
                format!("Imported {count} transactions"),
            );
            close();
        };
        let content = view()
            .gap_4()
            .child(modal_header(title, format!("Preview of the first {PREVIEW} rows:")))
            .child(view().gap_1().child(rows))
            .child(modal_actions(
                close,
                btn(Variant::Primary).on_press(add).child(text("Import")),
            ));
        modal("Import transactions", 512.0, close, content)
    })
}
