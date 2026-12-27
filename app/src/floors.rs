//! The floors of an airport: its rooms, ways and gates, floor by floor. OpenStreetMap knows them, but the map that is shown anyway leaves them out.
//! They are asked of Overpass, its service for such questions, when the user wants to see the gates: once, and kept for all devices. It is told the spot of the airport, and nothing else.
use crate::{data::Spot, gates};
use serde_json::{Value, json};
use std::{collections::BTreeMap, io::{Read, Write}, time::Duration};
use tripview_core::airports::distance;

const SERVICE: &str = "https://overpass-api.de/api/interpreter";
/// Days until they are asked about again: airports are rebuilt.
pub const FRESH: i64 = 180;
/// Kilometres from the nearest gate: hotels and stations have floors of their own.
const NEAR: f64 = 0.3;

pub fn id(place: &str) -> String { format!("answer:floors-{}", place.trim_start_matches("place:")) }

/// `on`: its floors. A gate that does not say has none.
#[derive(Clone, Debug, PartialEq)]
struct Thing { name: String, line: Vec<Spot>, area: bool, on: Vec<i32> }
#[derive(Clone, Debug, PartialEq)]
pub struct Floors { gates: Vec<Thing>, rooms: Vec<Thing>, /** Those one can choose, the highest first. */ pub levels: Vec<i32> }

/// "1", "0;1" and "-1-2", which is from -1 to 2. Half floors, between two, are left out.
fn levels(text: &str) -> Vec<i32> {
    let mut out: Vec<i32> = vec![];
    for part in text.split([';', ',']).map(str::trim) {
        if let Ok(n) = part.parse::<f64>() { if n.fract() == 0. && n.abs() < 100. { out.push(n as i32) } continue }
        let Some(cut) = part.char_indices().skip(1).find(|c| c.1 == '-').map(|c| c.0) else { continue };
        if let (Ok(a), Ok(b)) = (part[..cut].parse::<i32>(), part[cut + 1..].parse::<i32>()) { if a < b && b - a < 30 { out.extend(a..=b) } }
    }
    out.sort(); out.dedup();
    out
}

/// What Overpass says about the airport there, packed. Only what is shown is kept.
pub async fn ask(at: Spot) -> Result<Vec<u8>, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let around = format!("(around:4000,{:.4},{:.4})", at.1, at.0);
    let question = format!("[out:json][timeout:45];(node{around}[aeroway=gate];way{around}[indoor~\"^(room|area|corridor|wall|yes)$\"][level];relation{around}[indoor~\"^(room|area|corridor)$\"][level];);out tags geom qt;");
    let client = reqwest::Client::builder().timeout(Duration::from_secs(60)).user_agent(concat!("TripView/", env!("CARGO_PKG_VERSION"))).build().map_err(lost)?;
    let mut url: reqwest::Url = SERVICE.parse().map_err(|_| "no web address".to_string())?;
    url.query_pairs_mut().append_pair("data", &question);
    let r = client.get(url).send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    let said: Value = serde_json::from_slice(&r.bytes().await.map_err(lost)?).map_err(|e| e.to_string())?;
    // It says so here when it gave up on the way.
    if let Some(w) = said["remark"].as_str() { return Err(w.into()) }
    let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::best());
    z.write_all(read(&said).to_string().as_bytes()).and_then(|_| z.finish()).map_err(|e| e.to_string())
}
fn read(said: &Value) -> Value {
    let all = said["elements"].as_array().map(Vec::as_slice).unwrap_or_default();
    let spot = |p: &Value| Some([p["lon"].as_f64()?, p["lat"].as_f64()?]);
    let line = |g: &Value| g.as_array().map(|g| g.iter().filter_map(spot).collect::<Vec<_>>()).unwrap_or_default();
    let gates: Vec<_> = all.iter().filter(|e| e["tags"]["aeroway"] == "gate").filter_map(|e| Some((e["tags"]["ref"].as_str()?, spot(e)?, e["tags"]["level"].as_str().unwrap_or_default()))).collect();
    let mut rooms = vec![];
    for e in all.iter().filter(|e| e["tags"]["indoor"].is_string()) {
        let t = &e["tags"];
        let lines = if e["type"] == "relation" { e["members"].as_array().into_iter().flatten().filter(|m| m["role"] == "outer").map(|m| line(&m["geometry"])).filter(|l| l.len() > 3 && l.first() == l.last()).collect() } else { vec![line(&e["geometry"])] };
        for l in lines {
            let Some(m) = middle(&l) else { continue };
            if !gates.iter().any(|g| distance(g.1, m) < NEAR) { continue }
            let area = l.len() > 3 && l.first() == l.last() && t["indoor"] != "wall" && (t["highway"].is_null() || t["area"] == "yes");
            rooms.push(json!({ "name": t["name"].as_str().unwrap_or_default(), "level": t["level"], "area": area, "line": l }));
        }
    }
    json!({ "gates": gates, "rooms": rooms })
}
fn middle(l: &[[f64; 2]]) -> Option<[f64; 2]> { let n = l.len() as f64; (!l.is_empty()).then(|| [l.iter().map(|p| p[0]).sum::<f64>() / n, l.iter().map(|p| p[1]).sum::<f64>() / n]) }

impl Floors {
    pub fn open(packed: &[u8]) -> Option<Self> {
        let mut text = String::new();
        flate2::read::GzDecoder::new(packed).take(50 << 20).read_to_string(&mut text).ok()?;
        Self::of(&serde_json::from_str(&text).ok()?)
    }
    fn of(v: &Value) -> Option<Self> {
        let spot = |p: &Value| Some((p[0].as_f64()?, p[1].as_f64()?));
        let gates: Vec<Thing> = v["gates"].as_array()?.iter().filter_map(|g| Some(Thing { name: g[0].as_str()?.into(), line: vec![spot(&g[1])?], area: false, on: levels(g[2].as_str()?) })).collect();
        let rooms: Vec<Thing> = v["rooms"].as_array()?.iter().filter_map(|r| Some(Thing { name: r["name"].as_str()?.into(), line: r["line"].as_array()?.iter().filter_map(spot).collect(), area: r["area"].as_bool()?, on: levels(r["level"].as_str()?) })).collect();
        // A floor counts if it has a gate, or enough of what is beside the gates: not the seventh of an office above.
        let mut many: BTreeMap<i32, usize> = BTreeMap::new();
        for l in rooms.iter().flat_map(|r| &r.on) { *many.entry(*l).or_default() += 1 }
        let enough = (rooms.len() / 20).max(3);
        many.retain(|l, n| *n >= enough || gates.iter().any(|g| g.on.contains(l)));
        for l in gates.iter().flat_map(|g| &g.on) { many.entry(*l).or_default(); }
        Some(Self { gates, rooms, levels: many.into_keys().rev().collect() })
    }
    /// The floor with the most gates, to begin with.
    pub fn first(&self) -> Option<i32> { self.levels.iter().copied().max_by_key(|l| self.gates.iter().filter(|g| g.on.contains(l)).count()) }
    /// The floor of that gate, if all of that name are on one.
    pub fn of_gate(&self, gate: &str) -> Option<i32> {
        let mut on = self.gates.iter().filter(|g| gates::same(&g.name, gate)).map(|g| &g.on);
        let first = on.next().filter(|o| o.len() == 1)?;
        on.all(|o| o == first).then_some(first[0])
    }
    /// One floor for the map. A gate whose floor is not known is on all of them, but paler.
    pub fn draw(&self, level: i32, dark: bool) -> String {
        let (room, edge, ink, halo) = if dark { ("#3b4a63", "#8296b8", "#dbe5f5", "#10151c") } else { ("#c9d6ea", "#6f86a8", "#24344d", "#ffffff") };
        let mut out = vec![];
        for r in self.rooms.iter().filter(|r| r.on.contains(&level) && r.line.len() > 1) {
            let line: Vec<_> = r.line.iter().map(|p| [p.0, p.1]).collect();
            if r.area { out.push(json!({ "type": "Feature", "geometry": { "type": "Polygon", "coordinates": [line] }, "properties": { "fill-color": room, "fill-opacity": 0.55 } })) }
            out.push(json!({ "type": "Feature", "geometry": { "type": "LineString", "coordinates": line }, "properties": { "line-color": edge, "line-width": if r.area { 1.4 } else { 1. }, "line-opacity": if r.area { 0.9 } else { 0.55 } } }));
            if let Some(m) = middle(&line).filter(|_| !r.name.is_empty()) { out.push(sign(m, &r.name, 11., ink, halo, 1.4)) }
        }
        for g in self.gates.iter().filter(|g| g.on.is_empty() || g.on.contains(&level)) {
            let known = !g.on.is_empty();
            out.push(sign([g.line[0].0, g.line[0].1], &g.name, if known { 13. } else { 11. }, "#1f1a00", if known { "#ffd21f" } else { "#e6dba8" }, 3.));
        }
        json!({ "type": "FeatureCollection", "features": out }).to_string()
    }
}
fn sign(at: [f64; 2], text: &str, size: f64, ink: &str, halo: &str, wide: f64) -> Value {
    json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": at }, "properties": { "circle-radius": 1, "circle-opacity": 0, "text-field": text, "text-size": size, "text-color": ink, "text-halo-color": halo, "text-halo-width": wide } })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floors_are_read_however_they_are_written() { assert_eq!([levels("1"), levels("0;1"), levels("-1-2"), levels("-2--1"), levels("0.5"), levels("x")], [vec![1], vec![0, 1], vec![-1, 0, 1, 2], vec![-2, -1], vec![], vec![]]) }
    #[test]
    fn each_floor_shows_its_own() {
        let p = |x: f64, y: f64| json!({ "lon": x, "lat": y });
        let square = |x: f64| json!([p(x, 60.), p(x + 0.0001, 60.), p(x + 0.0001, 60.0001), p(x, 60.)]);
        let gate = |name: &str, level: Value, x: f64| json!({ "type": "node", "lon": x, "lat": 60., "tags": { "aeroway": "gate", "ref": name, "level": level } });
        let room = |name: &str, level: &str, x: f64| json!({ "type": "way", "geometry": square(x), "tags": { "indoor": "room", "level": level, "name": name } });
        let said = json!({ "elements": [gate("A1", json!("1"), 11.), gate("A2", json!("1"), 11.001), gate("B1", json!("2"), 11.), gate("C9", Value::Null, 11.),
            room("Lounge", "1", 11.), room("Cellar", "-1", 11.), room("Far off", "2", 11.2)] });
        let f = Floors::of(&read(&said)).unwrap();
        assert_eq!((f.levels.clone(), f.first(), f.of_gate("a01"), f.of_gate("C9"), f.of_gate("Z1")), (vec![2, 1], Some(1), Some(1), None, None));
        let (one, two) = (f.draw(1, true), f.draw(2, false));
        assert!(one.contains("A1") && one.contains("Lounge") && one.contains("C9") && !one.contains("B1"));
        assert!(two.contains("B1") && two.contains("C9") && !two.contains("Far off") && !two.contains("Lounge"));
    }
    /// `cargo test --lib real_floors -- --ignored --nocapture`
    #[test]
    #[ignore = "asks the real service"]
    fn real_floors() {
        let packed = tokio::runtime::Runtime::new().unwrap().block_on(ask((11.0997, 60.1937))).unwrap();
        let f = Floors::open(&packed).unwrap();
        println!("OSL: {} bytes, floors {:?}, {} gates, {} rooms", packed.len(), f.levels, f.gates.len(), f.rooms.len());
        assert!(f.levels.len() > 1);
    }
}
