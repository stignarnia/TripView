//! What lies open to whoever has its link, on a Cloudreve. Two things, each only once the user has asked for it:
//! - the private link (`LINKS`), for programs that cannot sign in: the list of trips, in which each trip has a link of its own to its file. It opens everything.
//! - a trip that is shared (`SHARED`): a copy for other people, with little in it, which one page for everybody shows (`web/index.html`).
//! The user's wish is in the data, so it holds for all devices. `tend` in `link_page.rs` carries it out, now or once the server can be reached.
use crate::{data::{Data, Trip}, format, weather};
use jiff::{Timestamp, civil::Date};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;
use tripview_core::{Entry, Record, kinds::{self, Shape}, parcels};

/// The short code in a link of Cloudreve is no secret: it has four or five letters, and nobody limits who tries them all. What protects a file is its name, which has to be right too.
/// So whatever gets a link is a copy with a name nobody can guess, made for that link and deleted with it. The files of the trips themselves never get one: whoever had the link once would know their names for good.
pub fn secret_name() -> anyhow::Result<String> { Ok(format!("shared/{}.json", (0..2).map(|_| tripview_core::new_id("s").map(|i| i[2..].to_string())).collect::<anyhow::Result<String>>()?)) }
/// `on`, `list`, and a field for each trip: `{"path", "link"}`, of its copy.
pub const LINKS: &str = "setting:links";
/// A field for each trip: `{"file", "link"}`, and `over` once it is to end.
pub const SHARED: &str = "setting:shared";
const PAGE: &str = "https://stignarnia.github.io/TripView/";

/// The page that shows what lies under a link. What follows the # stays in the browser: the page's own server never hears it. None: a page on the internet may not read from a server without https.
pub fn page_for(link: &str) -> Option<String> { Some(format!("{PAGE}#{}", link.strip_prefix("https://")?)) }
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

/// A trip for other people: where, when, gates and delays. Only what is named here is in it: no booking, seat, name, price, note, document or door code.
pub fn for_others(d: &Data, t: &Trip) -> Value {
    let place = |id: &str| {
        let mut o = Map::from_iter([("name".into(), json!(d.city(id)))]);
        if let Some(c) = d.code(id) { o.insert("code".into(), json!(c)); }
        if let Some((x, y)) = weather::spot(d, id) { o.insert("at".into(), json!([x, y])); }
        Value::Object(o)
    };
    let items: Vec<Value> = t.items.iter().filter_map(|i| d.get(i)).filter(|r| r.kind() != "note").map(|r| {
        let mut o = Map::from_iter([("kind".into(), json!(r.kind()))]);
        const PLAIN: [&str; 21] = ["number", "service", "cancelled", "status", "departs", "departs_expected", "departed", "took_off", "arrives", "arrives_expected", "landed", "arrived", "boarding", "check_in", "from_terminal", "from_gate", "to_terminal", "to_gate", "belt", "from_platform", "to_platform"];
        for k in PLAIN { if let Some(v) = r.get(k) { o.insert(k.into(), v.clone()); } }
        for k in ["airline", "operator", "company"] { if let Some(n) = r.text(k).map(|c| d.company_name(c)).filter(|n| !n.is_empty()) { o.insert(k.into(), json!(n)); } }
        if kinds::kind(r.kind()).is_some_and(|k| k.shape != Shape::Journey) && let Some(n) = r.text("name") { o.insert("name".into(), json!(n)); }
        for k in ["from", "to", "place"] { if let Some(p) = r.text(k) { o.insert(k.into(), place(p)); } }
        Value::Object(o)
    }).collect();
    json!({ "tripview_shared": 1, "name": t.name, "start": t.start, "end": t.end, "items": items })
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
    fn other_people_see_the_way_and_nothing_private() {
        let s = made(); let d = Data::from(&s, std::env::temp_dir()).unwrap(); let v = for_others(&d, d.trip("trip:1").unwrap()); let t = v.to_string();
        assert!(!t.contains("SECRET") && !t.contains("booking") && !t.contains("person"), "{t}");
        assert_eq!((v["items"].as_array().unwrap().len(), &v["items"][0]["from_gate"], &v["items"][0]["to"]["at"], &v["items"][1]["name"]), (2, &json!("B2"), &json!([-9.13, 38.77]), &json!("Hotel")));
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
    #[test]
    fn it_is_written_again_when_it_must_be() {
        let s = made(); let d = Data::from(&s, std::env::temp_dir()).unwrap(); let t = d.trip("trip:1").unwrap(); let now = Timestamp::from_second(1_000_000).unwrap(); let due = |b, p, day| is_due(b, p, now, t, day);
        let (during, long_before, after) = (date(2030, 3, 3), date(2030, 1, 1), date(2030, 5, 1));
        assert!(due(None, 1, after) && due(Some((2, 1_000_000)), 1, after) && !due(Some((1, 1_000_000)), 1, during) && due(Some((1, 990_000)), 1, during) && !due(Some((1, 0)), 1, long_before) && !due(Some((1, 0)), 1, after));
        assert_eq!((page_for("https://c.example.org/f/a/x.json").as_deref(), page_for("http://10.0.0.2/f/a/x.json")), (Some("https://stignarnia.github.io/TripView/#c.example.org/f/a/x.json"), None));
    }
}
