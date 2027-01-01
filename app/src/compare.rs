//! Comparing oneself with a friend: the user's totals of each year, the file that gives them and nothing else to others (`FORMAT.md`), and what friends have given.
//! They are counted by `stats.rs`, so they cannot differ from the statistics. Years that are not on this device have them in their line (`years.rs`).
use crate::{data::Data, stats::{Group, Sieve, continent}};
use anyhow::{Context, Result, ensure};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tripview_core::{Record, airports, kinds::ME};

/// `share`: `{"file", "link"}`, and `over` once it is to end, as for a trip (`links.rs`). `name`: what the user is called there.
pub const MINE: &str = "setting:statistics";
/// The totals of friends, a field for each: `{"link", "updated", "statistics"}`. Gone once either side has ended it.
pub const THEIRS: &str = "setting:compared";

/// By code, or by name where there is none, with the name.
pub type Named = BTreeMap<String, String>;
pub type Ways = BTreeMap<(String, String), u64>;
fn way(a: &str, b: &str) -> (String, String) { (a.min(b).into(), a.max(b).into()) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Year { pub flights: u64, /** In whole ones, so that the sum is the same however it is added up. */ pub metres: u64, pub minutes: u64, /** Flights whose duration is not known. */ pub untimed: u64, pub countries: Named, pub airports: Named, pub airlines: Named, /** How often between two airports, by their codes in the order of the alphabet, either way. */ pub routes: Ways }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals { pub name: String, pub updated: Option<Timestamp>, pub years: BTreeMap<i16, Year> }

impl Year {
    fn add(&mut self, o: &Year) {
        self.flights += o.flights; self.metres += o.metres; self.minutes += o.minutes; self.untimed += o.untimed;
        for (all, more) in [(&mut self.countries, &o.countries), (&mut self.airports, &o.airports), (&mut self.airlines, &o.airlines)] { all.extend(more.iter().map(|(k, v)| (k.clone(), v.clone()))) }
        for (w, n) in &o.routes { *self.routes.entry(w.clone()).or_default() += n }
    }
    pub fn km(&self) -> f64 { self.metres as f64 / 1000. }
}
impl Totals {
    /// Of one year, or of all.
    pub fn of(&self, year: Option<i16>) -> Year { let mut all = Year::default(); for (_, y) in self.years.iter().filter(|y| year.is_none_or(|w| w == *y.0)) { all.add(y) } all }
}
/// What both have, what only the first has, and only the second.
pub fn apart(a: &Named, b: &Named) -> [Vec<String>; 3] {
    let only = |x: &Named, y: &Named| x.keys().filter(|k| !y.contains_key(*k)).cloned().collect();
    [a.keys().filter(|k| b.contains_key(*k)).cloned().collect(), only(a, b), only(b, a)]
}

/// The user's flights among these, year by year.
pub fn by_year<'a>(d: &Data, flights: impl Iterator<Item = &'a Record>) -> BTreeMap<i16, Year> {
    let flights: Vec<&Record> = flights.collect();
    let years = flights.iter().filter_map(|f| d.begins(f)).map(|m| m.local.year()).collect::<std::collections::BTreeSet<_>>();
    years.into_iter().filter_map(|y| {
        let s = d.stats_of(ME, flights.iter().copied(), &Sieve { year: Some(y), ..Default::default() });
        if s.flights.is_empty() { return None }
        let mut routes = Ways::new();
        for r in s.flights.iter().filter_map(|f| d.get(f)) { if let (Some(a), Some(b)) = (d.airport(r.text("from").unwrap_or_default()), d.airport(r.text("to").unwrap_or_default())) && a.code != b.code { *routes.entry(way(a.code, b.code)).or_default() += 1 } }
        let all = |g: &[Group], name: fn(&Group) -> (String, String)| g.iter().map(name).collect::<Named>();
        Some((y, Year { flights: s.flights.len() as u64, metres: (s.km * 1000.).round() as u64, minutes: s.minutes, untimed: (s.flights.len() - s.timed) as u64,
            countries: all(&s.countries, |g| (g.key.clone(), crate::words::country_in_english(&g.key).into())),
            airports: all(&s.airports, |g| (if g.below.is_empty() { g.name.clone() } else { g.below.clone() }, g.name.clone())),
            airlines: all(&s.airlines, |g| (g.key.clone(), g.name.clone())), routes }))
    }).collect()
}
/// The user's own, and whether they are all there: false if a year is neither here nor told in its line yet.
pub fn own(d: &Data, today: Date) -> (Totals, bool) {
    // A trip that is here in part is counted with its year.
    let mut years = by_year(d, d.flown(ME, today).filter(|f| !f.text("trip").is_some_and(|t| d.summed.contains(t))));
    let mut whole = true;
    for y in &d.years {
        match &y.mine { Some(v) => {
            // A line from before the routes were in it: a device that has the year writes it anew.
            whole &= v.as_array().is_some_and(|a| a.iter().all(|y| y["routes"].is_array()));
            for (n, more) in lines(v) { years.entry(n).or_default().add(&more) }
        } None => whole &= y.people.get(ME).is_none_or(|p| p.flights == 0) }
    }
    let name = d.get(MINE).and_then(|r| r.text("name")).or_else(|| d.get(ME)?.text("name")).unwrap_or_default().to_string();
    (Totals { name, updated: None, years }, whole)
}

/// As they are written, in the file and in the line of a year.
pub fn write(years: &BTreeMap<i16, Year>, round: bool) -> Value {
    let named = |n: &Named| n.iter().map(|(k, v)| if k == v { json!({ "name": v }) } else { json!({ "code": k, "name": v }) }).collect::<Vec<_>>();
    years.iter().rev().map(|(n, y)| json!({ "year": n, "flights": y.flights, "km": if round { json!(y.km().round() as u64) } else { json!(y.km()) }, "minutes": y.minutes, "untimed": y.untimed, "countries": named(&y.countries), "airports": named(&y.airports), "airlines": named(&y.airlines),
        "routes": y.routes.iter().map(|((a, b), n)| json!({ "between": [a, b], "flights": n })).collect::<Vec<_>>() })).collect()
}
/// The file for others. When it was written comes to it last: that alone is no news.
pub fn file(t: &Totals) -> Value { json!({ "tripview": 2, "app": env!("CARGO_PKG_VERSION"), "statistics": { "name": t.name, "years": write(&t.years, true) } }) }

/// Words of somebody else: short, and of one line.
fn word(v: &Value) -> Option<String> { v.as_str().map(str::trim).filter(|t| !t.is_empty() && t.chars().count() <= 100 && !t.chars().any(char::is_control)).map(Into::into) }
fn lines(v: &Value) -> BTreeMap<i16, Year> {
    let named = |v: &Value, is: fn(&str) -> bool| -> Named { v.as_array().into_iter().flatten().take(2000).filter_map(|x| { let name = word(&x["name"])?; Some(match word(&x["code"]) { Some(c) if is(&c) => (c, name), Some(_) => return None, None => (name.clone(), name) }) }).collect() };
    let up_to = |v: &Value, most: u64| v.as_u64().unwrap_or(0).min(most);
    v.as_array().into_iter().flatten().take(200).filter_map(|y| {
        let n = y["year"].as_i64().filter(|n| (1900..=2200).contains(n))? as i16;
        let flights = up_to(&y["flights"], 10_000);
        Some((n, Year { flights, metres: (y["km"].as_f64().unwrap_or(0.).clamp(0., 1e9) * 1000.).round() as u64, minutes: up_to(&y["minutes"], 600_000), untimed: up_to(&y["untimed"], flights),
            countries: named(&y["countries"], |c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase()) && continent(c).is_some()), airports: named(&y["airports"], |c| airports::airport(c).is_some()), airlines: named(&y["airlines"], |c| c.len() <= 3),
            routes: y["routes"].as_array().into_iter().flatten().take(5000).filter_map(|r| { let end = |i: usize| airports::airport(r["between"][i].as_str()?).map(|a| a.code); let (a, b) = (end(0)?, end(1)?); Some((way(a, b), up_to(&r["flights"], flights))).filter(|w| a != b && w.1 > 0) }).collect() }))
    }).collect()
}
fn from(v: &Value, updated: &Value) -> Option<Totals> { v["years"].is_array().then(|| Totals { name: word(&v["name"]).unwrap_or_default(), updated: updated.as_str().and_then(|t| t.parse().ok()), years: lines(&v["years"]) }) }
/// Takes from a file what belongs into it, and nothing else: it comes from a stranger.
pub fn read(file: &[u8]) -> Result<Totals> {
    let v: Value = serde_json::from_slice(file)?;
    ensure!(v["updated"].is_string(), "not shared statistics");
    from(&v["statistics"], &v["updated"]).context("not shared statistics")
}

/// What is kept of a friend.
pub fn keep(t: &Totals, link: &str) -> Value { json!({ "link": link, "updated": t.updated.map(|u| u.to_string()), "statistics": { "name": t.name, "years": write(&t.years, true) } }) }
pub fn of_friend(r: Option<&Record>, person: &str) -> Option<(String, Totals)> { let v = r?.get(person)?; Some((v["link"].as_str()?.into(), from(&v["statistics"], &v["updated"])?)) }
/// All friends whose totals are here, with their links.
pub fn friends(r: Option<&Record>) -> Vec<(String, String)> { r.into_iter().flat_map(|r| r.fields().filter_map(move |p| Some((p.to_string(), r.get(p)?["link"].as_str()?.to_string())))).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use tripview_core::Store;
    fn made() -> Store {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (p, x, y) in [("LIN", 9.28, 45.45), ("OSL", 11.1, 60.2), ("HND", 139.8, 35.5)] { let id = format!("place:{p}"); e.set(&id, "code", p)?; e.set(&id, "city", p)?; e.set(&id, "at", json!([x, y]))? }
            e.set(ME, "name", "Ann")?; e.set("person:b", "name", "SECRET")?;
            // The second begins in one year and is kept with the next.
            for (n, day, back, to, on) in [("1", "2024-03-01", "2024-03-08", "OSL", true), ("2", "2024-12-31", "2025-01-08", "HND", true), ("3", "2030-01-02", "2030-01-03", "OSL", true), ("4", "2024-03-02", "2024-03-08", "HND", false)] {
                let (t, f) = (format!("trip:{n}"), format!("flight:{n}"));
                for (k, v) in [("name", json!("SECRET")), ("start", json!(day)), ("end", json!(back)), ("owner", json!(ME)), ("people/person:me", json!(true)), ("people/person:b", json!(true))] { e.set(&t, k, v)? }
                for (k, v) in [("trip", json!(t)), ("number", json!("SK4711")), ("from", json!("place:LIN")), ("to", json!(format!("place:{to}"))), ("airline", json!("company:SK")), ("note", json!("SECRET")), ("people/person:b", json!(true)), ("departs", json!({ "local": format!("{day}T10:00:00"), "zone": "Europe/Rome" }))] { e.set(&f, k, v)? }
                if on { e.set(&f, "people/person:me", true)? }
                if n != "3" { e.set(&f, "arrives", json!({ "local": format!("{day}T12:30:00"), "zone": "Europe/Rome" }))? }
            }
            Ok(())
        }).unwrap(); s
    }
    fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-compare-{}", std::process::id()))).unwrap() }
    const TODAY: Date = Date::constant(2031, 1, 1);

    #[test]
    fn they_are_the_statistics() {
        let s = made(); let d = data(&s); let (t, whole) = own(&d, TODAY); let (all, st) = (t.of(None), d.stats(ME, TODAY, &Sieve::default()));
        assert!(whole && t.name == "Ann" && (all.km() - st.km).abs() < 0.01);
        assert_eq!((all.flights, all.minutes, all.untimed, all.countries.len(), all.airports.len(), all.airlines.len()), (3, 300, 1, st.countries.len(), st.airports.len(), st.airlines.len()));
        assert_eq!(all.routes, [(way("LIN", "OSL"), 2), (way("LIN", "HND"), 1)].into());
        assert_eq!(st.minutes, 300); assert_eq!(t.years.keys().copied().collect::<Vec<_>>(), [2024, 2030]); assert_eq!((t.of(Some(2024)).flights, t.of(Some(2024)).countries.keys().cloned().collect::<Vec<_>>()), (2, vec!["IT".to_string(), "JP".into(), "NO".into()]));
    }
    #[test]
    fn the_same_on_a_device_without_the_old_years() {
        let mut s = made(); s.settle(TODAY, &BTreeSet::new()).unwrap(); let before = own(&data(&s), TODAY);
        let old: BTreeSet<String> = ["2024".to_string(), "2025".into(), "2030".into()].into();
        // Their lines without the totals: it is seen that something is missing.
        let d = data(&s); crate::years::keep(&mut s, &d, &old, TODAY).unwrap(); s.forget(&old).unwrap();
        let d = data(&s); assert!(d.get("flight:1").is_none() && d.years.len() == 3); assert_eq!(own(&d, TODAY), before);
        // Lines from before the routes were in them.
        let mut v = s.get("year:2024").unwrap().unwrap().get("mine").unwrap().clone(); for y in v.as_array_mut().unwrap() { y.as_object_mut().unwrap().remove("routes"); }
        s.edit(|e| e.set("year:2024", "mine", v)).unwrap(); let (t, whole) = own(&data(&s), TODAY); assert!(!whole && t.of(None).flights == before.0.of(None).flights);
        s.edit(|e| e.set("year:2024", "mine", Value::Null)).unwrap(); assert!(!own(&data(&s), TODAY).1);
    }
    fn shared(d: &Data, more: &[tripview_core::Entry]) -> Value {
        let names = crate::format::names(&d.records.values().cloned().collect::<Vec<_>>()).into_iter().filter(|n| !n.0.starts_with("person:")).collect();
        let mut v = crate::links::statistics(file(&own(d, TODAY).0), &crate::links::flights(d, d.flown(ME, TODAY)).unwrap(), more, &names).unwrap(); v["updated"] = json!("2031-01-01T08:00:00Z"); v
    }
    fn guest(v: &Value) -> Data { let mut s = Store::in_memory().unwrap(); s.merge(&crate::format::read(v.to_string().as_bytes()).unwrap().entries).unwrap(); data(&s) }
    /// The link opens the very page of the app, so every number on it has to be the same.
    #[test]
    fn a_guest_sees_the_same_statistics() {
        let mut s = made();
        s.edit(|e| {
            e.set("trip:1", "purpose", "business")?; e.set("flight:2", "purpose", "leisure")?; e.set("flight:1", "registration", "XX-ABC")?; e.set("flight:1", "aircraft", "Airbus A320")?;
            e.set("answer:plane-XX-ABC", "answer", json!({ "since": "2020-03-01" }))?; e.set("flight:2", "people/person:me/cabin", "Economy")?; e.set("flight:2", "people/person:me/seat_type", "window")?; e.set("flight:2", "people/person:me/seat", "SECRET")?;
            e.set("flight:2", "people/person:me/seat_special", "exit row")?; e.set("flight:3", "cancelled", true)?; e.set("flight:1", "arrived", json!({ "local": "2024-03-01T13:15:00", "zone": "Europe/Rome" }))
        }).unwrap();
        let d = data(&s); let v = shared(&d, &[]); let g = guest(&v);
        for sieve in [Sieve::default(), Sieve { year: Some(2024), ..Default::default() }, Sieve { purpose: Some("business"), ..Default::default() }] { assert_eq!(format!("{:?}", g.stats(ME, TODAY, &sieve)), format!("{:?}", d.stats(ME, TODAY, &sieve))) }
        assert_eq!(g.stats(ME, TODAY, &Sieve::default()).aged.len(), 1); assert!(!v.to_string().contains("SECRET"));
        assert!(crate::ui::Page::Stats(ME.into()).is_for_guests() && crate::ui::Page::Flights(String::new(), vec![]).is_for_guests());
    }
    /// A device without the old years leaves those flights as they are in the file.
    #[test]
    fn flights_that_are_not_here_stay_in_the_file() {
        let mut s = made(); s.settle(TODAY, &BTreeSet::new()).unwrap(); let d = data(&s); let whole = shared(&d, &[]);
        let old: BTreeSet<String> = ["2024".to_string()].into(); crate::years::keep(&mut s, &d, &["2024".to_string(), "2025".into(), "2030".into()].into(), TODAY).unwrap(); s.forget(&old).unwrap();
        let d = data(&s); let away: BTreeSet<String> = d.trips.iter().filter(|t| t.away.is_some()).map(|t| t.id.clone()).collect(); assert!(!away.is_empty() && d.get("flight:1").is_none());
        let more = crate::links::flights_of(whole.to_string().as_bytes(), &away).unwrap(); assert_eq!(shared(&d, &more), whole);
        // A trip that is deleted goes; a file from before the flights were in it does not do.
        assert!(!crate::links::flights_of(whole.to_string().as_bytes(), &BTreeSet::new()).unwrap().iter().any(|e| e.record.starts_with("flight:")));
        let mut v = file(&own(&d, TODAY).0); v["updated"] = json!("2031-01-01T08:00:00Z"); assert!(crate::links::flights_of(v.to_string().as_bytes(), &away).is_none());
    }
    #[test]
    fn nothing_private_gets_out() {
        let d = data(&made()); let mut v = file(&own(&d, TODAY).0); let text = v.to_string();
        for no in ["SECRET", "SK4711", "place:", "flight:", "trip:", "person:", "-03-", "T10:", "company:"] { assert!(!text.contains(no), "{no} is in the totals") }
        let all = shared(&d, &[]).to_string(); assert!(all.contains("SK4711"));
        for no in ["SECRET", "person:b", "\"note\"", "owner"] { assert!(!all.contains(no), "{no} is in the file") }
        assert!(read(text.as_bytes()).is_err()); v["updated"] = json!("2031-01-01T08:00:00Z");
        let t = read(v.to_string().as_bytes()).unwrap(); let mine = own(&d, TODAY).0;
        assert_eq!((t.name.as_str(), t.of(None).flights, t.of(None).minutes, t.of(None).airports, t.updated.is_some()), ("Ann", 3, 300, mine.of(None).airports, true)); assert_eq!(t.of(None).routes, mine.of(None).routes);
        let mut s = Store::in_memory().unwrap(); s.edit(|e| e.set(THEIRS, "person:x", keep(&t, "https://a/f/b/c"))).unwrap();
        assert_eq!(of_friend(s.get(THEIRS).unwrap().as_ref(), "person:x"), Some(("https://a/f/b/c".into(), t))); assert_eq!(friends(s.get(THEIRS).unwrap().as_ref()).len(), 1);
    }
    #[test]
    fn a_stranger_gets_nothing_else_in() {
        let v = json!({ "updated": "2031-01-01T08:00:00Z", "statistics": { "name": "x\ny", "years": [{ "year": 1, "flights": 9 }, { "year": 2024, "flights": -4, "km": 1e99, "minutes": 1e30, "untimed": 5, "countries": [{ "code": "ZZ", "name": "No" }, { "code": "IT", "name": "Italy" }, { "code": ["x"], "name": 5 }], "airports": [{ "code": "../x", "name": "No" }, { "name": "a".repeat(500) }], "airlines": "all" }, { "year": 2025, "flights": 3, "routes": [{ "between": ["LIN", "OSL"], "flights": 1e9 as u64 }, { "between": ["LIN", "LIN"], "flights": 1 }, { "between": ["LIN", "../x"], "flights": 1 }, { "between": 4 }, 7] }] }, "settings": { "x": 1 } });
        let t = read(v.to_string().as_bytes()).unwrap(); let y = t.of(None);
        assert_eq!((t.name.as_str(), t.years.len(), y.flights, y.minutes, y.untimed, y.countries.len(), y.airports.len(), y.airlines.len()), ("", 2, 3, 0, 0, 1, 0, 0));
        assert_eq!(y.routes, [(way("LIN", "OSL"), 3)].into());
        assert!(read(b"{}").is_err() && read(b"<html>").is_err() && read(br#"{"updated":"x","statistics":{}}"#).is_err());
    }
    #[test]
    fn what_both_have_and_one_alone() {
        let n = |all: &[&str]| all.iter().map(|k| (k.to_string(), String::new())).collect::<Named>();
        assert_eq!(apart(&n(&["IT", "JP"]), &n(&["FR", "IT"])), [vec!["IT".to_string()], vec!["JP".into()], vec!["FR".into()]]);
    }
    /// `TRIP_OUT=file`: writes the statistics of the data in `TRIPVIEW_DATA` as they are shared, to look at them.
    #[test]
    #[ignore = "writes a file"]
    fn shared_statistics_to_look_at() {
        let f = std::path::PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap()); let d = Data::from(&Store::open(&f.join("tripview.db")).unwrap(), f).unwrap();
        let today = jiff::ZonedDateTime::now().date(); let names = crate::format::names(&d.records.values().cloned().collect::<Vec<_>>()).into_iter().filter(|n| !n.0.starts_with("person:")).collect();
        let mut v = crate::links::statistics(file(&own(&d, today).0), &crate::links::flights(&d, d.flown(ME, today)).unwrap(), &[], &names).unwrap(); v["updated"] = json!(Timestamp::now().to_string()); std::fs::write(std::env::var("TRIP_OUT").unwrap(), v.to_string()).unwrap();
    }
}
