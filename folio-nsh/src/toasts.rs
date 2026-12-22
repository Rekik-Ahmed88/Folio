//! Short messages at the bottom of the window (the web app's `sonner`).

use std::time::Duration;

use nsh_base::{
    Anchor, ToastManager, ToastMotion, ToastOptions, ToastStackState, ToastTransitionStatus, theme,
    toast, toast_stack,
};
use nsh_core::{prelude::*, time::now};

use crate::{dock, ui::token};

/// The messages not shown yet, each with its id, and those swiped away.
#[derive(Clone, Default)]
struct Queue {
    next: u64,
    waiting: Vec<(u64, SharedString)>,
    dismissed: Vec<u64>,
}

type Shown = (u64, SharedString, ToastTransitionStatus);

/// The messages on screen.
#[derive(Clone, Default)]
struct Messages(Vec<Shown>);

pub fn show(message: impl Into<SharedString>) {
    global::<Queue>().update(|queue| {
        queue.next += 1;
        queue.waiting.push((queue.next, message.into()));
    });
}

/// Tells how a change to the ledger went.
pub fn saved(result: Result<(), String>, done: impl Into<SharedString>) {
    let done = done.into();
    match result {
        Ok(()) => show(done),
        Err(error) => {
            log::error!("ledger not saved: {error}");
            show(format!("{done}, but it could not be saved to disk."));
        }
    }
}

/// The main window's messages, and the clock of all of them.
pub fn toasts() -> impl IntoElement {
    let manager = stored(ToastManager::<u64, SharedString>::new(ToastMotion::sonner()));
    let state = ToastStackState::new();
    let sync = move || {
        let shown = manager.with(|m| m.visible(3).map(|(id, t, s)| (*id, t.clone(), s)).collect());
        global::<Messages>().set(Messages(shown));
    };
    let queue = global::<Queue>();
    effect(move || {
        if queue.with(|q| q.waiting.is_empty() && q.dismissed.is_empty()) {
            return;
        }
        let mut new = Queue::default();
        queue.update(|q| {
            new.waiting = std::mem::take(&mut q.waiting);
            new.dismissed = std::mem::take(&mut q.dismissed);
        });
        for id in new.dismissed {
            manager.with(|m| m.dismiss(&id, now()));
        }
        for (id, message) in new.waiting {
            let options = ToastOptions::timeout(Some(Duration::from_secs(4)));
            manager.with(|m| m.push(id, message, options, now()));
        }
        sync();
    });
    set_interval(Duration::from_millis(50), move || {
        if manager.with(|m| m.advance(now(), state.is_expanded()).changed) {
            sync();
        }
    });
    stack(state)
}

/// The same messages inside a dialog: it covers the main window's.
pub fn in_dialog() -> impl IntoElement {
    stack(ToastStackState::new())
}

fn stack(state: ToastStackState) -> impl IntoElement {
    let stack = toast_stack()
        .placement(Anchor::BottomCenter)
        .state(state)
        .w(px(340.0))
        .child(each(|| global::<Messages>().get().0, |(id, _, _)| *id, move |item, _| {
            toast()
                .transition_status(move || item.get().2)
                .accessibility_label(move || Some(item.get().1))
                .on_dismiss_request(move || {
                    global::<Queue>().update(|q| q.dismissed.push(item.get_untracked().0));
                })
                .rounded(px(12.0))
                .px_4()
                .py_3()
                .bg(move || theme().popover)
                .ring(px(1.0))
                .ring_color(|| token("hairline"))
                .shadow_lg()
                .transition_all()
                .duration(200.0)
                .starting_class("opacity-0 translate-y-4")
                .ending_class("opacity-0 scale-95")
                .child(text(move || item.get().1).text_sm())
        }));
    // Above the page or the dialog it is in, clear of the dock and of the
    // keyboard on phones.
    overlay()
        .left_0()
        .right_0()
        .items_center()
        .bottom(|| dock::covered().max(safe_area().bottom).max(keyboard_height()) + px(16.0))
        .pointer_events(PointerEvents::BoxNone)
        .child(stack)
}
