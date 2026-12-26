//! Where a new station or hotel lies: asked once of OpenStreetMap's own search, Nominatim, and kept for all devices.
//! It is told the name, for a hotel the address too, and nothing else: not whose trip it is, nor when. Its rules (operations.osmfoundation.org/policies/nominatim):
//! at most one question a second, never the same one twice, a name for the program, credit on the screen, and another service or none wherever they ask for it. That is `setting:places`.
//! What is not certain is not shown.
use crate::data::Data;
use serde_json::{Value, json};
use std::{collections::BTreeSet, time::Duration};
use tripview_core::{Record, airports::distance};

pub const SETTING: &str = "setting:places";
pub const OFF: &str = "off";
const SERVICE: &str = "https://nominatim.openstreetmap.org/search";

pub fn answer_id(place: &str) -> String { format!("answer:place-{}", place.trim_start_matches("place:")) }

#[derive(Clone, Debug, PartialEq)]
pub enum What { Trains, Buses, Hotel }
#[derive(Clone, Debug, PartialEq)]
pub struct Sought { pub place: String, words: String, what: What, name: String, town: String, address: String, country: String, /// Where one can have come from in the time, and how far, in km.
    near: Vec<([f64; 2], f64)> }
impl Sought {
    pub fn words(&self) -> &str { &self.words }
    /// What is asked, one after the other until one is certain.
    fn questions(&self) -> Vec<String> {
        match self.what {
            What::Trains => vec![format!("{} railway station", self.name)],
            What::Buses => vec![format!("{} bus station", self.name), self.name.clone()],
            What::Hotel => {
                let town = if self.town.is_empty() || plain(&self.name).is_superset(&plain(&self.town)) { String::new() } else { format!(", {}", self.town) };
                let mut q = vec![format!("{}{town}", self.name)];
                if self.address.chars().any(|c| c.is_ascii_digit()) { q.push(self.address.clone()) }
                q
            }
        }
    }
}

/// All that is asked about a place. If the user corrects any of it, it is another question.
pub fn words(p: &Record) -> String { ["name", "city", "address", "country"].iter().filter_map(|f| p.text(f)).map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ") }

/// The service to ask, unless the user wants none.
pub fn service(d: &Data) -> Option<String> {
    match d.get(SETTING).and_then(|r| r.text("value")).unwrap_or_default().trim() { OFF => None, "" => Some(SERVICE.into()), own => own.starts_with("https://").then(|| own.to_string()) }
}
/// Stations and hotels of the trips that are not on the map, and were not asked about yet.
pub fn missing(d: &Data) -> Vec<Sought> {
    let mut out: Vec<Sought> = vec![];
    for r in d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)) {
        for (f, other) in [("from", "to"), ("to", "from"), ("place", "")] {
            let Some(p) = r.text(f).and_then(|p| d.get(p)) else { continue };
            if p.get("at").is_some() { continue }
            let what = match (p.text("type"), r.kind()) { (Some("station"), "train") => What::Trains, (Some("station"), "bus") => What::Buses, (Some("hotel"), "stay") => What::Hotel, _ => continue };
            let text = |f: &str| p.text(f).map(str::trim).unwrap_or_default().to_string();
            if text("name").is_empty() { continue }
            // No train is faster than this, nor a bus.
            let fast = if what == What::Buses { 110. } else { 330. };
            let near = r.text(other).and_then(|o| d.spot(o)).zip(d.minutes(r)).map(|((x, y), m)| ([x, y], m as f64 / 60. * fast + 5.));
            if let Some(s) = out.iter_mut().find(|s| s.place == p.id) { s.near.extend(near); continue }
            let s = Sought { place: p.id.clone(), words: words(p), what, name: text("name"), town: text("city"), address: text("address"), country: text("country"), near: near.into_iter().collect() };
            if d.get(&answer_id(&p.id)).and_then(|a| a.get("answer")).is_some_and(|a| a["for"] == s.words()) { continue }
            out.push(s);
        }
    }
    out
}

/// What the service said, and the spot if there is one that is certain. An error is no answer: it is asked again later.
pub async fn ask(service: &str, s: &Sought) -> Result<Value, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(25)).redirect(reqwest::redirect::Policy::none()).user_agent("TripView").build().map_err(lost)?;
    let (mut said, mut at) = (vec![], None);
    for (i, q) in s.questions().into_iter().enumerate() {
        if i > 0 { tokio::time::sleep(Duration::from_millis(1500)).await }
        let mut url: reqwest::Url = service.parse().map_err(|_| "no web address".to_string())?;
        { let mut p = url.query_pairs_mut(); p.append_pair("q", &q).append_pair("format", "jsonv2").append_pair("addressdetails", "1").append_pair("limit", "20"); if s.country.len() == 2 { p.append_pair("countrycodes", &s.country.to_lowercase()); } }
        let r = client.get(url).send().await.map_err(lost)?;
        if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
        let found: Value = serde_json::from_slice(&r.bytes().await.map_err(lost)?).map_err(|e| e.to_string())?;
        let found = found.as_array().cloned().ok_or_else(|| "not a list".to_string())?;
        at = certain(s, &found, i > 0 && s.what == What::Hotel);
        said.push(json!({ "asked": q, "found": found.iter().map(|f| json!({ "name": f["name"], "is": [f["category"], f["type"]], "at": [f["lon"], f["lat"]], "country": f["address"]["country_code"], "osm": [f["osm_type"], f["osm_id"]] })).collect::<Vec<_>>() }));
        if at.is_some() { break }
    }
    Ok(json!({ "by": "Nominatim", "for": s.words(), "said": said, "fields": at.map_or(json!({}), |a| json!({ "at": a })) }))
}

/// The words of a name, without accents, signs, and those that say only what it is.
fn plain(name: &str) -> BTreeSet<String> {
    const EMPTY: &[&str] = &["station", "stazione", "railway", "train", "bus", "fs", "gare", "estacion", "estacio", "autostazione", "hotel", "albergo", "the", "di", "de", "del", "della", "la", "il", "le", "of", "routiere", "autobuses"];
    let folded: String = name.to_lowercase().chars().map(|c| match c { 'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a', 'è' | 'é' | 'ê' | 'ë' => 'e', 'ì' | 'í' | 'î' | 'ï' => 'i', 'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'ø' => 'o', 'ù' | 'ú' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c if c.is_alphanumeric() => c, _ => ' ' }).collect();
    let all: BTreeSet<String> = folded.split_whitespace().map(String::from).collect();
    let some: BTreeSet<String> = all.iter().filter(|w| !EMPTY.contains(&w.as_str())).cloned().collect();
    if some.is_empty() { all } else { some }
}
/// The one spot that all which fits agrees on. None if nothing fits, or things in different places do.
fn certain(s: &Sought, found: &[Value], by_address: bool) -> Option<[f64; 2]> {
    let is = |f: &Value| { let (c, t) = (f["category"].as_str().unwrap_or_default(), f["type"].as_str().unwrap_or_default()); match s.what {
        What::Trains => c == "railway" && ["station", "halt", "stop"].contains(&t),
        What::Buses => t == "bus_station" || t == "bus_stop" || c == "public_transport",
        What::Hotel if by_address => f["address"]["house_number"].is_string(),
        What::Hotel => c == "tourism" && ["hotel", "hostel", "guest_house", "apartment", "motel", "chalet", "camp_site", "alpine_hut"].contains(&t),
    } };
    let number = |f: &dyn Fn(&str) -> Option<String>, k: &str| f(k).and_then(|t| t.parse::<f64>().ok());
    let spot = |f: &Value| { let t = |k: &str| f[k].as_str().map(String::from).or(f[k].as_f64().map(|n| n.to_string())); let at = [number(&t, "lon")?, number(&t, "lat")?]; (at[0].abs() <= 180. && at[1].abs() <= 90.).then_some(at) };
    let (ours, town) = (plain(&s.name), plain(&s.town));
    let fits: Vec<(BTreeSet<String>, [f64; 2])> = found.iter().filter(|f| is(f)).filter_map(|f| Some((plain(f["name"].as_str().unwrap_or_default()), spot(f)?))).filter(|(_, at)| s.near.iter().all(|(o, km)| distance(*o, *at) <= *km)).collect();
    let one = |all: Vec<[f64; 2]>, wide: f64| { let first = *all.first()?; all.iter().all(|a| distance(first, *a) <= wide).then_some(first) };
    if by_address {
        // The street and the number that were asked for, not another in the street.
        let asked = plain(&s.address);
        let good = |f: &&Value| { let a = &f["address"]; is(f) && a["house_number"].as_str().is_some_and(|n| plain(n).is_subset(&asked)) && ["road", "pedestrian", "square", "place"].iter().filter_map(|k| a[k].as_str()).any(|r| plain(r).is_subset(&asked)) };
        return one(found.iter().filter(good).filter_map(spot).collect(), 0.2);
    }
    // Stations of one name lie together: platforms, the building, the stop before it.
    let wide = if s.what == What::Hotel { 0.3 } else { 1. };
    let same: Vec<_> = fits.iter().filter(|f| f.0 == ours).map(|f| f.1).collect();
    if !same.is_empty() { return one(same, wide) }
    // "Rabat Ville" is "Gare Rabat Ville" with its Arabic name behind it. A hotel may have its town in its name.
    one(fits.iter().filter(|f| !f.0.is_empty() && (f.0.is_superset(&ours) || s.what == What::Hotel && f.0.is_subset(&ours) && ours.difference(&f.0).all(|w| town.contains(w)))).map(|f| f.1).collect(), wide)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    fn sought(what: What, name: &str) -> Sought { Sought { place: "place:1".into(), words: name.into(), what, name: name.into(), town: "".into(), address: "".into(), country: "IT".into(), near: vec![] } }
    fn thing(c: &str, t: &str, name: &str, lon: f64, lat: f64) -> Value { json!({ "category": c, "type": t, "name": name, "lat": lat.to_string(), "lon": lon.to_string(), "address": { "country_code": "it" } }) }
    #[test]
    fn only_what_is_certain_is_taken() {
        let station = |n: &str, x: f64, y: f64| thing("railway", "station", n, x, y);
        let all = [station("Alba", 8., 44.), station("Alba Nuova", 8.1, 44.1), thing("shop", "books", "Alba", 9., 45.)];
        assert_eq!(certain(&sought(What::Trains, "Alba"), &all, false), Some([8., 44.]));
        assert_eq!(certain(&sought(What::Trains, "Stazione di Alba Nuova"), &all, false), Some([8.1, 44.1]));
        assert_eq!(certain(&sought(What::Trains, "Bra"), &all, false), None);
        // Two of one name, far apart: neither. Unless only one can be reached in the time.
        let two = [station("Alba", 8., 44.), station("Alba", 16., 41.)];
        let mut s = sought(What::Trains, "Alba");
        assert_eq!(certain(&s, &two, false), None);
        s.near = vec![([8.5, 44.2], 100.)];
        assert_eq!(certain(&s, &two, false), Some([8., 44.]));
        // The building and its platform are one.
        assert_eq!(certain(&sought(What::Trains, "Alba"), &[station("Alba", 8., 44.), thing("railway", "stop", "ALBA", 8.002, 44.)], false), Some([8., 44.]));
        assert_eq!(certain(&sought(What::Trains, "Fes Ville"), &[station("Gare Fès Ville محطة", 8., 44.)], false), Some([8., 44.]));
        let mut h = sought(What::Hotel, "Hotel Prova Oslo"); (h.town, h.address) = ("Oslo".into(), "5 Test Road, Oslo".into());
        assert_eq!(certain(&h, &[thing("tourism", "hotel", "Prova", 10., 59.)], false), Some([10., 59.]));
        assert_eq!(certain(&h, &[thing("tourism", "hotel", "Prova Garden", 10., 59.)], false), None);
        let mut house = thing("building", "yes", "", 10., 59.); house["address"] = json!({ "house_number": "5", "road": "Test Road" });
        assert_eq!(certain(&h, &[house.clone()], true), Some([10., 59.]));
        house["address"]["house_number"] = json!("7"); assert_eq!(certain(&h, &[house], true), None);
        for broken in [json!({}), json!(null), json!({ "category": "railway", "type": "station", "name": "Alba", "lat": "x", "lon": 900 })] { assert_eq!(certain(&sought(What::Trains, "Alba"), &[broken], false), None) }
    }
    #[test]
    fn each_place_is_asked_about_once() {
        let mut s = Store::in_memory().unwrap();
        let folder = std::env::temp_dir().join(format!("tripview-places-{}", std::process::id()));
        s.edit(|e| {
            e.set("trip:1", "name", "Coast")?;
            for (p, t, n) in [("place:a", "station", "Alba"), ("place:b", "station", "Bra"), ("place:h", "hotel", "Prova"), ("place:x", "home", "Ann's house")] { e.set(p, "type", t)?; e.set(p, "name", n)? }
            e.set("place:b", "at", json!([7.85, 44.7]))?;
            for (k, v) in [("trip", json!("trip:1")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", json!({ "local": "2030-03-01T12:00", "zone": "Europe/Rome" })), ("arrives", json!({ "local": "2030-03-01T13:00", "zone": "Europe/Rome" }))] { e.set("train:1", k, v)? }
            for (i, p) in [("stay:1", "place:h"), ("stay:2", "place:x")] { e.set(i, "trip", "trip:1")?; e.set(i, "place", p)? }
            Ok(())
        }).unwrap();
        let d = Data::from(&s, folder.clone()).unwrap();
        let m = missing(&d);
        assert_eq!(m.iter().map(|s| s.place.as_str()).collect::<BTreeSet<_>>(), ["place:a", "place:h"].into());
        assert_eq!(m.iter().find(|s| s.place == "place:a").unwrap().near, [([7.85, 44.7], 335.)]);
        s.edit(|e| { e.set(&answer_id("place:a"), "answer", json!({ "for": "Alba", "fields": { "at": [8.0, 44.6] } }))?; e.set(&answer_id("place:h"), "answer", json!({ "for": "Prova", "fields": {} })) }).unwrap();
        let d = Data::from(&s, folder.clone()).unwrap();
        assert_eq!((missing(&d).len(), d.spot("place:a"), d.spot("place:h")), (0, Some((8., 44.6)), None));
        // Another name is another question, and what was found for the old one is not shown.
        s.edit(|e| e.set("place:a", "name", "Alba Nuova")).unwrap();
        let d = Data::from(&s, folder.clone()).unwrap();
        assert_eq!((missing(&d).len(), d.spot("place:a")), (1, None));
        assert!(service(&d).unwrap().starts_with("https://nominatim."));
        s.edit(|e| e.set(SETTING, "value", OFF)).unwrap(); assert_eq!(service(&Data::from(&s, folder.clone()).unwrap()), None);
        s.edit(|e| e.set(SETTING, "value", "https://places.example.com/search")).unwrap(); assert_eq!(service(&Data::from(&s, folder.clone()).unwrap()).as_deref(), Some("https://places.example.com/search"));
        let _ = std::fs::remove_dir_all(folder);
    }
    /// Public places only, one question at a time: `cargo test --lib the_real_service -- --ignored --nocapture`.
    #[test] #[ignore]
    fn the_real_service_finds_public_places() {
        let run = tokio::runtime::Runtime::new().unwrap();
        for (what, name, town, address, country) in [(What::Trains, "Savona", "", "", "IT"), (What::Trains, "Rabat Ville", "", "", "MA"), (What::Trains, "Reggio Di Calabria Centrale", "", "", "IT"), (What::Hotel, "Hotel Adlon Kempinski", "Berlin", "77 Unter den Linden, Berlin", "DE"), (What::Hotel, "No Such House", "Berlin", "77 Unter den Linden, Berlin", "DE")] {
            let s = Sought { place: "place:1".into(), words: name.into(), what, name: name.into(), town: town.into(), address: address.into(), country: country.into(), near: vec![] };
            match run.block_on(ask(SERVICE, &s)) { Ok(a) => println!("{name}: {} after {} questions", a["fields"]["at"], a["said"].as_array().unwrap().len()), Err(e) => println!("{name}: {e}") }
            std::thread::sleep(Duration::from_millis(1500));
        }
    }
}
