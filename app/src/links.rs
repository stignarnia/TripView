//! What lies open to whoever has its link, on a Cloudreve. Two things, each only once the user has asked for it:
//! - the private link (`LINKS`), for programs that cannot sign in: the list of trips, in which each trip has a link of its own to its file. It opens everything. If the user wants it to edit too, the list also says where changes are left (`CHANGES`).
//! - a trip that is shared (`SHARED`): a copy for other people, with little in it, which one page for everybody shows (`web.rs`).
//! The user's wish is in the data, so it holds for all devices. `tend` in `link_page.rs` carries it out, now or once the server can be reached.
use crate::{data::{Data, Trip}, format, weather};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tripview_core::{Entry, Record, kinds::{self, ME}, parcels};

/// The short code in a link of Cloudreve is no secret: it has four or five letters, and nobody limits who tries them all. What protects a file is its name, which has to be right too.
/// So whatever gets a link is a copy with a name nobody can guess, made for that link and deleted with it. The files of the trips themselves never get one: whoever had the link once would know their names for good.
pub fn secret_name() -> anyhow::Result<String> { Ok(format!("shared/{}.json", (0..2).map(|_| tripview_core::new_id("s").map(|i| i[2..].to_string())).collect::<anyhow::Result<String>>()?)) }
/// `on`, `edit` if it also edits, `list`, and a field for each trip: `{"path", "link"}`, of its copy. `old`: the copies of a link that was replaced, until they are gone.
pub const LINKS: &str = "setting:links";
/// A field for each trip: `{"file", "link"}`, and `over` once it is to end.
pub const SHARED: &str = "setting:shared";
/// The half of the private link that writes, for Cloudreve has no link that does both: `share`, which is `{"id", "link"}` of the way into `changes/`, and `over` once it is to end.
pub const CHANGES: &str = "setting:changes";
pub const PAGE: &str = "https://stignarnia.github.io/TripView/";

/// The page that shows what lies under a link. What follows the # stays in the browser: the page's own server never hears it. None: a page on the internet may not read from a server without https.
pub fn page_for(link: &str) -> Option<String> { Some(format!("{PAGE}#{}", link.strip_prefix("https://")?)) }
/// The fields of `LINKS` that are no trip.
pub const NO_TRIPS: [&str; 4] = ["on", "edit", "list", "old"];
pub fn edits(r: Option<&Record>) -> bool { is_on(r) && r.and_then(|r| r.get("edit")) == Some(&json!(true)) }
/// Where the private link leaves changes: None if it only reads, or the way is not open yet, or no longer.
pub fn way_in(links: Option<&Record>, changes: Option<&Record>) -> Option<String> { told(changes, "share", "link").filter(|_| edits(links) && changes.and_then(|r| r.get("share")).is_some_and(|v| v["over"] != true)).map(Into::into) }
/// What to write so that the private link is made (`Some`: whether it also edits) or ended. A new one shares nothing with the one before, neither its files nor its way in: whoever had that could else go on, or edit all at once.
pub fn turn(links: Option<&Record>, changes: Option<&Record>, to: Option<bool>) -> anyhow::Result<Vec<(&'static str, String, Value)>> {
    let mut out = vec![];
    if let Some(mut v) = changes.and_then(|r| r.get("share")).cloned() { v["over"] = json!(true); out.push((CHANGES, "share".into(), v)) }
    let Some(edit) = to else { out.push((LINKS, "on".into(), Value::Null)); return Ok(out) };
    let mut old: Vec<Value> = links.and_then(|r| r.get("old")).and_then(Value::as_array).cloned().unwrap_or_default();
    for f in links.into_iter().flat_map(|r| r.fields()) {
        if let Some(p) = told(links, f, "path") { old.push(json!(p)) }
        if !NO_TRIPS.contains(&f) { out.push((LINKS, f.to_string(), Value::Null)) }
    }
    out.extend([("on", json!(true)), ("edit", if edit { json!(true) } else { Value::Null }), ("list", json!({ "path": secret_name()? })), ("old", if old.is_empty() { Value::Null } else { json!(old) })].map(|(k, v)| (LINKS, k.to_string(), v)));
    Ok(out)
}
pub fn is_on(r: Option<&Record>) -> bool { r.and_then(|r| r.get("on")) == Some(&json!(true)) }
/// What a field says of its file and its link.
pub fn told<'a>(r: Option<&'a Record>, field: &str, what: &str) -> Option<&'a str> { r?.get(field)?[what].as_str() }

/// The trips behind the private link as they are in their files, of those that are on this device: what their copies hold. With the ids of all trips there are.
pub fn copies(all: &[Record], entries: &[Entry], held: impl Fn(&str) -> bool, today: Date) -> anyhow::Result<(Vec<(String, String)>, BTreeSet<String>)> {
    let names = format::names(all);
    let list: Value = serde_json::from_str(&format::list(all, &names, true, false, today)?)?;
    let there: BTreeSet<String> = list["trips"].as_array().into_iter().flatten().filter_map(|t| t["id"].as_str().map(Into::into)).collect();
    let mut out = vec![];
    for (base, own) in format::split(entries, all, &parcels::homes(all, today), held, today) {
        let Some((_, id)) = base.strip_prefix("trips/").and_then(|b| b.split_once('-')) else { continue };
        let id = format!("trip:{id}");
        if there.contains(&id) { out.push((id, format::write(&base, None, &own, &names)?)) }
    }
    Ok((out, there))
}

/// What services said that a guest sees too: it says nothing of anybody. The rest stays here, such as what a budget has left.
const SHARED_ANSWERS: [&str; 4] = ["weather", "sky", "delay", "legs"];
/// A trip for other people, in the format of all trips: of each thing in it the fields that `kinds.rs` calls `shared`, and of places and companies they name the same. Nothing else gets in, and a new field has to say there which it is.
pub fn for_others(d: &Data, t: &Trip) -> anyhow::Result<Value> {
    let (mut out, mut todo, mut done): (Vec<Entry>, Vec<&str>, BTreeSet<&str>) = (vec![], std::iter::once(t.id.as_str()).chain(t.items.iter().map(String::as_str)).collect(), BTreeSet::new());
    // Who changed what, and when, is nobody's business.
    let mut tell = |id: &str, k: &str, v: &Value| -> anyhow::Result<()> { out.push(serde_json::from_value(json!({ "id": id, "field": k, "value": v, "changed": "2000-01-01T00:00:00.000Z-000000-shared" }))?); Ok(()) };
    while let Some(id) = todo.pop() {
        let (Some(r), true) = (d.get(id), done.insert(id)) else { continue };
        let Some(kind) = kinds::kind(r.kind()) else { continue };
        // Such as a note: that there is one is private too.
        if kind.item && kind.fields.iter().all(|f| !f.shared) { continue }
        for f in kind.fields.iter().filter(|f| f.shared) {
            let Some(v) = r.get(f.key) else { continue };
            tell(id, f.key, v)?;
            if let (kinds::Type::Of(_), Some(to)) = (f.is, v.as_str()) { todo.push(to) }
        }
    }
    let spots: BTreeSet<String> = done.iter().filter(|i| i.starts_with("place:")).filter_map(|p| weather::spot(d, p)).map(weather::key).collect();
    for a in d.records.values().filter(|r| r.kind() == "answer") {
        let Some((what, of)) = a.id.trim_start_matches("answer:").split_once('-').filter(|x| SHARED_ANSWERS.contains(&x.0)) else { continue };
        let ours = if ["weather", "sky"].contains(&what) { spots.iter().any(|s| of.strip_prefix(s.as_str()).is_some_and(|r| r.is_empty() || t.start.zip(t.end.or(t.start)).is_some_and(|(x, y)| r.trim_start_matches('-').parse::<Date>().is_ok_and(|day| x <= day && day <= y)))) } else { t.items.iter().any(|i| i.strip_prefix("flight:") == Some(of)) };
        if ours && let Some(v) = a.get("answer") { tell(&a.id, "answer", v)?; }
    }
    if let Some(v) = d.get(weather::SETTING).and_then(|r| r.get("value")) { tell(weather::SETTING, "value", v)?; }
    let all: Vec<Record> = d.records.values().cloned().collect();
    Ok(serde_json::from_str(&format::write("trips/shared", None, &out.iter().collect::<Vec<_>>(), &format::names(&all))?)?)
}
/// The user's flights for their shared statistics, so that the link opens the very page of the app: of each what `kinds.rs` calls `shared`, and of the user only what is counted there, which is class, kind of seat and purpose. Never the seat itself, the name of a trip, a booking, a note or who else was there.
pub fn flights<'a>(d: &Data, all: impl Iterator<Item = &'a Record>) -> anyhow::Result<Vec<Entry>> {
    let mut out: BTreeMap<(String, String), Entry> = BTreeMap::new();
    let mut tell = |id: &str, k: &str, v: &Value| -> anyhow::Result<()> { out.insert((id.into(), k.into()), serde_json::from_value(json!({ "id": id, "field": k, "value": v, "changed": "2000-01-01T00:00:00.000Z-000000-shared" }))?); Ok(()) };
    let open = |r: &Record| kinds::kind(r.kind()).into_iter().flat_map(|k| k.fields.iter().filter(|f| f.shared)).filter_map(|f| Some((f, r.get(f.key)?.clone()))).collect::<Vec<_>>();
    for r in all {
        for (f, v) in open(r) {
            tell(&r.id, f.key, &v)?;
            // Of its trip there is only that the user was on it.
            if f.key == "trip" { if let Some(t) = v.as_str() { tell(t, &format!("people/{ME}"), &json!(true))? } continue }
            if let (kinds::Type::Of(_), Some(to)) = (f.is, v.as_str().and_then(|i| d.get(i))) { for (f, v) in open(to) { tell(&to.id, f.key, &v)? } }
        }
        tell(&r.id, &format!("people/{ME}"), &json!(true))?;
        for (k, v) in [("cabin", r.text(&format!("people/{ME}/cabin")).map(String::from)), ("seat_type", d.seat_type(r, ME)), ("seat_special", d.seat_is(r, ME).map(|s| crate::seats::kept(&s)))] { if let Some(v) = v { tell(&r.id, &format!("people/{ME}/{k}"), &json!(v))? } }
        if let Some(p) = d.purpose(r) { tell(&r.id, "purpose", &json!(p))? }
        for a in answers_of(&r.id, r.text("registration")) { if let Some(v) = d.get(&a).and_then(|a| a.get("answer")) { tell(&a, "answer", v)? } }
    }
    Ok(out.into_values().collect())
}
/// Its stops, and how old its plane is.
fn answers_of(flight: &str, tail: Option<&str>) -> Vec<String> { [format!("answer:legs-{}", flight.trim_start_matches("flight:"))].into_iter().chain(tail.map(crate::live::plane_id)).collect() }
/// Out of the file as it was: the flights of trips that are not on this device. None: it holds no flights yet.
pub fn flights_of(before: &[u8], trips: &BTreeSet<String>) -> Option<Vec<Entry>> {
    let all = format::read(before).ok()?.entries;
    if !all.iter().any(|e| e.record.starts_with("flight:")) { return None }
    let ours: BTreeSet<&str> = all.iter().filter(|e| e.field == "trip" && e.value.as_str().is_some_and(|t| trips.contains(t))).map(|e| e.record.as_str()).collect();
    let mut with: BTreeSet<String> = ours.iter().map(|f| f.to_string()).collect();
    for e in all.iter().filter(|e| ours.contains(e.record.as_str())) {
        with.extend(e.value.as_str().filter(|_| ["from", "to", "airline", "operator", "trip"].contains(&e.field.as_str())).map(Into::into));
        with.extend(answers_of(&e.record, e.value.as_str().filter(|_| e.field == "registration")));
    }
    Some(all.into_iter().filter(|e| with.contains(&e.record)).collect())
}
/// The file of the shared statistics: the totals, which friends compare themselves with, and the flights.
pub fn statistics(totals: Value, d: &[Entry], more: &[Entry], names: &format::Names) -> anyhow::Result<Value> {
    // Those of this device last: they are newer.
    let all: BTreeMap<(&str, &str), &Entry> = more.iter().chain(d).map(|e| ((e.record.as_str(), e.field.as_str()), e)).collect();
    let mut v: Value = serde_json::from_str(&format::write("common/shared", None, &all.into_values().collect::<Vec<_>>(), names)?)?;
    v["statistics"] = totals["statistics"].clone(); Ok(v)
}
/// Whether it is written again: something in it changed, or, while the trip goes on, an hour is over. Then the page can say that this is still how it is.
pub fn is_due(before: Option<(u64, i64)>, print: u64, now: Timestamp, t: &Trip, today: Date) -> bool {
    let Some((old, at)) = before else { return true };
    let near = |a: Option<Date>, days: i32| a.is_some_and(|a| a.since(today).is_ok_and(|s| s.get_days() <= days));
    let past = |a: Option<Date>, days: i32| a.is_some_and(|a| today.since(a).is_ok_and(|s| s.get_days() > days));
    old != print || now.as_second() - at >= 3600 && near(t.start, 1) && !past(t.end.or(t.start), 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use tripview_core::Store;
    fn made() -> Store {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (k, v) in [("name", json!("Lisbon")), ("start", json!("2030-03-01")), ("end", json!("2030-03-08")), ("note", json!("SECRET")), ("people/person:me", json!(true))] { e.set("trip:1", k, v)? }
            for (k, v) in [("trip", json!("trip:1")), ("number", json!("XX 12")), ("from", json!("place:LIN")), ("to", json!("place:LIS")), ("from_gate", json!("B2")), ("departs", json!({ "local": "2030-03-01T10:00:00", "zone": "Europe/Rome" })), ("booking", json!("booking:1")), ("note", json!("SECRET")), ("people/person:me", json!(true)), ("people/person:me/seat", json!("SECRET"))] { e.set("flight:1", k, v)? }
            for (k, v) in [("trip", json!("trip:1")), ("name", json!("Hotel")), ("door", json!("SECRET")), ("wifi", json!("SECRET")), ("room", json!("SECRET")), ("arrives", json!({ "local": "2030-03-01T15:00:00", "zone": "Europe/Lisbon" }))] { e.set("stay:1", k, v)? }
            e.set("note:1", "trip", "trip:1")?; e.set("note:1", "name", "SECRET")?;
            e.set("booking:1", "code", "SECRET")?; e.set("person:me", "name", "SECRET")?;
            for (p, c, x, y) in [("place:LIN", "LIN", 9.27, 45.44), ("place:LIS", "LIS", -9.13, 38.77)] { e.set(p, "code", c)?; e.set(p, "city", c)?; e.set(p, "at", json!([x, y]))? }
            Ok(())
        }).unwrap(); s
    }
    #[test]
    fn a_guest_opens_connecting_flights() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            e.set("trip:1", "name", "Hanoi")?; for (p, c) in [("SGN", "Asia/Ho_Chi_Minh"), ("CDG", "Europe/Paris"), ("LIN", "Europe/Rome")] { e.set(&format!("place:{p}"), "code", p)?; e.set(&format!("place:{p}"), "zone", c)? }
            for (id, a, z, out, back) in [("1", ("SGN", "Asia/Ho_Chi_Minh"), ("CDG", "Europe/Paris"), "2030-02-03T23:25:00", "2030-02-04T06:55:00"), ("2", ("CDG", "Europe/Paris"), ("LIN", "Europe/Rome"), "2030-02-04T10:45:00", "2030-02-04T12:15:00")] {
                let id = format!("flight:{id}"); e.set(&id, "trip", "trip:1")?; e.set(&id, "from", format!("place:{}", a.0))?; e.set(&id, "to", format!("place:{}", z.0))?; e.set(&id, "departs", json!({ "local": out, "zone": a.1 }))?; e.set(&id, "arrives", json!({ "local": back, "zone": z.1 }))?;
            }
            Ok(())
        }).unwrap();
        let mut guest = Store::in_memory().unwrap(); guest.merge(&format::read(shared(&s, "trip:1").to_string().as_bytes()).unwrap().entries).unwrap();
        let d = Data::from(&guest, std::env::temp_dir()).unwrap(); let ways = &d.trip("trip:1").unwrap().ways;
        assert_eq!((ways.len(), ways[0].len()), (1, 2)); let page = crate::ui::Page::of(&ways[0]); assert!(page == crate::ui::Page::Way("flight:1".into()) && page.is_for_guests());
    }
    fn shared(s: &Store, trip: &str) -> Value { let d = Data::from(s, std::env::temp_dir()).unwrap(); for_others(&d, d.trip(trip).unwrap()).unwrap() }
    #[test]
    fn other_people_see_the_way_and_nothing_private() {
        let v = shared(&made(), "trip:1"); let t = v.to_string();
        assert!(!t.contains("SECRET") && !t.contains("booking") && !t.contains("person:me") && !t.contains("note:1") && v.get("plain").is_none(), "{t}");
        assert_eq!((v["items"].as_array().unwrap().len(), &v["items"][0]["from_gate"]["value"], &v["items"][1]["name"]["value"]), (2, &json!("B2"), &json!("Hotel")));
    }
    /// Whatever kinds and fields there are, those of tomorrow too: each that is shared arrives, each that is not stays, and a guest's TripView opens the page of every one.
    #[test]
    fn every_kind_of_thing_can_be_shared() {
        use kinds::{KINDS, TRAVELLER, Type::*};
        let mut s = Store::in_memory().unwrap(); let at = |h: &str| json!({ "local": format!("2030-03-01T{h}:00"), "zone": "Europe/Rome" });
        let value = |f: &kinds::Field, id: &str| match f.is {
            Moment => at(if f.key.starts_with("arrive") || f.key == "landed" { "15:00" } else { "10:00" }), Date => json!("2030-03-01"), Yes => json!(false), Number => json!(3), Point => json!([9.5, 45.5]), Money => json!({ "amount": 5, "currency": "EUR" }),
            Of("trip") => json!("trip:1"), Of(k) => json!(format!("{k}:{id}-{}", f.key)), _ => json!(if f.shared { format!("open-{}", f.key) } else { format!("SECRET-{}", f.key) }),
        };
        s.edit(|e| {
            for k in KINDS.iter().filter(|k| k.item || ["trip", "place", "company", "person", "booking", "file"].contains(&k.id)) {
                let own: Vec<String> = if k.id == "trip" { vec!["trip:1".into()] } else if k.item { vec![format!("{}:1", k.id)] } else { KINDS.iter().filter(|i| i.item || i.id == "trip").flat_map(|i| i.fields.iter().map(move |f| (i, f))).filter(|(_, f)| f.is == Of(k.id)).map(|(i, f)| format!("{}:{}-{}", k.id, i.id, f.key)).collect() };
                for id in own { for f in k.fields {
                    if let Set(to) = f.is { e.set(&id, &format!("{}/{to}:SECRET", f.key), true)?; if k.item { for t in TRAVELLER { e.set(&id, &format!("{}/{to}:SECRET/{}", f.key, t.key), "SECRET")? } } } else { e.set(&id, f.key, value(f, id.split(':').next().unwrap()))? }
                } }
            }
            Ok(())
        }).unwrap();
        let v = shared(&s, "trip:1"); let t = v.to_string(); assert!(!t.contains("SECRET"), "{}", &t[t.find("SECRET").unwrap().saturating_sub(200)..][..260]);
        let mut guest = Store::in_memory().unwrap(); guest.merge(&format::read(t.as_bytes()).unwrap().entries).unwrap();
        let d = Data::from(&guest, std::env::temp_dir()).unwrap(); let trip = d.trip("trip:1").unwrap();
        // Every line of the trip opens, for a guest too: single things, and flights that are one journey.
        assert!(trip.items.iter().all(|i| trip.ways.iter().any(|w| w.contains(i)))); for w in &trip.ways { assert!(crate::ui::Page::of(w).is_for_guests(), "a guest cannot open {w:?}") }
        for k in KINDS.iter().filter(|k| k.item) {
            let (id, open) = (format!("{}:1", k.id), k.fields.iter().filter(|f| f.shared).collect::<Vec<_>>());
            assert_eq!(trip.items.contains(&id), !open.is_empty(), "{id}"); if open.is_empty() { continue }
            assert!(open.iter().any(|f| f.key == "trip"), "{}: without `trip` shared a guest never sees it", k.id);
            let r = d.get(&id).unwrap(); for f in open { assert!(r.get(f.key).is_some(), "{id}: {} did not arrive", f.key); if let Of(to) = f.is { assert!(kinds::kind(to).unwrap().fields.iter().any(|f| f.shared), "{id}: {} is shared, but nothing of a {to} is", f.key); assert!(d.get(r.text(f.key).unwrap()).is_some(), "{id}: {} leads nowhere", f.key) } }
            assert!(!d.title(r).is_empty() && d.begins(r).is_some(), "{id}"); let (_, _, _) = (d.about(r), d.rest(r), d.subtitle(r)); let (_, _) = (d.end(r, true), d.end(r, false));
        }
    }
    /// `TRIPVIEW_DATA=folder`, a copy of real data, `TRIP=<id>` and `TRIP_OUT=file`: that trip as others get it, for `TRIP_GUEST=file`, or to be put beside the page of `web/`.
    #[test]
    #[ignore = "writes a shared trip out of real data"]
    fn a_shared_trip_to_look_at() {
        let f = std::path::PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap()); let s = Store::open(&f.join("tripview.db")).unwrap(); let d = Data::from(&s, f).unwrap();
        let mut v = for_others(&d, d.trip(&std::env::var("TRIP").unwrap()).unwrap()).unwrap(); v["updated"] = json!(Timestamp::now().to_string()); std::fs::write(std::env::var("TRIP_OUT").unwrap(), v.to_string()).unwrap();
    }
    #[test]
    fn the_copies_are_the_trips_and_the_list_leads_to_them() {
        let mut s = made(); let day = date(2030, 3, 1);
        s.edit(|e| { e.set("trip:gone", "name", "Gone")?; e.set("trip:old", "name", "Old")?; e.set("trip:old", "end", "2028-01-01")?; e.set("year:2028", "trips", json!([{ "id": "trip:old", "name": "Old", "end": "2028-01-01" }])) }).unwrap(); s.edit(|e| e.delete("trip:gone")).unwrap();
        let (all, own) = (s.records().unwrap(), s.entries().unwrap());
        let (c, there) = copies(&all, &own, |p| p == "now", day).unwrap(); assert_eq!(c.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["trip:1"]); assert!(!there.contains("trip:gone"));
        // All that is in it, booking codes too: the settings say so.
        assert!(c[0].1.contains("SECRET") && format::read(c[0].1.as_bytes()).is_ok());
        assert_eq!(copies(&all, &own, |_| true, day).unwrap().0.len(), 2);
        s.edit(|e| { e.set(LINKS, "on", true)?; e.set(LINKS, "trip:1", json!({ "path": "shared/b.json", "link": "https://x/f/b" })) }).unwrap();
        let list = |links, s: &Store| format::list(&s.records().unwrap(), &format::Names::new(), true, links, day).unwrap(); assert!(list(true, &s).contains("https://x/f/b") && !list(false, &s).contains("/f/"));
        s.edit(|e| e.set(LINKS, "on", Value::Null)).unwrap(); assert!(!list(true, &s).contains("/f/"));
        let (a, b) = (secret_name().unwrap(), secret_name().unwrap()); assert!(a != b && a.len() == "shared/.json".len() + 32, "{a}");
    }
    /// One link, which reads or also edits. Another one shares nothing with it.
    #[test]
    fn the_private_link_reads_or_also_edits() {
        let mut s = made();
        let turn_to = |s: &mut Store, to| { let steps = turn(s.record(LINKS).unwrap().as_ref(), s.record(CHANGES).unwrap().as_ref(), to).unwrap(); s.edit(|e| { for (r, f, v) in steps { e.set(r, &f, v)? } Ok(()) }).unwrap(); };
        let list = |s: &Store, links| serde_json::from_str::<Value>(&format::list(&s.records().unwrap(), &format::Names::new(), true, links, date(2030, 3, 1)).unwrap()).unwrap();
        let path = |s: &Store| told(s.record(LINKS).unwrap().as_ref(), "list", "path").unwrap().to_string();
        turn_to(&mut s, Some(true)); assert!(list(&s, true).get("changes").is_none()); let first = path(&s);
        s.edit(|e| { e.set(CHANGES, "share", json!({ "id": "a", "link": "https://x/in/" }))?; e.set(LINKS, "trip:1", json!({ "path": "shared/b.json", "link": "https://x/f/b" })) }).unwrap();
        // Only the list behind the link says it, never the one in `common/`.
        assert_eq!(list(&s, true)["changes"], "https://x/in/"); assert!(list(&s, false).get("changes").is_none());
        turn_to(&mut s, Some(false)); let r = s.record(LINKS).unwrap();
        assert!(list(&s, true).get("changes").is_none() && !list(&s, true).to_string().contains("/f/b") && path(&s) != first && !edits(r.as_ref()) && is_on(r.as_ref()));
        let mut old: Vec<&str> = r.as_ref().unwrap().get("old").unwrap().as_array().unwrap().iter().filter_map(Value::as_str).collect(); old.sort(); let mut both = [first.as_str(), "shared/b.json"]; both.sort(); assert_eq!(old, both);
        assert_eq!(s.record(CHANGES).unwrap().unwrap().get("share").unwrap()["over"], true);
        // Wanted again before the old way in is closed: that one is still not used.
        turn_to(&mut s, Some(true)); assert!(list(&s, true).get("changes").is_none());
        turn_to(&mut s, None); assert!(!is_on(s.record(LINKS).unwrap().as_ref()));
    }
    #[test]
    fn it_is_written_again_when_it_must_be() {
        let s = made(); let d = Data::from(&s, std::env::temp_dir()).unwrap(); let t = d.trip("trip:1").unwrap(); let now = Timestamp::from_second(1_000_000).unwrap(); let due = |b, p, day| is_due(b, p, now, t, day);
        let (during, long_before, after) = (date(2030, 3, 3), date(2030, 1, 1), date(2030, 5, 1));
        assert!(due(None, 1, after) && due(Some((2, 1_000_000)), 1, after) && !due(Some((1, 1_000_000)), 1, during) && due(Some((1, 990_000)), 1, during) && !due(Some((1, 0)), 1, long_before) && !due(Some((1, 0)), 1, after));
        assert_eq!((page_for("https://c.example.org/f/a/x.json").as_deref(), page_for("http://10.0.0.2/f/a/x.json")), (Some("https://stignarnia.github.io/TripView/#c.example.org/f/a/x.json"), None));
    }
}
