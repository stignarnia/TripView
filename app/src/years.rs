//! Years that are over, in a few lines each (`year:2024`): every device has these, also one that does not hold the year itself.
//! They show its trips in the lists, its routes on the globe and its numbers in the counts, until the year is opened and comes whole.
//! Any device that holds a year whole works them out, and all come to the same.
use crate::data::{Data, Trip};
use jiff::civil::Date;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tripview_core::{Record, Store, airports::distance, kinds::{ME, Shape}, parcels};

/// Whose journeys a route counts, for the page of all friends and family.
pub const OTHERS: &str = "others";

/// How often a route was travelled, by whom: a person, the user's own trips, or those of the others.
#[derive(Debug, PartialEq)]
pub struct Way { pub from: String, pub to: String, pub air: bool, pub times: BTreeMap<String, usize> }
#[derive(Debug, Default, PartialEq)]
pub struct Sums { pub flights: usize, pub km: f64, pub airports: BTreeSet<String>, pub airlines: BTreeSet<String> }
/// A year that is on the server and not here.
pub struct Year { pub year: String, pub trips: Vec<Trip>, pub ways: Vec<Way>, pub people: BTreeMap<String, Sums>, /** The user's own totals, as `compare.rs` writes them. None: not worked out yet. */ pub mine: Option<Value> }

pub fn id(year: &str) -> String { format!("year:{year}") }

fn words(v: &Value) -> BTreeSet<String> { v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() }
pub fn read(r: &Record) -> Option<Year> {
    let year = r.id.strip_prefix("year:").filter(|y| parcels::is_year(y))?.to_string();
    let list = |k: &str| r.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let text = |v: &Value, k: &str| v[k].as_str().map(String::from);
    let day = |v: &Value, k: &str| v[k].as_str().and_then(|t| t.parse::<Date>().ok());
    Some(Year {
        trips: list("trips").iter().filter_map(|t| Some(Trip { id: text(t, "id")?, name: text(t, "name")?, start: day(t, "start"), end: day(t, "end"), owner: text(t, "owner").unwrap_or(ME.into()), people: words(&t["people"]).into_iter().collect(), items: vec![], ways: vec![], picture: None, away: Some(year.clone()) })).collect(),
        ways: list("routes").iter().filter_map(|w| Some(Way { from: text(w, "from")?, to: text(w, "to")?, air: w["air"] == true, times: w["times"].as_object()?.iter().filter_map(|(p, n)| Some((p.clone(), n.as_u64()? as usize))).collect() })).collect(),
        people: r.get("people").and_then(Value::as_object).into_iter().flatten().map(|(p, v)| (p.clone(), Sums { flights: v["flights"].as_u64().unwrap_or(0) as usize, km: v["km"].as_f64().unwrap_or(0.), airports: words(&v["airports"]), airlines: words(&v["airlines"]) })).collect(),
        mine: r.get("mine").filter(|v| v.is_array()).cloned(),
        year,
    })
}
/// What to write of the years that are here whole.
pub fn sums(d: &Data, here: &BTreeSet<String>, today: Date) -> Vec<(String, &'static str, Value)> {
    let mut by: BTreeMap<String, Vec<&Trip>> = here.iter().filter(|p| parcels::is_year(p)).map(|p| (p.clone(), vec![])).collect();
    for t in d.trips.iter().filter(|t| t.away.is_none()) { if let Some(r) = d.get(&t.id) && let Some(all) = by.get_mut(&parcels::of_trip(r, today)) { all.push(t) } }
    let mut out = vec![];
    for (year, mut trips) in by {
        // One that never had anything has no lines either.
        if trips.is_empty() && d.get(&id(&year)).is_none() { continue }
        trips.sort_by(|a, b| a.id.cmp(&b.id));
        let (mut ways, mut people) = (BTreeMap::<(String, String, bool), BTreeMap<String, usize>>::new(), BTreeMap::<String, Sums>::new());
        for t in &trips { for r in t.items.iter().filter_map(|i| d.get(i)).filter(|r| d.shape(r) == Shape::Journey && r.kind() != "car" && r.get("cancelled") != Some(&Value::Bool(true))) {
            let (Some(a), Some(b)) = (r.text("from"), r.text("to")) else { continue };
            let mut on: BTreeSet<&str> = r.members("people").filter(|p| *p != ME).collect();
            if t.owner == ME || t.people.iter().any(|p| p == ME) { on.insert(ME); }
            if t.owner != ME || t.people.iter().any(|p| p != ME) { on.insert(OTHERS); }
            let air = r.kind() == "flight";
            let way = ways.entry((a.min(b).into(), a.max(b).into(), air)).or_default();
            for p in on { *way.entry(p.into()).or_default() += 1 }
            if air { for p in r.members("people") {
                let s = people.entry(p.into()).or_default(); s.flights += 1;
                s.airports.extend([a.into(), b.into()]); s.airlines.extend(d.airline(r).map(|x| x.brand.code.to_string()).or(r.text("airline").map(Into::into)));
                if let (Some(a), Some(b)) = d.ends_at(r) { s.km += distance(a.into(), b.into()) }
            } }
        } }
        let day = |x: Option<Date>| x.map(|x| x.to_string());
        let id = id(&year);
        out.push((id.clone(), "trips", trips.iter().map(|t| { let mut p = t.people.clone(); p.sort(); json!({ "id": t.id, "name": t.name, "start": day(t.start), "end": day(t.end), "owner": t.owner, "people": p }) }).collect()));
        out.push((id.clone(), "routes", ways.into_iter().map(|((a, b, air), times)| json!({ "from": a, "to": b, "air": air, "times": times })).collect()));
        let inside: BTreeSet<&str> = trips.iter().map(|t| t.id.as_str()).collect();
        let mine = crate::compare::by_year(d, d.flown(ME, today).filter(|f| f.text("trip").is_some_and(|t| inside.contains(t))));
        out.push((id.clone(), "mine", crate::compare::write(&mine, false)));
        out.push((id, "people", people.into_iter().map(|(p, s)| (p, json!({ "flights": s.flights, "km": s.km.round() as u64, "airports": s.airports, "airlines": s.airlines }))).collect::<serde_json::Map<_, _>>().into()));
    }
    out
}
/// Writes them, where they are not as they were.
pub fn keep(store: &mut Store, d: &Data, here: &BTreeSet<String>, today: Date) -> anyhow::Result<()> {
    let new: Vec<_> = sums(d, here, today).into_iter().filter(|(id, k, v)| d.get(id).and_then(|r| r.get(k)) != Some(v)).collect();
    if new.is_empty() { return Ok(()) }
    store.edit(|e| new.into_iter().try_for_each(|(id, k, v)| e.set(&id, k, v)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_year_that_is_not_here_is_still_in_the_lists_and_counts() {
        let folder = std::env::temp_dir().join(format!("tripview-years-{}", std::process::id()));
        let today: Date = "2030-01-01".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (p, x, y) in [("LIN", 9.28, 45.45), ("OSL", 11.1, 60.2)] { let id = format!("place:{p}"); e.set(&id, "code", p)?; e.set(&id, "at", json!([x, y]))? }
            e.set(ME, "name", "Ann")?; e.set("person:b", "name", "Bob")?;
            for (t, y) in [("1", "2024"), ("2", "2030")] {
                let (t, f) = (format!("trip:{t}"), format!("flight:{t}"));
                for (k, v) in [("name", json!("North")), ("start", json!(format!("{y}-03-01"))), ("end", json!(format!("{y}-03-08"))), ("owner", json!(ME)), ("people/person:me", json!(true)), ("people/person:b", json!(true))] { e.set(&t, k, v)? }
                for (k, v) in [("trip", json!(t)), ("from", json!("place:OSL")), ("to", json!("place:LIN")), ("airline", json!("company:SK")), ("departs", json!({ "local": format!("{y}-03-01T10:00:00"), "zone": "Europe/Oslo" })), ("people/person:me", json!(true))] { e.set(&f, k, v)? }
            }
            Ok(())
        }).unwrap();
        s.settle(today, &BTreeSet::new()).unwrap();
        let open = |s: &Store| Data::from(s, folder.clone()).unwrap();
        let whole = open(&s);
        let later = "2031-01-01".parse().unwrap();
        let (count, mine) = (whole.count(ME, later), whole.trips_of("person:b").len());
        keep(&mut s, &whole, &["2024".to_string()].into(), today).unwrap();
        // The same again is not news.
        let before = s.entries().unwrap(); let d = open(&s); keep(&mut s, &d, &["2024".to_string()].into(), today).unwrap(); assert_eq!(s.entries().unwrap(), before);
        assert!(d.years.is_empty());
        s.forget(&["2024".to_string()].into()).unwrap();
        let d = open(&s);
        assert!(d.get("flight:1").is_none() && d.trip("trip:1").unwrap().away.as_deref() == Some("2024") && d.trip("trip:2").unwrap().away.is_none());
        let now = d.count(ME, later);
        assert_eq!((now.trips, now.flights, now.airports, now.airlines, d.trips_of("person:b").len()), (count.trips, count.flights, count.airports, count.airlines, mine)); assert!((now.km - count.km).abs() < 1.);
        // One that was moved there stays in part: it is not counted twice.
        s.edit(|e| { e.set("trip:1", "name", "North")?; e.set("trip:1", "end", "2024-03-08")?; e.set("trip:1", "people/person:me", true)?; e.set("flight:1", "trip", "trip:1")?; e.set("flight:1", "departs", json!({ "local": "2024-03-01T10:00:00", "zone": "Europe/Oslo" }))?; e.set("flight:1", "people/person:me", true) }).unwrap();
        let x = open(&s); assert_eq!((x.count(ME, later).flights, x.trips.len(), x.trip("trip:1").unwrap().away.is_some()), (count.flights, 2, true));
        s.hold("2024").unwrap(); s.set_here("seen", r#"{"whole":[]}"#).unwrap();
        let x = open(&s); assert_eq!((x.count(ME, later).flights, x.trips.len(), x.trip("trip:1").unwrap().away.is_some()), (count.flights, 2, false));
        assert_eq!(d.years[0].ways, [Way { from: "place:LIN".into(), to: "place:OSL".into(), air: true, times: [(ME.to_string(), 1), (OTHERS.to_string(), 1)].into() }]);
    }
    /// `TRIP_SPLIT=folder`: takes the past years off a copy, to look at the app as it is on a device that does not hold them.
    #[test]
    #[ignore = "changes the data it is given"]
    fn past_years_are_taken_off_a_copy() {
        let f = std::path::PathBuf::from(std::env::var("TRIP_SPLIT").unwrap()); let today = jiff::ZonedDateTime::now().date();
        let mut s = Store::open(&f.join("tripview.db")).unwrap(); s.settle(today, &BTreeSet::new()).unwrap(); let held = s.held().unwrap();
        let d = Data::from(&s, f.clone()).unwrap(); keep(&mut s, &d, &held, today).unwrap(); println!("{held:?}: {}", s.forget(&held).unwrap());
    }
}
