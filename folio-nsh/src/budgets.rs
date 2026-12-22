//! The Budgets page (`src/components/budgets/budgets-page.tsx`).

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::{
    finance::{self, Cents, MonthStats},
    store, toasts,
    ui::{self, Variant, btn, card, enter, icon, muted, text_field, token, tw},
};

/// The budget typed, in dollars and whole cents. Zero takes it away.
fn parse_budget(typed: &str) -> Option<f64> {
    let amount: f64 = typed.trim().replace(',', "").parse().ok()?;
    (amount.is_finite() && amount >= 0.0).then(|| (amount * 100.0).round() / 100.0)
}

pub fn budgets() -> impl IntoElement {
    let stats = computed(|| {
        let month = store::month().get().0;
        store::ledger().with(|l| {
            finance::month_stats(&l.data.transactions, &l.data.budgets, &month, finance::today())
        })
    });
    // The category whose budget is being changed.
    let editing = signal(None::<&'static str>);
    view()
        .gap_6()
        .child(text("Budgets").font_family(ui::SERIF.family).text_2xl())
        .child(enter(0.0, envelope(stats)))
        .child(enter(
            60.0,
            view()
                .gap_2()
                .child(finance::EXPENSE.map(|(id, label)| category(id, label, stats, editing))),
        ))
}

/// All categories together.
fn envelope(stats: Memo<MonthStats>) -> impl IntoElement {
    let used = move || stats.with(|s| finance::percent(s.expense, s.budget_total));
    card()
        .p_5()
        .child(text("Monthly envelope").text_sm().text_color(muted))
        .child(
            text(move || finance::money(stats.with(|s| s.expense), Cents::Auto))
                .test_id("envelope")
                .font_family(ui::SERIF.family)
                .tabular_nums()
                .mt_2()
                .app_class(tw("text-3xl tracking-tight leading-tight"))
                .child(
                    text(move || {
                        format!(" of {}", finance::money(stats.with(|s| s.budget_total), Cents::Never))
                    })
                    .text_color(muted),
                ),
        )
        .child(progress(used, move || used() > 100.0).mt_4())
        .child(
            text(move || {
                let left = stats.with(|s| s.budget_remaining);
                let amount = finance::money(left.abs(), Cents::Auto);
                if left >= 0.0 {
                    format!("{amount} left across categories.")
                } else {
                    format!("{amount} over the planned envelope.")
                }
            })
            .text_sm()
            .text_color(muted)
            .mt_3(),
        )
}

fn progress(percent: impl Fn() -> f64 + 'static, over: impl Fn() -> bool + 'static) -> View {
    ui::bar(
        move || percent().min(100.0),
        move || if over() { token("expense") } else { theme().primary },
    )
}

fn category(
    id: &'static str,
    label: &'static str,
    stats: Memo<MonthStats>,
    editing: Signal<Option<&'static str>>,
) -> impl IntoElement {
    let spent = move || stats.with(|s| s.spent_on(id));
    let planned = move || {
        store::ledger()
            .with(|l| l.data.budgets.iter().find(|b| b.category == id).map_or(0.0, |b| b.amount))
    };
    let over = move || planned() > 0.0 && spent() > planned();
    let used = move || match (planned(), spent()) {
        (planned, spent) if planned > 0.0 => finance::percent(spent, planned),
        (_, spent) if spent > 0.0 => 100.0,
        _ => 0.0,
    };
    let state = move || {
        let (planned, spent) = (planned(), spent());
        if planned == 0.0 {
            "No budget set".to_owned()
        } else if spent > planned {
            format!("{} over", finance::money(spent - planned, Cents::Auto))
        } else {
            format!("{} remaining", finance::money(planned - spent, Cents::Auto))
        }
    };
    let edit = move || {
        btn(Variant::Ghost)
            .h(px(36.0))
            .px_3()
            .rounded(px(8.0))
            .accessibility_label(format!("Edit {label} budget"))
            .on_press(move || editing.set(Some(id)))
            .child(text("Edit"))
    };
    card()
        .p_4()
        .flex_row()
        .items_start()
        .gap_3()
        .child(
            view()
                .mt(px(2.0))
                .size(px(40.0))
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(move || theme().secondary)
                .child(icon(ui::category_icon(id), 16.0, muted)),
        )
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(text(label).font_weight(FontWeight::MEDIUM))
                        .child(
                            text(move || finance::money(spent(), Cents::Auto))
                                .text_sm()
                                .tabular_nums()
                                .child(
                                    text(move || format!(" / {}", finance::money(planned(), Cents::Never)))
                                        .text_color(muted),
                                ),
                        ),
                )
                .child(progress(used, over).mt_3())
                .child(
                    // On a phone the form takes a line of its own.
                    view()
                        .mt_2()
                        .min_h(px(36.0))
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            text(state)
                                .test_id(&format!("budget-{id}"))
                                .text_xs()
                                .text_color(move || if over() { token("expense") } else { muted() }),
                        )
                        .child(
                            when(move || editing.get() == Some(id), move || {
                                form(id, label, untracked(planned), editing)
                            })
                            .otherwise(edit),
                        ),
                ),
        )
}

fn form(
    id: &'static str,
    label: &'static str,
    planned: f64,
    editing: Signal<Option<&'static str>>,
) -> impl IntoElement {
    let draft = signal(planned.to_string());
    let save = move || {
        let Some(amount) = parse_budget(&draft.get_untracked()) else {
            toasts::show("Enter a valid budget.");
            return;
        };
        toasts::saved(store::set_budget(id, amount), format!("{label} budget saved"));
        editing.set(None);
    };
    let small = |variant| btn(variant).h(px(36.0)).px_3().rounded(px(8.0));
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(
            text_field()
                .value(draft)
                .on_change(move |t: &str| draft.set(t.to_owned()))
                .on_submit(move |_: &str| save())
                .keyboard_type(KeyboardType::Decimal)
                .label(format!("{label} budget"))
                .auto_focus(true)
                .h(px(36.0))
                .w(px(96.0)),
        )
        .child(small(Variant::Primary).on_press(save).child(text("Save")))
        .child(small(Variant::Ghost).on_press(move || editing.set(None)).child(text("Cancel")))
}

#[cfg(test)]
mod tests {
    use super::parse_budget;

    #[test]
    fn budgets_are_whole_cents_and_may_be_zero() {
        assert_eq!(parse_budget(" 1,250.505 "), Some(1250.51));
        assert_eq!(parse_budget("0"), Some(0.0));
        for bad in ["", "abc", "-5", "NaN", "inf"] {
            assert_eq!(parse_budget(bad), None, "{bad}");
        }
    }
}
