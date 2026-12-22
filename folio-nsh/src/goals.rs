//! The savings goals on the Overview, and the dialog that adds, changes and
//! deletes them (`src/components/overview/goal-dialog.tsx`).

use std::rc::Rc;

use chrono::NaiveDate;
use nsh_base::{button, theme};
use nsh_core::{element::AnyElement, prelude::*};

use crate::{
    budgets::parse_budget,
    date_field::date_field,
    db::Goal,
    finance::{self, Cents},
    store::{self, GoalEditor},
    toasts,
    transaction_dialog::parse_amount,
    ui::{
        self, Variant, btn, card, destructive, field, icon, icon_btn, modal, modal_header, muted,
        text_field,
    },
};

pub fn goals() -> impl IntoElement {
    let list = || -> Vec<AnyElement> {
        store::ledger().with(|l| l.data.goals.iter().map(|g| row(g).into_element()).collect())
    };
    card()
        .p_5()
        .gap_4()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icon(ui::TARGET, 16.0, || theme().foreground))
                .child(text("Savings Goals").text_sm().font_weight(FontWeight::MEDIUM).flex_1())
                .child(
                    btn(Variant::Ghost)
                        .h(px(36.0))
                        .px_3()
                        .rounded(px(8.0))
                        .on_press(|| store::goal_editor().set(GoalEditor::Create))
                        .child(text("Add goal")),
                ),
        )
        .child(
            when(|| store::ledger().with(|l| l.data.goals.is_empty()), || {
                text("No goals yet. Add one to start tracking.").text_sm().text_color(muted)
            })
            .otherwise(move || view().gap_3().child(dynamic(list))),
        )
}

fn row(goal: &Goal) -> impl IntoElement + use<> {
    let (current, target) = (goal.current_amount, goal.target_amount);
    let edited = Rc::new(goal.clone());
    let amounts =
        format!("{} / {}", finance::money(current, Cents::Auto), finance::money(target, Cents::Auto));
    button()
        .gap(px(6.0))
        .p_3()
        .rounded(px(12.0))
        .hover(|s| s.bg(move || theme().accent.opacity(0.6)))
        .accessibility_label(format!("{}, {amounts}", goal.name))
        .on_press(move || store::goal_editor().set(GoalEditor::Edit(edited.clone())))
        .child(
            view()
                .flex_row()
                .justify_between()
                .gap_3()
                .child(
                    text(goal.name.clone())
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .truncate()
                        .flex_1()
                        .min_w_0(),
                )
                .child(text(amounts).text_sm().tabular_nums()),
        )
        .child(ui::bar(
            move || finance::percent(current, target).clamp(0.0, 100.0),
            || theme().primary,
        ))
        .child(goal.deadline.as_ref().map(|deadline| {
            text(format!("Due {deadline}")).text_xs().text_color(muted)
        }))
}

pub fn goal_dialog() -> impl IntoElement {
    when(|| store::goal_editor().with(|e| !matches!(e, GoalEditor::Closed)), || {
        let editing = match store::goal_editor().get_untracked() {
            GoalEditor::Edit(goal) => Some(goal),
            _ => None,
        };
        let title = if editing.is_some() { "Edit goal" } else { "Add goal" };
        modal(title, 448.0, close, form(title, editing))
    })
}

fn close() {
    store::goal_editor().set(GoalEditor::Closed);
}

fn form(title: &'static str, editing: Option<Rc<Goal>>) -> View {
    let goal = editing.as_deref();
    let name = signal(goal.map(|g| g.name.clone()).unwrap_or_default());
    let target = signal(goal.map(|g| g.target_amount.to_string()).unwrap_or_default());
    let current = signal(goal.map(|g| g.current_amount.to_string()).unwrap_or_default());
    let deadline =
        signal(goal.and_then(|g| g.deadline.as_ref()?.parse::<NaiveDate>().ok()));
    let description = goal.map_or("Set a savings target to track progress.".to_owned(), |g| {
        format!("Edit \"{}\"", g.name)
    });
    let id = stored(goal.map(|g| g.id.clone()));
    let update = goal.is_some();

    let submit = move || {
        let name = name.get_untracked().trim().to_owned();
        let target = parse_amount(&target.get_untracked());
        let (false, Some(target_amount)) = (name.is_empty(), target) else {
            toasts::show("Enter a valid goal name and target amount");
            return;
        };
        let current = current.get_untracked();
        let current = if current.trim().is_empty() { Some(0.0) } else { parse_budget(&current) };
        let Some(current_amount) = current else {
            toasts::show("Enter what you have saved so far, or leave it empty");
            return;
        };
        let goal = Goal {
            id: id.with(|id| id.clone()).unwrap_or_else(store::new_id),
            name,
            target_amount,
            current_amount,
            deadline: deadline.get_untracked().map(|day| day.format("%Y-%m-%d").to_string()),
        };
        toasts::saved(store::save_goal(goal), if update { "Goal updated" } else { "Goal created" });
        close();
    };
    let delete = move || {
        if let Some(id) = id.with(|id| id.clone()) {
            toasts::saved(store::delete_goal(&id), "Goal deleted");
        }
        close();
    };
    let amount = move |label: &'static str, value: Signal<String>, hint: &'static str| {
        let input = text_field()
            .value(value)
            .on_change(move |t: &str| value.set(t.to_owned()))
            .on_submit(move |_: &str| submit())
            .keyboard_type(KeyboardType::Decimal)
            .placeholder(hint)
            .label(label)
            .tabular_nums();
        field(label, input).flex_1().min_w_0()
    };

    view()
        .gap_4()
        .child(modal_header(title, description))
        .child(field(
            "Name",
            text_field()
                .value(name)
                .on_change(move |t: &str| name.set(t.to_owned()))
                .on_submit(move |_: &str| submit())
                .placeholder("Emergency fund")
                .label("Name"),
        ))
        .child(
            view()
                .flex_row()
                .gap_3()
                .child(amount("Target", target, "10000"))
                .child(amount("Current", current, "0")),
        )
        .child(field(
            "Deadline (optional)",
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(view().flex_1().min_w_0().child(date_field(
                    "Deadline",
                    move || deadline.get(),
                    move |day| deadline.set(Some(day)),
                )))
                .child(when(move || deadline.with(Option::is_some), move || {
                    icon_btn(ui::X, "Clear deadline").on_press(move || deadline.set(None))
                })),
        ))
        .child(
            view()
                .flex_row()
                .justify_end()
                .gap_2()
                .child(update.then(|| destructive("Delete").on_press(delete)))
                .child(btn(Variant::Ghost).on_press(close).child(text("Cancel")))
                .child(
                    btn(Variant::Primary)
                        .on_press(submit)
                        .child(text(if update { "Save" } else { "Create" })),
                ),
        )
}
