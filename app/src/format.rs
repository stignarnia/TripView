//! The files that hold the trips, on a server and in an export: which there are (`split`), and how one is written and read. `FORMAT.md` describes them for others: what changes here changes there.
//! Easy to read for people and programs: each field has the one value to show, with who said it and when. What services said of a flight is in that flight.
//! Nothing may be lost on the way: `write` reads back what it wrote, and what does not come back the same is written as plain lines instead.
use crate::live::SERVICES;
use anyhow::{Context, Result, ensure};
use jiff::civil::Date;
use serde_json::{Map, Value, json};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, hash::{DefaultHasher, Hash, Hasher}};
use tripview_core::{Entry, Record, kinds, parcels::{self, Homes, NOW}};

pub const VERSION: u64 = 2;
pub const APP: &str = env!("CARGO_PKG_VERSION");
pub const TRIPS: &str = "trips";
pub const COMMON: &str = "common";
pub const LOOKED: &str = "looked";
pub const SETTINGS: &str = "settings";
/// The list of all trips. It is made out of the others, and never read by the app.
pub const LIST: &str = "common/trips.json";
/// Those of `common/`, all of them always at hand.
const SHELVES: [&str; 5] = ["people", "places", "companies", "planes", "years"];
const YOU: &str = "you";
const DELETED: &str = "deleted";

// ── Which file ───────────────────────────────────────────────────────────────

/// Where a file lies: `trips/2024-<trip>`, `common/more-2024`, and the device that wrote it, where each writes its own.
#[derive(Debug, PartialEq)]
pub struct Spot { pub base: String, pub parcel: String, pub device: Option<String> }
fn is_name(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }
fn is_time(p: &str) -> bool { p == NOW || parcels::is_year(p) }
pub fn path(base: &str, device: Option<&str>) -> String { match device { Some(d) => format!("{base}.{d}.json"), None => format!("{base}.json") } }
pub fn is_setting(id: &str) -> bool { id.starts_with("setting:") || id.starts_with("budget:") }
/// None: it is not one of ours, or the list.
pub fn read_path(path: &str) -> Option<Spot> {
    let (folder, file) = path.split_once('/')?;
    let mut parts = file.strip_suffix(".json")?.split('.');
    let (name, device) = (parts.next()?, parts.next());
    if parts.next().is_some() || !is_name(name) || device.is_some_and(|d| d.is_empty() || !d.bytes().all(|b| b.is_ascii_alphanumeric())) { return None }
    let parcel = match folder {
        TRIPS => name.split_once('-').filter(|x| is_time(x.0) && !x.1.is_empty())?.0,
        COMMON if SHELVES.contains(&name) => NOW,
        COMMON => name.strip_prefix("more-").filter(|p| is_time(p))?,
        SETTINGS if name == SETTINGS => NOW,
        LOOKED if parcels::is_looked(name) && parcels::is_name(name) => name,
        _ => return None,
    };
    Some(Spot { base: format!("{folder}/{name}"), parcel: parcel.into(), device: device.map(Into::into) })
}
fn shelf(id: &str) -> String {
    let (kind, rest) = id.split_once(':').unwrap_or((id, ""));
    match (kind, rest.split('-').next().unwrap_or_default()) {
        ("person", _) => "common/people".into(), ("place", _) | ("answer", "place" | "floors") => "common/places".into(), ("company", _) => "common/companies".into(),
        ("answer", "plane" | "hex") => "common/planes".into(), ("year", _) => "common/years".into(), ("setting" | "budget", _) => "settings/settings".into(),
        _ => format!("common/more-{NOW}"),
    }
}
/// The trips each record belongs to. One that is not here belongs to none.
fn owners(all: &[Record]) -> HashMap<&str, BTreeSet<&str>> {
    let mut out: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    let mut bookings: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for r in all {
        if r.kind() == "trip" { out.insert(&r.id, [r.id.as_str()].into()); }
        if kinds::kind(r.kind()).is_some_and(|k| k.item) && let Some(t) = r.text("trip") { out.insert(&r.id, [t].into()); if let Some(b) = r.text("booking") { bookings.entry(b).or_default().insert(t); } }
    }
    out.extend(bookings);
    let flights: HashMap<&str, BTreeSet<&str>> = out.iter().filter_map(|(id, t)| Some((id.strip_prefix("flight:")?, t.clone()))).collect();
    for r in all.iter().filter(|r| r.kind() == "answer") { if let Some(t) = of_flight(&r.id).and_then(|f| flights.get(f)) { out.insert(&r.id, t.clone()); } }
    let ids: HashMap<&str, &str> = all.iter().filter(|r| r.kind() == "file").map(|r| (r.id.as_str(), r.id.as_str())).collect();
    let papers: Vec<(&str, Vec<&str>)> = all.iter().map(|r| (r.id.as_str(), parcels::files_in(r).iter().filter_map(|f| ids.get(f.as_str()).copied()).collect::<Vec<_>>())).filter(|p| !p.1.is_empty()).collect();
    // An email has papers of its own.
    for _ in 0..4 { for (of, files) in &papers { if let Some(t) = out.get(of).cloned() { for f in files { out.entry(f).or_default().extend(t.iter().copied()) } } } }
    out
}
/// The flight an answer is about, without its kind.
fn of_flight(answer: &str) -> Option<&str> {
    let (what, of) = answer.strip_prefix("answer:")?.split_once('-')?;
    match what { "track" | "board" | "delay" | "legs" => Some(of), "live" => Some(of.rsplit_once('-')?.0), _ => None }
}
/// Which entries lie in which file (`Spot::base`), of the parcels that `held` says.
/// What belongs to a trip is in the file of that trip. A thing that was moved to another time leaves behind where it went, for who holds only the old one.
pub fn split<'a>(entries: &'a [Entry], all: &[Record], homes: &Homes, held: impl Fn(&str) -> bool, today: Date) -> BTreeMap<String, Vec<&'a Entry>> {
    let owners = owners(all);
    let trips: HashMap<&str, String> = all.iter().filter(|r| r.kind() == "trip" && is_name(r.id.trim_start_matches("trip:"))).map(|r| (r.id.as_str(), parcels::of_trip(r, today))).collect();
    let mut by: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for e in entries { by.entry(&e.record).or_default().push(e) }
    let mut out: BTreeMap<String, BTreeMap<(&str, &str), &Entry>> = BTreeMap::new();
    let mut put = |base: String, all: &[&'a Entry]| out.entry(base).or_default().extend(all.iter().map(|e| ((e.record.as_str(), e.field.as_str()), *e)));
    let none = BTreeSet::new();
    for (id, own) in &by {
        let of: Vec<(&str, &String)> = owners.get(id).unwrap_or(&none).iter().filter_map(|t| Some((*t, trips.get(t)?))).collect();
        for p in homes.get(*id).into_iter().flatten().filter(|p| held(p)) {
            if parcels::is_looked(p) { put(format!("{LOOKED}/{p}"), own); continue }
            let mut found = false;
            for (t, _) in of.iter().filter(|t| t.1 == p) { found = true; put(format!("{TRIPS}/{p}-{}", t.trim_start_matches("trip:")), own) }
            if found { continue }
            let more = format!("{COMMON}/more-{p}");
            if of.is_empty() { put(if p == NOW { shelf(id) } else { more }, own); continue }
            // Moved away. An answer, a booking and a paper go where their flight goes.
            if id.starts_with("answer:") || id.starts_with("booking:") || id.starts_with("file:") { continue }
            for (t, _) in &of { put(more.clone(), &by.get(t).into_iter().flatten().filter(|e| ["start", "end"].contains(&e.field.as_str())).copied().collect::<Vec<_>>()) }
            put(more, &own.iter().filter(|e| ["trip", "start", "end", DELETED].contains(&e.field.as_str())).copied().collect::<Vec<_>>());
        }
    }
    out.into_iter().filter(|f| !f.1.is_empty()).map(|(b, e)| (b, e.into_values().collect())).collect()
}

// ── One file ─────────────────────────────────────────────────────────────────

/// What an id is called, for places, people and companies.
pub type Names = BTreeMap<String, String>;
pub fn names(all: &[Record]) -> Names {
    all.iter().filter(|r| !r.is_deleted()).filter_map(|r| {
        let name = match r.kind() {
            "place" => r.text("code").and_then(|c| tripview_core::airports::which(c)).or_else(|| r.text("code").and_then(|_| r.text("city"))).or(r.text("name")),
            "person" | "company" => r.text("name"),
            _ => None,
        };
        Some((r.id.clone(), name?.to_string()))
    }).collect()
}
fn name_of(id: &str, names: &Names) -> Option<String> { names.get(id).cloned().or_else(|| crate::airlines::airline(id.strip_prefix("company:")?, None).map(|a| a.name.to_string())) }
fn stamp(e: &Entry) -> Value { Value::String(e.stamp.as_str().into()) }

/// An answer about a flight that can be told apart into the fields of that flight: who gave it, its stamp, those fields, and what else it says.
struct Said<'a> { by: &'a str, entry: &'a Entry, fields: &'a Map<String, Value>, rest: Map<String, Value> }
fn said<'a>(id: &'a str, own: &[&'a Entry]) -> Option<(&'a str, Said<'a>)> {
    let flight = of_flight(id)?;
    let by = if id.starts_with("answer:track-") { "track" } else { SERVICES.iter().find(|s| id.ends_with(&format!("-{s}")))? };
    let [entry] = own else { return None };
    if entry.field != "answer" || !id.starts_with(if by == "track" { "answer:track-" } else { "answer:live-" }) { return None }
    let all = entry.value.as_object()?; let fields = all.get("fields")?.as_object()?;
    if all.contains_key("gave") || all.contains_key("changed") { return None }
    Some((flight, Said { by, entry, fields, rest: all.iter().filter(|(k, _)| *k != "fields").map(|(k, v)| (k.clone(), v.clone())).collect() }))
}
fn record(id: &str, own: &[&Entry], said: &[Said], names: &Names) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), json!(id));
    out.insert("kind".into(), json!(id.split(':').next()));
    let mut fields: BTreeMap<&str, Map<String, Value>> = BTreeMap::new();
    for e in own {
        let mut f = Map::new();
        f.insert("value".into(), e.value.clone()); f.insert("by".into(), json!(YOU)); f.insert("changed".into(), stamp(e));
        fields.insert(&e.field, f);
    }
    // In the order in which the app believes them.
    for s in said { for (k, v) in s.fields {
        let f = fields.entry(k).or_default();
        if f.get("value").is_none_or(Value::is_null) {
            // The user has emptied it, or says nothing of it.
            if let Some(c) = f.remove("changed") { f.insert("emptied".into(), c); }
            f.insert("value".into(), v.clone()); f.insert("by".into(), json!(s.by)); f.insert("changed".into(), stamp(s.entry));
        } else { f.entry("others").or_insert_with(|| json!({}))[s.by] = v.clone(); }
    } }
    for (k, mut f) in fields {
        let id = f.get("value").and_then(Value::as_str).or_else(|| k.rsplit_once('/').map(|x| x.1));
        if let Some(n) = id.and_then(|i| name_of(i, names)) { f.insert("name".into(), json!(n)); }
        out.insert(k.into(), f.into());
    }
    if !said.is_empty() {
        out.insert("answers".into(), said.iter().map(|s| { let mut a = s.rest.clone(); a.insert("gave".into(), s.fields.keys().cloned().collect()); a.insert("changed".into(), stamp(s.entry)); (s.by.to_string(), Value::Object(a)) }).collect::<Map<_, _>>().into());
    }
    out.into()
}
fn entry(id: &str, field: &str, value: Value, changed: &Value) -> Result<Entry> { Ok(serde_json::from_value(json!({ "id": id, "field": field, "value": value, "changed": changed }))?) }
/// The other way round.
fn unfold(r: &Value, out: &mut Vec<Entry>) -> Result<()> {
    let r = r.as_object().context("a record is no object")?;
    let id = r.get("id").and_then(Value::as_str).context("a record without an id")?;
    let answers = r.get("answers").and_then(Value::as_object);
    for (k, f) in r.iter().filter(|(k, _)| !["id", "kind", "answers"].contains(&k.as_str())) {
        let f = f.as_object().with_context(|| format!("{id}: {k}"))?;
        if let Some(c) = f.get("emptied") { out.push(entry(id, k, Value::Null, c)?) }
        else if f.get("by").is_some_and(|b| b == YOU) { let c = f.get("changed").with_context(|| format!("{id}: {k} without its time"))?; out.push(entry(id, k, f.get("value").cloned().unwrap_or_default(), c)?) }
    }
    for (by, a) in answers.into_iter().flatten() {
        let mut a = a.as_object().with_context(|| format!("{id}: {by}"))?.clone();
        let changed = a.remove("changed").context("an answer without its time")?;
        let gave = a.remove("gave").unwrap_or_default();
        let mut fields = Map::new();
        for k in gave.as_array().into_iter().flatten().filter_map(Value::as_str) {
            let f = r.get(k).with_context(|| format!("{id}: {k} is missing"))?;
            let v = if f["by"] == by.as_str() { f.get("value") } else { f["others"].get(by) };
            fields.insert(k.into(), v.with_context(|| format!("{id}: {k} of {by} is missing"))?.clone());
        }
        a.insert("fields".into(), fields.into());
        let short = id.split_once(':').context("an id without a kind")?.1;
        out.push(entry(&if by == "track" { format!("answer:track-{short}") } else { format!("answer:live-{short}-{by}") }, "answer", a.into(), &changed)?);
    }
    Ok(())
}

fn dress(base: &str, device: Option<&str>, entries: &[&Entry], names: &Names) -> Value {
    let mut by: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for e in entries { by.entry(&e.record).or_default().push(e) }
    let gone = |own: &[&Entry]| own.iter().find(|e| e.field == DELETED && e.value == true).is_some_and(|d| !own.iter().any(|e| e.stamp > d.stamp));
    let mut answers: HashMap<String, Vec<Said>> = HashMap::new();
    for (id, own) in &by { if let Some((flight, s)) = said(id, own) { let f = format!("flight:{flight}"); if by.get(f.as_str()).is_some_and(|o| !gone(o)) { answers.entry(f).or_default().push(s) } } }
    let rank = |by: &str| SERVICES.iter().position(|s| *s == by).unwrap_or(SERVICES.len());
    for a in answers.values_mut() { a.sort_by_key(|s| rank(s.by)) }
    let within: BTreeSet<&str> = answers.values().flatten().map(|s| s.entry.record.as_str()).collect();
    let mut parts: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for (id, own) in by.iter().filter(|(id, _)| !within.contains(**id)) {
        let kind = id.split(':').next().unwrap_or_default();
        let part = if gone(own) { DELETED } else { match kind { "trip" if base.starts_with(TRIPS) => "trip", "booking" => "bookings", "file" => "documents", k if kinds::kind(k).is_some_and(|k| k.item) => "items", _ => "records" } };
        parts.entry(part).or_default().push(record(id, own, answers.get(*id).map_or(&[], |a| a.as_slice()), names));
    }
    if let Some(items) = parts.get_mut("items") {
        let when = |r: &Value| { let at = |k: &str| r[k]["value"]["local"].as_str().map(String::from); let journey = kinds::kind(r["kind"].as_str().unwrap_or_default()).is_some_and(|k| k.shape == kinds::Shape::Journey); let (a, b) = (at("departs"), at("arrives")); if journey { a.or(b) } else { b.or(a) } };
        items.sort_by_cached_key(|r| (when(r), r["id"].as_str().map(String::from)));
    }
    let mut out = head(device);
    if let Some(mut t) = parts.remove("trip") { if t.len() == 1 { out.insert("trip".into(), t.remove(0)); } else { parts.entry("records").or_default().extend(t) } }
    for (k, v) in parts { out.insert(k.into(), v.into()); }
    out.into()
}
fn head(device: Option<&str>) -> Map<String, Value> {
    let mut out = Map::from_iter([("tripview".into(), json!(VERSION)), ("app".into(), json!(APP))]);
    if let Some(d) = device { out.insert("device".into(), json!(d)); }
    out
}
fn text(v: &Value, base: &str) -> Result<String> { Ok(if base.starts_with(TRIPS) { serde_json::to_string_pretty(v)? } else { serde_json::to_string(v)? }) }
/// The order of what is in a value has no meaning, and a value that came through a file has another.
fn level(v: &Value) -> Value {
    match v { Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), level(v))).collect::<BTreeMap<_, _>>().into_iter().collect::<Map<_, _>>().into(), Value::Array(a) => a.iter().map(level).collect(), v => v.clone() }
}
fn sorted(all: &[Entry]) -> Vec<(&str, &str, String, &str)> { let mut v: Vec<_> = all.iter().map(|e| (e.record.as_str(), e.field.as_str(), level(&e.value).to_string(), e.stamp.as_str())).collect(); v.sort(); v }

/// The text of a file.
pub fn write(base: &str, device: Option<&str>, entries: &[&Entry], names: &Names) -> Result<String> {
    let nice = text(&dress(base, device, entries, names), base)?;
    let own: Vec<Entry> = entries.iter().map(|e| (*e).clone()).collect();
    if read(nice.as_bytes()).is_ok_and(|f| sorted(&f.entries) == sorted(&own)) { return Ok(nice) }
    // Such as a field of tomorrow that is called "id".
    log::info!("{base} is written as plain lines");
    let mut out = head(device); out.insert("plain".into(), serde_json::to_value(entries)?);
    text(&out.into(), base)
}
/// What a file says.
#[derive(Debug)]
pub struct Sheet { pub device: Option<String>, pub entries: Vec<Entry>, app: String, names: u64 }
/// Written by a version of this app that writes differently: it is left as it is.
#[derive(Debug)]
pub struct Newer;
impl std::fmt::Display for Newer { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("written by a newer TripView") } }
impl std::error::Error for Newer {}
/// One cut short on its way is an error, not a shorter file.
pub fn read(bytes: &[u8]) -> Result<Sheet> {
    let v: Value = serde_json::from_slice(bytes)?;
    let version = v["tripview"].as_u64().context("not a TripView file")?;
    if version > VERSION { return Err(Newer.into()) }
    ensure!(version == VERSION, "written by an older TripView");
    let mut out = vec![];
    if let Some(p) = v.get("plain") { out = serde_json::from_value(p.clone())? }
    if let Some(t) = v.get("trip") { unfold(t, &mut out)? }
    for k in ["items", "bookings", "documents", "records", DELETED] { for r in v.get(k).and_then(Value::as_array).into_iter().flatten() { unfold(r, &mut out)? } }
    let mut called = BTreeSet::new(); gather(&v, &mut called);
    Ok(Sheet { device: v["device"].as_str().map(Into::into), entries: out, app: v["app"].as_str().unwrap_or_default().into(), names: hash(&called) })
}
fn gather(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => { if let (Some(n), true) = (o.get("name").and_then(Value::as_str), o.contains_key("by") && o.contains_key("value")) { out.insert(format!("{}={n}", o["value"])); } for x in o.values() { gather(x, out) } }
        Value::Array(a) => for x in a { gather(x, out) },
        _ => {}
    }
}
fn hash(x: &impl Hash) -> u64 { let mut h = DefaultHasher::new(); x.hash(&mut h); h.finish() }

/// What a file holds, to know whether it must be written anew: the fields, the names beside them, and which version wrote it.
pub fn print(s: &Sheet) -> String { format!("{:016x} {:016x} {} {}", hash(&sorted(&s.entries)), s.names, s.app, s.entries.len()) }
/// Whether the file with this print still does for what is to be in it. Names alone are not written over a newer version's, or two versions would never come to rest.
pub fn does(there: &str, wanted: &str) -> bool {
    let cut = |p: &str| { let mut x = p.split(' ').map(String::from); (x.next(), x.next(), x.next().unwrap_or_default().split('.').map(|n| n.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>()) };
    let (a, b) = (cut(there), cut(wanted));
    a.0 == b.0 && (a.1 == b.1 || a.2 > b.2)
}

/// The list of all trips, newest first: what a program looks at to know which there are. It is made only out of what every device has. Where each device writes its own files, a trip has several: then `file` is what their names begin with.
/// `links`: the one behind the private link, in which each trip has its own, and which says where changes are left if it also edits. The other has neither.
pub fn list(all: &[Record], names: &Names, shared: bool, links: bool, today: Date) -> Result<String> {
    let mut out: BTreeMap<String, (Option<String>, Value)> = BTreeMap::new();
    let of = |id: &str| all.iter().find(|r| links && r.id == id);
    let way_in = crate::links::way_in(of(crate::links::LINKS), of(crate::links::CHANGES));
    let links = of(crate::links::LINKS).filter(|r| crate::links::is_on(Some(r)));
    let mut put = |id: &str, name: &str, start: Option<&str>, end: Option<&str>, people: Vec<&str>, owner: Option<&str>, parcel: &str| {
        let people: Vec<Value> = people.into_iter().map(|p| json!({ "id": p, "name": name_of(p, names) })).collect();
        let file = format!("{TRIPS}/{parcel}-{}{}", id.trim_start_matches("trip:"), if shared { ".json" } else { "" });
        let mut t = json!({ "id": id, "name": name, "start": start, "end": end, "owner": owner.unwrap_or(kinds::ME), "people": people, "file": file });
        // For programs that cannot sign in, once the user wants that.
        if let Some(l) = crate::links::told(links, id, "link") { t["link"] = json!(l) }
        out.insert(id.into(), (start.or(end).map(Into::into), t));
    };
    for y in all.iter().filter(|r| r.kind() == "year" && !r.is_deleted()) { for t in y.get("trips").and_then(Value::as_array).into_iter().flatten() {
        let s = |k: &str| t[k].as_str();
        if let (Some(id), Some(name)) = (s("id"), s("name")) { put(id, name, s("start"), s("end"), t["people"].as_array().into_iter().flatten().filter_map(Value::as_str).collect(), s("owner"), y.id.trim_start_matches("year:")) }
    } }
    for t in all.iter().filter(|r| r.kind() == "trip" && !r.is_deleted() && parcels::of_trip(r, today) == NOW) { put(&t.id, t.text("name").unwrap_or("Trip"), t.text("start"), t.text("end"), t.members("people").collect(), t.text("owner"), NOW) }
    let mut trips: Vec<(Option<String>, Value)> = out.into_values().collect();
    trips.sort_by(|a, b| (&b.0, b.1["id"].as_str()).cmp(&(&a.0, a.1["id"].as_str())));
    let mut v = head(None); if let Some(w) = way_in { v.insert("changes".into(), json!(w)); }
    v.insert("trips".into(), trips.into_iter().map(|t| t.1).collect());
    Ok(serde_json::to_string_pretty(&v)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    const TODAY: Date = jiff::civil::date(2030, 1, 1);
    fn at(h: &str) -> Value { json!({ "local": format!("2030-03-01T{h}:00"), "zone": "Europe/Rome" }) }
    fn made() -> Store {
        let mut s = Store::in_memory().unwrap(); let paper = format!("file:{}", "a".repeat(64));
        s.edit(|e| {
            e.set("trip:1", "name", "Lisbon")?; e.set("trip:1", "start", "2030-03-01")?; e.set("trip:1", "end", "2030-03-08")?; e.set("trip:1", "people/person:me", true)?;
            e.set("person:me", "name", "Ann")?; e.set("place:LIS", "code", "LIS")?; e.set("place:LIS", "city", "Lisbon")?;
            for (k, v) in [("trip", json!("trip:1")), ("to", json!("place:LIS")), ("airline", json!("company:TP")), ("from_gate", json!("B2")), ("belt", json!("7")), ("departs", at("10:00")), ("booking", json!("booking:1")), ("people/person:me", json!(true)), ("people/person:me/seat", json!("12A")), (&format!("files/{paper}"), json!(true))] { e.set("flight:x-1", k, v)? }
            e.set("flight:x-1", "belt", Value::Null)?;
            e.set("booking:1", "code", "ABC")?; e.set(&paper, "name", "Ticket")?; e.set("stay:1", "trip", "trip:1")?; e.set("stay:1", "arrives", at("09:00"))?; e.set("setting:key-x", "value", "secret")?;
            e.set("answer:live-x-1-skylink", "answer", json!({ "asked": "now", "hex": null, "fields": { "from_gate": "C9", "belt": "4", "departed": at("10:07") }, "as": "XX 1" }))?;
            e.set("answer:live-x-1-aerodatabox", "answer", json!({ "asked": "then", "fields": { "belt": "5", "aircraft": "A320" } }))?;
            e.set("answer:track-x-1", "answer", json!({ "file": "x", "fields": {} }))?; e.set("answer:delay-x-1", "answer", json!({ "plane": 1 }))?; e.set("flight:gone", "trip", "trip:1")
        }).unwrap();
        s.edit(|e| e.delete("flight:gone")).unwrap();
        s
    }
    fn files(s: &mut Store) -> BTreeMap<String, String> {
        let homes = s.settle(TODAY, &BTreeSet::new()).unwrap(); let (e, r) = (s.entries().unwrap(), s.records().unwrap()); let n = names(&r);
        split(&e, &r, &homes, |_| true, TODAY).into_iter().map(|(b, e)| { let t = write(&b, None, &e, &n).unwrap(); (b, t) }).collect()
    }
    #[test]
    fn a_trip_is_one_file_that_anyone_can_read() {
        let mut s = made(); let f = files(&mut s);
        assert_eq!(f.keys().map(String::as_str).collect::<Vec<_>>(), ["common/people", "common/places", "settings/settings", "trips/now-1"]);
        let v: Value = serde_json::from_str(&f["trips/now-1"]).unwrap(); let flight = &v["items"][1];
        assert_eq!((v["trip"]["name"]["value"].as_str(), v["items"][0]["id"].as_str(), v["deleted"][0]["id"].as_str(), v["bookings"][0]["code"]["value"].as_str()), (Some("Lisbon"), Some("stay:1"), Some("flight:gone"), Some("ABC")));
        assert_eq!((&flight["to"]["name"], &flight["airline"]["name"], &flight["people/person:me"]["name"]), (&json!("Lisbon"), &json!("TAP Air Portugal"), &json!("Ann")));
        // The user's word counts, and the service's stands beside it. What the user emptied, the first service fills.
        assert_eq!((&flight["from_gate"]["value"], &flight["from_gate"]["by"], &flight["from_gate"]["others"]["skylink"]), (&json!("B2"), &json!("you"), &json!("C9")));
        assert_eq!((&flight["belt"]["value"], &flight["belt"]["by"], &flight["belt"]["others"]["aerodatabox"]), (&json!("4"), &json!("skylink"), &json!("5")));
        assert_eq!((&flight["aircraft"]["by"], flight["departed"]["value"]["local"].as_str()), (&json!("aerodatabox"), Some("2030-03-01T10:07:00")));
        assert!(v.get("plain").is_none() && !f["trips/now-1"].contains("secret"));
    }
    #[test]
    fn nothing_is_lost_on_the_way() {
        let mut s = made();
        s.edit(|e| { e.set("submarine:1", "depth", json!([1, null, { "value": "è\n" }]))?; e.set("flight:x-1", "id", "a field of tomorrow")?; e.set("booking:9", "code", "of nothing") }).unwrap();
        let f = files(&mut s); let mut b = Store::in_memory().unwrap();
        for t in f.values() { b.merge(&read(t.as_bytes()).unwrap().entries).unwrap(); }
        assert_eq!(b.entries().unwrap(), s.entries().unwrap()); assert!(f["trips/now-1"].contains("\"plain\"") && !f["common/more-now"].contains("\"plain\""));
        let t = &f["trips/now-1"]; assert!(read(&t.as_bytes()[..t.len() - 1]).is_err() && read(b"{}").is_err() && read(b"").is_err() && read(br#"{"tripview":99}"#).unwrap_err().is::<Newer>());
    }
    #[test]
    fn the_names_of_files_are_understood() {
        for (p, base, parcel, device) in [("trips/now-ab-1.json", "trips/now-ab-1", "now", None), ("trips/2024-ab.4d7.json", "trips/2024-ab", "2024", Some("4d7")), ("common/people.json", "common/people", "now", None), ("common/more-2024.x.json", "common/more-2024", "2024", Some("x")), ("settings/settings.json", "settings/settings", "now", None), ("looked/LIN-2026-12.json", "looked/LIN-2026-12", "LIN-2026-12", None)] {
            let s = read_path(p).unwrap(); assert_eq!((s.base.as_str(), s.parcel.as_str(), s.device.as_deref()), (base, parcel, device)); assert_eq!(path(base, device), p);
        }
        for p in [LIST, "trips/ab.json", "trips/now-.json", "trips/now-a.b.c.json", "trips/now-a (copy).json", "common/x.json", "x/people.json", "trips/now-a..json", "trips/now-a.jsonl", "looked/now.json"] { assert_eq!(read_path(p), None, "{p}") }
    }
    #[test]
    fn a_name_alone_is_not_written_over_a_newer_version() {
        assert!(does("a n 0.3.0", "a n 0.3.0") && !does("a n 0.3.0", "a m 0.3.0") && !does("a n 0.3.0", "a m 0.4.0") && does("a n 0.10.0", "a m 0.4.0") && !does("a n 0.10.0", "b n 0.4.0"));
    }
}
