# TripView

Personal trip and flight app that replaces KAYAK Trips and byAir.
This is a fresh start. The old HTML/JS/Python prototype is only in git history (up to `a572582`) and nothing should be built on it.

## Decisions

- **Linux desktop first, for faster iteration. Then the same code goes to Android.** Keep shared code platform-neutral and check every change on Linux first.
- **Serverless.** No backend. Devices sync through the user's own WebDAV server.
- **Sync comes from `../Shelfly`** (GPL-3.0): the `data-webdav` module and `ui-backup/.../features/sync`. Do not modify Shelfly from here.
- **No KAYAK or byAir integration in the app.** Their data is imported once, from the local files below.
- **The import keeps every rich field.** No ICS and no GDPR exports as a source. Report any source field that is not mapped.
- **The core works without any API.** Live flight status comes later, with an API key supplied by the user.

## Undecided

- UI framework: Compose Multiplatform or Flutter. Ask before choosing.

## Sync: what must differ from Shelfly

- Merge per field, not newest record wins, so edits to different fields of one trip on two devices both survive.
- Use random stable IDs. Match duplicate flights by number, date and route.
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
