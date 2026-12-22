//! Short messages at the bottom of the window (the web app's `sonner`).

use std::time::Duration;

use nsh_base::{
    Anchor, ToastManager, ToastMotion, ToastOptions, ToastStackState, ToastTransitionStatus, theme,
    toast, toast_stack,
};
use nsh_core::{prelude::*, time::now};

use crate::ui::token;

/// The messages not shown yet, each with its id.
#[derive(Clone, Default)]
struct Queue {
    next: u64,
    waiting: Vec<(u64, SharedString)>,
}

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

pub fn toasts() -> impl IntoElement {
    let manager = stored(ToastManager::<u64, SharedString>::new(ToastMotion::sonner()));
    let shown = signal(Vec::<(u64, SharedString, ToastTransitionStatus)>::new());
    let state = ToastStackState::new();
    let sync = move || {
        shown.set(manager.with(|m| m.visible(3).map(|(id, t, s)| (*id, t.clone(), s)).collect()));
    };
    let queue = global::<Queue>();
    effect(move || {
        if queue.with(|q| q.waiting.is_empty()) {
            return;
        }
        let mut waiting = Vec::new();
        queue.update(|q| waiting = std::mem::take(&mut q.waiting));
        for (id, message) in waiting {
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
    let stack = toast_stack()
        .placement(Anchor::BottomCenter)
        .state(state)
        .w(px(340.0))
        .child(each(shown, |(id, _, _)| *id, move |item, _| {
            toast()
                .transition_status(move || item.get().2)
                .accessibility_label(move || Some(item.get().1))
                .on_dismiss_request(move || {
                    manager.with(|m| m.dismiss(&item.get().0, now()));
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
    // Above the page and any dialog, clear of the dock on phones.
    overlay()
        .left_0()
        .right_0()
        .items_center()
        .bottom(move || safe_area().bottom + px(if window().width >= px(768.0) { 16.0 } else { 72.0 }))
        .pointer_events(PointerEvents::BoxNone)
        .child(stack)
}
