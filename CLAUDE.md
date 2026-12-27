# TripView

Personal trip and flight app that replaces KAYAK Trips and byAir.
This is a fresh start. The old HTML/JS/Python prototype is only in git history (up to `a572582`) and nothing should be built on it.

## Decisions

- **This file is the plan.** `README.md` is for people and describes the finished app: keep it true to the plan, and look here for what exists.
- **Linux only for now.** Android is proven to work and comes back later: do not build or test it until asked. Keep shared code platform-neutral.
- **The trip is the unit, not the flight.** Friends and family are an area of their own, not a label.
- **Serverless.** No backend. Devices sync through the user's own WebDAV server.
- **Sync comes from `../Shelfly`** (GPL-3.0): the `data-webdav` module and `ui-backup/.../features/sync`. Do not modify Shelfly from here. It is Kotlin: reuse the design, write it anew in Rust.
- **No KAYAK or byAir integration in the app.** Their data was imported once.
- **byAir's account link for assistants does not exist.** Never mention it, propose it, ask for it or consider it, in answers or in reasoning. Not as an option, and not to say it is ruled out.
- **The core works without any API.** Live flight status comes later, with an API key supplied by the user.

## Order of work

1. [x] Records and local database
2. [x] Import. Done once, for good: the importer is gone (in git history up to `4ca930b`). The data was then converted, once, to the shape in `core/src/kinds.rs`: nothing of KAYAK or byAir is left in it, and nothing may come back.
3. [ ] The screens, with real trips. Done: trips with search, trip, connecting flights as one journey, item (flights like a ticket, delays in colour), friends and family, settings (language, appearance, WebDAV server).
4. [x] **Airlines and planes.** Done: a logo for every airline in the user's trips, and for every flight a picture of its plane: the exact type, in the real livery of that year, with its own tail number. None left out, and never a guess: what is not known is not shown. Airlines that are one brand are one (easyJet flies as U2, EC and DS), though each flight keeps the code it flew under. The pictures are made for us from photos, not taken from byAir. Behind them a sky for the hour of the flight, with stars by night.
   **Operated by.** Done. A flight has the airline that sold it and, where it is another, the one that really flew it (`operated_by` in `data.rs`), each with its name and logo: on the ticket, on the page, and in the statistics, which count by either. The plane, its picture and its stand-in go by who flew it, and so does what is owed (EU 261); the number, the booking and check-in stay with the seller. It is `operator` where that is said, by the user, a live answer or a confirmation. Else the tail number tells it (`REGISTERED` in `airlines.rs`: a 9H- of Ryanair is Malta Air, SP- is Buzz), else the code it flew under: that is worked out, never stored. The tail number comes before the code. Callsigns tell too, but not those of Ryanair, SAS, TAP and Finnair, who lend theirs. Old flights were filled in once, where a source says it. What is not certain stays empty.
   [ ] **Trains and buses.** Not started: the same as above for trains and buses (a logo for every operator, and a picture of the exact train or bus in its livery).
5. [ ] What needs no service. Done: a countdown to the next known time (boarding, leaving, landing), compensation that may be owed (EU 261 and the British one, `owed` in `app/src/data.rs`; for flights of one booking `owed_on_the_way`, which counts to the last of them, a missed connection too, by the next flight there that is in the trip. A new European regulation, 2026/2202, is said to apply from 23 October 2027: read it in the Official Journal before then, and change the sums for flights from that day on), a warning when a change of planes means another terminal or airport, km or miles. The countdown also knows check-in, on board and landed. A button leads to the airline's check-in while it is open (`CHECK_IN_PAGES` in `airlines.rs`). Reminders (`reminders` in `data.rs`: check-in open and closing, boarding, leaving) are said once on each device, while the app runs. Documents are sorted (`SORTS`), added by a button or dropped on the page, and taken away. The weather of the next 16 days (`weather.rs`), in °C or °F, by day on the page of a trip and for the hour of landing on that of a flight: only once the user turns it on in the settings. To do: reminders while the app is closed on Android.
6. [x] Statistics. Done (`app/src/stats.rs` counts, `stats_page.rs` shows, `card.rs` draws the card), for each person, opened from their row of numbers. All of what byAir counts, in our own look: by year, between two days or by purpose; flights at home and abroad, when one flies, a calendar, time, distance and the way to the Moon, countries by continent, airports, routes, airlines, alliances (by the day of the flight), planes, tail numbers and plane age on the day of the flight (`answer:plane-<tail>`, filled by `live::since` via AeroDataBox for any new tail number), seat, class and purpose, delays. Every number leads to its flights. The card to share has the map in front and the calendar behind; on Android it is shared or saved through `Pictures.java`. Every journey can be shared as a ticket with its map, or as text (`pass.rs` draws, `share_page.rs` shows): never with name, seat or booking code, for with those anyone can change the booking.
7. [ ] Editing and adding. Everything can be edited: `correct.rs` turns a thing into fields to type (from `KINDS`) and back into steps, `edit_page.rs` shows them. The button is on the page of every item, trip and person, and one beside it leads to the booking. Only what was changed is written: what a service said is on show, but never copied. If the day moves, the user's other times move with it, and so do the days of the trip. If the number, the day or the airports change, the answers and the track of the old flight go; another plane takes only the track. From there an item can also go to another trip, or be deleted, and so can a whole trip. All of it can be undone. `TRIP_SCRIPT=edit:<id>` shows it, and saves another hour: only on a copy.
   Done: rename, merge and split trips, say whose a trip is, undo (`app/src/edit.rs`). Flights are added from the + that is on every page (`add_page.rs`): a line typed, a confirmation pasted, an email, web page or PDF chosen or dropped (`mail.rs`; PDFs by `pdf.rs`, with nothing to install, but not scans, which hold no text), the text of a boarding pass's bar code, or by hand. `add.rs` reads flights, `rides.rs` trains and buses (Trenitalia, FlixBus, ALSA, ONCF), `stays.rs` hotels (Booking.com). A ticket without the user's name becomes a trip of the one it names. The page shows what was understood, and all that is in a text is added together or not at all, to a trip of those days or a new one; a file read is kept with the booking. A year that is not written is the next that comes, or that of the email. `TRIP_MAILS=folder cargo test --lib mails_are_read -- --ignored --nocapture` tells what is read out of real texts, which never go into the repository. The bar codes of boarding passes are read in pictures, PDFs and what is attached to an email (`codes.rs`, with `rxing`, on the device itself): they fill in what the words leave out, each belongs to the one it names (`is_named` in `add.rs`), and several for one flight give each traveller their seat. To do: trying it on the phone and with a real boarding pass, other railways, buses and hotels, and bookings from the mailbox.
8. [ ] Sync. Pressing the sync button starts a round (`meet`, `go_round` in `ui_live.rs`): it meets the server, then asks every service at once, without waiting for their turn: about each flight that leaves within three days and may still change (`wanted_now` in `live.rs`, not twice within five minutes), the weather, places not on the map yet, where the plane is, and the tracks of flights just landed. The archive of old tracks only goes on by itself, for it takes minutes for each. The rules stay: the monthly budget, no question for what is final, one second between those to Nominatim, and what the user turned off stays off. If the server cannot be reached, the services are asked all the same, for the user wants it. At the end it says that all is up to date, or what did not work, a missing key and a spent budget too.
   Done: the server is checked and saved (`app/src/dav.rs`), and the file for it is written after every change (`core/src/sync.rs`). A whole round with the server, records and documents (`app/src/sync.rs`), is tested with simulated devices that go offline, conflict and delete. It knows nothing of kinds and fields, so new ones sync by themselves. The app runs it (`sync_now` in `ui_live.rs`) at the start, seconds after each change and every minute. A trip deleted on one device while something in it was edited on another comes back with that alone (`bring_back`). A call is marked as taken in `taken/` (`take`), and none is made while the server cannot be reached. `TRIP_DAV=file` (`address`, `user`, `password`) uses a server for one run and keeps nothing of it, unless it says `"keep": true`. The PC syncs with the user's real server since 2026-12-26; it does not support conditional writes. To do: the phone, and marking a call with a real flight. This file is also the export of all data.
9. [ ] Live flight status. Under way (`app/src/live.rs`, tried on a real flight on 2026-12-27): asks about each flight more often as it comes near and stops once it is over, fills in gate, terminal, belt, times, plane and tail number, and tells what changed, in the app and on the desktop. The plane in the air is on the map. In the four hours before a flight whose tail number is known, its page says where that plane is, every five minutes from adsb.lol: at the airport already, still at another, or how far away in the air, and on the map too (`before` in `live.rs`). If it cannot be there in time even at full speed, the earliest it could leave is said: a limit, not a guess. While the window is closed, the desktop card asks and reminds: it starts `gpui-trips round` every 5 minutes within a day of a journey, else every 30, which does what the app does by itself, once, unseen, and ends (`round` in `widget.rs`; `alone.rs` tells whether the app is open, and then none starts). Without the card, nothing is asked. To do: plane details and seat map. The page of a flight shows how its time went from gate to gate, once all four times are known (`phases` in `data.rs`), and says if that very plane was flown before.
10. [ ] Delay prediction, with its reason: weather, the plane arriving late, traffic, the airport. Done, without saying how likely: rough weather in the hour of leaving and of landing (if the weather is turned on), and that the user's own flights from there usually left 15 minutes late or more (`hindrances` in `weather.rs`). To do: the rest. Learn from how byAir does it, but compute it here: never call its servers.
11. [ ] Airports. Done: a page for each (`airport_page.rs`), opened by the sign beside its name on the page of a flight, or found by the search, one nobody flew to as well: the time and the weather there, the flights to come, those one had, and how late they usually were. Those with a star (`setting:favourites`, a field for each) are on the first page. The money of the country too, on the page of a trip as well: its name for every country, and what it is worth in euros where the European Central Bank says it (`money.rs`; one file a day for the whole world, asked for only while a trip within 30 days needs it, kept in `answer:money`). Its gates are on the map, from OpenStreetMap, in yellow from close by (`gates.rs`): a button on its page goes there, and one beside the gate on the page of a flight goes to that very gate. Then the inside is there too (`floors.rs`): walls, rooms, shops, toilets, stairs and lifts, with signs of our own (`signs.rs`), and a lift on the map that chooses the floor. It comes from Overpass, OpenStreetMap's service, when the button is pressed, once for all devices (`answer:floors-<code>` names the file, asked again after 180 days, or when `EDITION` changes). What does not say its floor is on every floor, paler. An airport with one known floor has no lift. A gate that OpenStreetMap does not have leads to the nearest number, and that is said. KDE's KOSMIndoorMap is the model for what to show. `TRIP_SCRIPT=gates:<place>#A1` shows it. About it: its code for pilots, height and runways (`about.tsv`, from OurAirports). To do: departures and arrivals, how late things run now, and what is tapped inside telling more (opening hours).
    **Stations, later:** the same for railway and metro stations, from the page of a train: their floors, platforms by number, stairs and lifts, and the way from one platform to the other when changing. `floors.rs` begins at the gates; there it would begin at the platforms (`railway=platform`, `platform_edge`, `stop_position`).
12. [ ] Baggage, check-in and boarding rules by airline. Done: hand baggage of eight airlines (`CABIN` in `airlines.rs`), on the page of a flight still to come, from the airlines' own pages, whose address is beside each: look again now and then. A weight that is not clear there is left out. By when to hand in the bags and be at the gate, for five airlines (`BEFORE`, there too). To do: other airlines, checked baggage (it depends on the ticket), and what the user's own ticket says.
13. [ ] Offline maps, downloaded per trip. Done (`maps.rs`): a button on the page of a trip keeps the map 10 km around each of its places, down to the streets, on this device, and then takes it away again, and the settings say how much room that takes. OpenFreeMap's terms (19 December 2026) allow it only so: each download started by the user, at most 3 000 tiles and 50 MB and 4 at a time, with the app's name. Never fetch maps by itself. The small signs of the map are kept too, in `cache/signs/`, and asked for once a week. To do: trying it on the phone.
14. [ ] An MCP server on the desktop, local only, so that an assistant can read the trips. Done (`app/src/mcp.rs`): `gpui-trips mcp`, started by the assistant itself and spoken to by standard input and output. No port, no window, and the database is opened to be read only (`Store::look`). Booking codes, tickets, loyalty numbers, door codes and notes (`PRIVATE`) are told only with `private`; a new field of that sort belongs in that list. The desktop widget is `gpui-trips widget` (`widget.rs`), with `top-left` and so on for another corner: a card under the windows with what comes next (`ahead` in `data.rs`), which only reads the trips and opens the app at that page. It needs a desktop with layer shell: KDE has it, GNOME not. Tried on Sway in the cloud, on KDE not yet. To photograph it without KDE: `WLR_BACKENDS=x11 WLR_RENDERER=pixman sway` inside `Xvfb`.
15. [ ] With Android: lock screen, watch, measuring a bag with the camera.
16. [ ] Hard, or in need of something we do not have: automatic check-in, a video of the year, a live link anyone can open (needs a server).
17. [ ] Last, and done properly: the minimum connection time of each airport, by terminal and by kind of connection. Until then the limits are fixed (`layover` in `ui_parts.rs`).

Not wanted: getting to the airport (the system's navigation does that), tips from travellers, calendars in or out, messages to family by WhatsApp or Telegram, friends' flights arriving by themselves, a choice of app icons, anything sold.

The licences of everything built in are in the app (`licences_page.rs`, from the settings). `python3 -I app/licences.py` gathers them, for Linux and Android, and must be run again whenever `Cargo.lock` changes: a test tells.

## Not human reviewed

Built, tested by programs and with made-up trips, but the user has not looked at it yet. Do not call these finished. A line goes once the user says it is good; what they find wrong is fixed first. What is new and not looked at is added here.

| # | What | Where to look |
|---|---|---|
| 1 | Editing everything, moving an item to another trip, deleting, undo | page of an item, trip or person |
| 2 | Page of an airport: star, search, time, weather, runways | sign beside the airport on a flight, or the search |
| 3 | Offline map of a trip, and taking it away | page of a trip; not on the phone either |
| 4 | Weather, and that it is kept for days that are over | settings, then trip and flight |
| 5 | Money of the country and what it is worth | page of a trip or airport |
| 6 | Sync button that asks every service | title bar |
| 7 | Where the plane is before a flight | page of a flight, 4 hours before |
| 8 | What may delay a flight | page of a flight |
| 9 | How the time went, gate to gate | page of a past flight |
| 10 | Hand baggage, bag drop and gate deadlines | page of a flight to come |
| 11 | Compensation for a missed connection | flights of one booking |
| 12 | Card on the desktop, and its rounds while the app is closed | `gpui-trips widget`; not on KDE yet |
| 13 | Most of the pictures of planes | page of a flight |
| 14 | Adding from text, email, PDF and boarding pass | the +; no real pass yet |
| 15 | Trains, buses and hotels out of confirmations | the + |
| 16 | Rename, merge, split, whose a trip is | page of a trip |
| 17 | Sharing a ticket, and the card of the statistics | page of a flight, statistics; not on the phone |
| 18 | Reminders, and the button to check-in | page of a flight |
| 19 | Documents: add, sort, take away | page of an item |
| 20 | Warning of another terminal or airport | flights with a change |
| 21 | Who operated old flights | page of a flight, statistics |
| 22 | New stations and hotels put on the map | after adding one |
| 23 | An assistant that reads the trips | `gpui-trips mcp` |
| 24 | Sync on the phone after its password moved | phone |
| 25 | What is not available, why, and the button to try again | page of a trip, flight or airport |
| 26 | Calendar, clock, suggestions, currencies, stars and boxes of several lines | editing anything, and the + by hand |

## Model

Everything is a record: a trip, an item in it, a booking, a person, a place, a file, a setting, a saved API answer.
A record is a set of fields. A field has one value, and when it was written. No sources, no second opinions, no originals.

- **The trip is the unit.** Every item (flight, train, bus, car, stay, activity, note) belongs to exactly one trip.
- **A booking can cover several items**, such as a flight out and back.
- **People are as real as trips.** Each has their own trips. A trip has any number of travellers, each with their own seat.
- **Companies are records:** an airline, a railway, a rental, a site that sells. Name, logo and phone are kept once, not on every flight.
- **Live data never overwrites the user.** The answer of a flight service stays in its own record, and is shown where the user has said nothing.
- **What can be worked out is not stored:** durations, nights, distances, counts.
- **Kinds are described in one place** (`core/src/kinds.rs`). A new kind or field needs no change to the database or to sync.
- **Unknown kinds and fields are kept** and passed on, so an older version cannot lose what a newer one wrote.
- Times are local to the place, with its time zone. Where only the day is known, the time is written as a day alone (`2030-03-01`), never as midnight: no hour is shown, and none is counted.

## Screens

1. **Trips:** the globe, the current or next trip in large, past trips by year.
   The globe shows airports by their code, and planes or trains (with buses and ferries), never both: a switch with the two icons, planes first. A line is blue, and turns orange the more often that same route was travelled (`worn` in `ui.rs`).
2. **Trip:** a timeline by day beside the map. Choosing in one moves the other.
3. **Item:** what is needed now first (gate, seat, code, address), then every useful field in sections. A test fails if any field reaches no page (`app/src/data.rs`).
   Flights, trains, buses and cars are shown like a ticket: `ON_CARDS` names the fields the cards take over from the lists.
4. **Friends and family:** who is travelling now and next, and for each person their trips, the trips taken together,
   their flights on the map, loyalty numbers and statistics. Their trips stay out of the user's own statistics.

Search and adding are available everywhere. Later features become sections, not new menus.

## UI: GPUI, in Rust

- **Official `gpui`, one codebase, machine code on both platforms, native Wayland on Linux.** Use the newest releases. If a library lags behind, port it rather than going back a version.
- **Map: `gpui-maps`** (globe to street level), drawn on GPUI's own graphics device. Tiles from OpenFreeMap, no key. Its data credit must stay on screen.
- `app/src/data.rs` works out what to show, `ui.rs` and the `ui_*.rs` beside it show it: the map (`ui_map.rs`), what is asked of services (`ui_live.rs`), the pages (`ui_pages.rs`) and their parts (`ui_parts.rs`). The user's data is in `data/`; `TRIPVIEW_DATA=folder` uses another one.
- **A city with several airports is named with the airport**: "Milano Linate" (`which` in `core/src/airports.rs`; a new one is one entry there). Stations are named without their address (`station` in `data.rs`).
- **Nothing that can be known is left out in silence.** `lacking.rs` says at the page what is missing and why (`Why`), and offers the sync button only where a sync really asks for it again (`Why::Again`). Whatever a service can tell gets its line there, and its question in the round of the sync button, for the page that is open too.
- **Every field can be typed in, and what can be chosen has help below it too** (`pick.rs` knows what is offered, `pick_page.rs` shows it, `rich` puts it under a field): a calendar, a clock, airports, airlines, planes, stations, hotels and companies with those used most first, currencies, − and +, stars. Notes and addresses are boxes of several lines (`Field::tall`). `TRIP_SCRIPT=pick:<id>#<number of a field>` shows one. The seat is only typed so far: how to choose it on a plan is for the user to decide. AeroLOPA's terms forbid copying its plans and unauthorised framing; links are welcome.
- **Pressing any value copies it** (`copyable` in `ui_parts.rs`). What leads somewhere has a sign beside it that goes there.
- How late: green up to 4 minutes or early, amber from 5, red from 15 (`late_colour`). byAir is the model for how flights are shown, but its drawings, texts and code are not ours to copy.
- **Airlines** are in `app/src/airlines.rs`: names, and which fly as one brand. A new one is one line there.
- **Every plane is a native SVG, drawn from exact shapes. Never a patchwork:** no picture inside it, no enlarged or repainted image, no filter to hide faults. The shape of each type is lifted, part by part, out of the maker's own drawing (Boeing, Airbus, Embraer, Bombardier, ATR, Agusta); only the A320 family and the 737-800 come from a free one (Julien Scavini, CC BY-SA 3.0: the picture names him and keeps that licence). Nothing that costs money, and nothing more from Wikimedia. Only the livery is ours: traced from photos of that very plane, as it was on the day of the flight, and laid beside the photo at full size before it goes into the app.
- **Planes** are pictures in `planes/`, committed, found by `app/src/planes.rs`. `<tail number>-<date>.svg` is that very plane as it looked on that day (the day of the picture, never of a flight: those are private). `blank-<type>.svg` is a type without livery: every type has one, for airlines new on it, and a test fails if one is missing (`plane.py blank`). An A330 that does not say which is shown as the -200. `like-<airline>-<type>.svg` is a livery without tail number or name, for flights whose own plane has no picture. A picture counts as the very plane only for the days its photos prove (`from`, `until`); on other days `near` shows it, and the app says that it is that very plane, and of which day the picture is. `index.json` is written by `python3 -I planes/index.py [folder]`, never by hand: it takes in finished planes and what is known of each (`about/`). It says how long each looked so, and links planes without a picture, by tail number or by airline and type, to a similar one. The app takes the very plane, else a linked one, else the blank one, and says so when it is not the very plane. `TRIPVIEW_DATA=$PWD/../data cargo test --lib every_flight_has_its_plane -- --ignored --nocapture` lists what is missing. The tail number is drawn into the picture of the very plane. **To add or correct one, start with `tools/planes/README.md`**: all that is needed is in that folder, and `plane.py` does it all (setting photos level, drawing, comparing, finishing). Never invent a shape: every outline is lifted from a real drawing of that type. All in inches from the nose. A plane that was repainted has a picture for each livery.
- **Logos** are pictures in `logos/`, committed: one for each brand in `airlines.rs`, and for railways and buses, which are found by their names (`GROUND` in `app/src/logos.rs`). They have a notice of their own in `logos/LICENSE`, for they belong to the companies. `AZA-2005.png` is how one looked from then on (`app/src/logos.rs`). The app fetches none: a new airline is one line and one picture, 400 × 400, with where it is from in `SOURCES.md`. A test fails if one is missing. Logos of companies that are not there, such as car rentals, are in the data.
- Every text goes through `app/src/words.rs`, in English and Italian. A test fails if a translation is missing.
- **The letters are Inter**, regular and bold, in `app/fonts/` (SIL OFL): built in, for not every system has it, and GPUI draws variable fonts in one weight. No other weight is there: use none.
- The window frame and title bar are ours (`app/src/frame.rs`). The map lies under the interface: nothing opaque may be painted over it.
- Wayland takes the window icon from `app/linux/tripview.desktop` and `tripview.svg`, once they are installed. Do not install them while testing: no menu entry.
- **Every library is declared in the `Cargo.toml` of this folder, and nowhere else:** its version, and for those not from crates.io where they come from, at which commit, and why. `app/` and `core/` only name them, and Gradle reads it too. A change to somebody's library goes to them as a pull request, and until it is in, we use the branch of our fork: no copy beside it. `vendor/` holds the ones still copied. Keep each change small, and commit it apart from app changes.
- **No source file longer than 1 000 lines** (excluding `vendor/`). Split a file by responsibility before it grows past that limit.
- **On a narrow window or a phone** the panel lies under the map and is pulled by its bar (`grip`, `stops` in `ui.rs`). On the phone the map reaches the edges. Its keyboard tells its height (`keyboard` in `lib.rs`), and the panel makes room for it. Questions (`asked`) come from below, over everything.
- **On Android** certificates are checked by the system, which `trust` in `lib.rs` sets up. The native side can run once in a process: a second activity starts the app again (`Restart.java`, from `TripActivity.java`). gpui-mobile keeps the passwords (`GpuiCredentials.java`) and opens links and documents in other apps (`GpuiOpener.java`): its Java is taken from where Cargo has put it.
- Animate what can be pressed or pointed at, with the springs in `app/src/motion.rs`. The app must draw nothing while nothing moves.
- Android sends a cancelled touch before a swipe that soon follows another. Never count it as a tap (`app/src/taps.rs`).

### Build

**Nothing outside this folder, except in `/tmp`, and Gradle in `~/.gradle`.** No builds, caches, downloads, data, menu entries or icons anywhere else. The app is portable (`app/src/main.rs`). All of these are gitignored: `data/` (the user's trips), `cache/` (map tiles), `target/`, `recordings/` (flight recordings from adsb.lol and OpenSky, kept for later), `work/` (old working files, only on this computer; nothing may depend on them), `byair-apk/`.

Run in `app/`. `core/` is the data: `cargo test -p tripview-core`.

- Linux: `cargo run --release`. Prefix `env -u DISPLAY` to prove it is native Wayland.
- Tests: `cargo test --lib`
- Android needs the NDK, `cargo-ndk`, and `app/android/local.properties` with `sdk.dir`:
  1. `ANDROID_NDK_HOME=/opt/android-ndk RUST_FONTCONFIG_DLOPEN=on cargo ndk -t arm64-v8a --platform 26 build --profile small --lib`, then copy only `../target/aarch64-linux-android/small/libgpui_trips.so` to `android/app/src/main/jniLibs/arm64-v8a/`.
     To try things, `--profile phone` builds only what changed (some 12 seconds); its library is in `phone/` instead of `small/`.
  2. In `app/android/`: `./gradlew assembleRelease`, on the installed JDK (27 works). The wrapper fetches the Gradle it names into `~/.gradle`, once: install none by hand. To go to a newer one: `./gradlew wrapper --gradle-version <version> --gradle-distribution-sha256-sum <its checksum>`, twice, so that the jar is the new one too. `planes/` and `logos/` are packed in, and unpacked at the start (`unpack` in `lib.rs`). Signed with the debug key for now.
- To photograph the app without a screen, or with the screen locked: `kwin_wayland --virtual --width 1300 --height 880 --no-lockscreen --socket name --exit-with-session target/release/gpui-trips`. `TRIP_SCRIPT=asks` shows all that is asked, `TRIP_SCRIPT=add` adds two flights, or those in `TRIP_FILE=file`, and with `TRIP_UNDO=1` takes them back: only on a copy of the data, with a copy of `files/` too. `TRIP_SIZE=420x900` makes the window narrow. `TRIP_SCRIPT=pass:<id of an item>` shows its ticket to share. `TRIP_SCRIPT=swipe` with `TRIP_SWIPE=x,y,x,y` draws a finger across the statistics.
- Without KDE, as in a cloud container: `Xvfb :77`, then `DISPLAY=:77 weston --backend=x11 --renderer=gl --width=1300 --height=880 --socket=name`, and the app with `env -u DISPLAY WAYLAND_DISPLAY=name`. It needs `libxkbcommon-dev`, `mesa-vulkan-drivers` and `fonts-inter`. Weston's headless backend has no seat, and GPUI stops without one. `TRIP_SCRIPT=licences` shows the licences.
- `GPUI_SHOT=/path/name`: create `/path/name.want` and the app saves its next frame there as raw pixels. `TRIP_SCRIPT=1` plays a fixed tour of the user's data and quits. `TRIP_SCRIPT=<id of an item>` shows that item. Pictures of it are private.

### Not solved yet

- The map may stay blank if the graphics device is reset, because it keeps the old one. Untested.
- Alerts and sync while the app is closed need Android code of our own.
- GPUI cannot show PDFs or HTML emails: they open in another program.

## Sync and API calls

- One file per device on the user's WebDAV server. A device writes only its own. Not encrypted: the server is.
- It is `sync/<device>.jsonl`: a line about the file, then one line per field: `{"id":"flight:8f3a…","field":"number","value":"XX 12","changed":"2030-03-01T10:00:00.000Z-000000-<device>"}`.
- Merge per field, newest stamp wins. Deleting is a write like any other. An edit made after a deletion brings the record back.
- **Whatever is downloaded is kept and synced**, airport facts too: each thing is fetched once, for all devices. Fetch only what the trips need.
- **Every API answer is saved as a record**, "not found" included, so no other device asks again.
- Before a call: look in the own copy, sync, mark the call as taken, check the shared monthly budget.
- No automatic calls while the sync server cannot be reached. The user can still force one.
- A finished flight is never asked about again once its final times are in.
- **Services:** the user's keys are in the data (`setting:key-<service>`), so every device has them, one shop at a time (`SHOPS` in `live.rs`). Only the password of the server is in the keyring of each device. aviationstack is the one in use: free, 100 questions a month, only flights of today, and its times are local though they say +00:00. AeroDataBox (three shops) knows days ahead and costs more. adsb.lol needs no key, for 500 questions a day: where a plane is now, which plane a transponder belongs to, and its track of the last day. Ask only `api.adsb.lol`: their website is for people and refuses programs. hexdb.io gives the transponder of a tail number.
- **The real track of a flight** (`app/src/track.rs`) is a file, named in `answer:track-<flight>`: cut to the flight, with everything the plane said, fetched while it flies and once after landing. The page of one flight shows it, coloured by height, and pointing at it tells all; pages with more flights show arcs. A track also gives take-off and landing. Older flights were filled in once, by hand, on 2026-12-26: the day of a plane is taken out of adsb.lol's archive on GitHub with some 50 MB, not whole days (`work/hist/ranges.py`: planes whose code ends alike lie together), its half-hourly files say who was where (`heat.py`, `who.py`), OpenSky's monthly lists give 2019 to 2022. `days_of_recordings` and `answers_fetched_by_hand` in `track.rs` put it all into the data. A flight added late is filled in by the app (`dig` in `ui_live.rs`): its track from the archive (`archive.rs`, from 17 February 2023 on, needs its tail number and hour, some 50 MB each, once, one at a time, not sooner than 36 hours after landing), and gate, terminal and belt with one question to AeroDataBox, for a year back (`late` in `live.rs`; a third of the month stays for flights to come). A new answer never takes away what an earlier one said (`kept` in `live.rs`).
- The answer about a flight is `answer:live-<flight>`, what was spent is `budget:<shop>-<month>`. `Data` lays the answer under the user's own fields; it is never copied into the flight.
- Malta Air (MW) and Buzz fly under Ryanair's number: MW 12 is asked for as FR12 (`numbers` in `live.rs`).
- `TRIP_KEY=file` puts a key from a file into the data, once. Key files (`credentials.json` for OpenSky, `aviationstack.json`) lie in this folder, gitignored. The app does not read them by itself.
- **Where a new station or hotel lies** (`app/src/places.rs`) is asked once of Nominatim, OpenStreetMap's search, with the user's consent: the name, for a hotel the address too, never whose trip or when. The answer is `answer:place-<place>`, and `Data` lays it under the place. A name that fits two spots, or one that no train could have reached in the time, stays off the map. Their rules (operations.osmfoundation.org/policies/nominatim) hold for every change here: at most one question a second, never the same twice, no search while typing, credit on the screen, and another service or none without a new version (`setting:places`, in the settings).
- **The weather** is Open-Meteo's: no key, free where nothing is sold, credit on the screen (CC BY 4.0), 10 000 questions a day for each address on the internet. It is told only a spot rounded to 0.1 degrees, never a day, but for the archive. `answer:weather-<lat>,<lon>` is asked again after 6 hours, and not shown after 36. Each day of a trip is kept for good in `answer:sky-<lat>,<lon>-<day>` (`keep` in `weather.rs`), with its hours, and shown even with the weather turned off: first as it was said to become, and once it is over as it was. The service gives up to 92 days back without being told a day, so trips of the last three months are filled in. Older ones come from its archive (`long_ago`, from 1940 on), up to 40 spots in one question, each once. It must be told the days, to which the user said yes on 2026-12-27; the settings say so. `TRIP_DEMO=folder cargo test --lib a_made_up_trip -- --ignored` writes a made-up trip with real weather, to look at the app without anyone's data.
- Files (PDFs, emails, logos, photos) are uploaded once, under the hash of their contents.
- Not synced: map tiles (large, free, not counted), and this device's own server login.
- To test first: whether the user's server supports conditional writes (the check in the settings says so), which marking a call as taken relies on.
- IDs are random and stable. Airports and airlines have their code (`place:XXX`, `company:XX`), files the hash of their contents: the same on every device.

What must differ from Shelfly:

- It merges whole records, newest wins. Here it is per field.
- It works out deletions by comparing with its last upload. Here they are written down when they happen.
- Its `SyncRemoteSource.read` returns null both for "file not found" and for a network error. Tell them apart.
- Its WebDAV client only handles text. Documents need binary upload.

## The user's data

In `data/`: `tripview.db`, `files/`, `sync/`, and `backup-old-format/`, the data as it was imported, with all originals. Private: never commit it or copy its contents into tracked files.

The originals are in `import/`, `byair_flights_export_*.csv` and `flightdiary_*.csv` (plane models and tail numbers, added once). They are gitignored, not backed up by git, and no longer read by anything. Never commit them, and never run `git clean -x`.

Tail numbers of past flights are looked up by hand, never by the app: adsb.lol has recordings of whole days, OpenSky answers by airport and day, from the middle of 2016 on (`work/hist/`). For earlier flights there is no source yet. Only sure ones are written, and only once the user has said yes.
