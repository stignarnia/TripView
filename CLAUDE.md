# TripView

Personal trip and flight app that replaces KAYAK Trips and byAir.
This is a fresh start. The old HTML/JS/Python prototype is only in git history (up to `a572582`) and nothing should be built on it.

## Decisions

- **Read `docs/PLAN.md` first:** the agreed model, screens, sync rules and order of work.
- **Linux only for now.** Android is proven to work and comes back later: do not build or test it until asked. Keep shared code platform-neutral.
- **The trip is the unit, not the flight.** Friends and family are an area of their own, not a label.
- **Serverless.** No backend. Devices sync through the user's own WebDAV server.
- **Sync comes from `../Shelfly`** (GPL-3.0): the `data-webdav` module and `ui-backup/.../features/sync`. Do not modify Shelfly from here. It is Kotlin: reuse the design, rewrite it in Rust.
- **No KAYAK or byAir integration in the app.** Their data is imported once, from the local files below.
- **The import keeps every rich field.** No ICS and no GDPR exports as a source. Report any source field that is not mapped.
- **The core works without any API.** Live flight status comes later, with an API key supplied by the user.

## UI: GPUI, in Rust

- **Official `gpui`, one codebase, machine code on both platforms, native Wayland on Linux.** Use the newest releases. If a library lags behind, port it rather than going back a version.
- **Map: `gpui-maps`** (globe to street level), drawn on GPUI's own graphics device. Tiles from OpenFreeMap, no key. Its data credit must stay on screen.
- `app/` is a demo with invented trips. The real app grows from it.
- `vendor/` holds libraries we had to change. See `vendor/README.md`. Keep each change small, and commit it apart from app changes.
- Animate what can be pressed or pointed at, with the springs in `app/src/motion.rs`. The app must draw nothing while nothing moves.
- Android sends a cancelled touch before a swipe that soon follows another. Never count it as a tap (`app/src/taps.rs`).

### Build

Run in `app/`. `core/` is the data: `cargo test -p tripview-core`.

- Linux: `cargo run --release`. Prefix `env -u DISPLAY` to prove it is native Wayland.
- Tests: `cargo test --lib`
- Android needs the NDK, `cargo-ndk`, and `app/android/local.properties` with `sdk.dir`:
  1. `ANDROID_NDK_HOME=/opt/android-ndk RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a --platform 26 build --profile small --lib`, then copy only `../target/aarch64-linux-android/small/libgpui_trips.so` to `android/app/src/main/jniLibs/arm64-v8a/`.
  2. In `app/android/`: Gradle 9.9.3 on JDK 21, `assembleRelease`. Signed with the debug key for now.
- `GPUI_SHOT=/path/name`: create `/path/name.want` and the app saves its next frame there as raw pixels. `TRIP_SCRIPT=1` plays a fixed tour and quits.

### Not solved yet

- The map may stay blank if the graphics device is reset, because it keeps the old one. Untested.
- Alerts and sync while the app is closed need Android code of our own.
- Maps offline: only places already seen are kept. Trip areas must be downloaded in advance.
- GPUI cannot show PDFs or HTML emails.

## Sync: what must differ from Shelfly

- Merge per field, not newest record wins, so edits to different fields of one trip on two devices both survive.
- Use random stable IDs, except for imports, whose IDs come from the source so that importing twice changes nothing. Match duplicate flights by number, date and route.
- Everything syncs, including every API answer: no device repeats a call another has made. No encryption, the server has its own.
- Tell "file not found" apart from "network error" when reading this device's own sync file. Shelfly's `SyncRemoteSource.read` returns null for both, which can lose a deletion.
- Documents (PDFs, boarding passes) need binary upload. Shelfly's client only handles text.

## Import data

Private, gitignored, and not backed up by git. Never commit it, never copy its contents into tracked files, and never run `git clean -x`.

- `import/kayak/raw/`: unmodified KAYAK responses.
  - `trips/NN/events.json`: bookings, the main source. Expect 14 trips and 42 bookings.
  - `trips/NN/trip.json`, `parsedEmails.json`, `sharing.json`: trip details and links to emails.
  - `emails/NN.viewbody.html`, `NN.meta.json`: 43 original confirmation emails.
  - `attachments/NN-K.*`: email attachments, 17 of them PDFs. `NN` is the email number.
- `byair_flights_export_*.csv`: 199 flights, 184 with ownership `mine` and 15 `friend`.

All 32 KAYAK flight segments match a byAir flight by route and date. 7 have different flight numbers: keep both values and show the conflict.
