//! What may be taken on board, by airline: from CarrySizer, an open list made out of the airlines' own pages.
//! One file for all airlines is fetched, about once a month and for all devices: nothing says which airline is wanted. The last one stays, should there be no newer.
use crate::{data::{Data, State}, words::say};
use jiff::{Timestamp, civil::Date};
use serde_json::{Map, Value, json};
use std::time::Duration;
use tripview_core::Record;

pub const ANSWER: &str = "answer:bags";
pub const CREDIT: &str = "CarrySizer, CC BY 4.0";
pub const SITE: &str = "https://carrysizer.com/open-data/";
const SERVICE: &str = "https://carrysizer.com/data/carrysizer-airlines.json";
/// Hours after which it is asked again, or where the user asks for it.
pub const FRESH: i64 = 30 * 24;
pub const PRESSED: i64 = 24;

/// A bag. Some airlines limit its sides, some only their sum, some both. `together`: the weight is that of both bags. `every`: whether it comes with every ticket, where that is said.
#[derive(Debug, Default, PartialEq)]
pub struct Bag { pub sides: Option<[u64; 3]>, pub sum: Option<u64>, pub kilos: Option<f64>, pub together: bool, pub every: Option<bool> }
#[derive(Debug, PartialEq)]
pub struct Cabin { pub under: Bag, pub above: Bag, /** Where the airline says so. */ pub page: String, /** When the list looked there last. */ pub checked: Option<Date> }
impl Bag {
    pub fn words(&self) -> String {
        let all: Vec<String> = [self.sides.map(|[a, b, c]| format!("{a} × {b} × {c} cm")), self.sum.map(|s| say("{} cm total dimensions", &[&s.to_string()])),
            self.kilos.map(|k| if self.together { say("{} kg including the small bag", &[&k.to_string()]) } else { format!("{k} kg") })].into_iter().flatten().collect();
        if all.is_empty() { "–".into() } else { all.join(" · ") }
    }
}

pub fn has_come(d: &Data) -> bool { d.get(ANSWER).and_then(|a| a.get("answer")).is_some() }
pub fn of(d: &Data, brand: &str) -> Option<Cabin> {
    let a = &d.get(ANSWER)?.get("answer")?["all"][brand];
    let bag = |v: &Value| Bag { sides: serde_json::from_value(v["sides"].clone()).ok(), sum: v["sum"].as_u64(), kilos: v["kilos"].as_f64(), together: v["together"] == true, every: v["every"].as_bool() };
    Some(Cabin { under: bag(&a["under"]), above: bag(&a["above"]), page: a["page"].as_str()?.into(), checked: a["checked"].as_str().and_then(|c| c.parse().ok()) })
}
/// Whether this list, or that of the websites, is to be fetched. Only while a flight is still to come: one of a trip, or the one that is open.
pub fn due(d: &Data, answer: &str, now: Timestamp, fresh: i64, open: Option<&str>) -> bool {
    let asked = d.get(answer).and_then(|a| a.get("answer")?["asked"].as_str()?.parse::<Timestamp>().ok());
    let ahead = |r: &Record| r.kind() == "flight" && d.state(&[r], now) == State::Planned;
    asked.is_none_or(|t| now.duration_since(t).as_hours() >= fresh) && (open.and_then(|o| d.get(o)).is_some_and(ahead) || d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).any(ahead))
}
pub async fn ask(now: Timestamp) -> Result<Value, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = crate::system::client(Duration::from_secs(60), false).map_err(lost)?;
    let r = client.get(SERVICE).send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    read(&r.bytes().await.map_err(lost)?, now).ok_or_else(|| "not a list of bags".into())
}
/// Only what is shown is kept: the file is thirty times as large.
fn read(bytes: &[u8], now: Timestamp) -> Option<Value> {
    let file: Value = serde_json::from_slice(bytes).ok()?;
    let mut all = Map::new();
    for a in file["airlines"].as_array()?.iter().filter(|a| a["operational_status"] == "active") {
        let (Some(code), Some(page)) = (a["iata"].as_str(), a["source_url"].as_str().filter(|p| p.starts_with("https://"))) else { continue };
        let (big, small) = (&a["cabin_bag"], &a["personal_item"]);
        let sides = |b: &Value| { let d = &b["dimensions_cm"]; let mut s = [d["length"].as_f64()?, d["width"].as_f64()?, d["depth"].as_f64()?].map(|x| x.round() as u64); s.sort_by(|a, b| b.cmp(a)); Some(s) };
        // With every ticket, only if that is said of each class there is.
        let every = |has: &dyn Fn(&Value) -> Option<bool>| { let c: Vec<_> = big["classes"].as_object()?.values().map(has).collect(); if c.contains(&Some(false)) { Some(false) } else if c.is_empty() || c.contains(&None) { None } else { Some(true) } };
        // An example of a bag that fits is no limit of its sides.
        let limit = big["dimensions_role"] == "axis_limits";
        let shared = small["shares_cabin_weight"] == true;
        let mine = json!({
            "under": { "sides": sides(small), "kilos": small["weight_kg"].as_f64().filter(|_| !shared), "every": every(&|c| c["personal_item"].as_bool()) },
            "above": { "sides": sides(big).filter(|_| limit), "sum": big["limit_model"]["linear_total_cm"].as_f64().map(|s| s.round() as u64), "kilos": big["combined_weight_kg"].as_f64().filter(|_| shared).or(big["weight_kg"].as_f64()), "together": shared,
                "every": every(&|c| c["cabin_bags_allowed"].as_u64().map(|n| n > 0)) },
            "page": page, "checked": a["last_checked"].as_str().and_then(|c| c.get(..10)),
        });
        all.entry(code).or_insert(mine);
    }
    (all.len() > 50).then(|| json!({ "by": CREDIT, "asked": now.to_string(), "version": file["data_version"], "all": all }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    fn list() -> Vec<u8> {
        let one = |code: &str, big: Value, small: Value| json!({ "iata": code, "operational_status": "active", "source_url": "https://example.org", "last_checked": "2026-09-30T00:00:00Z", "cabin_bag": big, "personal_item": small });
        let box_ = |a: f64, b: f64, c: f64| json!({ "length": a, "width": b, "depth": c });
        let mut all = vec![
            one("FR", json!({ "dimensions_cm": box_(55., 40., 20.), "dimensions_role": "axis_limits", "weight_kg": 10, "classes": { "basic_economy": { "cabin_bags_allowed": 0, "personal_item": true }, "economy": { "cabin_bags_allowed": 1, "personal_item": true } } }), json!({ "dimensions_cm": box_(30., 40., 20.) })),
            // Only the sum counts, and the weight is that of both.
            one("TN", json!({ "dimensions_cm": box_(55., 35., 25.), "dimensions_role": "example_only", "limit_model": { "linear_total_cm": 115 }, "weight_kg": 10, "combined_weight_kg": 12, "classes": { "economy": { "cabin_bags_allowed": 1 } } }), json!({ "weight_kg": 3, "shares_cabin_weight": true })),
            json!({ "iata": "AB", "operational_status": "ceased", "source_url": "https://example.org" }),
        ];
        all.extend((0..60).map(|n| one(&format!("X{n}"), json!({}), json!({}))));
        serde_json::to_vec(&json!({ "data_version": "2026-11-16", "airlines": all })).unwrap()
    }
    #[test]
    fn what_may_be_taken_on_board_is_read_and_nothing_is_made_up() {
        let now: Timestamp = "2030-03-10T12:00:00Z".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| e.set(ANSWER, "answer", read(&list(), now).unwrap())).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap();
        let fr = of(&d, "FR").unwrap();
        assert_eq!((fr.under.words(), fr.under.every, fr.above.words(), fr.above.every, fr.checked), ("40 × 30 × 20 cm".into(), Some(true), "55 × 40 × 20 cm · 10 kg".into(), Some(false), Some("2026-09-30".parse().unwrap())));
        let tn = of(&d, "TN").unwrap();
        assert_eq!((tn.under.words(), tn.under.every, tn.above.sides, tn.above.sum, tn.above.kilos, tn.above.together, tn.above.every), ("–".into(), None, None, Some(115), Some(12.), true, Some(true)));
        assert!(of(&d, "AB").is_none() && of(&d, "ZZ").is_none() && read(b"<html>", now).is_none());
    }
    #[test]
    fn the_list_is_asked_for_once_a_month_and_only_before_a_flight() {
        let now: Timestamp = "2030-03-10T12:00:00Z".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        let at = |t: &str| json!({ "local": t, "zone": "Europe/Rome" });
        s.edit(|e| { for (id, day) in [("flight:1", "2030-03-01"), ("flight:2", "2030-03-12")] { e.set(id, "departs", at(&format!("{day}T08:00:00")))?; e.set(id, "arrives", at(&format!("{day}T10:00:00")))? } Ok(()) }).unwrap();
        let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        assert_eq!([None, Some("flight:1"), Some("flight:2")].map(|o| due(&open(&s), ANSWER, now, FRESH, o)), [false, false, true]);
        s.edit(|e| { e.set("trip:1", "name", "North")?; e.set("flight:2", "trip", "trip:1") }).unwrap();
        assert!(due(&open(&s), ANSWER, now, FRESH, None));
        s.edit(|e| e.set(ANSWER, "answer", json!({ "asked": "2030-03-08T12:00:00Z", "all": {} }))).unwrap();
        assert!(!due(&open(&s), ANSWER, now, FRESH, None) && due(&open(&s), ANSWER, now, PRESSED, None));
    }
    /// `TRIP_BAGS=file cargo test --lib the_real_list -- --ignored --nocapture` shows how the file as it is today is read.
    #[test]
    #[ignore = "needs the file"]
    fn the_real_list_is_read() {
        let v = read(&std::fs::read(std::env::var("TRIP_BAGS").unwrap()).unwrap(), Timestamp::now()).unwrap();
        println!("{} bytes", v.to_string().len());
        if let Ok(to) = std::env::var("TRIP_BAGS_TO") { std::fs::write(to, v.to_string()).unwrap() }
        let mut s = Store::in_memory().unwrap(); s.edit(|e| e.set(ANSWER, "answer", v.clone())).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap();
        for c in v["all"].as_object().unwrap().keys() { let b = of(&d, c).unwrap(); println!("{c} | {} {:?} | {} {:?} | {:?}", b.under.words(), b.under.every, b.above.words(), b.above.every, b.checked) }
    }
}
