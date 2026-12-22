# Folio

A calm place to keep track of your money: a balance, a monthly budget per
category, savings goals and charts. It runs on Linux, Windows and Android, keeps
everything on your device, and needs no account.

- **Private.** The ledger is a file on your device. Nothing is uploaded.
- **Synced your way.** Two devices on the same network pair with a short code or
  a QR code and merge their ledgers directly, end-to-end encrypted.
- **Open to other files.** Import your bank's CSV; export and import the whole
  ledger as JSON.

Folio is written in Rust with [Native Shell](https://github.com/longbridge/nsh)
(nsh): GTK 4 on Linux, Direct2D on Windows, Android views on Android.

## Install

Get the file for your system from the Releases page.

| System | File | Needs |
|---|---|---|
| Linux, x86-64 | `.AppImage` | GTK 4.14 and glibc 2.39, as in Ubuntu 24.04, or later |
| Windows, x86-64 | `-setup.exe`, or `.zip` to run without installing | Windows 10 (1809) or later |
| Android, arm64 | `.apk` | Android 10 or later |

The Windows files are not signed, so Windows may warn before it opens them. Each
release has a `SHA256SUMS.txt` to check a download against.

A first start shows demo data. **Settings > Clear all data** starts an empty
ledger.

## Build

You need [Rust](https://rustup.rs) and the
[nsh command](https://nsh.dev/docs/installation), version 0.10.1 like the crates.
On Linux, also GTK's development files and clang (`libgtk-4-dev clang` on
Ubuntu). A copy of nsh in `.tools/nsh/bin`, which git ignores, is used first.

```sh
nsh run                   # runs it here
cargo test                # unit tests, and UI tests without a window
./package.sh linux        # .nsh/out/*.AppImage, needs appimagetool
./package.sh android      # .nsh/out/*.apk
./package.sh windows      # .nsh/out/*.zip, on Windows only
```

Use `nsh run`, not `cargo run`: it applies `theme.json` and the assets.

Android needs `ANDROID_HOME` (platform 35, build-tools 35, an NDK), a JDK in
`JAVA_HOME`, and `rustup target add aarch64-linux-android`.

## How it works

- **Ledger** (`src/store.rs`, `src/db.rs`): an SQLite database in the app's data
  folder. What the app remembers between starts, such as the theme and the
  account shown, are rows of its `settings` table.
- **Accounts**: every page shows the transactions of the account picked, and
  those that have no account or whose account is gone. The starting balance and
  the budgets are the ledger's, not an account's.
- **Sync** (`src/sync.rs`): the wire format is that of the first Folio, a Tauri
  app, so the two still pair. That app is in this repository's history, at the
  tag `tauri-app`.
- **Export and import** (`src/exports.rs`, `src/import.rs`): the desktops ask
  where to save. Android has no such dialog in nsh, so an export goes to
  Downloads. Import lists the exports Folio made; Android shows an app no others,
  so any other file goes through the system's picker.
- **QR scanner** (`src/scanner.rs`): a native Android view, because nsh has no
  camera preview. It uses `android.hardware.Camera`, which is deprecated but
  works: the newer API cannot be called without Java code. On the desktops the
  code is typed, or shown for a phone to scan.

## License

Copyright (C) 2026 Rekik-Ahmed88

Folio is free software: you can redistribute it and/or modify it under the terms
of the GNU General Public License as published by the Free Software Foundation,
either version 3 of the License, or (at your option) any later version. It comes
without any warranty. See [LICENSE](LICENSE).

The fonts Newsreader and Public Sans are under the SIL Open Font License
(`assets/fonts/*-OFL.txt`), and the icons are from Lucide (`assets/icons/LICENSE`).
