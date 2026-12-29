//! What lies where on the server, so that a device need not hold everything.
//! `now` is always on every device: settings, people, trips under way and to come, and all that no other parcel takes.
//! A trip that is over goes, with all that belongs to it, into the parcel of its year (`2024`); flights that were only looked at into one for each airport and month (`LIN-2026-12`).
//! Every device works this out by itself, from what is written in the records and from the day.
use crate::{Record, kinds};
use jiff::{ToSpan, civil::Date};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const NOW: &str = "now";
/// A trip is still at hand for these days after its end: for a late invoice, and for clocks that disagree.
const AFTER: i64 = 7;

/// The parcels of each record. One that belongs to several things, such as a booking, is in the parcel of each.
pub type Homes = BTreeMap<String, BTreeSet<String>>;

/// Whether these are flights that were only looked at: such parcels are many, and are listed only where they are needed.
pub fn is_looked(parcel: &str) -> bool { parcel.contains('-') }
pub fn is_year(parcel: &str) -> bool { parcel.len() == 4 && parcel.bytes().all(|b| b.is_ascii_digit()) }
pub fn is_name(parcel: &str) -> bool { !parcel.is_empty() && parcel.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') }
/// The parcel of the flights looked at from an airport in the month of a day.
pub fn looked(airport: &str, day: Date) -> String { format!("{airport}-{}", day.strftime("%Y-%m")) }

pub fn of_trip(trip: &Record, today: Date) -> String {
    let day = |f: &str| trip.text(f)?.parse::<Date>().ok();
    match day("end").or_else(|| day("start")) { Some(end) if end < today.saturating_sub(AFTER.days()) => format!("{:04}", end.year()), _ => NOW.into() }
}
/// `flight:board-<number>-<day>-<airport>`
fn of_looked(id: &str) -> Option<String> {
    let mut p = id.strip_prefix("flight:board-")?.rsplitn(5, '-');
    let (airport, _, m, y) = (p.next()?, p.next()?, p.next()?, p.next()?);
    let out = format!("{airport}-{y}-{m}");
    (is_name(&out) && is_year(y)).then_some(out)
}
/// The documents and pictures a record speaks of, wherever in it.
pub fn files_in(r: &Record) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut find = |text: &str| for (at, _) in text.match_indices("file:") { if let Some(h) = text.get(at + 5..at + 69) && h.bytes().all(|b| b.is_ascii_hexdigit()) { out.insert(format!("file:{h}")); } };
    for f in r.fields() { find(f); if let Some(v) = r.get(f) { match v.as_str() { Some(t) => find(t), None if v.is_object() || v.is_array() => find(&v.to_string()), None => {} } } }
    if r.kind() == "file" { out.remove(&r.id); }
    out
}

/// Where each record belongs. The deleted ones too: what they say of themselves is still there, and the others must hear of it.
pub fn homes(all: &[Record], today: Date) -> Homes {
    let now = || BTreeSet::from([NOW.to_string()]);
    let mut out = Homes::new();
    let day = |r: &Record, f: &str| r.text(f).and_then(|t| t.parse::<Date>().ok());
    let mut spans = vec![];
    for t in all.iter().filter(|r| r.kind() == "trip") {
        let p = of_trip(t, today);
        if let Some(a) = day(t, "start").or(day(t, "end")) { spans.push((a, day(t, "end").unwrap_or(a), p.clone())) }
        out.insert(t.id.clone(), BTreeSet::from([p]));
    }
    // The flights by what follows "flight:", for the answers are named after that.
    let mut flights: HashMap<&str, BTreeSet<String>> = HashMap::new();
    let mut bookings: HashMap<&str, BTreeSet<String>> = HashMap::new();
    for r in all.iter().filter(|r| kinds::kind(r.kind()).is_some_and(|k| k.item)) {
        let home = match r.text("trip") { Some(t) => out.get(t).cloned().unwrap_or_else(now), None => of_looked(&r.id).map_or_else(now, |p| [p].into()) };
        // The weather of its day goes with a flight in no trip.
        if let (None, Some(p)) = (r.text("trip"), of_looked(&r.id)) && let Some(z) = r.moment("arrives").or(r.moment("departs")).map(|m| m.local.date()) { spans.push((z, z, p)) }
        if let Some(short) = r.id.strip_prefix("flight:") { flights.insert(short, home.clone()); }
        if let Some(b) = r.text("booking") { bookings.entry(b).or_default().extend(home.iter().cloned()) }
        out.insert(r.id.clone(), home);
    }
    for r in all.iter().filter(|r| !out_has(&out, r) && r.kind() != "file").collect::<Vec<_>>() {
        let home = match r.kind() {
            "booking" => bookings.get(r.id.as_str()).cloned(),
            "answer" => of_answer(&r.id, &flights, &spans),
            _ => None,
        };
        out.insert(r.id.clone(), home.unwrap_or_else(now));
    }
    // A document is where what it hangs on is. An email has papers of its own.
    let mut files: HashMap<String, BTreeSet<String>> = HashMap::new();
    for r in all.iter().filter(|r| r.kind() != "file") { for f in files_in(r) { files.entry(f).or_default().extend(out[&r.id].iter().cloned()) } }
    let inner: Vec<(&str, BTreeSet<String>)> = all.iter().filter(|r| r.kind() == "file").map(|r| (r.id.as_str(), files_in(r))).filter(|f| !f.1.is_empty()).collect();
    for _ in 0..3 { for (of, papers) in &inner { if let Some(h) = files.get(*of).cloned() { for p in papers { files.entry(p.clone()).or_default().extend(h.iter().cloned()) } } } }
    for r in all.iter().filter(|r| r.kind() == "file") { out.insert(r.id.clone(), files.remove(&r.id).unwrap_or_else(now)); }
    out
}
fn out_has(out: &Homes, r: &Record) -> bool { out.contains_key(&r.id) }
fn of_answer(id: &str, flights: &HashMap<&str, BTreeSet<String>>, spans: &[(Date, Date, String)]) -> Option<BTreeSet<String>> {
    let (what, of) = id.strip_prefix("answer:")?.split_once('-')?;
    match what {
        "track" | "board" | "delay" | "legs" => flights.get(of).cloned(),
        "live" => flights.get(of.rsplit_once('-')?.0).cloned(),
        // The weather and the money of a day belong to the trips of that day.
        "sky" | "rates" => {
            let day: Date = of.get(of.len().checked_sub(10)?..)?.parse().ok()?;
            let all: BTreeSet<String> = spans.iter().filter(|(a, z, _)| a.saturating_sub(1.day()) <= day && day <= z.saturating_add(1.day())).map(|s| s.2.clone()).collect();
            (!all.is_empty()).then_some(all)
        }
        _ => None,
    }
}
/// The documents that every device has at hand: all of `now`, but for the floors of airports, which are fetched where they are looked at.
pub fn at_hand(all: &[Record], homes: &Homes) -> BTreeSet<String> {
    let here = |r: &&Record| !r.is_deleted() && homes.get(&r.id).is_some_and(|h| h.contains(NOW));
    let floors = |r: &&Record| r.id.starts_with("answer:floors-");
    let other: BTreeSet<String> = all.iter().filter(here).filter(|r| !floors(r)).flat_map(files_in).collect();
    let rooms: BTreeSet<String> = all.iter().filter(floors).flat_map(files_in).filter(|f| !other.contains(f)).collect();
    all.iter().filter(here).filter(|r| r.kind() == "file" && !rooms.contains(&r.id)).map(|r| r.id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Store;
    use serde_json::json;
    #[test]
    fn everything_goes_along_with_its_trip() {
        let (one, two, three) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
        let (f1, f2, f3) = (format!("file:{one}"), format!("file:{two}"), format!("file:{three}"));
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (t, a, b) in [("trip:old", "2024-12-30", "2025-01-03"), ("trip:new", "2030-03-01", "2030-03-08"), ("trip:older", "2024-05-01", "2024-05-02")] { e.set(t, "start", a)?; e.set(t, "end", b)? }
            e.set("trip:open", "name", "No days yet")?;
            for (i, t, b) in [("flight:1", "trip:old", "booking:1"), ("flight:2", "trip:new", "booking:2"), ("stay:1", "trip:old", "booking:2")] { e.set(i, "trip", t)?; e.set(i, "booking", b)? }
            for b in ["booking:1", "booking:2", "booking:3"] { e.set(b, "code", "X")? }
            e.set("booking:1", &format!("files/{f1}"), json!({ "sort": "ticket" }))?; e.set(&f1, "name", "Mail")?; e.set(&f1, &format!("files/{f2}"), true)?; e.set(&f2, "name", "Paper")?; e.set(&f3, "name", "Way")?;
            for a in ["answer:live-1-skylink", "answer:delay-1", "answer:legs-1", "answer:board-9", "answer:plane-X-Y", "answer:sky-45.5,-9.2-2024-12-31", "answer:sky-45.5,9.2-2029-01-01", "answer:rates-2024-12-31"] { e.set(a, "answer", 1)? }
            e.set("answer:track-1", "answer", json!({ "file": f3 }))?;
            e.set("flight:board-SN3146-2026-12-28-LIN", "number", "SN3146")?; e.set("answer:board-board-SN3146-2026-12-28-LIN", "answer", 1)?;
            e.set("place:LIN", "code", "LIN")?; e.set("submarine:1", "depth", 4)
        }).unwrap();
        s.edit(|e| e.delete("trip:older")).unwrap();
        let all = s.records().unwrap();
        let h = homes(&all, "2030-01-01".parse().unwrap());
        let at = |id: &str| h[id].iter().map(String::as_str).collect::<Vec<_>>().join(" ");
        for (id, home) in [("trip:old", "2025"), ("trip:new", "now"), ("trip:open", "now"), ("trip:older", "2024"), ("flight:1", "2025"), ("stay:1", "2025"), ("booking:1", "2025"), ("booking:2", "2025 now"), ("booking:3", "now"), (&f1, "2025"), (&f2, "2025"), (&f3, "2025"),
            ("answer:live-1-skylink", "2025"), ("answer:track-1", "2025"), ("answer:delay-1", "2025"), ("answer:legs-1", "2025"), ("answer:board-9", "now"), ("answer:plane-X-Y", "now"), ("answer:sky-45.5,-9.2-2024-12-31", "2025"), ("answer:sky-45.5,9.2-2029-01-01", "now"), ("answer:rates-2024-12-31", "2025"),
            ("flight:board-SN3146-2026-12-28-LIN", "LIN-2026-12"), ("answer:board-board-SN3146-2026-12-28-LIN", "LIN-2026-12"), ("place:LIN", "now"), ("submarine:1", "now")] { assert_eq!(at(id), home, "{id}") }
        assert!(at_hand(&all, &h).is_empty());
        // It stays at hand for a week after its end.
        assert_eq!((homes(&all, "2030-03-15".parse().unwrap())["trip:new"].first().unwrap().as_str(), homes(&all, "2030-03-16".parse().unwrap())["trip:new"].first().unwrap().as_str()), ("now", "2030"));
    }
}
