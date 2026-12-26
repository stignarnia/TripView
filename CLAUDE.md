# TripView

Personal trip and flight app that replaces KAYAK Trips and byAir.
This is a fresh start. The old HTML/JS/Python prototype is only in git history (up to `a572582`) and nothing should be built on it.

## Decisions

- **This file is the plan.** `README.md` is for people and describes the finished app: keep it true to the plan, and look here for what exists.
- **Linux only for now.** Android is proven to work and comes back later: do not build or test it until asked. Keep shared code platform-neutral.
- **The trip is the unit, not the flight.** Friends and family are an area of their own, not a label.
- **Serverless.** No backend. Devices sync through the user's own WebDAV server.
- **Sync comes from `../Shelfly`** (GPL-3.0): the `data-webdav` module and `ui-backup/.../features/sync`. Do not modify Shelfly from here. It is Kotlin: reuse the design, write it anew in Rust. TripView is MIT, so do not copy or translate Shelfly's GPL code.
- **No KAYAK or byAir integration in the app.** Their data is imported once, from the local files below.
- **The import keeps every rich field.** No ICS and no GDPR exports as a source. Report any source field that is not mapped.
- **The core works without any API.** Live flight status comes later, with an API key supplied by the user.

## Order of work

1. [x] Records and local database
2. [ ] Import, with a report of every field not mapped (done: `importer/`). Old flights are grouped into trips, then reviewed by the user: merge, split, rename.
   byAir does not say whose the 15 friends' flights are: they belong to "Unnamed friend" until the user says.
3. [ ] The screens, with real trips. Done: trips, trip, item, friends and family. Missing: search, and the review of step 2
4. [ ] Editing and adding: paste a confirmation email, drop in a PDF, type a flight number, or by hand
5. [ ] Sync, tested with simulated devices that go offline, conflict and delete
6. [ ] Live flight status, with alerts when something changes. Candidates: AeroDataBox, FlightAware AeroAPI (its personal licence allows storing the data)
7. [ ] Statistics: distance, hours in the air, airports, airlines, countries
8. [ ] Offline maps, downloaded per trip

Before the first release: a screen in the app with the licences of everything built into it (they ask for it), made from `cargo tree`.

## Model

Everything is a record: a trip, an item in it, a booking, a person, a place, a file, a setting, a saved API answer.
A record is a set of fields, and each field keeps what every source said about it.

- **The trip is the unit.** Every item (flight, train, bus, car, stay, activity, note) belongs to exactly one trip.
- **A booking can cover several items**, such as a flight out and back.
- **People are as real as trips.** Each has their own trips. A trip has any number of travellers, each with their own seat.
- **Order of trust:** the user, then live data, then the booking (KAYAK), then byAir. Nothing is overwritten: a disagreement is shown.
- **Kinds are described in one place** (`core/src/kinds.rs`). A new kind or field needs no change to the database or to sync.
- **Unknown kinds and fields are kept** and passed on, so an older version cannot lose what a newer one wrote.
- **Raw originals are kept** beside what was read from them.
- byAir's times are local airport time (31 of the 32 flights also in KAYAK agree to the minute).

## Screens

1. **Trips:** the globe, the current or next trip in large, past trips by year.
2. **Trip:** a timeline by day beside the map. Choosing in one moves the other.
3. **Item:** what is needed now first (gate, seat, code, address), then every field in sections, with its source.
4. **Friends and family:** who is travelling now and next, and for each person their trips, the trips taken together,
   their flights on the map, loyalty numbers and statistics. Their trips stay out of the user's own statistics.

Search and adding are available everywhere. Later features become sections, not new menus.

## UI: GPUI, in Rust

- **Official `gpui`, one codebase, machine code on both platforms, native Wayland on Linux.** Use the newest releases. If a library lags behind, port it rather than going back a version.
- **Map: `gpui-maps`** (globe to street level), drawn on GPUI's own graphics device. Tiles from OpenFreeMap, no key. Its data credit must stay on screen.
- `app/src/data.rs` works out what to show, `ui.rs` shows it. The user's data is in `~/.local/share/tripview`; `TRIPVIEW_DATA=folder` uses another one.
- `vendor/` holds libraries we had to change. See `vendor/README.md`. Keep each change small, and commit it apart from app changes.
- Animate what can be pressed or pointed at, with the springs in `app/src/motion.rs`. The app must draw nothing while nothing moves.
- Android sends a cancelled touch before a swipe that soon follows another. Never count it as a tap (`app/src/taps.rs`).

### Build

Run in `app/`. `core/` is the data: `cargo test -p tripview-core`. `importer/` brings in the old data, once: see its `src/main.rs`.

- Linux: `cargo run --release`. Prefix `env -u DISPLAY` to prove it is native Wayland.
- Tests: `cargo test --lib`
- Android needs the NDK, `cargo-ndk`, and `app/android/local.properties` with `sdk.dir`:
  1. `ANDROID_NDK_HOME=/opt/android-ndk RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a --platform 26 build --profile small --lib`, then copy only `../target/aarch64-linux-android/small/libgpui_trips.so` to `android/app/src/main/jniLibs/arm64-v8a/`.
  2. In `app/android/`: Gradle 9.9.3 on JDK 21, `assembleRelease`. Signed with the debug key for now.
- `GPUI_SHOT=/path/name`: create `/path/name.want` and the app saves its next frame there as raw pixels. `TRIP_SCRIPT=1` plays a fixed tour of the user's data and quits. Pictures of it are private.

### Not solved yet

- The map may stay blank if the graphics device is reset, because it keeps the old one. Untested.
- Alerts and sync while the app is closed need Android code of our own.
- Maps offline: only places already seen are kept. Trip areas must be downloaded in advance.
- GPUI cannot show PDFs or HTML emails: they open in another program.
- Bold text needs a font with a bold of its own: GPUI draws variable fonts in one weight. The app asks for Inter, and should bring it along.

## Sync and API calls

- One file per device on the user's WebDAV server. A device writes only its own. Not encrypted: the server is.
- Merge per field and source, newest stamp wins. Deleting is a write like any other. An edit made after a deletion brings the record back.
- **Every API answer is saved as a record**, "not found" included, so no other device asks again.
- Before a call: look in the own copy, sync, mark the call as taken, check the shared monthly budget.
- No automatic calls while the sync server cannot be reached. The user can still force one.
- A finished flight is never asked about again once its final times are in.
- Files (PDFs, emails, logos, photos) are uploaded once, under the hash of their contents.
- Not synced: map tiles (large, free, not counted), and this device's own server login.
- To test first: whether the user's server supports conditional writes, which marking a call as taken relies on.
- IDs are random and stable, except for imports, whose IDs come from the source so that importing twice changes nothing. Match duplicate flights by number, date and route.

What must differ from Shelfly:

- It merges whole records, newest wins. Here it is per field.
- It works out deletions by comparing with its last upload. Here they are written down when they happen.
- Its `SyncRemoteSource.read` returns null both for "file not found" and for a network error. Tell them apart.
- Its WebDAV client only handles text. Documents need binary upload.

## Import data

Private, gitignored, and not backed up by git. Never commit it, never copy its contents into tracked files, and never run `git clean -x`.

- `import/kayak/raw/`: unmodified KAYAK responses.
  - `trips/NN/events.json`: bookings, the main source. Expect 14 trips and 42 bookings.
  - `trips/NN/trip.json`, `parsedEmails.json`, `sharing.json`: trip details and links to emails.
  - `emails/NN.viewbody.html`, `NN.meta.json`: 43 original confirmation emails.
  - `attachments/NN-K.*`: email attachments, 17 of them PDFs. `NN` is the email number.
- `images/`: hotel pictures and logos those answers link to, with `index.json` saying which is which.
- `import/homes.json`: where the user lived, and when.
- `byair_flights_export_*.csv`: 199 flights, 184 with ownership `mine` and 15 `friend`.

All 32 KAYAK flight segments match a byAir flight by route and date. 7 have different flight numbers: keep both values and show the conflict.
