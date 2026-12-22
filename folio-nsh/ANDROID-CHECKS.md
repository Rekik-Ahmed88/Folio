# To check on a phone

What was built or changed since the last test on a real phone (December 22,
2026) and has only been compiled for Android. Tick a line off, or delete it,
once it works.

Install with `adb install -r ".nsh/out/Folio Preview.apk"` after
`./package.sh android`. Export first: several checks replace the ledger.

## Start and tour

- [ ] The splash screen follows the system's own without a flash of another
      color, moves smoothly, and gives way to the page after two seconds.
- [ ] On a fresh install the tour starts by itself after it. The frame sits
      exactly around each dock button, the Add button and the gear (also with a
      camera cutout and with gesture and three-button navigation), and glides
      between them.
- [ ] Turning the phone moves the frame to where its target went.
- [ ] Back ends the tour, not the app. After a restart it does not come back.
- [ ] Settings > **Take the tour** starts it over.
- [ ] On its side, or on a tablet, the sidebar shows without the button that
      folds it.

## Floating dock

- [ ] The bar floats clear of the gesture bar (and of the three buttons), and
      the page scrolls under it and fades out behind it.
- [ ] A swipe along it, also one that starts on a button, moves the pill with
      the finger without lag, ticks at each page and opens the one let go on.
- [ ] A short flick goes to the page beside it. A tap still works, and a swipe
      never also counts as a tap.
- [ ] A swipe near the window's edge does not trigger the system's Back.
- [ ] The last entry of every page scrolls clear of the bar, and messages show
      above it.
- [ ] With the keyboard open in Activity's search, the bar covers nothing.

## Settings

- [ ] The dialog shows eight entries and fits the screen; the ones that ask a
      question come back to Settings.
- [ ] **Export data** says "Data exported to Downloads" with no permission
      prompt, and the Files app shows `folio-export-<date>.json` in Downloads
      with the whole ledger in it. (`src/export.rs`: MediaStore over JNI, never
      run yet.)
- [ ] A second export on the same day makes a second file and leaves the first.
- [ ] **Import data** opens the system's picker, offers `.json` files (not
      grayed out) and brings back the export made above.
- [ ] Importing a file from the current app (exported on the desktop, and on
      the phone) works.
- [ ] Importing a file that is no ledger says "Import failed" and changes
      nothing.
- [ ] Android's Back in the picker imports nothing and leaves the app usable.
- [ ] **Clear all data**, then a restart: the ledger is still empty.
- [ ] **Restore demo** brings the entries back and keeps a changed budget.
- [ ] **Light mode**, then a restart: still light, from the splash screen on, with
      readable status bar icons.
- [ ] Back closes a question or Settings, not the app.

## Accounts

- [ ] Settings > **Switch account**: the dialog scrolls, and with the keyboard
      open the name field and Create stay in reach.
- [ ] Create works with one tap while the keyboard is open.
- [ ] The Type list opens over the dialog and picks.
- [ ] A long account name is cut off, with Edit and Delete still visible.
- [ ] Picking an account changes every page, also after a restart.

## Savings goals

- [ ] Add goal and a tap on a goal open the dialog; Target and Current bring up
      the number keyboard and stay above it, side by side.
- [ ] Create and Save work with one tap while the keyboard is open.
- [ ] The calendar opens for the deadline, and the X beside it takes the date
      away.

## Messages

- [ ] A message is readable above an open dialog (try a wrong amount in Add
      transaction, and an export) and can be swiped away there.
- [ ] It does not blink or jump when the dialog closes while it shows.

## Android versions

- [ ] Exporting on Android 9 or older can only fail with "Export failed":
      `MediaStore.Downloads` came with Android 10. Decide whether that matters.

## From before

- [ ] Import CSV with a real bank export.
