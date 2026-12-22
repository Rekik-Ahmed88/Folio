//! The first-run tour (`src/components/layout/tour-guide.tsx`): a card that
//! explains the app while a frame points at the part it is about.

use std::time::Duration;

use nsh_base::{dialog, theme};
use nsh_core::{
    element::{ElementRef, LayoutCurve, LayoutTransition},
    prelude::*,
};

use crate::{
    store, toasts,
    ui::{self, Variant, btn, icon_btn, muted, token},
};

/// The key that remembers that the tour was seen.
const SEEN: &str = "tour";

/// What a step points at.
#[derive(Clone, Copy)]
enum Target {
    /// A page's button, by its place in the navigation.
    Page(usize),
    Add,
    Settings,
}

struct Step {
    target: Option<Target>,
    title: &'static str,
    body: &'static str,
}

const STEPS: [Step; 8] = [
    Step {
        target: None,
        title: "Welcome to Folio",
        body: "A calm place to keep track of your money. Let me show you around — it takes about \
               a minute.",
    },
    Step {
        target: Some(Target::Page(0)),
        title: "Overview",
        body: "Your dashboard: balance, cashflow, and where your money goes this month.",
    },
    Step {
        target: Some(Target::Page(1)),
        title: "Activity",
        // The web app says to tap a row, which does nothing there either.
        body: "Every transaction, with search and filters. The menu on a row edits or deletes it.",
    },
    Step {
        target: Some(Target::Page(2)),
        title: "Budgets",
        body: "Set a limit per category and watch it hold as you spend through the month.",
    },
    Step {
        target: Some(Target::Page(3)),
        title: "Insights",
        body: "Trends and patterns across your spending, month over month.",
    },
    Step {
        target: Some(Target::Add),
        title: "Add a transaction",
        body: "Log income or an expense in one tap. This is where most of your time goes.",
    },
    Step {
        target: Some(Target::Settings),
        title: "Settings",
        body: "Theme, account sync, and data tools — export, import, and restore the demo.",
    },
    Step {
        target: None,
        title: "You're all set",
        body: "Start by adding a transaction, or explore the demo data. Enjoy Folio.",
    },
];

/// The step shown, while the tour runs.
#[derive(Clone, Copy, PartialEq, Default)]
struct Tour(Option<usize>);

pub fn start() {
    global::<Tour>().set(Tour(Some(0)));
}

/// Starts the tour unless it was seen before. Without a database nothing would
/// remember that, so it does not start by itself.
pub fn start_once() {
    if store::remembers() && store::recall(SEEN).is_none() {
        start();
    }
}

fn finish() {
    store::remember(SEEN, "seen");
    global::<Tour>().set(Tour(None));
}

/// The parts of the shell the tour points at. The wide and the narrow layout
/// have their own navigation and Settings button.
#[derive(Clone, Copy)]
pub struct Targets {
    pub sidebar: [ElementRef; 4],
    pub sidebar_settings: ElementRef,
    pub dock: [ElementRef; 4],
    pub gear: ElementRef,
    pub add: ElementRef,
}

impl Targets {
    pub fn new() -> Self {
        Self {
            sidebar: std::array::from_fn(|_| element_ref()),
            sidebar_settings: element_ref(),
            dock: std::array::from_fn(|_| element_ref()),
            gear: element_ref(),
            add: element_ref(),
        }
    }

    fn find(&self, target: Target, wide: bool) -> ElementRef {
        match target {
            Target::Page(i) if wide => self.sidebar[i],
            Target::Page(i) => self.dock[i],
            Target::Add => self.add,
            Target::Settings if wide => self.sidebar_settings,
            Target::Settings => self.gear,
        }
    }
}

pub fn tour(targets: Targets) -> impl IntoElement {
    when(|| global::<Tour>().get().0.is_some(), move || running(targets))
}

fn running(targets: Targets) -> impl IntoElement {
    // The last step stays readable while the dialog fades away.
    let last_step = stored(0);
    let step = computed(move || {
        let step = global::<Tour>().get().0.unwrap_or(last_step.get());
        last_step.replace(step);
        step
    });
    let go = move |to: usize| global::<Tour>().set(Tour(Some(to)));

    let title = text(move || STEPS[step.get()].title)
        .test_id("tour-title")
        .text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .flex_1()
        .min_w_0();
    let back = move || {
        btn(Variant::Ghost)
            .h(px(36.0))
            .px_3()
            .rounded(px(8.0))
            .on_press(move || go(step.get_untracked().saturating_sub(1)))
            .child(text("Back"))
    };
    let next = btn(Variant::Primary)
        .h(px(36.0))
        .px_3()
        .rounded(px(8.0))
        .on_press(move || match step.get_untracked() + 1 {
            next if next < STEPS.len() => go(next),
            _ => finish(),
        })
        .child(text(move || {
            if step.get() + 1 < STEPS.len() { "Next" } else { "Start using Folio" }
        }));
    let card = view()
        .w(move || px((f32::from(window().width) * 0.92).min(352.0)))
        .rounded(px(24.0))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .text_color(move || theme().card_foreground)
        .shadow_2xl()
        .p_5()
        .child(
            view()
                .flex_row()
                .items_start()
                .justify_between()
                .gap_3()
                .child(title)
                .child(icon_btn(ui::X, "Skip tour").on_press(finish)),
        )
        .child(
            text(move || STEPS[step.get()].body)
                .mt_2()
                .text_sm()
                .app_class(ui::tw("leading-relaxed"))
                .text_color(muted),
        )
        .child(
            view()
                .mt_5()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    text(move || format!("{} / {}", step.get() + 1, STEPS.len()))
                        .test_id("tour-step")
                        .text_xs()
                        .tabular_nums()
                        .text_color(muted),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(when(move || step.get() > 0, back))
                        .child(next),
                ),
        );
    let content = view()
        .flex_1()
        .overflow_hidden()
        .items_center()
        .justify_center()
        .child(spotlight(targets, step))
        .child(card)
        .child(toasts::in_dialog());
    dialog()
        .label("Folio tour")
        .animation(ModalAnimation::Fade)
        // The first control is the one that ends the tour: a Return meant for
        // something else must not press it.
        .auto_focus(false)
        .on_cancel(finish)
        // On Android a dialog starts below the status bar otherwise, and the
        // frame would be that much too low.
        .status_bar_translucent(true)
        .child(content)
}

/// How far the dimming around the frame reaches: past any window's edge.
const REACH: f32 = 8000.0;
/// The gap between a target and the frame, and the frame's corners.
const GAP: f32 = 6.0;
const RADIUS: f32 = 16.0;

/// Dims the window, except for the step's target, which gets a frame.
fn spotlight(targets: Targets, step: Memo<usize>) -> impl IntoElement {
    let found = signal(None::<Bounds<Points>>);
    let hole = element_ref();
    let measured_step = stored(usize::MAX);
    effect(move || {
        let (step, wide) = (step.get(), ui::wide());
        // A window that changes its size moves the target.
        let _ = window();
        let Some(target) = STEPS[step].target else {
            found.set(None);
            return;
        };
        let target = targets.find(target, wide);
        spawn(async move {
            // A target of the other layout is not there yet when the window
            // has just changed to it.
            let mut bounds = None;
            for _ in 0..30 {
                bounds = target.measure().await.map(|m| Bounds::new(m.page, m.frame.size));
                if bounds.is_some() {
                    break;
                }
                timer(Duration::from_millis(16)).await;
            }
            // It glides from target to target, but sticks to one that moves.
            if measured_step.replace(step) != step {
                hole.animate_layout(LayoutTransition::new(LayoutCurve::EaseOut, 300.0));
            }
            found.set(bounds);
        });
    });
    let at = move |f: fn(Bounds<Points>) -> f32| {
        move || px(found.get().map_or(0.0, f))
    };
    // One view whose wide border is the dimming keeps the hole's corners round.
    let framed = move || {
        view()
            .element_ref(&hole)
            .absolute()
            .left(at(|b| f32::from(b.origin.x) - GAP - REACH))
            .top(at(|b| f32::from(b.origin.y) - GAP - REACH))
            .w(at(|b| f32::from(b.size.width) + 2.0 * (GAP + REACH)))
            .h(at(|b| f32::from(b.size.height) + 2.0 * (GAP + REACH)))
            .rounded(px(RADIUS + REACH))
            .border(px(REACH))
            .border_color(dimming())
            .child(
                view()
                    .test_id("tour-frame")
                    .size_full()
                    .rounded(px(RADIUS))
                    .border_2()
                    .border_color(|| token("chart")),
            )
    };
    view().absolute().inset_0().pointer_events(PointerEvents::None).child(
        when(move || found.get().is_some(), framed)
            .otherwise(|| view().absolute().inset_0().bg(dimming())),
    )
}

fn dimming() -> Hsla {
    black().opacity(0.55)
}
