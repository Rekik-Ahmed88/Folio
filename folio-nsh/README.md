# Folio, nsh prototype

The four pages, the transaction dialog and device sync in Rust with
[nsh](https://github.com/longbridge/nsh) 0.10.1: GTK4 on Linux, Direct2D on
Windows, Android views on Android. No webview and no JavaScript.

It compiles the current app's own database module (`../src-tauri/src/db.rs`).
Its app id is `com.folio.nshpreview`, so it keeps a separate ledger and never
opens the real one. A first start fills it with demo data.

## Sync

`src/sync.rs` speaks the protocol of `../src-tauri/src/sync.rs`, so this app and
the Tauri app pair with each other. Change the wire format in both or in neither.

The QR scanner (`src/scanner.rs`) is a native Android view of this app, because
nsh has no camera preview. It uses `android.hardware.Camera`, which Android
deprecated but still supports: the newer API cannot be called without Java code.
On the desktops the code is typed, or shown for a phone to scan.

## Run and build

The `nsh` CLI (same version as the crates) must be on `PATH`; a copy is in
`.tools/nsh/bin`, which git ignores.

```sh
nsh run                                          # desktop
cargo test                                       # unit and headless UI tests
./package.sh linux                               # .nsh/out/*.AppImage
./package.sh android                             # .nsh/out/*.apk
```

`package.sh` builds on every core, for trying things out. Add `--release` for
what you publish: nsh's own settings, slower to build (on one core) and smaller.

Use `nsh run`, not `cargo run`: the CLI applies `theme.json` and the assets.

Android needs `ANDROID_HOME` (platform 35, build-tools 35, an NDK), a JDK in
`JAVA_HOME`, and `rustup target add aarch64-linux-android`. Windows builds have
to be made on Windows.

An AppImage needs a glibc at least as new as that of the machine that built it.
Build releases on Ubuntu 24.04, not on a rolling distribution. GTK 4.14 or later
must be installed where it runs.

## The floating dock

Narrow windows navigate with a bar that floats over the page (`src/dock.rs`),
where the Tauri app has a fixed one. A swipe along it moves the pill, and the
page it is let go on opens; a flick goes to the page beside it.

## Accounts

Every page shows the transactions of the account picked, and those that have no
account. Entries of an account that is gone show in every account too; the Tauri
app hides them. The starting balance and the budgets are the ledger's, not an
account's, as in the Tauri app.

## Kept between starts

The account and the theme picked, whether the sidebar is folded and whether the
tour was seen are rows of the database's `settings` table (`store::remember`).
To see the first-run tour by itself again, delete the row `tour`.

## Export and import

Settings writes and reads the current app's own JSON format, so a ledger moves
between the two apps as a file. On Android (10 or later) an export goes to
Downloads, because nsh has no save dialog there (`src/export.rs`).

`ANDROID-CHECKS.md` lists what still has to be tried on a phone.

## Not in the prototype

Scanning with a desktop's webcam.
