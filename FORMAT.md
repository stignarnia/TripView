# The files of TripView

TripView keeps your trips as plain JSON files on your own server. The same files are in the zip that **Settings → Export and import** makes.
Read them with whatever you like, and make your own view of your trips: a widget, a script, a web page, an assistant.
Nothing in them has to be worked out from TripView's code. This page describes version **2** of the format.

**Only read them.** Change trips in the app: a program that writes here can damage what your devices agree on.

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
| `taken/` | Notes of the devices to each other. Of no interest |

The names end in `.json`. In the name of a trip's file, `now` means that the trip is under way, to come, or ended no more than 7 days ago. After that the year stands there: `trips/2030-8f3a….json`. So a file changes its name once: go by the list, or by the `id`.

**On a WebDAV server each device writes files of its own**, with its name in them: `trips/now-8f3a….4d7c12ab.json`. Read all the files that begin alike, and of each field take the one whose `changed` is the greatest, compared as text. Two that are equal in `changed` are the same.
On Cloudreve and in the zip there is one file, and nothing to compare.

## The list

```json
{
  "tripview": 2,
  "app": "0.3.0",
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
- **An assistant** reads it over the MCP server of Cloudreve: **Settings → Sync → AI assistants** gives the address and a key that can only read, and does not open `settings/`.
- **A program that cannot sign in**, such as a widget, needs the private link that **Settings → Sync → Private link** makes on Cloudreve. It opens a list like `common/trips.json`, in which each trip has a `link` of its own. Any web page may read them. Behind the links are copies, written again whenever the trip changes, and deleted when you take the link back.
  Whoever has that link reads everything, booking codes too, until you take it back.

## A trip

```json
{
  "tripview": 2,
  "app": "0.3.0",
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

All kinds with all their fields are in [`core/src/kinds.rs`](core/src/kinds.rs).

## Shared statistics

**Statistics → Share my statistics** writes one more file into `shared/`, for friends who compare themselves with you. It holds totals, and nothing they were counted from: no dates, flight numbers, trips, seats or other people.

```json
{
  "tripview": 2,
  "app": "0.3.0",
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
