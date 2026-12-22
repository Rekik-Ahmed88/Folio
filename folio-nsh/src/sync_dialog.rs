//! The dialog that pairs two devices and merges their ledgers
//! (`src/components/sync/sync-dialog.tsx`).

use std::{cell::{Cell, RefCell}, rc::Rc, sync::atomic::Ordering, time::Duration};

use nsh_base::theme;
use nsh_core::prelude::*;
use qrcode::QrCode;

use crate::{
    scanner,
    store::{self, Sheet},
    sync::{self, Canceller, Host},
    toasts,
    ui::{self, Variant, btn, icon, modal, modal_header, muted, spinner, text_field, token},
};

/// How long a pairing code is good for.
const HOST_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Menu,
    Host,
    Join,
}

pub fn sync_dialog() -> impl IntoElement {
    when(|| store::sheet().get() == Sheet::Sync, || {
        let step = signal(Step::Menu);
        let content = view()
            .gap_4()
            .child(modal_header(
                "Sync devices",
                "Sync directly with another device on your local network. Transfers are \
                 end-to-end encrypted.",
            ))
            .child(dynamic(move || match step.get() {
                Step::Menu => menu(step),
                Step::Host => host(step),
                Step::Join => join(step),
            }));
        modal("Sync devices", 448.0, close, content)
    })
}

fn close() {
    store::sheet().set(Sheet::Closed);
}

/// Runs `task` to its end even when the dialog closes: once the other device
/// has merged this one's ledger, this one merges too.
fn outliving_the_view(task: impl Future<Output = ()> + 'static) {
    Owner::detached().run(|| spawn(task));
}

/// Merges the other device's snapshot and tells the user.
fn finish(remote: &str) {
    match store::merge_json(remote) {
        Ok((added, saved)) => {
            let entries = if added == 1 { "entry" } else { "entries" };
            toasts::saved(saved, format!("Synced — {added} new {entries}"));
        }
        Err(error) => toasts::show(error),
    }
}

fn menu(step: Signal<Step>) -> View {
    view()
        .gap_2()
        .child(
            btn(Variant::Secondary)
                .on_press(move || step.set(Step::Host))
                .child(icon(ui::KEY_ROUND, 16.0, || theme().secondary_foreground))
                .child(text("Create a pairing code")),
        )
        .child(
            btn(Variant::Outline)
                .on_press(move || step.set(Step::Join))
                .child(icon(ui::KEYBOARD, 16.0, || theme().foreground))
                .child(text("Enter a pairing code")),
        )
}

// ── The device that shows the code ──────────────────────────────────────────

/// Whether the host view is still there, and how to end its session.
#[derive(Default)]
struct Session {
    left: bool,
    canceller: Option<Canceller>,
}

fn host(step: Signal<Step>) -> View {
    let code = signal(None::<String>);
    let session = Rc::new(RefCell::new(Session::default()));
    cleanup({
        let session = session.clone();
        move || {
            let mut session = session.borrow_mut();
            session.left = true;
            if let Some(canceller) = &session.canceller {
                canceller.cancel();
            }
        }
    });
    outliving_the_view(async move {
        let result = async {
            let host = blocking(Host::open).await.map_err(|e| e.to_string())??;
            {
                let mut session = session.borrow_mut();
                if session.left {
                    return Err(String::new());
                }
                session.canceller = Some(host.canceller());
            }
            code.set(Some(sync::format_code(host.code())));
            let ours = store::snapshot_json()?;
            blocking(move || host.wait(&ours, HOST_TIMEOUT)).await.map_err(|e| e.to_string())?
        }
        .await;
        let left = session.borrow().left;
        match result {
            // Also when the user left just then: the other device has merged.
            Ok(remote) => {
                finish(&remote);
                if !left {
                    close();
                }
            }
            Err(error) if !left => {
                toasts::show(error);
                step.set(Step::Menu);
            }
            Err(_) => {}
        }
    });

    let shown = move || {
        let code = code.get_untracked().unwrap_or_default();
        view()
            .items_center()
            .gap_3()
            .child(qr(&code))
            .child(
                text(code)
                    .test_id("pairing-code")
                    .app_class(tw_mono())
                    .text_3xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .letter_spacing(px(4.0))
                    .selectable(true),
            )
            .child(waiting("Waiting for the other device…"))
            .child(
                text(
                    "On the other device, open Sync and choose “Enter a pairing code” to scan or \
                     type it.",
                )
                .text_xs()
                .text_center()
                .text_color(muted),
            )
    };
    view()
        .items_center()
        .gap_3()
        .child(when(move || code.with(Option::is_some), shown).otherwise(|| waiting("Starting…")))
        .child(btn(Variant::Outline).on_press(move || step.set(Step::Menu)).child(text("Cancel")))
}

fn tw_mono() -> Option<SharedString> {
    ui::tw("font-mono")
}

fn waiting(message: &'static str) -> View {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(spinner(muted))
        .child(text(message).text_sm().text_color(muted))
}

/// `code` as a QR code, dark on white in both themes, so cameras read it.
fn qr(code: &str) -> Option<View> {
    // Points per module, and the white modules a reader wants around it.
    const MODULE: f32 = 6.0;
    const QUIET: usize = 4;
    let qr = QrCode::new(code).inspect_err(|e| log::error!("no QR code: {e}")).ok()?;
    let (width, colors) = (qr.width(), qr.to_colors());
    let side = px((width + 2 * QUIET) as f32 * MODULE);
    let draw = move || {
        // One path: rectangles filled one by one show seams between them.
        let dark = colors.iter().enumerate().filter(|(_, c)| **c == qrcode::Color::Dark);
        dark.fold(Painter::new().fill_color(black()).begin_path(), |painter, (i, _)| {
            let at = |n: usize| px((n + QUIET) as f32 * MODULE);
            painter.rect(bounds(
                point(at(i % width), at(i / width)),
                size(px(MODULE), px(MODULE)),
            ))
        })
        .fill()
    };
    Some(
        view()
            .rounded(px(24.0))
            .bg(white())
            .p_1()
            .ring(px(1.0))
            .ring_color(|| token("hairline"))
            .label("Pairing QR code")
            .child(canvas(draw).size(side)),
    )
}

// ── The device that enters the code ─────────────────────────────────────────

fn join(step: Signal<Step>) -> View {
    let typed = signal(String::new());
    let scanning = signal(false);
    let connecting = signal(false);
    let ready = move || !connecting.get() && typed.with(|t| sync::normalize_code(t).is_some());

    // Outlives the view, for the tasks that end after it.
    let left = Rc::new(Cell::new(false));
    cleanup({
        let left = left.clone();
        move || left.set(true)
    });
    let left = stored(left);
    let connect = move || {
        if !untracked(ready) {
            return;
        }
        connecting.set(true);
        let left = left.with(|left| left.clone());
        let code = typed.get_untracked();
        outliving_the_view(async move {
            let result = async {
                let ours = store::snapshot_json()?;
                blocking(move || sync::connect(&code, ours)).await.map_err(|e| e.to_string())?
            }
            .await;
            match result {
                Ok(remote) => {
                    finish(&remote);
                    if !left.get() {
                        close();
                    }
                }
                Err(error) => {
                    toasts::show(error);
                    if !left.get() {
                        connecting.set(false);
                    }
                }
            }
        });
    };
    let found = move |data: &str| {
        scanning.set(false);
        if sync::normalize_code(data).is_none() {
            toasts::show("That doesn't look like a Folio pairing code");
            return;
        }
        typed.set(sync::format_code(data));
        connect();
    };
    let toggle_camera = move || {
        if scanning.get_untracked() {
            scanning.set(false);
            return;
        }
        spawn(async move {
            match scanner::allowed().await {
                true => scanning.set(true),
                false => toasts::show(
                    "Folio can't use the camera. Type the code, or allow it in the system's settings.",
                ),
            }
        });
    };

    view()
        .gap_2()
        .child(
            text_field()
                .value(typed)
                .on_change(move |t: &str| typed.set(sync::format_code(t)))
                .on_submit(move |_: &str| connect())
                .auto_capitalize(AutoCapitalize::Characters)
                .auto_correct(false)
                .placeholder("XXXX-XXXX")
                .label("Pairing code")
                .app_class(tw_mono())
                .text_lg()
                .text_center()
                .letter_spacing(px(5.0)),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    btn(Variant::Primary)
                        .flex_1()
                        .disabled(move || !ready())
                        .disabled_style(|s| s.opacity(0.4))
                        .on_press(connect)
                        .child(
                            when(connecting, || spinner(|| theme().primary_foreground)).otherwise(
                                || icon(ui::WIFI, 16.0, || theme().primary_foreground),
                            ),
                        )
                        .child(text("Connect")),
                )
                .child(scanner::AVAILABLE.load(Ordering::Relaxed).then(|| {
                    btn(Variant::Outline)
                        .on_press(toggle_camera)
                        .child(icon(ui::SCAN_LINE, 16.0, || theme().foreground))
                        .child(text(move || if scanning.get() { "Stop camera" } else { "Scan QR" }))
                })),
        )
        .child(when(scanning, move || {
            scanner::view(found, move |error| {
                scanning.set(false);
                toasts::show(error.to_owned());
            })
        }))
        .child(btn(Variant::Ghost).on_press(move || step.set(Step::Menu)).child(text("Back")))
}
