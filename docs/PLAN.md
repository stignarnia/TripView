# TripView plan

Agreed on 2026-12-26. Linux only for now: the Android code stays, but is not built or tested until asked.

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

## Order of work

1. [x] Records and local database
2. [ ] Import, with a report of every field not mapped. Old flights are grouped into trips, then reviewed by the user: merge, split, rename.
   byAir does not say whose the 15 friends' flights are: ask in the same review.
3. [ ] The screens, with real trips
4. [ ] Editing and adding
5. [ ] Sync, tested with simulated devices that go offline, conflict and delete
6. [ ] Live flight status. Candidates: AeroDataBox, FlightAware AeroAPI (its personal licence allows storing the data)
