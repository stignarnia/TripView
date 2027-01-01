# The files of TripView

TripView keeps your trips as plain JSON files on your own server. The same files are in the zip that **Settings → Export and import** makes.
Read them with whatever you like, and make your own view of your trips: a widget, a script, a web page, an assistant.
Nothing in them has to be worked out from TripView's code. This page describes version **2** of the format. TripView keeps a copy of it on the server, in `common/FORMAT.md`.

## If you are an assistant

You are here to help with the trips, so answer about those and not about the server.

- All paths on this page are inside `cloudreve://my/TripView/`: the list of trips is `cloudreve://my/TripView/common/trips.json`. Your key opens `trips/`, `common/` and `files/`, and `changes/` if it can write. Everything above these folders is refused, so do not list it.
- Begin with `read_text` on `common/trips.json`. Then read only the trips you need, each at the path in its `file`.
- `person:me` is the user you are talking to. Of a field, show its `value`. Leave out what is under `deleted`.
- Times are those of the clock at that place. Say so where two places differ.
- **To change something, write a new file into `changes/`** ([how](#changing-something)). Never write, rename or delete anything in the other folders. Ask the user before you change or delete something.

**Only read the files.** To change something, leave a file in [`changes/`](#changing-something): a program that writes into the other files can damage what your devices agree on.

## Where to find what

| File | What is in it |
|---|---|
| `common/trips.json` | The list of all trips, newest first. **Start here.** |
| `trips/…` | One file for each trip, with everything that belongs to it |
| `common/people`, `places`, `companies` | People, airports, stations and hotels, airlines and other companies |
| `common/planes` | What is known of single planes, by tail number |
| `common/years` | Short lines about each year that is over. `mine` holds your own totals, as in [shared statistics](#shared-statistics) |
| `common/more-…` | What belongs to no single trip: weather by place and day, exchange rates |
| `looked/…` | Flights that were only looked at, by airport and month |
| `settings/settings` | Settings, **and the keys of the flight services**: never give this one away |
| `files/<hash>` | Documents, pictures, flight tracks and airport floors, as they are |
| `shared/` | What is open to whoever has its link: trips shared with other people, in the format of `trips/` but only with what others may see, and when it was `updated`, [shared statistics](#shared-statistics), and, while there is a private link, a list and a copy of each trip for it |
| `changes/` | Where programs leave [what they want changed](#changing-something). TripView does it and takes the file away |
| `taken/` | Notes of the devices to each other. Of no interest |

The names end in `.json`. In the name of a trip's file, `now` means that the trip is under way, to come, or ended no more than 7 days ago. After that the year stands there: `trips/2030-8f3a….json`. So a file changes its name once: go by the list, or by the `id`.

**On a WebDAV server each device writes files of its own**, with its name in them: `trips/now-8f3a….4d7c12ab.json`. Read all the files that begin alike, and of each field take the one whose `changed` is the greatest, compared as text. Two that are equal in `changed` are the same.
On Cloudreve and in the zip there is one file, and nothing to compare.

## The list

```json
{
  "tripview": 2,
  "app": "0.0.7",
  "trips": [
    {
      "id": "trip:8f3a", "name": "Lisbon", "start": "2030-03-01", "end": "2030-03-08",
      "owner": "person:me",
      "people": [{ "id": "person:me", "name": "Ann" }],
      "file": "trips/now-8f3a.json"
    }
  ]
}
```

`person:me` is the user of the app. A trip of friends has another `owner`. `start` and `end` may be `null`.
On WebDAV, `file` is what the names of the trip's files begin with.

## How to get in

- **A program that can sign in** reads the folder over WebDAV, or over the API of Cloudreve.
- **An assistant** uses the MCP server of Cloudreve, which only the [Dvorinka edition](https://github.com/Dvorinka/cloudreve) has: **Settings → Sync → AI assistants** gives the address and a key, **Read only** or **Read and edit**, which never opens `settings/`. Tell it to read `common/FORMAT.md` first.
- **A program that cannot sign in**, such as a widget, needs the private link that **Settings → Sync → Link for other apps** makes on Cloudreve. It opens a list like `common/trips.json`, in which each trip has a `link` of its own. Any web page may read them. Behind the links are copies, written again whenever the trip changes, and deleted when you take the link back.
  Whoever has that link reads everything, booking codes too, until you take it back.
- **To change something without signing in**, make that link with **Read and edit** (the Dvorinka edition again). Its list then has an address in `changes`, beside `trips`, [which takes your changes](#without-signing-in) and shows nothing. A link that is **Read only** has no `changes`.

## Changing something

Put a file of your own, with a name nobody had before that ends in `.json`, into `changes/`:

```json
{
  "changes": [
    { "id": "trip:rome-2030", "name": "Rome" },
    { "id": "flight:rome-out", "trip": "trip:rome-2030", "number": "AZ 2011", "airline": "company:AZ", "from": "place:LIN", "to": "place:FCO",
      "departs": "2030-05-02T09:00:00", "arrives": "2030-05-02T10:10:00", "people/person:me/seat": "12A" },
    { "id": "stay:rome", "trip": "trip:rome-2030", "name": "Hotel Roma", "arrives": "2030-05-02", "departs": "2030-05-05", "note": "Late check-in" }
  ]
}
```

- Each thing has its `id` and only the fields that are to change. `null` empties a field. `"deleted": true` deletes the thing, and a trip with all that is in it.
- **A new thing** gets an `id` you make up: its kind, a colon, and letters, digits, `-` or `_`. A trip, person, place or company needs a `name`. What is in a trip needs its `trip` and when it begins.
- Fields and what they take are in [the table](#all-fields). A time is as it stands on the ticket, or `{"local": "…", "zone": "Europe/Rome"}`; a day alone where the hour is not known. Without a `zone` it is that of the place.
- Airports are `place:` and their three letters, airlines `company:` and their two: these need not be made.
- Who is not said to be on a new thing (`"people/person:me": true`) is taken to be everyone on its trip. The days of the trip grow by themselves.
- All of a file is done, or nothing of it. At most 300 things and 256 KB.

TripView does it the next time it runs on any device, tells the user, who can undo it, and takes the file away. If something is wrong, `<name>.refused.json` lies there instead for a day, with the reason in `why`. A trip of a past year is changed by a device that has that year.

### Without signing in

Open the private link, take the address in `changes`, add the name of your file to its end, and send the file there:

```sh
curl -X PUT -H 'Content-Type: application/octet-stream' --data-binary @rome.json '<changes>rome-8f3a.json'
```

**A web page** can read through the link, but it can send changes only if the admin of the Cloudreve allows its address, in `data/conf.ini` or with the variable `CR_CONF_CORS.AllowOrigins`, and starts Cloudreve again:

```ini
[CORS]
AllowOrigins = https://my-page.example.org
```

Then it sends the file in two steps, for browsers refuse the single one above even so:

```js
async function change(changes, name, what) {
  const to = new URL(changes), upload = to.origin + '/api/v4/file/upload', body = new TextEncoder().encode(JSON.stringify(what));
  const ask = async (url, how) => { const a = await (await fetch(url, how)).json(); if (a.code) throw new Error(a.msg); return a.data; };
  const s = await ask(upload, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ uri: to.searchParams.get('uri') + name, size: body.length, last_modified: Date.now() }) });
  await ask(`${upload}/${s.session_id}/0`, { method: 'POST', headers: { 'Content-Type': 'application/octet-stream' }, body });
}
```

## A trip

```json
{
  "tripview": 2,
  "app": "0.0.7",
  "trip": { "id": "trip:8f3a", "kind": "trip", "name": { "value": "Lisbon", "by": "you", "changed": "…" } },
  "items": [
    {
      "id": "flight:77c1", "kind": "flight",
      "number": { "value": "XX 12", "by": "you", "changed": "2030-02-01T10:00:00.000Z-000000-4d7c12ab" },
      "to": { "value": "place:LIS", "name": "Lisbon", "by": "you", "changed": "…" },
      "departs": { "value": { "local": "2030-03-01T10:00:00", "zone": "Europe/Rome" }, "by": "you", "changed": "…" },
      "departs_expected": { "value": { "local": "2030-03-01T10:25:00", "zone": "Europe/Rome" }, "by": "skylink", "changed": "…" },
      "from_gate": { "value": "B2", "by": "you", "changed": "…", "others": { "skylink": "C9" } },
      "people/person:me/seat": { "value": "12A", "by": "you", "changed": "…" },
      "answers": { "skylink": { "asked": "…", "gave": ["departs_expected", "from_gate"], "changed": "…" } }
    }
  ],
  "bookings": [], "documents": [], "records": [], "deleted": []
}
```

- `items` are sorted by time: `flight`, `train`, `bus`, `ferry`, `transfer`, `car`, `stay`, `activity`, `note`.
- `bookings` have the codes, `documents` the names of the files of this trip. One that belongs to two trips is in both.
- `records` is all else about this trip, such as what may delay a flight.
- `deleted` is what was deleted. Leave it out of what you show.
- A part that would be empty is left out.

## A field

| | |
|---|---|
| `value` | The one to show, already chosen: what the user said, else what a service said |
| `name` | What the value is called, where it is the `id` of a place, a person or a company |
| `by` | Who said it: `you`, `skylink`, `aviationstack`, `aerodatabox`, or `track` for what the plane itself sent |
| `changed` | When: a time in UTC, a counter and the device |
| `others` | What services said, where another value counts |
| `emptied` | The user emptied this field then, and a service has filled it |

A `value` that is `null` is empty: show nothing.

- **Times** are local to the place, with its time zone. Where only the day is known, `local` is a day alone: `2030-03-01`.
- `departs` and `arrives` are as planned, `…_expected` as they are expected, `departed`, `took_off`, `landed` and `arrived` as they were. The delay is the difference: it is not in the file.
- **Who is on it** is in fields of its own: `people/<person>` is `true`, `people/<person>/seat` is their seat. `seat_type` (`window`, `middle`, `aisle`) and `seat_special` (such as `more legroom, exit row`, or `none` where the user took away what the map says) are there only where the user said it: else TripView takes them from the map of the plane.
- `files/<document>` is `true` for each document. Its file is `files/<hash>`: the `id` without `file:`.
- `booking` is the `id` of one in `bookings`.
- What can be worked out is not in the files: durations, nights, distances, countdowns, what is next.

## All fields

What is not said to be something else is a text. **day** is `2030-03-01`, **time** is as above, **money** is `{"amount": 120, "currency": "EUR"}`. Travellers are `people/<person>`: `true`, and documents `files/<document>`: `true`.

| Kind | Fields |
|---|---|
| `trip` | `name`, `owner` (id of a person), `start` (day), `end` (day), `destination` (id of a place), `purpose` (leisure / business / other), `note`, `cover` (id of a file) |
| `flight` | `number`, `airline` (id of a company), `operator` (id of a company), `codeshare`, `status`, `cancelled` (true / false), `from` (id of a place), `from_terminal`, `from_gate`, `check_in`, `boarding` (time), `departs` (time), `departs_expected` (time), `departed` (time), `took_off` (time), `to` (id of a place), `to_terminal`, `to_gate`, `belt`, `arrives` (time), `arrives_expected` (time), `landed` (time), `arrived` (time), `purpose` (leisure / business / other), `aircraft`, `registration`, `picture` (id of a file), `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `train` | `service`, `number`, `company` (id of a company), `status`, `cancelled` (true / false), `from` (id of a place), `from_platform`, `departs` (time), `departs_expected` (time), `departed` (time), `to` (id of a place), `to_platform`, `arrives` (time), `arrives_expected` (time), `arrived` (time), `coach`, `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `bus` | `service`, `number`, `company` (id of a company), `status`, `cancelled` (true / false), `from` (id of a place), `from_platform`, `departs` (time), `departs_expected` (time), `departed` (time), `to` (id of a place), `to_platform`, `arrives` (time), `arrives_expected` (time), `arrived` (time), `coach`, `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `ferry` | `service`, `number`, `company` (id of a company), `status`, `cancelled` (true / false), `from` (id of a place), `from_platform`, `departs` (time), `departs_expected` (time), `departed` (time), `to` (id of a place), `to_platform`, `arrives` (time), `arrives_expected` (time), `arrived` (time), `coach`, `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `transfer` | `service`, `number`, `company` (id of a company), `status`, `cancelled` (true / false), `from` (id of a place), `from_platform`, `departs` (time), `departs_expected` (time), `departed` (time), `to` (id of a place), `to_platform`, `arrives` (time), `arrives_expected` (time), `arrived` (time), `coach`, `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `car` | `company` (id of a company), `car_type`, `details`, `cancelled` (true / false), `from` (id of a place), `departs` (time), `to` (id of a place), `arrives` (time), `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `stay` | `name`, `place` (id of a place), `arrives` (time), `departs` (time), `cancelled` (true / false), `room`, `room_type`, `rooms` (number), `guests` (number), `door`, `wifi`, `phone`, `website` (link), `summary`, `about`, `stars` (number), `score` (number), `reviews` (number), `picture` (id of a file), `booking` (id of a booking), `note`, `trip` (id of a trip) |
| `activity` | `name`, `type`, `place` (id of a place), `arrives` (time), `departs` (time), `phone`, `website` (link), `cancelled` (true / false), `booking` (id of a booking), `note`, `picture` (id of a file), `trip` (id of a trip) |
| `note` | `name`, `note`, `arrives` (time), `place` (id of a place), `trip` (id of a trip) |
| `booking` | `code`, `reference`, `booked` (day), `cancelled` (true / false), `site` (id of a company), `phone`, `price` (money), `payment`, `policies`, `note` |
| `company` | `name`, `code`, `phone`, `website` (link), `logo` (id of a file), `note` |
| `person` | `name`, `first`, `last`, `relation`, `picture` (id of a file), `colour`, `birthday` (day), `follow` (true / false), `phone`, `email`, `loyalty`, `note`, `home` (id of a place) |
| `place` | `name`, `type`, `code`, `city`, `nearest_airport`, `country`, `address`, `at` ([longitude, latitude]), `zone`, `phone`, `website` (link), `note` |
| a traveller, under `people/<person>/` | `seat`, `seat_type` (window / middle / aisle), `seat_special`, `coach`, `cabin` (economy / premium economy / business / first), `ticket`, `loyalty`, `boarding_pass` (id of a file), `group` |

## Shared statistics

**Statistics → Share my statistics** writes one more file into `shared/`, for friends who compare themselves with you. It holds your totals, and the flights they were counted from, for the link opens the statistics page of TripView itself. The flights are in `records` and `items`, as in a trip, with their dates, numbers, airports, planes and delays, your class, the kind of seat and the purpose. Names of trips, seat numbers, bookings, notes and other people are not in it. Friends who compare keep only the totals.

```json
{
  "tripview": 2,
  "app": "0.0.7",
  "updated": "2030-03-08T19:20:00Z",
  "statistics": {
    "name": "Ann",
    "years": [
      {
        "year": 2030, "flights": 2, "km": 3370, "minutes": 340, "untimed": 0,
        "countries": [{ "code": "IT", "name": "Italy" }, { "code": "PT", "name": "Portugal" }],
        "airports": [{ "code": "LIN", "name": "Milano Linate" }, { "code": "LIS", "name": "Lisbon" }],
        "airlines": [{ "code": "TP", "name": "TAP" }],
        "routes": [{ "between": ["LIN", "LIS"], "flights": 2 }]
      }
    ]
  }
}
```

- `name` is what you chose to be called there. `years` begins with the newest, and has only years in which you flew.
- Only flights already flown count. `minutes` is their time from gate to gate, as planned; `untimed` is how many flights are not in it, for their duration is not known.
- `routes` says how many flights there were between two airports, either way. Files written before 31 December 2026 lack it.
- What has no `code` has only a `name`. The names of countries are in English.
- To count several years, add up the numbers, but join the lists: the same country may be in each.

## What you can rely on

- Fields and kinds are **added, never changed in meaning**. Pass over what you do not know.
- `tripview` is the version of the format. It goes up only if something you may rely on becomes another.
- A file that would not come back exactly the same has one list `plain` in place of the parts above: `{ "id", "field", "value", "changed" }` for each field. No trip needs it today.
- Files are fresh as of the last time the app ran on one of your devices.
