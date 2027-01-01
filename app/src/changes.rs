//! Changes that programs of others and assistants leave on the server, in `changes/` (`FORMAT.md` tells them how). They never have to write into the files of the trips: the app reads what they want, looks whether it can be, and does it as if the user had typed it.
//! It comes from outside: only things of a trip, people, places and companies can be changed, only fields that `kinds.rs` knows, and all of a file or nothing. Never a setting, for those hold the keys and say what is shared.
use crate::{add, correct, data::{Data, Trip}, edit::Step};
use jiff::{civil::Date, tz::TimeZone};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tripview_core::{Moment, Record, kinds::{self, ME, Shape, TRAVELLER, Type}};

pub const FOLDER: &str = "changes";
/// The description of the files, beside the list of trips: where every key for an assistant can read it.
pub const GUIDE: &str = "common/FORMAT.md";
pub const WORDS: &str = include_str!("../../FORMAT.md");
/// A file that could not be done is taken away, and this says why, for a day.
pub const WHY: &str = ".refused.json";
/// The most of one file, and of one round.
pub const MOST: u64 = 256 * 1024;
pub const FILES: usize = 50;
const THINGS: usize = 300;

/// A file that lies there.
#[derive(Clone, Debug)]
pub struct Left { pub path: String, pub bytes: Vec<u8> }
#[derive(Debug, PartialEq)]
pub enum Found { /** What to do. Nothing, if all of it is so already. */ Do(Vec<Step>), /** It is about a year that is not on this device: one that has it does it. */ Elsewhere, /** In English, for whoever wrote it. */ Refused(String) }

/// `own`: a record as the user has it, without what services said of it.
pub fn understand(d: &Data, own: &dyn Fn(&str) -> Option<Record>, bytes: &[u8]) -> Found {
    let r = Reader { d, own, new: BTreeMap::new(), out: vec![] };
    match r.read(bytes) { Ok(s) => Found::Do(s), Err(No::Elsewhere) => Found::Elsewhere, Err(No::Because(w)) => Found::Refused(w) }
}
enum No { Elsewhere, Because(String) }
fn no<T>(why: impl Into<String>) -> Result<T, No> { Err(No::Because(why.into())) }

fn is_id(id: &str) -> bool { id.split_once(':').is_some_and(|(k, r)| !k.is_empty() && (1..=80).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) }
/// What can be changed from outside: a trip and what is in it, its bookings, and what these name.
fn is_open(kind: &str) -> bool { matches!(kind, "trip" | "booking" | "person" | "place" | "company") || kinds::kind(kind).is_some_and(|k| k.item) }

struct Reader<'a> { d: &'a Data, own: &'a dyn Fn(&str) -> Option<Record>, /** What this file makes, with what it says of it. */ new: BTreeMap<String, Map<String, Value>>, out: Vec<Step> }
impl Reader<'_> {
    fn read(mut self, bytes: &[u8]) -> Result<Vec<Step>, No> {
        let v: Value = match serde_json::from_slice(bytes) { Ok(v) => v, Err(e) => return no(format!("not JSON: {e}")) };
        let Some(all) = v["changes"].as_array() else { return no("\"changes\" is missing: a list of things, each with its \"id\" and the fields to set") };
        if all.len() > THINGS { return no(format!("more than {THINGS} things in one file")) }
        let mut things: Vec<(String, Map<String, Value>)> = vec![];
        for x in all {
            let Some(o) = x.as_object() else { return no("each of \"changes\" is an object") };
            let Some(id) = o.get("id").and_then(Value::as_str).filter(|i| is_id(i)) else { return no("an \"id\" is missing or is not like \"flight:77c1\"") };
            let kind = id.split(':').next().unwrap_or_default();
            if !is_open(kind) { return no(format!("{id}: a {kind} cannot be changed here")) }
            if things.iter().any(|t| t.0 == id) { return no(format!("{id} is there twice")) }
            // As in the files of the trips, or the value alone.
            let fields: Map<String, Value> = o.iter().filter(|(k, _)| !["id", "kind"].contains(&k.as_str())).map(|(k, v)| (k.clone(), match v.as_object() { Some(f) if f.contains_key("value") => f["value"].clone(), _ => v.clone() })).collect();
            things.push((id.into(), fields));
        }
        for (id, f) in &things { if self.d.get(id).is_none() && f.get("deleted") != Some(&json!(true)) { self.new.insert(id.clone(), f.clone()); } }
        for (id, f) in &things { self.thing(id, f)? }
        self.around(&things)?;
        // What is so already is not written again: another device may have been first.
        let mut out = vec![];
        for s in std::mem::take(&mut self.out) { match &s { Step::Set(r, f, v) if (self.own)(r).is_some_and(|r| !r.is_deleted() && r.get(f).unwrap_or(&Value::Null) == v) => {} _ if out.contains(&s) => {} _ => out.push(s) } }
        // Of an airport that is not written yet, nothing else is told by that it is made.
        if out.iter().all(|s| matches!(s, Step::Create(_))) { out.clear() }
        Ok(out)
    }
    fn trip_of(&self, id: &str) -> Option<&Trip> { self.d.trip(id) }
    /// A year of the user's that is on the server only.
    fn some_are_away(&self) -> bool { self.d.trips.iter().any(|t| t.away.is_some()) }

    fn thing(&mut self, id: &str, f: &Map<String, Value>) -> Result<(), No> {
        let kind = id.split(':').next().unwrap_or_default();
        if self.trip_of(id).is_some_and(|t| t.away.is_some()) { return Err(No::Elsewhere) }
        if f.get("deleted") == Some(&json!(true)) {
            if matches!(kind, "person" | "place" | "company") { return no(format!("{id}: a {kind} cannot be deleted here")) }
            if kind == "booking" && self.d.get(id).is_some() { self.out.push(Step::Delete(id.into())) }
            else if self.d.get(id).is_some() { self.out.extend(correct::delete(self.d, id)) }
            // Not here: it is gone already, or lies in another year.
            else if self.some_are_away() { return Err(No::Elsewhere) }
            return Ok(());
        }
        let k = kinds::kind(kind).expect("open kinds are known");
        if self.new.contains_key(id) {
            let has = |x: &str| f.get(x).is_some_and(|v| !v.is_null());
            let lacks = if k.item { [("trip", has("trip")), (if k.shape == Shape::Journey { "departs" } else { "arrives" }, has("departs") || has("arrives"))].into_iter().find(|x| !x.1).map(|x| x.0) }
                else if kind == "booking" { None } else { (!has("name") && !has("code")).then_some("name") };
            // Perhaps it is not new, but of a year that is not here.
            if let Some(x) = lacks { return if self.some_are_away() { Err(No::Elsewhere) } else { no(format!("{id} is not there. To make a new one, give its \"{x}\" too")) } }
            self.out.push(Step::Create(id.into()));
        }
        for (key, v) in f.iter().filter(|(k, _)| *k != "deleted") {
            let is = match key.split_once('/') {
                None => k.fields.iter().find(|x| x.key == key && !matches!(x.is, Type::Set(_))).map(|x| x.is),
                Some(("people", rest)) if k.fields.iter().any(|x| x.key == "people") => {
                    let (who, what) = rest.split_once('/').map_or((rest, None), |(a, b)| (a, Some(b)));
                    self.known("person", who, &format!("{id}: {key}"))?;
                    match what { None => Some(Type::Yes), Some(w) if k.item => TRAVELLER.iter().find(|x| x.key == w).map(|x| x.is), Some(_) => None }
                }
                Some(("files", file)) if k.fields.iter().any(|x| x.key == "files") => { self.known("file", file, &format!("{id}: {key}"))?; Some(Type::Yes) }
                Some(("loyalty", _)) if kind == "person" => Some(Type::Text),
                Some(_) => None,
            };
            let Some(is) = is else { return no(format!("{id}: a {kind} has no field \"{key}\"")) };
            let v = self.value(id, key, is, v, f)?;
            self.out.push(Step::Set(id.into(), key.clone(), v));
        }
        // Another day or airport: what services said was of the old flight.
        if let Some(r) = self.d.get(id).filter(|r| r.kind() == "flight") {
            let day = |v: &Value| serde_json::from_value::<Moment>(v.clone()).ok().map(|m| m.local.date());
            let sets = |key: &str| self.out.iter().rev().find_map(|s| match s { Step::Set(x, f, v) if x == id && f == key => Some(v.clone()), _ => None });
            let other = ["number", "from", "to"].iter().any(|k| sets(k).is_some_and(|v| v.as_str() != r.text(k))) || sets("departs").is_some_and(|v| day(&v) != r.moment("departs").map(|m| m.local.date()));
            let tail = sets("registration").is_some_and(|v| v.as_str() != r.text("registration"));
            correct::another(self.d, id, other, tail, &mut self.out);
        }
        Ok(())
    }
    /// A person, a place, a booking that is there or made in this file.
    fn known(&self, kind: &str, id: &str, at: &str) -> Result<(), No> {
        if !is_id(id) || id.split(':').next() != Some(kind) { return no(format!("{at}: not the id of a {kind}")) }
        if self.d.get(id).is_some() || self.new.contains_key(id) || id == ME || self.trip_of(id).is_some() { Ok(()) } else { no(format!("{at}: there is no {id}")) }
    }
    fn value(&mut self, id: &str, key: &str, is: Type, v: &Value, all: &Map<String, Value>) -> Result<Value, No> {
        let at = format!("{id}: {key}");
        if v.is_null() { return if key == "trip" { no(format!("{at}: a thing is always in a trip")) } else { Ok(Value::Null) } }
        let text = |most: usize| match v.as_str().map(str::trim) { Some(t) if t.chars().count() <= most && !t.chars().any(|c| c.is_control() && c != '\n' && c != '\t') => Ok(t.to_string()), Some(_) => no(format!("{at}: more than {most} letters, or signs that cannot be shown")), None => no(format!("{at}: not a text")) };
        Ok(match is {
            Type::Text | Type::Code | Type::Phone | Type::Email => { let t = text(500)?; if let Some(all) = correct::one_of(key) && !all.contains(&t.as_str()) { return no(format!("{at}: one of {}", all.join(", "))) } json!(t) }
            Type::Long => json!(text(20_000)?),
            Type::Link => { let t = text(2000)?; if !t.starts_with("https://") && !t.starts_with("http://") { return no(format!("{at}: a link begins with https://")) } json!(t) }
            Type::Number => { if !v.is_number() { return no(format!("{at}: not a number")) } v.clone() }
            Type::Yes => { if !v.is_boolean() { return no(format!("{at}: true or false")) } v.clone() }
            Type::Date => match text(40)?.parse::<Date>() { Ok(x) if (1900..=2200).contains(&x.year()) => json!(x.to_string()), _ => return no(format!("{at}: a day like 2030-03-01")) },
            Type::Money => match (v["amount"].as_f64(), v["currency"].as_str()) { (Some(_), Some(c)) if c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase()) => json!({ "amount": v["amount"], "currency": c }), _ => return no(format!("{at}: like {{\"amount\": 120, \"currency\": \"EUR\"}}")) },
            Type::Point => match (v[0].as_f64(), v[1].as_f64(), v.as_array().map(Vec::len)) { (Some(x), Some(y), Some(2)) if x.abs() <= 180. && y.abs() <= 90. => v.clone(), _ => return no(format!("{at}: [longitude, latitude]")) },
            Type::Moment => {
                let v = if v.is_string() { json!({ "local": v }) } else { v.clone() };
                let Some(mut m) = serde_json::from_value::<Moment>(v).ok().filter(|m| (1900..=2200).contains(&m.local.year())) else { return no(format!("{at}: like {{\"local\": \"2030-03-01T10:00:00\", \"zone\": \"Europe/Rome\"}}, the clock there, or a day alone")) };
                if m.zone.is_none() { m.zone = self.zone_of(id, key, all) }
                if m.zone.as_deref().is_some_and(|z| TimeZone::get(z).is_err()) { return no(format!("{at}: unknown time zone")) }
                match serde_json::to_value(&m) { Ok(v) => v, Err(e) => return no(format!("{at}: {e}")) }
            }
            Type::Of(kind) => {
                let t = text(100)?;
                match kind {
                    "trip" => { self.known(kind, &t, &at)?; if self.trip_of(&t).is_some_and(|t| t.away.is_some()) { return Err(No::Elsewhere) } }
                    // Airports and airlines have their code, and need not be there.
                    "place" if self.d.get(&t).is_none() && !self.new.contains_key(&t) => match tripview_core::airports::airport(t.strip_prefix("place:").unwrap_or_default()) { Some(a) => { add::port(self.d, a, &mut self.out); } None => self.known(kind, &t, &at)? },
                    "company" if self.d.get(&t).is_none() && !self.new.contains_key(&t) => match t.strip_prefix("company:").filter(|c| crate::airlines::airline(c, None).is_some()) { Some(c) => self.out.extend([Step::Create(t.clone()), Step::Set(t.clone(), "code".into(), json!(c))]), None => self.known(kind, &t, &at)? },
                    _ => self.known(kind, &t, &at)?,
                }
                json!(t)
            }
            Type::Set(_) => return no(format!("{at}: see FORMAT.md")),
        })
    }
    fn zone_of(&self, id: &str, key: &str, all: &Map<String, Value>) -> Option<String> {
        let kind = kinds::kind(id.split(':').next()?)?;
        let side = if kind.shape != Shape::Journey { "place" } else if key.starts_with("depart") || ["took_off", "boarding"].contains(&key) { "from" } else { "to" };
        let place = all.get(side).and_then(Value::as_str).or_else(|| self.d.get(id)?.text(side))?;
        self.d.get(place).and_then(|p| p.text("zone")).map(String::from).or_else(|| self.new.get(place)?.get("zone")?.as_str().map(Into::into)).or_else(|| Some(self.d.airport(place)?.zone.to_string()))
    }
    /// What goes with it, as when the user adds something: who is on it, and the days of the trip.
    fn around(&mut self, things: &[(String, Map<String, Value>)]) -> Result<(), No> {
        let mut days: BTreeMap<String, Vec<Date>> = BTreeMap::new();
        let mut more = vec![];
        for (id, _) in things {
            let item = kinds::kind(id.split(':').next().unwrap_or_default()).is_some_and(|k| k.item);
            let (set, old) = (|key: &str| self.out.iter().rev().find_map(|s| match s { Step::Set(r, f, v) if r == id && f == key => Some(v.clone()), _ => None }), self.d.get(id));
            if id.starts_with("trip:") && self.new.contains_key(id) {
                if set("owner").is_none() { more.push(Step::Set(id.clone(), "owner".into(), json!(ME))) }
                if !self.out.iter().any(|s| matches!(s, Step::Set(r, f, _) if r == id && f.starts_with("people/"))) { more.push(Step::Set(id.clone(), format!("people/{ME}"), json!(true))) }
            }
            if !item || self.out.contains(&Step::Delete(id.clone())) { continue }
            let Some(trip) = set("trip").and_then(|v| v.as_str().map(String::from)).or_else(|| old?.text("trip").map(Into::into)) else { continue };
            for k in ["departs", "arrives"] { if let Some(m) = set(k).and_then(|v| serde_json::from_value::<Moment>(v).ok()) { days.entry(trip.clone()).or_default().push(m.local.date()) } }
            let on = |id: &str| -> BTreeSet<String> { self.out.iter().filter_map(|s| match s { Step::Set(r, f, Value::Bool(true)) if r == id => f.strip_prefix("people/").filter(|p| !p.contains('/')).map(String::from), _ => None }).collect() };
            let mut there = on(&trip); there.extend(self.trip_of(&trip).into_iter().flat_map(|t| t.people.iter().cloned())); if there.is_empty() { there.insert(ME.into()); }
            let here = on(id);
            // Nobody said who: all of the trip.
            if self.new.contains_key(id) && !self.out.iter().any(|s| matches!(s, Step::Set(r, f, _) if r == id && f.starts_with("people/"))) { more.extend(there.iter().map(|p| Step::Set(id.clone(), format!("people/{p}"), json!(true)))) }
            more.extend(here.difference(&there).map(|p| Step::Set(trip.clone(), format!("people/{p}"), json!(true))));
        }
        for (trip, on) in days {
            let said = |k: &str| self.out.iter().rev().find_map(|s| match s { Step::Set(r, f, v) if *r == trip && f == k => Some(v.as_str()?.parse::<Date>().ok()), _ => None }).flatten().or_else(|| self.d.get(&trip)?.text(k)?.parse().ok());
            let (Some(a), Some(z)) = (on.iter().min(), on.iter().max()) else { continue };
            // It only grows: what the user gave it stays.
            if said("start").is_none_or(|s| *a < s) { more.push(Step::Set(trip.clone(), "start".into(), json!(a.to_string()))) }
            if said("end").is_none_or(|e| *z > e) { more.push(Step::Set(trip, "end".into(), json!(z.to_string()))) }
        }
        self.out.extend(more); Ok(())
    }
}

/// What was changed, for the user: the names of the trips.
pub fn about(d: &Data, steps: &[Step]) -> String {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for s in steps { let (Step::Set(r, ..) | Step::Create(r) | Step::Delete(r) | Step::Restore(r)) = s; let trip = if r.starts_with("trip:") { Some(r.as_str()) } else { d.get(r).and_then(|r: &Record| r.text("trip")) }; out.extend(trip.and_then(|t| d.trip(t)).map(|t| t.name.clone()).filter(|n| !n.is_empty())); }
    out.into_iter().collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join("tripview-changes")).unwrap() }
    fn made() -> Store {
        let mut s = Store::in_memory().unwrap();
        let d = data(&s); let Found::Do(all) = ask(&s, &d, json!([
            { "id": "person:ann", "name": "Ann" },
            { "id": "trip:1", "name": "Lisbon", "people/person:me": true, "people/person:ann": true },
            { "id": "flight:1", "trip": "trip:1", "number": "TP 823", "airline": "company:TP", "from": "place:MXP", "to": "place:LIS", "departs": "2030-03-01T10:00:00", "arrives": { "local": "2030-03-01T12:00:00" } },
        ])) else { panic!() };
        crate::edit::apply(&mut s, &all).unwrap(); s
    }
    fn ask(s: &Store, d: &Data, v: Value) -> Found { understand(d, &|id| s.record(id).unwrap(), json!({ "changes": v }).to_string().as_bytes()) }
    fn change(s: &mut Store, v: Value) -> Vec<Step> { match ask(s, &data(s), v) { Found::Do(x) => crate::edit::apply(s, &x).unwrap(), x => panic!("{x:?}") } }

    #[test]
    fn a_trip_is_made_out_of_little() {
        let s = made(); let d = data(&s); let (t, f) = (d.trip("trip:1").unwrap(), d.get("flight:1").unwrap());
        assert_eq!((t.name.as_str(), t.owner.as_str(), t.start.unwrap().to_string(), t.end.unwrap().to_string(), t.items.len(), t.people.len()), ("Lisbon", ME, "2030-03-01".into(), "2030-03-01".into(), 1, 2));
        // The airports, the airline, the time zones and who is on it were not said.
        assert_eq!((d.town("place:LIS").as_str(), f.moment("departs").unwrap().zone.as_deref(), f.moment("arrives").unwrap().zone.as_deref()), ("Lisbon", Some("Europe/Rome"), Some("Europe/Lisbon")));
        assert_eq!(f.members("people").count(), 2); assert!(d.airline(f).is_some() && d.ends_at(f).1.is_some());
    }
    #[test]
    fn the_same_again_changes_nothing_and_all_can_be_undone() {
        let mut s = made(); let before = s.records().unwrap();
        let v = json!([{ "id": "flight:1", "from_gate": { "value": "B2", "by": "you" }, "people/person:me/seat": "12A", "note": "x" }, { "id": "stay:1", "trip": "trip:1", "name": "Hotel", "arrives": "2030-03-01", "departs": "2030-03-08" }]);
        let back = change(&mut s, v.clone()); let d = data(&s);
        assert_eq!((d.get("flight:1").unwrap().text("from_gate"), d.trip("trip:1").unwrap().end.unwrap().to_string()), (Some("B2"), "2030-03-08".into()));
        assert_eq!(ask(&s, &d, v), Found::Do(vec![]));
        assert_eq!(about(&d, &[Step::Set("stay:1".into(), "x".into(), Value::Null)]), "Lisbon");
        crate::edit::apply(&mut s, &back).unwrap(); let d = data(&s);
        assert!(d.get("stay:1").is_none() && d.get("flight:1").unwrap().text("from_gate").is_none() && d.trip("trip:1").unwrap().end.unwrap().to_string() == "2030-03-01"); drop(before);
        change(&mut s, json!([{ "id": "trip:1", "deleted": true }])); let d = data(&s); assert!(d.trip("trip:1").is_none() && d.get("flight:1").is_none());
        assert_eq!(ask(&s, &d, json!([{ "id": "trip:1", "deleted": true }])), Found::Do(vec![]));
    }
    #[test]
    fn another_day_takes_the_old_answers_with_it() {
        let mut s = made(); let live = crate::live::answer_id("flight:1", "skylink");
        s.edit(|e| e.set(&live, "answer", json!({ "fields": { "from_gate": "C9" } }))).unwrap();
        change(&mut s, json!([{ "id": "flight:1", "from_terminal": "1" }])); assert!(data(&s).get(&live).is_some());
        change(&mut s, json!([{ "id": "flight:1", "departs": "2030-03-02T10:00:00", "arrives": "2030-03-02T12:00:00" }])); assert!(data(&s).get(&live).is_none());
    }
    #[test]
    fn nothing_else_gets_in() {
        let s = made(); let d = data(&s);
        for (v, why) in [
            (json!([{ "id": "setting:key-skylink", "value": "x" }]), "cannot be changed"), (json!([{ "id": "setting:shared", "trip:1": {} }]), "cannot be changed"), (json!([{ "id": "answer:track-1", "answer": {} }]), "cannot be changed"),
            (json!([{ "id": "file:abc", "name": "x" }]), "cannot be changed"), (json!([{ "id": "flight:../x", "trip": "trip:1" }]), "is not like"), (json!([{ "id": "flight:1", "gate": "B2" }]), "no field \"gate\""),
            (json!([{ "id": "flight:1", "departs": "soon" }]), "the clock there"), (json!([{ "id": "flight:1", "departs": { "local": "2030-03-01T10:00:00", "zone": "Mars/Base" } }]), "time zone"), (json!([{ "id": "flight:1", "cancelled": "yes" }]), "true or false"),
            (json!([{ "id": "flight:1", "trip": null }]), "always in a trip"), (json!([{ "id": "flight:1", "trip": "trip:9" }]), "there is no trip:9"), (json!([{ "id": "flight:1", "to": "place:nowhere" }]), "there is no"), (json!([{ "id": "flight:1", "people/person:bob": true }]), "there is no person:bob"),
            (json!([{ "id": "flight:1", "files/file:abc": true }]), "there is no file:abc"), (json!([{ "id": "flight:2", "from_gate": "B2" }]), "is not there"), (json!([{ "id": "person:ann", "deleted": true }]), "cannot be deleted"), (json!([{ "id": "trip:1", "purpose": "fun" }]), "one of"), (json!("x"), "is missing"),
            (json!([{ "id": "place:x", "name": "X", "website": "javascript:alert(1)" }]), "https"), (json!([{ "id": "booking:1", "price": "120" }]), "amount"),
        ] { match ask(&s, &d, v.clone()) { Found::Refused(w) => assert!(w.contains(why), "{v}: {w}"), x => panic!("{v}: {x:?}") } }
        assert!(matches!(understand(&d, &|_| None, b"{"), Found::Refused(_)));
        // One thing that is wrong, and nothing of the file is done.
        assert!(matches!(ask(&s, &d, json!([{ "id": "flight:1", "from_gate": "B2" }, { "id": "flight:1x", "x": 1 }])), Found::Refused(_)));
    }
    #[test]
    fn a_year_that_is_not_here_waits_for_a_device_that_has_it() {
        let mut s = made(); let today = jiff::civil::date(2032, 1, 1); s.settle(today, &BTreeSet::new()).unwrap();
        let d = data(&s); let old: BTreeSet<String> = ["2030".to_string()].into(); crate::years::keep(&mut s, &d, &old, today).unwrap(); s.forget(&old).unwrap();
        let d = data(&s); assert!(d.trip("trip:1").unwrap().away.is_some());
        for v in [json!([{ "id": "flight:1", "from_gate": "B2" }]), json!([{ "id": "trip:1", "name": "X" }]), json!([{ "id": "stay:1", "trip": "trip:1", "arrives": "2030-03-01" }])] { assert_eq!(ask(&s, &d, v), Found::Elsewhere) }
    }

    /// The table in `FORMAT.md`: every field there is, by what it takes.
    fn table() -> String {
        let all = |f: &[kinds::Field]| f.iter().filter(|f| f.key != "people" && f.key != "files").map(|f| {
            let is = match f.is { Type::Text | Type::Code | Type::Long | Type::Phone | Type::Email => correct::one_of(f.key).map(|o| o.join(" / ")), Type::Link => Some("link".into()), Type::Number => Some("number".into()), Type::Yes => Some("true / false".into()), Type::Date => Some("day".into()), Type::Money => Some("money".into()), Type::Moment => Some("time".into()), Type::Point => Some("[longitude, latitude]".into()), Type::Of(k) => Some(format!("id of a {k}")), Type::Set(_) => None };
            is.map_or(format!("`{}`", f.key), |i| format!("`{}` ({i})", f.key))
        }).collect::<Vec<_>>().join(", ");
        let mut out = String::from("| Kind | Fields |\n|---|---|\n");
        for k in kinds::KINDS.iter().filter(|k| is_open(k.id)) { out += &format!("| `{}` | {} |\n", k.id, all(k.fields)) }
        out + &format!("| a traveller, under `people/<person>/` | {} |\n", all(TRAVELLER))
    }
    /// `TRIP_OUT=file` writes what belongs there.
    #[test]
    fn the_description_has_every_field() {
        if let Ok(f) = std::env::var("TRIP_OUT") { std::fs::write(f, table()).unwrap() }
        assert!(WORDS.contains(&table()), "the table in FORMAT.md is not that of kinds.rs: TRIP_OUT=file writes it");
        // The examples in it work.
        let s = Store::in_memory().unwrap(); let d = data(&s);
        for x in WORDS.split("```json\n").skip(1).map(|x| x.split("```").next().unwrap()).filter(|x| x.contains("\"changes\"")) { assert!(matches!(understand(&d, &|_| None, x.as_bytes()), Found::Do(s) if !s.is_empty()), "{x}") }
        // An assistant reads no more at once.
        assert!(WORDS.len() < 200 * 1024);
    }
}
