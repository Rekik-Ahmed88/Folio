//! The accounts dialog (`src/components/layout/account-dialog.tsx`): picks the
//! account shown, and adds, changes and deletes accounts.

use nsh_base::{ButtonElement, button, theme};
use nsh_core::prelude::*;

use crate::{
    db::Account,
    store::{self, Sheet},
    toasts,
    ui::{
        self, Variant, btn, dropdown, field, icon, modal, modal_actions, modal_header, muted,
        text_field, token,
    },
};

const TYPES: [(&str, &str); 4] =
    [("checking", "Checking"), ("savings", "Savings"), ("credit", "Credit"), ("cash", "Cash")];

/// An account as a row of the list shows it.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Row {
    id: String,
    name: String,
    kind: String,
}

impl Row {
    fn new(account: &Account) -> Self {
        Row {
            id: account.id.clone(),
            name: account.name.clone(),
            kind: account.account_type.clone(),
        }
    }
}

#[derive(Clone, Copy)]
struct Form {
    /// The account being changed, none for a new one.
    editing: Signal<Option<Row>>,
    name: Signal<String>,
    kind: Signal<SharedString>,
    /// The account to delete once the user confirms, and how many
    /// transactions it has.
    deleting: Signal<Option<(Row, usize)>>,
}

impl Form {
    fn new() -> Self {
        Form {
            editing: signal(None),
            name: signal(String::new()),
            kind: signal(TYPES[0].0.into()),
            deleting: signal(None),
        }
    }

    fn reset(self) {
        self.editing.set(None);
        self.name.set(String::new());
        self.kind.set(TYPES[0].0.into());
    }

    fn edit(self, row: Row) {
        self.name.set(row.name.clone());
        self.kind.set(row.kind.clone().into());
        self.editing.set(Some(row));
    }

    fn submit(self) {
        let name = self.name.get_untracked().trim().to_owned();
        if name.is_empty() {
            toasts::show("Enter an account name");
            return;
        }
        let editing = self.editing.get_untracked();
        let done = if editing.is_some() { "Account updated" } else { "Account created" };
        let account = Account {
            id: editing.map_or_else(store::new_id, |row| row.id),
            name,
            account_type: self.kind.get_untracked().to_string(),
        };
        toasts::saved(store::save_account(account), done);
        self.reset();
    }

    /// Deletes an account, after a question when it has transactions: a new
    /// account of the same name would not get them back.
    fn ask_to_delete(self, row: Row) {
        let count = store::ledger().with_untracked(|l| {
            l.data.transactions.iter().filter(|t| t.account_id.as_ref() == Some(&row.id)).count()
        });
        if count == 0 {
            self.delete(&row);
        } else {
            self.deleting.set(Some((row, count)));
        }
    }

    fn delete(self, row: &Row) {
        toasts::saved(store::delete_account(&row.id), "Account deleted");
        if self.editing.with_untracked(|e| e.as_ref().is_some_and(|e| e.id == row.id)) {
            self.reset();
        }
    }
}

pub fn accounts_dialog() -> impl IntoElement {
    when(|| store::sheet().get() == Sheet::Accounts, || {
        let form = Form::new();
        let content = view().child(
            when(move || form.deleting.with(Option::is_some), move || question(form))
                .otherwise(move || editor(form)),
        );
        modal("Accounts", 448.0, close, content)
    })
}

fn close() {
    store::sheet().set(Sheet::Closed);
}

fn question(form: Form) -> impl IntoElement {
    let back = move || form.deleting.set(None);
    let (row, count) = form.deleting.get_untracked().expect("asked about an account");
    let entries = if count == 1 { "Its transaction stays" } else { "Its transactions stay" };
    let title = format!("Delete {}?", row.name);
    let delete = btn(Variant::Primary)
        .on_press(move || {
            form.delete(&row);
            back();
        })
        .child(text("Delete"));
    view()
        .gap_4()
        .child(modal_header(
            title,
            format!("{entries} in the ledger and will show in every account ({count})."),
        ))
        .child(modal_actions(back, delete))
}

fn editor(form: Form) -> impl IntoElement {
    let Form { editing, name, kind, .. } = form;
    let changing = move || editing.with(Option::is_some);
    let several = || store::ledger().with(|l| l.data.accounts.len() > 1);
    let header = when(changing, move || {
        let name = move || editing.with(|e| e.as_ref().map_or(String::new(), |e| e.name.clone()));
        dynamic(move || modal_header("Edit account", format!("Edit \"{}\"", name())))
    })
    .otherwise(|| modal_header("Add account", "Add a new account to track."));
    let delete = when(move || changing() && several(), move || {
        destructive("Delete")
            .h(px(44.0))
            .px_4()
            .rounded(px(12.0))
            .accessibility_label("Delete this account")
            .on_press(move || {
                if let Some(row) = editing.get_untracked() {
                    form.ask_to_delete(row);
                }
            })
    });
    let rows =
        computed(|| store::ledger().with(|l| l.data.accounts.iter().map(Row::new).collect::<Vec<_>>()));
    view()
        .gap_4()
        .child(header)
        .child(field(
            "Name",
            text_field()
                .value(name)
                .on_change(move |t: &str| name.set(t.to_owned()))
                .on_submit(move |_: &str| form.submit())
                .placeholder("Main")
                .label("Name"),
        ))
        .child(field(
            "Type",
            dropdown("Type", kind, || {
                TYPES.map(|(id, label)| (id.into(), label.into())).to_vec()
            }),
        ))
        .child(
            view()
                .flex_row()
                .justify_end()
                .gap_2()
                .child(delete)
                .child(btn(Variant::Ghost).on_press(close).child(text("Cancel")))
                .child(
                    btn(Variant::Primary)
                        .on_press(move || form.submit())
                        .child(text(move || if changing() { "Save" } else { "Create" })),
                ),
        )
        .child(view().mt_2().gap_1().child(each(rows, Row::clone, move |row, _| {
            account_row(row.get_untracked(), form, several)
        })))
}

fn account_row(row: Row, form: Form, several: fn() -> bool) -> impl IntoElement {
    let id = row.id.clone();
    let on = computed(move || store::ledger().with(|l| l.account() == id));
    let (picked, edited, deleted) = (row.id.clone(), row.clone(), row.clone());
    let name = row.name.clone();
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .p_2()
        .child(
            button()
                .flex_1()
                .min_w_0()
                .min_h(px(36.0))
                .flex_row()
                .items_center()
                .gap_2()
                .px_1()
                .rounded(px(8.0))
                .selected(on)
                .accessibility_label(format!("{} ({})", row.name, row.kind))
                .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
                .on_press(move || store::select_account(&picked))
                .child(icon(ui::CHECK, 14.0, move || {
                    if on.get() { token("income") } else { muted().opacity(0.0) }
                }))
                .child(
                    text(format!("{} ({})", row.name, row.kind)).text_sm().truncate().flex_1().min_w_0(),
                ),
        )
        .child(
            small(btn(Variant::Ghost))
                .accessibility_label(format!("Edit {name}"))
                .on_press(move || form.edit(edited.clone()))
                .child(text("Edit")),
        )
        .child(when(several, move || {
            let deleted = deleted.clone();
            small(destructive("Delete"))
                .accessibility_label(format!("Delete {name}"))
                .on_press(move || form.ask_to_delete(deleted.clone()))
        }))
}

fn small(button: ButtonElement) -> ButtonElement {
    button.h(px(36.0)).px_3().rounded(px(8.0))
}

fn destructive(label: &'static str) -> ButtonElement {
    btn(Variant::Ghost).child(text(label).text_color(move || theme().destructive))
}
