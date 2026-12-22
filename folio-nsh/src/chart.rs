//! What the six-month charts share: the months, the axes and the tooltip
//! (`src/components/charts`).

use nsh_base::{
    plot::{
        AxisPlacement, GridElement, PlotAxisElement, PlotElement, Scale, TickFormat, grid, plot,
        plot_axis,
    },
    theme,
};
use nsh_core::{element::Rows, prelude::*};

use crate::{
    finance::{self, Cents, MonthPoint},
    store,
    ui::{muted, token, tw},
};

/// The colors of a tooltip's two lines.
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Colored,
    Muted,
}

/// The room beside the plot, for the amounts.
const LEFT: f32 = 36.0;
const RIGHT: f32 = 8.0;

/// Where the six months are across the plot.
#[derive(Clone, Copy, PartialEq)]
pub enum Spread {
    /// Six equal bands (bars).
    Bands,
    /// Six points from one edge to the other (lines).
    Points,
}

impl Spread {
    /// The month at a place across the plot, from 0 to 1.
    fn at(self, place: f32) -> u32 {
        let month = match self {
            Spread::Bands => (place * 6.0).floor(),
            Spread::Points => (place * 5.0).round(),
        };
        month.clamp(0.0, 5.0) as u32
    }

    fn center(self, month: u32) -> f32 {
        match self {
            Spread::Bands => (month as f32 + 0.5) / 6.0,
            Spread::Points => month as f32 / 5.0,
        }
    }

    fn width(self) -> f32 {
        match self {
            Spread::Bands => 1.0 / 6.0,
            Spread::Points => 0.0,
        }
    }
}

/// The six months up to the one shown.
#[derive(Clone, Copy)]
pub struct Months {
    pub series: Memo<Vec<MonthPoint>>,
    /// The month under the pointer.
    hovered: Signal<Option<u32>>,
    /// The month last under the pointer: nsh's tooltip still shows it while it
    /// fades out.
    last: Signal<Option<u32>>,
    /// The month tapped on a touch screen.
    tapped: Signal<Option<u32>>,
    /// The amount between two lines of the grid, which has four.
    step: Memo<f64>,
}

impl Months {
    pub fn new() -> Self {
        let series = computed(|| {
            let month = store::month().get().0;
            store::ledger().with(|l| finance::monthly_series(&l.data.transactions, &month, 6))
        });
        let step = computed(move || {
            let max = series.with(|s| s.iter().fold(0.0, |m: f64, p| m.max(p.income).max(p.expense)));
            nice_step(max)
        });
        Months { series, hovered: signal(None), last: signal(None), tapped: signal(None), step }
    }

    /// The chart without its series and its x scale, with room for the axes.
    pub fn plot(self, tone: Tone) -> PlotElement {
        let Months { series, hovered, last, step, .. } = self;
        plot()
            .data(move || Rows::from_columns(series.with(Vec::len), []))
            .y_scale(move || {
                Some(Scale::Linear { domain: Some([0.0, step.get() * 4.0]), reverse: false })
            })
            .on_hover_change(move |index: &Option<u32>| {
                hovered.set(*index);
                if index.is_some() {
                    last.set(*index);
                }
            })
            .tooltip_content(self.tooltip(tone, last))
            .flex_1()
            .ml(px(LEFT))
            .mr(px(RIGHT))
            .mt(px(8.0))
            .mb(px(24.0))
    }

    /// The card's area for a chart: the plot, and what shows a month on a touch
    /// screen. nsh's plots only follow a mouse, so a tap on a month shows its
    /// amounts here, until a second tap.
    pub fn frame(self, plot: PlotElement, months: Spread, tone: Tone) -> View {
        let width = signal(0.0_f32);
        let Months { hovered, tapped, .. } = self;
        view()
            .test_id("months")
            .app_class(tw("h-56 sm:h-64"))
            .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
            .on_press(move |e: &PressEvent| {
                // A mouse already shows the month it is over.
                if hovered.get_untracked().is_some() {
                    return;
                }
                let at = (e.position.x.0 - LEFT) / (width.get_untracked() - LEFT - RIGHT);
                let month = Some(months.at(at));
                tapped.set(if tapped.get_untracked() == month { None } else { month });
            })
            .child(self.mark(months, width))
            .child(plot)
            .child(dynamic(move || {
                tapped.get().map(|month| {
                    // Beside the month, on the side that has room.
                    let across = width.get() - LEFT - RIGHT;
                    let center = LEFT + across * months.center(month);
                    let gap = months.width() * across / 2.0 + 6.0;
                    let tip = view().absolute().top(px(8.0)).pointer_events(PointerEvents::None);
                    let tip = if month < 3 {
                        tip.left(px(center + gap))
                    } else {
                        tip.right(px(width.get() - center + gap))
                    };
                    tip.child(self.tooltip(tone, tapped))
                })
            }))
    }

    /// What marks the month shown: a band behind the bars (nsh's own cross line
    /// goes over them and would hide them), or a line for a tap on a line
    /// chart. From the top line of the grid to the bottom one: nsh keeps 8 px
    /// free above and below them.
    fn mark(self, months: Spread, width: Signal<f32>) -> impl IntoElement {
        let Months { hovered, tapped, .. } = self;
        let shown = move || match months {
            Spread::Bands => hovered.get().or(tapped.get()),
            Spread::Points => tapped.get(),
        };
        dynamic(move || {
            shown().map(|month| {
                let across = width.get() - LEFT - RIGHT;
                let wide = (across * months.width()).max(1.0);
                view()
                    .absolute()
                    .pointer_events(PointerEvents::None)
                    .top(px(16.0))
                    .bottom(px(32.0))
                    .left(px(LEFT + across * months.center(month) - wide / 2.0))
                    .w(px(wide))
                    .bg(move || match months {
                        Spread::Bands => theme().accent,
                        Spread::Points => theme().border,
                    })
            })
        })
    }

    fn ticks(self) -> impl Fn() -> Option<Vec<f64>> + Copy + 'static {
        move || Some((0..=4).map(|i| f64::from(i) * self.step.get()).collect())
    }

    pub fn grid(self) -> GridElement {
        grid().y(self.ticks()).stroke_color(move || theme().border)
    }

    pub fn amounts(self) -> PlotAxisElement {
        plot_axis()
            .placement(AxisPlacement::Left)
            .tick_values(self.ticks())
            .format(TickFormat::from_fn(|v, _| short_amount(v).into()))
            .label_class("pr-2 text-xs text-muted-foreground")
    }

    pub fn names(self) -> PlotAxisElement {
        plot_axis()
            .placement(AxisPlacement::Bottom)
            .format(move || {
                let keys = self.series.with(|s| s.iter().map(|p| p.key.clone()).collect::<Vec<_>>());
                Some(TickFormat::from_fn(move |_, i| {
                    keys.get(i).map_or("", |key| finance::month_short(key)).into()
                }))
            })
            .label_class("pt-2 text-xs text-muted-foreground")
    }

    fn tooltip(self, tone: Tone, month: Signal<Option<u32>>) -> impl IntoElement {
        let point = move || {
            let index = month.get()? as usize;
            self.series.with(|s| s.get(index).cloned())
        };
        let line = move |name: &str, of: fn(&MonthPoint) -> f64| {
            point().map_or(String::new(), |p| format!("{name} {}", finance::money(of(&p), Cents::Never)))
        };
        let colored = tone == Tone::Colored;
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
                text(move || line("In", |p| p.income))
                    .tabular_nums()
                    .text_color(move || if colored { token("income") } else { theme().foreground }),
            )
            .child(
                text(move || line("Out", |p| p.expense))
                    .tabular_nums()
                    .text_color(move || if colored { token("expense") } else { muted() }),
            )
    }
}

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

#[cfg(test)]
mod tests {
    use super::Spread;

    #[test]
    fn a_tap_finds_the_month_drawn_there() {
        for months in [Spread::Bands, Spread::Points] {
            for month in 0..6 {
                assert_eq!(months.at(months.center(month)), month);
            }
            // The amounts' side and past the right edge.
            assert_eq!((months.at(-0.2), months.at(1.1)), (0, 5));
        }
    }
}
