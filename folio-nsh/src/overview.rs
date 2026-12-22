//! The Overview page (`src/components/overview`).

use nsh_base::{
    plot::{
        AxisPlacement, Curve, Scale, TickFormat, area, grid, line, plot,
        plot_axis,
    },
    theme,
};
use nsh_core::{
    element::{AnyElement, RowAccessor, Rows},
    prelude::*,
};

use crate::{
    finance::{self, Cents, Entry, MonthPoint, MonthStats},
    store,
    ui::{self, Variant, btn, card, card_header, enter, icon, muted, token, tw},
};

pub fn overview() -> impl IntoElement {
    let stats = computed(|| {
        let month = store::month().get().0;
        store::ledger()
            .with(|l| finance::month_stats(&l.data.transactions, &l.data.budgets, &month))
    });
    view()
        .gap_6()
        .child(enter(0.0, hero(stats)))
        .child(enter(
            60.0,
            view()
                .test_id("cash-flow-row")
                .app_class(tw("grid gap-4 lg:grid-cols-5"))
                .child(cash_flow().app_class(tw("lg:col-span-3")))
                .child(where_it_went(stats).app_class(tw("lg:col-span-2"))),
        ))
        .child(enter(120.0, recent()))
        .child(enter(180.0, goals()))
}

fn hero(stats: Memo<MonthStats>) -> impl IntoElement {
    let balance = computed(|| {
        store::ledger().with(|l| finance::balance(&l.data.transactions, l.data.starting_balance))
    });
    let pace = move || {
        stats.with(|s| {
            if s.income == 0.0 && s.expense == 0.0 {
                "Add a first entry to see this month take shape.".to_owned()
            } else if s.net >= 0.0 {
                format!("You are keeping {:.0}% of income this month.", s.savings_rate)
            } else {
                "Spending is ahead of income this month.".to_owned()
            }
        })
    };
    card()
        .rounded(px(28.0))
        .overflow_hidden()
        .app_class(tw("px-5 py-6 sm:px-8 sm:py-8"))
        .child(view().app_class(tw(
            "absolute -top-24 -left-16 size-72 rounded-full bg-hero-wash blur-2xl",
        )))
        .child(text("Balance").text_sm().text_color(muted))
        .child(
            text(move || finance::money(balance.get(), Cents::Always))
                .test_id("balance")
                .font_family(ui::SERIF.family)
                .tabular_nums()
                // The serif's digits are taller than a line height of 1, and the
                // text view clips; the margin gives back the extra height.
                .mt_1()
                .app_class(tw("text-4xl sm:text-5xl tracking-tight leading-tight")),
        )
        .child(
            text(move || {
                let net = stats.with(|s| s.net);
                format!("{} this month", finance::money_signed(net, Cents::Auto))
            })
            .test_id("net")
            .font_family(ui::SERIF.family)
            .tabular_nums()
            .mt_3()
            .text_color(move || token(if stats.with(|s| s.net >= 0.0) { "income" } else { "expense" }))
            .app_class(tw("text-xl sm:text-2xl")),
        )
        .child(text(pace).text_sm().text_color(muted).mt_2())
        .child(
            view()
                .mt_6()
                .pt_5()
                .border_t_1()
                .border_color(move || theme().border)
                .flex_row()
                .gap_3()
                .child(metric("Income", move || stats.with(|s| s.income), || token("income")))
                .child(metric("Spent", move || stats.with(|s| s.expense), || token("expense")))
                .child(metric(
                    "Budget left",
                    move || stats.with(|s| s.budget_remaining),
                    move || {
                        if stats.with(|s| s.budget_remaining >= 0.0) {
                            theme().foreground
                        } else {
                            token("expense")
                        }
                    },
                )),
        )
}

fn metric(
    label: &'static str,
    value: impl Fn() -> f64 + 'static,
    color: impl Fn() -> nsh_core::element::AdaptiveColor + 'static,
) -> impl IntoElement {
    view()
        .flex_1()
        .min_w_0()
        .child(text(label).text_xs().text_color(muted))
        .child(
            text(move || finance::money(value(), Cents::Never))
                .font_family(ui::SERIF.family)
                .tabular_nums()
                .truncate()
                .mt_1()
                .text_color(color)
                .app_class(tw("text-lg tracking-tight sm:text-xl")),
        )
}

// ── Cash flow ───────────────────────────────────────────────────────────────

/// A round top for the y axis: four equal steps that reach `max`.
fn nice_step(max: f64) -> f64 {
    let raw = (max / 4.0).max(1.0);
    let magnitude = 10_f64.powf(raw.log10().floor());
    [1.0, 1.5, 2.0, 2.5, 3.0, 5.0, 7.5, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|step| *step >= raw)
        .unwrap_or(raw)
}

fn short_amount(value: f64) -> String {
    if value >= 1000.0 {
        let thousands = value / 1000.0;
        if thousands.fract() == 0.0 { format!("{thousands:.0}k") } else { format!("{thousands:.1}k") }
    } else {
        format!("{value:.0}")
    }
}

fn cash_flow() -> View {
    let series = computed(|| {
        let month = store::month().get().0;
        store::ledger().with(|l| finance::monthly_series(&l.data.transactions, &month, 6))
    });
    let hovered = signal(None::<u32>);
    let step = computed(move || {
        series.with(|s| nice_step(s.iter().fold(0.0, |m: f64, p| m.max(p.income).max(p.expense))))
    });
    let ticks = move || Some((0..=4).map(|i| f64::from(i) * step.get()).collect::<Vec<_>>());
    // The months, which the pointer moves between.
    let months = move || Rows::from_columns(series.with(Vec::len), []);
    // The curves, drawn through many points as nsh's own overshoots.
    let curves = computed(move || {
        series.with(|s| {
            let curve = |f: fn(&MonthPoint) -> f64| {
                finance::monotone(&s.iter().map(f).collect::<Vec<_>>(), 16)
            };
            let (income, expense) = (curve(|p| p.income), curve(|p| p.expense));
            let y = |points: &[(f64, f64)]| points.iter().map(|p| p.1).collect::<Vec<_>>();
            Rows::from_columns(
                income.len(),
                [
                    ("x".into(), income.iter().map(|p| p.0).collect()),
                    ("income".into(), y(&income)),
                    ("expense".into(), y(&expense)),
                ],
            )
        })
    });
    let edge = |key: &'static str| {
        line()
            .data(move || Some(curves.get()))
            .x(RowAccessor::key("x"))
            .y(RowAccessor::key(key))
            .curve(Curve::Linear)
    };
    let wash = |key: &'static str| {
        area()
            .data(move || Some(curves.get()))
            .x(RowAccessor::key("x"))
            .y1(RowAccessor::key(key))
            .curve(Curve::Linear)
            .hover_dot_class("hidden")
    };
    let chart = plot()
        .data(months)
        .x_scale(Scale::Linear { domain: Some([0.0, 5.0]), reverse: false })
        .y_scale(move || {
            Some(Scale::Linear { domain: Some([0.0, step.get() * 4.0]), reverse: false })
        })
        .accessibility_label("Income and spending over the last six months")
        .cross_line_class("w-px bg-border")
        .dot_class("size-2 rounded-full bg-foreground")
        .on_hover_change(move |index: &Option<u32>| hovered.set(*index))
        .tooltip_content(tooltip(series, hovered))
        .flex_1()
        .ml(px(36.0))
        .mr(px(8.0))
        .mt(px(8.0))
        .mb(px(24.0))
        .child(grid().y(ticks).stroke_color(move || theme().border))
        .child(
            wash("expense")
                .background_class("bg-linear-to-b from-chart/18 to-chart/0"),
        )
        .child(
            edge("expense")
                .stroke_color(|| token("chart-muted"))
                .stroke_width(px(1.5)),
        )
        .child(
            wash("income")
                .background_class("bg-linear-to-b from-income/28 to-income/0"),
        )
        .child(
            edge("income")
                .stroke_color(|| token("income"))
                .stroke_width(px(1.75)),
        )
        .child(
            plot_axis()
                .placement(AxisPlacement::Left)
                .tick_values(ticks)
                .format(TickFormat::from_fn(|v, _| short_amount(v).into()))
                .label_class("pr-2 text-xs text-muted-foreground"),
        )
        .child(
            plot_axis()
                .placement(AxisPlacement::Bottom)
                .tick_values((0..6).map(f64::from).collect::<Vec<_>>())
                .format(move || {
                    let keys = series.with(|s| s.iter().map(|p| p.key.clone()).collect::<Vec<_>>());
                    Some(TickFormat::from_fn(move |_, i| {
                        keys.get(i).map_or("", |key| finance::month_short(key)).into()
                    }))
                })
                .label_class("pt-2 text-xs text-muted-foreground"),
        );
    card()
        .min_w_0()
        .p_5()
        .gap_4()
        .child(card_header("Cash flow", "Last six months"))
        .child(view().app_class(tw("h-56 sm:h-64")).child(chart))
}

fn tooltip(series: Memo<Vec<MonthPoint>>, hovered: Signal<Option<u32>>) -> impl IntoElement {
    let point = move || {
        let index = hovered.get()? as usize;
        series.with(|s| s.get(index).cloned())
    };
    view()
        .rounded(px(12.0))
        .bg(move || theme().popover)
        .px_3()
        .py_2()
        .ring(px(1.0))
        .ring_color(|| token("hairline"))
        .text_xs()
        .child(
            text(move || point().map_or("", |p| finance::month_short(&p.key)))
                .font_weight(FontWeight::MEDIUM)
                .mb_1(),
        )
        .child(
            text(move || format!("In {}", finance::money(point().map_or(0.0, |p| p.income), Cents::Never)))
                .tabular_nums()
                .text_color(|| token("income")),
        )
        .child(
            text(move || format!("Out {}", finance::money(point().map_or(0.0, |p| p.expense), Cents::Never)))
                .tabular_nums()
                .text_color(|| token("expense")),
        )
}

// ── Spending by category ────────────────────────────────────────────────────

fn where_it_went(stats: Memo<MonthStats>) -> View {
    let rows = move || stats.with(|s| s.by_category.iter().take(7).copied().collect::<Vec<_>>());
    let max = move || stats.with(|s| s.by_category.first().map_or(0.0, |c| c.2));
    card()
        .min_w_0()
        .p_5()
        .gap_4()
        .child(card_header("Where it went", "Spending this month"))
        .child(
            when(
                move || stats.with(|s| s.by_category.is_empty()),
                || {
                    text("No expenses recorded this month.")
                        .text_sm()
                        .text_center()
                        .text_color(muted)
                        .py_8()
                },
            )
            .otherwise(move || {
                view().gap_3().child(each(
                    rows,
                    |(id, _, _)| *id,
                    move |row, _| {
                        let (id, label, _) = row.get_untracked();
                        let amount = move || row.get().2;
                        view()
                            .gap(px(6.0))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(icon(ui::category_icon(id), 14.0, muted))
                                    .child(text(label).text_sm().truncate().flex_1())
                                    .child(
                                        text(move || finance::money(amount(), Cents::Auto))
                                            .text_sm()
                                            .tabular_nums(),
                                    ),
                            )
                            .child(ui::bar(
                                move || finance::percent(amount(), max()).max(3.0),
                                0.8,
                            ))
                    },
                ))
            }),
        )
}

// ── Recent activity ─────────────────────────────────────────────────────────

fn recent() -> impl IntoElement {
    let entries = computed(|| {
        let month = store::month().get().0;
        store::ledger().with(|l| {
            l.data
                .transactions
                .iter()
                .filter(|t| t.date.starts_with(&month))
                .take(6)
                .map(Entry::new)
                .collect::<Vec<_>>()
        })
    });
    card()
        .pb_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px_5()
                .pt_5()
                .pb_4()
                .child(card_header("Recent activity", "This month"))
                .child(
                    btn(Variant::Ghost)
                        .h(px(36.0))
                        .px_3()
                        .on_press(|| store::page().set(store::Page(1)))
                        .child(text("See all"))
                        .child(icon(ui::ARROW_UP_RIGHT, 16.0, || theme().foreground)),
                ),
        )
        .child(
            when(move || entries.with(Vec::is_empty), empty_month).otherwise(move || {
                view().child(each(entries, Entry::key, entry_row))
            }),
        )
}

fn empty_month() -> impl IntoElement {
    view()
        .items_center()
        .gap_3()
        .px_5()
        .py_10()
        .child(text("Nothing posted this month yet.").text_sm().text_color(muted))
        .child(
            btn(Variant::Primary)
                .h(px(36.0))
                .on_press(|| store::editor().set(store::Editor::Create))
                .child(text("Add transaction")),
        )
}

fn entry_row(entry: ReadSignal<Entry>, index: ReadSignal<usize>) -> impl IntoElement {
    let entry = entry.get_untracked();
    let (label, title) = (finance::category_label(&entry.category), entry.title());
    let Entry { category, amount, .. } = entry;
    view()
        .flex_row()
        .items_center()
        .gap_3()
        .px_5()
        .py_3()
        .border_color(move || theme().border)
        .border_t(move || px(if index.get() == 0 { 0.0 } else { 1.0 }))
        .child(
            view()
                .size(px(36.0))
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(move || theme().secondary)
                .child(icon(ui::category_icon(&category), 16.0, muted)),
        )
        .child(
            view()
                .flex_1()
                .min_w_0()
                .child(text(title).text_sm().font_weight(FontWeight::MEDIUM).truncate())
                .child(text(label).text_xs().text_color(muted)),
        )
        .child(
            text(finance::money_signed(amount, Cents::Auto))
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(move || if amount > 0.0 { token("income") } else { theme().foreground }),
        )
}

// ── Goals (read-only in the prototype) ──────────────────────────────────────

fn goals() -> impl IntoElement {
    let list = || -> Vec<AnyElement> {
        store::ledger().with(|l| {
            l.data
                .goals
                .iter()
                .map(|goal| {
                    let (current, target) = (goal.current_amount, goal.target_amount);
                    view()
                        .gap(px(6.0))
                        .p_3()
                        .child(
                            view()
                                .flex_row()
                                .justify_between()
                                .child(text(goal.name.clone()).text_sm().font_weight(FontWeight::MEDIUM))
                                .child(
                                    text(format!(
                                        "{} / {}",
                                        finance::money(current, Cents::Auto),
                                        finance::money(target, Cents::Auto)
                                    ))
                                    .text_sm()
                                    .tabular_nums(),
                                ),
                        )
                        .child(ui::bar(move || finance::percent(current, target).min(100.0), 1.0))
                        .child(goal.deadline.as_ref().map(|deadline| {
                            text(format!("Due {deadline}")).text_xs().text_color(muted)
                        }))
                        .into_element()
                })
                .collect()
        })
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
                .child(text("Savings Goals").text_sm().font_weight(FontWeight::MEDIUM)),
        )
        .child(view().gap_3().child(dynamic(list)))
}
