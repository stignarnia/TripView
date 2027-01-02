# TripView

> [!WARNING]
> This project was written with the help of AI.

> **Work in progress.** This README describes the finished app. Working today, on Linux and Android:
> trips, people, statistics, the map, live flight status, what may delay a flight, airports with their
> departures, arrivals and floors, adding and editing, documents, the weather, sync with a WebDAV server
> or Cloudreve, and with Cloudreve trips and statistics shared by link, comparing yourself with friends,
> and access for your own programs and assistants.
> **Not finished yet:** checked baggage, searching past
> flights in your own words, public holidays, other flights when yours is cancelled, rain and snow on
> the map, wind and turbulence, the weather reports of airports, signing in to Cloudreve on the phone
> itself (connect it from the PC with a QR code), and Google Drive, which is planned and not started.
> The [releases](https://github.com/stignarnia/TripView/releases) have an APK for Android and an AppImage for Linux.
> [`CLAUDE.md`](CLAUDE.md) tracks the real status, under "Order of work".

Your trips, on one beautiful map. Flights, trains, hotels, cars and everything in between, for you and the people you care about, on Linux and Android.

TripView is built around the **trip**, not the flight. Open one and you see the whole story: where you land, where you sleep, what you booked, who is coming, and what happens next.

## Screenshots

Every trip in these pictures is made up.

![The first page on Linux: the next trip, numbers and past trips beside the globe](screenshots/trips.png)

| A trip | A flight |
|---|---|
| ![A trip with its weather, money and days beside the map](screenshots/trip.png) | ![A flight with its plane, times and countdown](screenshots/flight.png) |

| Inside an airport | Statistics |
|---|---|
| ![The gates, shops and floors of Oslo airport on the map](screenshots/airport.png) | ![Countries and airports beside the globe with all flights](screenshots/statistics.png) |

A trip shared by link, as others see it in their browser, with nothing to install:

![A shared trip in a small browser window](screenshots/shared.png)

On Android:

| Trips | A trip | A flight | The seat map |
|---|---|---|---|
| ![The globe over the list of trips](screenshots/android-trips.png) | ![The map over a trip and its weather](screenshots/android-trip.png) | ![The plane and the ticket of a flight](screenshots/android-flight.png) | ![The seats of the plane, with the chosen one in blue](screenshots/android-seat.png) |

## What it does

### Every trip in one place

- **A globe that goes down to the street.** Spin the world, tap a trip, and fly down to the 3D buildings around your hotel.
- **A timeline beside the map.** Each day in order, with local times everywhere. Choose something in one and the other follows.
- **Rain, snow and clouds** on the map, with one button, and photos of the ground with another.
- **Your plane and your seat.** A drawing of the plane in its livery, often that very plane, and a map of its seats with yours.
- **What you need, when you need it.** Gate, seat, confirmation code or address at the top. Every other detail is one scroll away.
- **All kinds of travel.** Flights, trains, buses, ferries, transfers, cars, stays, activities and notes.
- **Your documents with it.** Tickets, boarding passes and confirmation emails sit next to the booking they belong to.

### Live flights

Delays, gates, terminals, baggage belts and actual times, with an alert when something changes. On Android alerts and reminders (check-in, boarding, leaving) come with the app closed too. Bring your own key for a flight data service: SkyLink, aviationstack or AeroDataBox, and their free plans are enough. With several keys they share the work, and where one has nothing left, the next is asked. Without one, everything else still works.

- **What may delay it.** From six hours before: whether its plane can be there in time, queues, closed runways, strikes and other notices, flights held back in the United States, and the weather. It says the least it will be late, never a guess, and the (i) shows in drawings how it gets there.
- **What the airline may owe you.** For a late or cancelled flight, by the law of each country that has one: the EU, Britain, Turkey, Canada, Israel, Thailand, Vietnam, Indonesia, Mexico, Colombia, Peru, Ecuador, Bolivia and Nigeria. In your own currency, with the rules of the countries it links and the day each was read.
- **Where the plane is.** One button opens the flight your plane is on now, with its track.
- **Another way there.** When a flight is cancelled or very late: the other flights to the same place, those with a stop on the way too.
- **Wind and turbulence.** How much the wind up there shortens or lengthens your flight, and warnings of turbulence on the way.
- **The last days of this flight.** One button shows which gate it usually had and how late it was. It says how many times you can still ask this month.
- **Public holidays.** A word when you leave on one, for queues and transport.
- **Any flight.** Type a number in the search, or press a line on the board of an airport. One that lands on the way and goes on, such as Dubai, Athens, Newark, shows all its legs.

### Airports

A page for each airport in the world: its departures and arrivals, how late things run now, its weather, runways and money. The reports pilots read, METAR and TAF, are there in plain words. Come close to it on the map to see its gates, shops and stairs, floor by floor, and let your phone take you there.

### Friends and family

- See who is travelling now and who is next, and follow their flights on the map.
- Each person has their own trips, seats, loyalty numbers and documents.
- Look back at the trips you took together.
- Add a trip that a friend shares by link: gates, times and delays keep themselves up to date, and you can put yourself on it too. Stop whenever you like, and the trip stays.
- Compare yourself with friends who use TripView too: countries, distance, hours in the air. Each of you shares a link to your statistics, which opens the very page you see yourself, and can take it back.

### Your travel history

Every flight and trip you ever took: distance, hours in the air, airports, airlines and countries. Your friends' flights stay out of your numbers. Share it as a card, and any journey as a ticket. Search it in your own words: "longest this year", "from Newark in business". No AI, and nothing leaves your device.

### What you say wins

What a flight service answers is shown only where you have said nothing. Whatever you type yourself always stays.

### Ask an assistant

With [Cloudreve](https://github.com/Dvorinka/cloudreve) as your server, an assistant of your choice can read your trips and answer questions about them, on your phone too, and, if you let it, add and change them: TripView tells you what was changed. The settings make a key for it, one that only reads or one that also edits, and take it back. This needs the Cloudreve of that link; the official one has no assistants. With Google Drive, connect the assistant to your Drive in its own settings: it may then see your other files there too, and you disconnect it in the same place. Either way, TripView's settings and your service keys stay closed to it. What it reads goes to the assistant you connect.

### Share a trip

One press makes a link to send with any app. Whoever opens it sees the trip on a map, with gates, delays and a countdown, and needs no app and no account. Who has TripView adds it to their own with one press. Names, seats, bookings, prices, notes and documents are not in it. It follows the trip until you stop sharing. This needs Google Drive, or Cloudreve reached over HTTPS.

### Make your own view

Your trips are plain files that any program can read: a widget, a script, a web page. [FORMAT.md](FORMAT.md) tells how, how a program gets in, and how it changes something.

## Your data stays yours

There is no TripView account and no TripView server. Your devices sync through a place of **your own**: your Google Drive, a WebDAV folder, such as Nextcloud's, or [Cloudreve](https://github.com/cloudreve/cloudreve). With Google Drive you just sign in, and TripView can open only its own files there.

- **Works offline.** Everything is stored on each device. Download a trip's maps before you go.
- **Nothing gets lost.** Change a hotel on your phone and a note on your laptop at the same time, and both changes stay.
- **Deleted by mistake?** Press Undo, and the trip is back with everything that was in it.
- **The floors of an airport** are asked once of OpenStreetMap (Overpass), when the map comes close to it. It is told where the airport is, and nothing else.
- **New stations and hotels** are looked up once at OpenStreetMap to put them on the map: the name, and for a hotel the address. Never whose trip it is, nor when. You can turn this off in the settings.
- **Sparing with your keys.** Every answer from a flight data service is shared between your devices, so none of them asks twice. The settings show what each service says is left, and the app stops before it runs out.

> [!IMPORTANT]
> The files on your server or Google Drive are not encrypted by TripView. They contain booking codes, names and your service keys, so use a place you trust, and a server over HTTPS. A plain `http://` address works only for a server in your own network or VPN. On Android 17 and later, the app asks for permission to reach a server in your local network.
>
> Sync is not a backup: a deletion reaches every device. **Settings → Export and import** puts everything into one zip
> file, also what is only on your server or Google Drive, and takes it in again. It works without a server too. The file is not encrypted.

## Install

Download the newest version from the [releases](https://github.com/stignarnia/TripView/releases).

- **Android** 8 or later, 64-bit ARM: open the `.apk` on your phone.
- **Linux**, 64-bit PC (x86_64), with Wayland: put the `.AppImage` in a folder of its own, make it executable and open it. Your trips are kept in the folder `data` beside it. To update, put the new file in the same folder.

## Getting started

1. Open TripView and press **+**. Paste a confirmation email, drop in a PDF, a wallet pass (`.pkpass`) or a picture of a boarding pass, type a flight number, or fill it in yourself. On the phone you can also share a file from another app with TripView.
2. To use more than one device, open **Settings → Sync** on the first and sign in with Google, enter your WebDAV address and login, or sign in to your Cloudreve, where an admin registers TripView once.
   With Google Drive, sign in with the same account on every other device. With WebDAV and Cloudreve there is nothing to type there, whichever is the PC and whichever the phone:
   - On the one that syncs, press **Connect a new device**. It shows a QR code, with a key to copy below it.
   - On the new one, press **Connect to another device** and scan the QR code, or paste the key.

   Each QR code works once and expires after ten minutes. Generating a new one invalidates the previous one. With Cloudreve, your sign-in is stored encrypted on your own server until the new device picks it up. With WebDAV, the QR code contains your server password, so do not share it.
   Signing out on one device leaves the others signed in.
3. For live flights, open **Settings → Flights to come** and enter your key once. Your other devices receive it through sync.

### Finding your way on the map

| | Mouse | Touch |
|---|---|---|
| Move | Drag | One finger |
| Zoom | Scroll | Pinch, or double-tap |
| Turn and tilt | Right-drag | Two fingers: twist to turn, slide up or down to tilt |
| Face north again | Click the compass | Tap the compass |

## Build it yourself

TripView is written in Rust and runs as native code on both systems, straight on Wayland on Linux. You need a current Rust toolchain and a GPU with Vulkan or OpenGL.

```sh
./install.sh
```

This builds TripView and adds it to your menu. The program and your trips stay in this folder, so keep it. Run it again to update. `./install.sh --dev` does the same with a quicker build, to try changes. `./install.sh --uninstall` removes the program, the menu entry and the icon, and leaves your trips.

To run it without installing: `cd app`, then `cargo run --profile linux-release`.

For Android you also need the Android SDK and NDK, a current JDK and `cargo-ndk`. Gradle comes by itself, through `gradlew`. The exact steps are in [CLAUDE.md](CLAUDE.md).

| Folder | What is in it |
|---|---|
| `app/` | The app: screens, map and animations |
| `core/` | The data: trips, people, and how devices agree |
| `web/` | The page that opens shared links: the same app, for the browser |
| `planes/`, `seats/`, `logos/` | Drawings of planes, seat maps, and logos of airlines and railways |
| `tools/` | Scripts that draw planes, make seat maps, find your phone and run the Android app on the PC |
| `vendor/` | Libraries adapted for TripView. Where each is from, and why, is in [Cargo.toml](Cargo.toml) |

Run the tests with `cargo test`.

## Thanks to

- [GPUI](https://github.com/zed-industries/zed), the interface toolkit from the makers of Zed
- [gpui-maps](https://github.com/swatmobility/gpui-maps), the map engine
- [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile), GPUI on Android
- [OpenFreeMap](https://openfreemap.org), [OpenMapTiles](https://www.openmaptiles.org) and [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors, for the maps
- [EOxCloudless](https://cloudless.eox.at) by EOX IT Services GmbH (contains modified Copernicus Sentinel data 2025, CC BY-NC-SA 4.0), for the photos of the ground
- [EUMETSAT](https://view.eumetsat.int) (contains modified EUMETSAT Meteosat data, CC BY 4.0), for the clouds
- [Open-Meteo](https://open-meteo.com), for the weather, CC BY 4.0
- [Overpass API](https://overpass-api.de), for the floors of airports, out of OpenStreetMap (ODbL)
- [Nominatim](https://nominatim.org), OpenStreetMap's search, for where stations and hotels lie ([its rules](https://operations.osmfoundation.org/policies/nominatim/))
- [rxing](https://github.com/rxing-core/rxing), for bar codes, Apache-2.0, and [pdf-extract](https://github.com/jrmuizel/pdf-extract), for the words in PDFs, MIT
- [Material Design Icons](https://github.com/google/material-design-icons) by Google, Apache-2.0
- [Inter](https://github.com/rsms/inter), the font, SIL Open Font License
- [Julien Scavini](https://creativecommons.org/licenses/by-sa/3.0/), for the drawings behind the Airbus A320 family and the Boeing 737-800, CC BY-SA 3.0
- [Unicode CLDR](https://cldr.unicode.org), for the names of countries and currencies
- [Natural Earth](https://www.naturalearthdata.com), for the outline of the continents on the card to share. Public domain.
- [adsb.lol](https://adsb.lol), for where planes are and the way they flew ([ODbL](https://opendatacommons.org/licenses/odbl/))
- [CarrySizer](https://carrysizer.com/open-data/), for what each airline lets you take on board, CC BY 4.0
- [Wikidata](https://www.wikidata.org), for the websites of the airlines, CC0
- The [Bank of Italy](https://tassidicambio.bancaditalia.it), for the exchange rates of some 170 currencies. Sums worked out with them are the app's own, not the bank's
- [Israel Central Bureau of Statistics](https://www.cbs.gov.il/en/Pages/Enduser-license.aspx), for the prices by which the compensation of Israel's law rises every year
- [Aviation Weather Center](https://aviationweather.gov) (public domain) and the [FAA](https://nasstatus.faa.gov), for what may delay a flight
- [Virtual Radar Server](https://github.com/vradarserver/standing-data)'s list of routes, for where a plane in the air goes. CC0.
- [OurAirports](https://ourairports.com/data/), for the airports, and [timezone-boundary-builder](https://github.com/evansiroky/timezone-boundary-builder), for their time zones (from OpenStreetMap, [ODbL](https://opendatacommons.org/licenses/odbl/))

## Licence

[MIT](LICENSE). The libraries in `vendor/` keep their own licences. The logos in `logos/` belong to their companies and are not under MIT: see [their notice](logos/LICENSE).
