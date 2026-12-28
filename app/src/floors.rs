//! The floors of an airport: its walls, rooms, shops, toilets, stairs, lifts and gates, floor by floor. OpenStreetMap knows them, but the map that is shown anyway leaves most out.
//! They are asked of Overpass, its service for such questions, when the user wants to see the gates: once, and kept for all devices. It is told the spot of the airport, and nothing else.
use crate::{data::Spot, gates, signs};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet}, io::{Read, Write}, time::Duration};
use tripview_core::airports::distance;

const SERVICE: &str = "https://overpass-api.de/api/interpreter";
/// Days until they are asked about again: airports are rebuilt.
pub const FRESH: i64 = 180;
/// Kilometres from the nearest gate, for what is not in a terminal: hotels and stations have floors of their own.
const NEAR: f64 = 0.15;
/// And from the walls of a terminal: the station under it belongs to it.
const BESIDE: f64 = 0.08;
/// Changes with what is kept, so that what an older version kept is asked for anew.
const EDITION: u64 = 2;

pub fn id(place: &str) -> String { format!("answer:floors-{}", place.trim_start_matches("place:")) }

type P = [f64; 2];
/// `on`: its floors. What does not say has none.
#[derive(Clone, Debug, PartialEq)]
struct Thing { kind: String, name: String, line: Vec<P>, on: Vec<i32> }
#[derive(Clone, Debug, PartialEq)]
pub struct Floors { /** Rings, those of the terminals and those of the houses beside them. */ halls: Vec<Vec<Vec<P>>>, houses: Vec<Vec<Vec<P>>>, gates: Vec<Thing>, rooms: Vec<Thing>, walls: Vec<Thing>, steps: Vec<Thing>, spots: Vec<Thing>,
    /** Those one can choose, the highest first. */ pub levels: Vec<i32> }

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
    let a = format!("(around:4000,{:.4},{:.4})", at.1, at.0);
    // First the gates, then their terminals, then what is in and beside those.
    let near = |what: &str| ["(around.g:200)", "(around.t:120)"].map(|n| what.replace('@', n)).concat();
    let question = format!("[out:json][timeout:50];node{a}[aeroway=gate]->.g;wr(around.g:80)[aeroway=terminal]->.t;(.g;.t;{});out geom qt;",
        near("nwr@[level];nwr@[indoor];wr@[building];wr@[\"building:part\"];way@[highway=steps];nwr@[highway=elevator];node@[shop];node@[amenity];"));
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

/// Which sign something gets, if any.
fn kind(t: &Value) -> Option<&'static str> {
    let is = |k: &str, all: &[&str]| t[k].as_str().is_some_and(|v| all.contains(&v));
    let moving = t["conveying"].as_str().is_some_and(|c| c != "no");
    Some(match () {
        _ if is("highway", &["elevator"]) || is("room", &["elevator"]) || is("building:part", &["elevator"]) || is("stairwell", &["elevator"]) || t["elevator"] == "yes" => "lift",
        _ if is("highway", &["steps"]) => if moving { "escalator" } else { "stairs" },
        _ if t["stairs"] == "yes" || is("room", &["stairs"]) => "stairs",
        _ if is("amenity", &["toilets"]) || is("room", &["toilet", "toilets"]) => "toilets",
        _ if is("amenity", &["restaurant", "food_court"]) => "food",
        _ if is("amenity", &["fast_food", "ice_cream"]) => "fast",
        _ if is("amenity", &["cafe"]) || is("shop", &["coffee", "bakery", "pastry"]) => "cafe",
        _ if is("amenity", &["bar", "pub"]) => "bar",
        _ if is("amenity", &["pharmacy"]) || is("shop", &["chemist"]) => "pharmacy",
        _ if is("shop", &["ticket", "travel_agency"]) || is("aeroway", &["checkin", "check_in"]) || is("amenity", &["check_in", "checkin"]) => "desk",
        _ if t["shop"].as_str().is_some_and(|s| s != "no" && s != "vacant") => "shop",
        _ if is("amenity", &["atm", "bank"]) => "cash",
        _ if is("amenity", &["bureau_de_change"]) => "change",
        _ if is("amenity", &["lounge"]) || is("aeroway", &["lounge"]) || is("room", &["lounge"]) => "lounge",
        _ if is("amenity", &["drinking_water"]) => "water",
        _ if is("amenity", &["smoking_area"]) || is("room", &["smoking"]) => "smoking",
        _ if is("amenity", &["security_check", "security_control"]) || is("aeroway", &["security", "security_check"]) || is("barrier", &["security_control"]) => "security",
        _ if is("amenity", &["passport_control"]) || is("government", &["border_control", "customs", "immigration"]) || is("barrier", &["border_control"]) => "passport",
        _ if is("amenity", &["baggage_claim", "luggage_locker", "left_luggage"]) || is("aeroway", &["baggage_claim"]) => "bags",
        _ if is("amenity", &["car_rental"]) => "car",
        _ if is("amenity", &["place_of_worship"]) => "prayer",
        _ if is("amenity", &["post_office"]) => "post",
        _ if is("amenity", &["charging_station", "device_charging_station"]) => "charge",
        _ if is("amenity", &["clinic", "doctors", "first_aid"]) || is("emergency", &["defibrillator", "first_aid"]) => "help",
        _ if is("leisure", &["playground"]) => "play",
        _ if is("tourism", &["information"]) && !is("information", &["board", "map", "guidepost"]) => "info",
        _ if is("railway", &["platform", "station", "subway_entrance"]) => "train",
        _ if is("highway", &["bus_stop"]) => "bus",
        _ if is("entrance", &["yes", "main"]) => "door",
        _ => return None,
    })
}

/// Lines that belong together, as closed rings. What does not close is left out.
fn rings(mut lines: Vec<Vec<P>>) -> Vec<Vec<P>> {
    let mut out = vec![];
    while let Some(mut r) = lines.pop() {
        while r.len() > 1 && r.first() != r.last() {
            let end = r[r.len() - 1];
            let Some(i) = lines.iter().position(|l| l.first() == Some(&end) || l.last() == Some(&end)) else { break };
            let mut l = lines.swap_remove(i);
            if l.first() != Some(&end) { l.reverse() }
            r.extend(l.into_iter().skip(1));
        }
        if closed(&r) { out.push(r) }
    }
    out
}
fn closed(l: &[P]) -> bool { l.len() > 3 && l.first() == l.last() }
fn inside(p: P, ring: &[P]) -> bool { ring.windows(2).filter(|w| (w[0][1] > p[1]) != (w[1][1] > p[1]) && p[0] < (w[1][0] - w[0][0]) * (p[1] - w[0][1]) / (w[1][1] - w[0][1]) + w[0][0]).count() % 2 == 1 }
fn middle(l: &[P]) -> Option<P> {
    let l = if closed(l) { &l[1..] } else { l }; let n = l.len() as f64;
    (!l.is_empty()).then(|| [l.iter().map(|p| p[0]).sum::<f64>() / n, l.iter().map(|p| p[1]).sum::<f64>() / n])
}

/// The outer rings of a way or a relation, each with its holes behind it.
fn shapes(e: &Value) -> Vec<Vec<Vec<P>>> {
    let line = |g: &Value| g.as_array().map(|g| g.iter().filter_map(|p| Some([p["lon"].as_f64()?, p["lat"].as_f64()?])).collect::<Vec<P>>()).unwrap_or_default();
    if e["type"] != "relation" { return Some(line(&e["geometry"])).filter(|l| closed(l)).map(|l| vec![l]).into_iter().collect() }
    let of = |role: &str| rings(e["members"].as_array().into_iter().flatten().filter(|m| m["type"] == "way" && m["role"] == role).map(|m| line(&m["geometry"])).collect());
    let holes = of("inner");
    of("outer").into_iter().map(|o| { let h: Vec<_> = holes.iter().filter(|h| inside(h[0], &o)).cloned().collect(); let mut all = vec![o]; all.extend(h); all }).collect()
}

fn read(said: &Value) -> Value {
    let all = said["elements"].as_array().map(Vec::as_slice).unwrap_or_default();
    let spot = |p: &Value| Some([p["lon"].as_f64()?, p["lat"].as_f64()?]);
    let gates: Vec<_> = all.iter().filter(|e| e["tags"]["aeroway"] == "gate").filter_map(|e| Some((e["tags"]["ref"].as_str()?, spot(e)?, e["tags"]["level"].as_str().unwrap_or_default()))).collect();
    let by_a_gate = |p: P, far: f64| gates.iter().any(|g| distance(g.1, p) < far);
    let (mut halls, mut houses, mut rooms, mut walls, mut steps, mut spots) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    // The terminals that have gates: not the one of the army, across the runway.
    for s in all.iter().filter(|e| e["tags"]["aeroway"] == "terminal").flat_map(shapes) { if gates.iter().any(|g| inside(g.1, &s[0])) || s[0].iter().any(|p| by_a_gate(*p, 0.06)) { halls.push(s) } }
    let here = |p: P| halls.iter().any(|h| inside(p, &h[0]) || h[0].iter().any(|w| distance(*w, p) < BESIDE)) || by_a_gate(p, NEAR);
    for e in all {
        let t = &e["tags"];
        if t["aeroway"] == "gate" || t["aeroway"] == "terminal" { continue }
        let (name, level) = (t["name"].as_str().or(t["brand"].as_str()).unwrap_or_default(), &t["level"]);
        let line: Vec<P> = e["geometry"].as_array().into_iter().flatten().filter_map(spot).collect();
        let sign = kind(t);
        if e["type"] == "node" {
            if let (Some(k), Some(p)) = (sign, spot(e)) { if here(p) { spots.push(json!([k, name, p, level])) } }
            continue
        }
        // Stairs, escalators and moving walkways are lines.
        if t["highway"] == "steps" || (t["highway"] == "footway" && t["conveying"].as_str().is_some_and(|c| c != "no")) {
            if line.len() > 1 && !closed(&line) && here(line[line.len() / 2]) { steps.push(json!([if t["highway"] == "steps" { sign.unwrap_or("stairs") } else { "walkway" }, line, level])) }
            continue
        }
        if t["indoor"] == "wall" { if line.len() > 1 && here(line[0]) { walls.push(json!([line, level])) } continue }
        let inner = t["indoor"].as_str().is_some_and(|i| i != "no") || t["room"].is_string() || t["building:part"].is_string();
        for s in shapes(e) {
            let Some(m) = middle(&s[0]) else { continue };
            if inner || (sign.is_some() && t["building"].is_null()) { if here(m) { rooms.push(json!([sign.unwrap_or(if t["indoor"] == "corridor" { "corridor" } else { "" }), name, s[0], level])) } }
            else if t["building"].is_string() { houses.push(json!(s)) }
        }
    }
    json!({ "edition": EDITION, "halls": halls, "houses": houses, "gates": gates, "rooms": rooms, "walls": walls, "steps": steps, "spots": spots })
}

impl Floors {
    pub fn open(packed: &[u8]) -> Option<Self> {
        let mut text = String::new();
        flate2::read::GzDecoder::new(packed).take(50 << 20).read_to_string(&mut text).ok()?;
        Self::of(&serde_json::from_str(&text).ok()?)
    }
    fn of(v: &Value) -> Option<Self> {
        if v["edition"] != EDITION { return None }
        let point = |p: &Value| Some([p[0].as_f64()?, p[1].as_f64()?]);
        let line = |l: &Value| l.as_array().map(|l| l.iter().filter_map(point).collect::<Vec<P>>()).unwrap_or_default();
        let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
        let shapes = |k: &str| list(k).iter().map(|s| s.as_array().into_iter().flatten().map(line).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect::<Vec<_>>();
        let text = |t: &Value| t.as_str().unwrap_or_default().to_string();
        let on = |t: &Value| levels(t.as_str().unwrap_or_default());
        let gates: Vec<Thing> = list("gates").iter().filter_map(|g| Some(Thing { kind: "gate".into(), name: text(&g[0]), line: vec![point(&g[1])?], on: on(&g[2]) })).collect();
        let rooms: Vec<Thing> = list("rooms").iter().map(|r| Thing { kind: text(&r[0]), name: text(&r[1]), line: line(&r[2]), on: on(&r[3]) }).collect();
        let walls: Vec<Thing> = list("walls").iter().map(|w| Thing { kind: String::new(), name: String::new(), line: line(&w[0]), on: on(&w[1]) }).collect();
        let steps: Vec<Thing> = list("steps").iter().map(|s| Thing { kind: text(&s[0]), name: String::new(), line: line(&s[1]), on: on(&s[2]) }).collect();
        let spots: Vec<Thing> = list("spots").iter().filter_map(|s| Some(Thing { kind: text(&s[0]), name: text(&s[1]), line: vec![point(&s[2])?], on: on(&s[3]) })).collect();
        // A floor counts if it has a gate, or enough of the rest: not the seventh of an office above.
        let mut many: BTreeMap<i32, usize> = BTreeMap::new();
        let rest = || rooms.iter().chain(&walls).chain(&steps).chain(&spots);
        for l in rest().flat_map(|r| &r.on) { *many.entry(*l).or_default() += 1 }
        let enough = (rest().count() / 25).max(2);
        many.retain(|_, n| *n >= enough);
        for l in gates.iter().flat_map(|g| &g.on) { many.entry(*l).or_default(); }
        Some(Self { halls: shapes("halls"), houses: shapes("houses"), gates, rooms, walls, steps, spots, levels: many.into_keys().rev().collect() })
    }
    /// Nothing to show but what the map has by itself.
    pub fn is_bare(&self) -> bool { self.halls.is_empty() && self.rooms.is_empty() && self.walls.is_empty() && self.levels.len() < 2 }
    /// The floor with the most gates, to begin with. Where no gate says its own, the ground.
    pub fn first(&self) -> Option<i32> {
        let gates = |l: &i32| self.gates.iter().filter(|g| g.on.contains(l)).count();
        self.levels.iter().copied().max_by_key(|l| (gates(l), -l.abs()))
    }
    /// The floor of that gate, if all of that name are on one.
    pub fn of_gate(&self, gate: &str) -> Option<i32> {
        let mut on = self.gates.iter().filter(|g| gates::same(&g.name, gate)).map(|g| &g.on);
        let first = on.next().filter(|o| o.len() == 1)?;
        on.all(|o| o == first).then_some(first[0])
    }
    /// The signs a floor needs: which, and whether pale.
    pub fn signs(&self) -> BTreeSet<(String, bool)> {
        let known = |t: &&Thing| signs::exists(&t.kind);
        self.rooms.iter().chain(&self.steps).chain(&self.spots).filter(known).map(|t| (t.kind.clone(), t.on.is_empty())).collect()
    }
    /// One floor for the map. What does not say its floor is on all of them, but paler.
    pub fn draw(&self, level: i32, dark: bool) -> String {
        let (floor, wall, house, edge, way, ink, halo) = if dark { ("#27324a", "#a9bbd8", "#1c2433", "#3a475e", "#303d57", "#e3ebf8", "#10151c") } else { ("#fbfcfe", "#5f7291", "#e2e6ec", "#b9c2cf", "#eef2f8", "#24344d", "#ffffff") };
        let here = |t: &&Thing| t.on.is_empty() || t.on.contains(&level);
        let mut out = vec![];
        let area = |rings: &[Vec<P>], colour: &str, much: f64| json!({ "type": "Feature", "geometry": { "type": "Polygon", "coordinates": rings }, "properties": { "fill-color": colour, "fill-opacity": much } });
        let line = |l: &[P], colour: &str, wide: f64| json!({ "type": "Feature", "geometry": { "type": "LineString", "coordinates": l }, "properties": { "line-color": colour, "line-width": wide } });
        for (all, fill, stroke, wide) in [(&self.houses, house, edge, 1.), (&self.halls, floor, wall, 3.2)] {
            for s in all { out.push(area(s, fill, 1.)) }
            for r in all.iter().flatten() { out.push(line(r, stroke, wide)) }
        }
        // The large ones first, so that a shop lies on its hall.
        let size = |t: &Thing| { let f = |i: usize| { let v = t.line.iter().map(|p| p[i]); v.clone().fold(f64::MIN, f64::max) - v.fold(f64::MAX, f64::min) }; f(0) * f(1) };
        let mut rooms: Vec<&Thing> = self.rooms.iter().filter(here).filter(|r| !(r.on.is_empty() && r.kind.is_empty())).collect();
        rooms.sort_by(|a, b| size(b).total_cmp(&size(a)));
        for r in &rooms {
            let tint = signs::exists(&r.kind);
            out.push(area(std::slice::from_ref(&r.line), if tint { signs::colour(&r.kind) } else { way }, if tint { if dark { 0.32 } else { 0.2 } } else { 1. }));
            out.push(line(&r.line, wall, if r.kind == "corridor" { 1.2 } else { 2. }));
        }
        for w in self.walls.iter().filter(here) { out.push(line(&w.line, wall, 2.4)) }
        for s in self.steps.iter().filter(here) { out.push(line(&s.line, "#7f8fa8", 5.)); out.push(line(&s.line, if dark { "#dbe4f2" } else { "#ffffff" }, 2.)) }
        // What comes first keeps its place where there is no room for all: gates, then signs, then names.
        for g in self.gates.iter().filter(here) {
            let known = !g.on.is_empty();
            out.push(words(g.line[0], &g.name, if known { 13. } else { 12. }, "#1f1a00", if known { "#ffd21f" } else { "#eadf9f" }, 3., 0.));
        }
        let places: Vec<(P, &Thing)> = rooms.iter().copied().filter(|r| signs::exists(&r.kind)).chain(self.spots.iter().filter(here)).filter_map(|t| Some((middle(&t.line)?, t)))
            .chain(self.steps.iter().filter(here).filter(|s| signs::exists(&s.kind)).map(|s| (s.line[s.line.len() / 2], s))).collect();
        // Shops and food last: a toilet or a lift is looked for more.
        let last = |t: &Thing| matches!(t.kind.as_str(), "shop" | "door" | "help" | "charge");
        for (at, t) in places.iter().filter(|p| !last(p.1)).chain(places.iter().filter(|p| last(p.1))) {
            out.push(json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": at }, "properties": { "circle-radius": 0, "icon-image": sign_name(&t.kind, t.on.is_empty()) } }));
        }
        for (at, t) in places.iter().filter(|p| !p.1.name.is_empty()) { out.push(words(*at, &t.name, 11., ink, halo, 1.5, 1.9)) }
        for r in rooms.iter().filter(|r| !signs::exists(&r.kind) && !r.name.is_empty()) { if let Some(m) = middle(&r.line) { out.push(words(m, &r.name, 11., ink, halo, 1.5, 0.)) } }
        json!({ "type": "FeatureCollection", "features": out }).to_string()
    }
}
pub fn sign_name(kind: &str, pale: bool) -> String { format!("inside-{kind}{}", if pale { "-pale" } else { "" }) }
fn words(at: P, text: &str, size: f64, ink: &str, halo: &str, wide: f64, down: f64) -> Value {
    json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": at }, "properties": { "circle-radius": 0, "text-field": text, "text-size": size, "text-color": ink, "text-halo-color": halo, "text-halo-width": wide, "text-anchor": if down > 0. { "top" } else { "center" }, "text-offset": [0, down] } })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floors_are_read_however_they_are_written() { assert_eq!([levels("1"), levels("0;1"), levels("-1-2"), levels("-2--1"), levels("0.5"), levels("x")], [vec![1], vec![0, 1], vec![-1, 0, 1, 2], vec![-2, -1], vec![], vec![]]) }
    #[test]
    fn walls_in_pieces_become_one() {
        let (a, b, c, d) = ([0., 0.], [1., 0.], [1., 1.], [0., 1.]);
        let r = rings(vec![vec![a, b], vec![c, b], vec![c, d, a]]);
        assert!(r.len() == 1 && closed(&r[0]) && inside([0.5, 0.5], &r[0]) && !inside([1.5, 0.5], &r[0]));
        assert!(rings(vec![vec![a, b, c]]).is_empty(), "what is open is no wall around");
    }
    #[test]
    fn each_floor_shows_its_own() {
        let p = |x: f64, y: f64| json!({ "lon": x, "lat": y });
        let square = |x: f64, s: f64| json!([p(x, 60.), p(x + s, 60.), p(x + s, 60. + s), p(x, 60. + s), p(x, 60.)]);
        let gate = |name: &str, level: Value, x: f64| json!({ "type": "node", "lon": x, "lat": 60.0001, "tags": { "aeroway": "gate", "ref": name, "level": level } });
        let room = |name: &str, level: &str, x: f64| json!({ "type": "way", "geometry": square(x, 0.0001), "tags": { "indoor": "room", "level": level, "name": name } });
        let shop = |name: &str, level: Value| json!({ "type": "node", "lon": 11.0002, "lat": 60.0002, "tags": { "shop": "gift", "name": name, "level": level } });
        let said = json!({ "elements": [gate("A1", json!("1"), 11.0001), gate("A2", json!("1"), 11.0002), gate("B1", json!("2"), 11.0003), gate("C9", Value::Null, 11.0004),
            json!({ "type": "relation", "tags": { "aeroway": "terminal", "type": "multipolygon" }, "members": [{ "type": "way", "role": "outer", "geometry": square(11., 0.001) }] }),
            room("Lounge", "1", 11.0002), room("Cellar", "-1", 11.0002), room("Far off", "2", 11.2), shop("Gifts", json!("1")), shop("Somewhere", Value::Null)] });
        let f = Floors::of(&read(&said)).unwrap();
        assert_eq!((f.levels.clone(), f.halls.len(), f.first(), f.of_gate("a01"), f.of_gate("C9"), f.of_gate("Z1")), (vec![2, 1], 1, Some(1), Some(1), None, None));
        let (one, two) = (f.draw(1, true), f.draw(2, false));
        assert!(["A1", "Lounge", "C9", "Gifts", "Somewhere"].iter().all(|w| one.contains(w)) && !one.contains("B1"));
        assert!(["B1", "C9", "Somewhere", "inside-shop-pale"].iter().all(|w| two.contains(w)) && !["Far off", "Lounge", "Gifts"].iter().any(|w| two.contains(w)));
        assert_eq!(f.signs().into_iter().collect::<Vec<_>>(), [("shop".to_string(), false), ("shop".to_string(), true)]);
        assert!(Floors::of(&json!({ "gates": [], "rooms": [] })).is_none(), "what an older version kept is asked for anew");
    }
    /// `cargo test --lib real_floors -- --ignored --nocapture`
    #[test]
    #[ignore = "asks the real service"]
    fn real_floors() {
        for (name, at) in [("LIN", (9.2785, 45.461)), ("OSL", (11.0997, 60.1937)), ("FRA", (8.5706, 50.0333))] {
            let packed = tokio::runtime::Runtime::new().unwrap().block_on(ask(at)).unwrap();
            let f = Floors::open(&packed).unwrap();
            println!("{name}: {} bytes, floors {:?} from {:?}, {} halls, {} houses, {} gates, {} rooms, {} walls, {} steps, {} spots", packed.len(), f.levels, f.first(), f.halls.len(), f.houses.len(), f.gates.len(), f.rooms.len(), f.walls.len(), f.steps.len(), f.spots.len());
            assert!(!f.halls.is_empty() && f.levels.len() > 1);
            std::thread::sleep(Duration::from_secs(2));
        }
    }
}
