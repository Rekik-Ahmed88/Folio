//! The Insights page (`src/components/insights/insights-page.tsx`).

use nsh_base::{
    plot::{BandScale, BarCornerRadii, Scale, bar},
    theme,
};
use nsh_core::{
    element::{AdaptiveColor, RowAccessor},
    prelude::*,
};

use crate::{
    chart::{Months, Spread, Tone},
    finance::{self, Cents, MonthPoint, MonthStats},
    store,
    ui::{self, card, card_header, enter, muted, token, tw},
};

/// The month shown and the one before.
#[derive(Clone, PartialEq)]
struct Pair {
    now: MonthStats,
    before: MonthStats,
}

pub fn insights() -> impl IntoElement {
    let pair = computed(|| {
        let month = store::month().get().0;
        let stats = |month: &str| {
            store::ledger().with(|l| {
                finance::month_stats(&l.data.transactions, &l.data.budgets, month, finance::today())
            })
        };
        Pair { now: stats(&month), before: stats(&finance::shift_month(&month, -1)) }
    });
    let now = move |read: fn(&MonthStats) -> f64| pair.with(|p| read(&p.now));
    // Income and spending move the other way round: more of one is good.
    let income = move || pair.with(|p| p.now.income - p.before.income);
    let spending = move || pair.with(|p| p.now.expense - p.before.expense);
    let over =
        move || pair.with(|p| p.now.budget_total > 0.0 && p.now.projected > p.now.budget_total);

    view()
        .gap_6()
        .child(text("Insights").font_family(ui::SERIF.family).text_2xl())
        .child(enter(
            0.0,
            view()
                .app_class(tw("grid gap-3 sm:grid-cols-3"))
                .child(stat(
                    "Savings rate",
                    move || {
                        if now(|s| s.income) == 0.0 {
                            "—".to_owned()
                        } else {
                            percent(now(|s| s.savings_rate))
                        }
                    },
                    move || {
                        if now(|s| s.income) == 0.0 {
                            "Needs income this month".to_owned()
                        } else if now(|s| s.savings_rate) >= 20.0 {
                            "Above a healthy 20% line".to_owned()
                        } else {
                            "Under the 20% rule of thumb".to_owned()
                        }
                    },
                    || theme().foreground,
                ))
                .child(stat(
                    "Daily spend",
                    move || finance::money(now(|s| s.daily), Cents::Never),
                    move || {
                        pair.with(|p| {
                            format!("{} of {} days elapsed", p.now.days_elapsed, p.now.days_in_month)
                        })
                    },
                    || theme().foreground,
                ))
                .child(stat(
                    "Projected spend",
                    move || finance::money(now(|s| s.projected), Cents::Never),
                    move || {
                        if over() {
                            "On pace to exceed the envelope".to_owned()
                        } else {
                            "On pace to stay inside budget".to_owned()
                        }
                    },
                    move || if over() { token("expense") } else { theme().foreground },
                )),
        ))
        .child(enter(
            60.0,
            view()
                .app_class(tw("grid gap-3 sm:grid-cols-2"))
                .child(delta("Income vs last month", "income-delta", income, move || income() > 0.0))
                .child(delta("Spending vs last month", "spending-delta", spending, move || {
                    spending() < 0.0
                })),
        ))
        .child(enter(120.0, comparison()))
        .child(enter(
            180.0,
            view()
                .app_class(tw("grid gap-3 sm:grid-cols-2"))
                .child(largest("Largest expense", "No expenses yet.", move || {
                    pair.with(|p| {
                        let (_, label, amount) = p.now.by_category.first()?;
                        Some((*label, *amount, p.now.expense, "spend"))
                    })
                }))
                .child(largest("Largest income", "No income yet.", move || {
                    pair.with(|p| {
                        let (label, amount) = p.now.top_income?;
                        Some((label, amount, p.now.income, "income"))
                    })
                })),
        ))
}

/// Rounded as JavaScript's `Math.round`, and never "-0%".
fn percent(value: f64) -> String {
    format!("{}%", (value + 0.5).floor() as i64)
}

fn figure(value: impl Fn() -> String + 'static) -> Text {
    text(value).font_family(ui::SERIF.family).tabular_nums()
}

fn stat(
    label: &'static str,
    value: impl Fn() -> String + 'static,
    hint: impl Fn() -> String + 'static,
    color: impl Fn() -> AdaptiveColor + 'static,
) -> impl IntoElement {
    card()
        .p_5()
        .min_w_0()
        .child(text(label).text_xs().text_color(muted))
        .child(
            figure(value)
                .mt_2()
                .text_color(color)
                .app_class(tw("text-3xl tracking-tight leading-tight")),
        )
        .child(text(hint).text_xs().text_color(muted).mt_2())
}

fn delta(
    label: &'static str,
    id: &'static str,
    value: impl Fn() -> f64 + Copy + 'static,
    good: impl Fn() -> bool + 'static,
) -> impl IntoElement {
    // Whole cents, so a sum does not show digits it only rounds to.
    let value = move || (value() * 100.0).round() / 100.0;
    card()
        .p_5()
        .min_w_0()
        .child(text(label).text_xs().text_color(muted))
        .child(
            figure(move || finance::money_signed(value(), Cents::Auto))
                .test_id(id)
                .mt_2()
                .text_color(move || match value() {
                    0.0 => theme().foreground,
                    _ if good() => token("income"),
                    _ => token("expense"),
                })
                .app_class(tw("text-2xl tracking-tight leading-tight")),
        )
}

/// The largest category: its label, its amount, what it is a part of and the
/// name of that.
type Largest = (&'static str, f64, f64, &'static str);

fn largest(
    title: &'static str,
    none: &'static str,
    top: impl Fn() -> Option<Largest> + Copy + 'static,
) -> impl IntoElement {
    let line = move || {
        top().map_or(String::new(), |(_, amount, whole, name)| {
            let share = percent(finance::percent(amount, whole));
            format!("{} · {share} of {name}", finance::money(amount, Cents::Auto))
        })
    };
    card()
        .p_5()
        .gap_4()
        .min_w_0()
        .child(text(title).text_sm().font_weight(FontWeight::MEDIUM))
        .child(
            when(move || top().is_some(), move || {
                view()
                    .child(
                        figure(move || top().map_or("", |t| t.0).to_owned())
                            .app_class(tw("text-2xl tracking-tight leading-tight")),
                    )
                    .child(text(line).tabular_nums().text_color(muted).mt_1())
            })
            .otherwise(move || text(none).text_sm().text_color(muted)),
        )
}

fn comparison() -> impl IntoElement {
    let chart = Months::new();
    let mut bands = BandScale::default();
    bands.padding_inner = Percentage(0.28);
    bands.padding_outer = Percentage(0.14);
    // Two bars of 18 points and 4 between them, at most.
    bands.max_band_width = Some(px(40.0));
    bands.group_padding = Percentage(0.18);
    let mut tops = BarCornerRadii::default();
    tops.top_left = px(4.0);
    tops.top_right = px(4.0);
    let bars = move |of: fn(&MonthPoint) -> f64| {
        bar()
            .value(move || {
                let values = chart.series.with(|s| s.iter().map(of).collect::<Vec<_>>());
                Some(RowAccessor::Rust(std::rc::Rc::new(move |i| {
                    values.get(i).copied().unwrap_or_default()
                })))
            })
            .corner_radii(tops)
    };
    let plot = chart
        .plot(Tone::Muted)
        .x_scale(Scale::Band(bands))
        .accessibility_label("Income and spending of the last six months, side by side")
        .child(chart.grid())
        .child(bars(|p| p.income).fill_color(move || theme().primary))
        .child(bars(|p| p.expense).fill_color(|| token("chart-muted")))
        .child(chart.amounts())
        .child(chart.names());
    card()
        .min_w_0()
        .p_5()
        .gap_4()
        .child(card_header("Income and spend", "Six-month comparison"))
        .child(chart.frame(plot, Spread::Bands, Tone::Muted))
}
