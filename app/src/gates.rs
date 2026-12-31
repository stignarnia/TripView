//! The gates of airports on the map. OpenStreetMap knows where many of them are, and the map that is shown anyway has them: only its style did not show them.
use crate::data::Spot;
use geo_types::Geometry;
use gpui_maps::{geo::TileId, mvt::{TagValue, decode}, style::StyleLayer, tile_source::TileSource};
use serde_json::json;
use std::sync::Arc;
use tripview_core::airports::distance;

/// The deepest that the map has: all gates are in it.
const DEPTH: u8 = 14;
/// Kilometres around the middle of an airport.
const AROUND: f64 = 4.;

/// Yellow as in the airport, from close by.
pub const LAYER: &str = "gates";
pub fn signs() -> Vec<StyleLayer> {
    let layer = json!({
        "id": LAYER, "type": "symbol", "source": "openmaptiles", "source-layer": "aeroway", "minzoom": 14.6,
        "filter": ["all", ["==", ["get", "class"], "gate"], ["has", "ref"]],
        "layout": { "text-field": ["get", "ref"], "text-font": ["Noto Sans Bold"], "text-size": 13, "text-padding": 4 },
        "paint": { "text-color": "#1f1a00", "text-halo-color": "#ffd21f", "text-halo-width": 3 },
    });
    gpui_maps::style_spec::compile_layer_json(&layer).unwrap_or_else(|e| { log::error!("the gates: {e:#}"); vec![] })
}

fn tile(s: Spot) -> (f64, f64) { let n = f64::from(1u32 << DEPTH); ((s.0 + 180.) / 360. * n, (1. - s.1.to_radians().tan().asinh() / std::f64::consts::PI) / 2. * n) }
fn spot(x: f64, y: f64) -> Spot { let n = f64::from(1u32 << DEPTH); (x / n * 360. - 180., (std::f64::consts::PI * (1. - 2. * y / n)).sinh().atan().to_degrees()) }

/// Every gate of the airport there, with its name.
pub async fn around(tiles: Arc<dyn TileSource>, at: Spot) -> Result<Vec<(String, Spot)>, String> {
    let (x, y) = tile(at);
    let reach = AROUND / (40075. * at.1.to_radians().cos().max(0.05) / f64::from(1u32 << DEPTH));
    let mut wanted: Vec<(u32, u32)> = ((x - reach) as u32..=(x + reach) as u32).flat_map(|tx| ((y - reach) as u32..=(y + reach) as u32).map(move |ty| (tx, ty))).collect();
    let mut out: Vec<(String, Spot)> = vec![];
    // Four at a time, as the terms of OpenFreeMap say: one after another takes too long.
    let mut busy = crate::system::JoinSet::new();
    loop {
        while busy.len() < 4 && let Some((tx, ty)) = wanted.pop() {
            let tiles = tiles.clone();
            busy.spawn(async move { (tx, ty, tiles.fetch(TileId { z: DEPTH, x: tx, y: ty }).await) });
        }
        let Some(got) = busy.join_next().await else { break };
        let (tx, ty, bytes) = got.map_err(|e| e.to_string())?;
        if let Some(b) = bytes.map_err(|e| format!("{e:#}"))? { read(b, tx, ty, &mut out)? }
    }
    out.retain(|g| distance([g.1.0, g.1.1], [at.0, at.1]) <= AROUND);
    Ok(out)
}
fn read(bytes: Vec<u8>, tx: u32, ty: u32, out: &mut Vec<(String, Spot)>) -> Result<(), String> {
    let t = decode(bytes).map_err(|e| format!("{e:#}"))?;
    for f in t.layers.iter().filter(|l| l.name == "aeroway").flat_map(|l| &l.features) {
        let word = |k: &str| match f.tags.get(k) { Some(TagValue::String(s)) => Some(s.clone()), Some(TagValue::Number(n)) => Some(n.to_string()), _ => None };
        if word("class").as_deref() != Some("gate") { continue }
        // One point, or one alone among many.
        let p = match &f.geometry { Geometry::Point(p) => *p, Geometry::MultiPoint(m) if m.0.len() == 1 => m.0[0], _ => continue };
        let Some(name) = word("ref") else { continue };
        // Points just over the edge are in the next one as well.
        if !(0..EXTENT).contains(&p.x()) || !(0..EXTENT).contains(&p.y()) { continue }
        out.push((name, spot(f64::from(tx) + f64::from(p.x()) / f64::from(EXTENT), f64::from(ty) + f64::from(p.y()) / f64::from(EXTENT))));
    }
    Ok(())
}
const EXTENT: i32 = 4096;

/// "b04" is "B4", and "E/F14" is both E14 and F14.
fn names(text: &str) -> Vec<String> {
    let plain = |t: &str| { let (a, n): (String, String) = (t.chars().take_while(|c| !c.is_ascii_digit()).collect(), t.chars().skip_while(|c| !c.is_ascii_digit()).collect()); format!("{a}{}", if n.is_empty() { "" } else { let n = n.trim_start_matches('0'); if n.is_empty() { "0" } else { n } }) };
    let mut out = vec![];
    for part in text.to_uppercase().replace(' ', "").split([';', ',']) {
        // "E3-7": all from the third to the seventh.
        let letters: String = part.chars().take_while(char::is_ascii_uppercase).collect();
        if let Some((a, b)) = part[letters.len()..].split_once('-').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.trim_start_matches(&letters[..]).parse::<u32>().ok()?))).filter(|(a, b)| a < b && b - a < 30) { out.extend((a..=b).map(|n| format!("{letters}{n}"))); continue }
        let number: String = part.chars().skip_while(|c| !c.is_ascii_digit()).collect();
        match part.split_once('/') { Some((a, _)) if !a.is_empty() && a.bytes().all(|b| b.is_ascii_uppercase()) => out.extend([format!("{a}{number}"), part.split_once('/').unwrap().1.to_string()]), Some((a, b)) => out.extend([a.to_string(), b.to_string()]), None => out.push(part.to_string()) }
    }
    out.iter().map(|t| plain(t)).filter(|t| !t.is_empty()).collect()
}
/// Whether both are the same gate.
pub fn same(a: &str, b: &str) -> bool { let b = names(b); b.len() == 1 && names(a).contains(&b[0]) }
/// Where the gate of that name is. Not if it is said of places far from each other: then one of them is another gate.
pub fn find(all: &[(String, Spot)], gate: &str) -> Option<Spot> {
    let wanted = names(gate);
    let [wanted] = &wanted[..] else { return None };
    let here: Vec<Spot> = all.iter().filter(|g| names(&g.0).contains(wanted)).map(|g| g.1).collect();
    let first = *here.first()?;
    here.iter().all(|s| distance([s.0, s.1], [first.0, first.1]) < 0.25).then_some(first)
}
/// The gate of the same letters whose number is nearest, for one that is not on the map: up to five away.
pub fn beside(all: &[(String, Spot)], gate: &str) -> Option<(String, Spot)> {
    let cut = |n: &str| { let at = n.find(|c: char| c.is_ascii_digit())?; Some((n[..at].to_string(), n[at..].parse::<i64>().ok()?)) };
    let [wanted] = &names(gate)[..] else { return None };
    let (letters, number) = cut(wanted)?;
    all.iter().flat_map(|g| names(&g.0).into_iter().map(move |n| (n, g.1))).filter_map(|(n, at)| { let (l, m) = cut(&n)?; (l == letters && (m - number).abs() <= 5).then_some(((m - number).abs(), n, at)) })
        .min_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1))).map(|b| (b.1, b.2))
}
/// The middle of them, where the terminal is.
pub fn middle(all: &[(String, Spot)]) -> Option<Spot> {
    if all.is_empty() { return None }
    let of = |f: fn(&(String, Spot)) -> f64| { let mut v: Vec<f64> = all.iter().map(f).collect(); v.sort_by(f64::total_cmp); v[v.len() / 2] };
    Some((of(|g| g.1.0), of(|g| g.1.1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_gate_is_found_however_it_is_written() {
        assert_eq!((names("b04"), names("E/F14"), names("12;13"), names("A 7"), names("E3-5")), (vec!["B4".to_string()], vec!["E14".into(), "F14".into()], vec!["12".into(), "13".into()], vec!["A7".into()], vec!["E3".into(), "E4".into(), "E5".into()]));
        let all: Vec<(String, Spot)> = [("B4", 11.), ("B4", 11.001), ("E/F14", 11.01), ("C1", 11.), ("C1", 11.03)].map(|(n, x)| (n.to_string(), (x, 60.))).to_vec();
        assert_eq!([find(&all, "B04"), find(&all, "F14"), find(&all, "C1"), find(&all, "B5"), find(&all, "")], [Some((11., 60.)), Some((11.01, 60.)), None, None, None]);
        let near = |g| beside(&all, g).map(|b| b.0);
        assert_eq!([near("B6"), near("F18"), near("C9"), near("Z1")], [Some("B4".to_string()), Some("F14".into()), None, None]);
        assert_eq!((middle(&all), middle(&[])), (Some((11.001, 60.)), None));
    }
    #[test]
    fn the_signs_are_understood_by_the_map() { assert_eq!(signs().len(), 1) }
    #[test]
    fn a_spot_and_its_tile_belong_together() { let (x, y) = tile((11.1, 60.19)); let s = spot(x, y); assert!((s.0 - 11.1).abs() < 1e-9 && (s.1 - 60.19).abs() < 1e-9) }
    /// `cargo test --lib real_gates -- --ignored --nocapture`
    #[test]
    #[ignore = "asks the real map"]
    fn real_gates() {
        let tiles = gpui_maps::basemaps::load_with_disk_cache(gpui_maps::basemaps::Basemap::Liberty, None).unwrap().source;
        for (name, at) in [("OSL", (11.0997, 60.1937)), ("LIN", (9.2785, 45.461))] {
            let t = std::time::Instant::now();
            let all = tokio::runtime::Runtime::new().unwrap().block_on(around(tiles.clone(), at)).unwrap();
            println!("{name}: {} in {:?}, the middle at {:?}, {:?}", all.len(), t.elapsed(), middle(&all), all.iter().take(5).collect::<Vec<_>>());
            assert!(all.len() > 10);
        }
    }
}
