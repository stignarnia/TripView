//! One plane out of a whole day of all planes, as adsb.lol publishes them on GitHub since February 2023 (ODbL).
//! A day is a tar of up to 4 GB, but all planes whose code ends alike lie together in it: some looks find the place, then only that is fetched, some 50 MB.
use crate::{data::Spot, track::{Leg, unpack}};
use tripview_core::airports::distance;
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc, time::Duration};

/// The first whole day there is, in seconds since 1970: 2023-02-17.
pub const SINCE: f64 = 1_676_592_000.;
/// So long after landing the day is over everywhere, and published.
pub const PUBLISHED: f64 = 36. * 3600.;
const LOOK: usize = 160 << 10;
const PIECE: usize = 4 << 20;
/// Further than this from where the group was found, there is none of it.
const REACH: usize = 16 << 20;

#[derive(Debug, PartialEq)]
pub enum Found { /// What is known of the plane on those days, as it was published.
    Days(Vec<Value>), /// Nobody heard it.
    Nothing, /// The days are not there: perhaps not yet.
    NotThere }

/// The bytes of one day, wherever they are.
enum Source { Web { client: reqwest::Client, parts: Vec<(String, usize)> }, #[cfg(test)] Here(Vec<u8>) }

impl Source {
    fn size(&self) -> usize { match self { Self::Web { parts, .. } => parts.iter().map(|p| p.1).sum(), #[cfg(test)] Self::Here(b) => b.len() } }
    async fn read(&self, from: usize, to: usize) -> Result<Vec<u8>, String> {
        let to = to.min(self.size());
        match self {
            Self::Web { client, parts } => {
                let (mut out, mut at) = (Vec::with_capacity(to.saturating_sub(from)), 0);
                for (url, size) in parts {
                    let (a, z) = (from.max(at), to.min(at + size));
                    if a < z { out.extend(range(client, url, a - at, z - at).await?) }
                    at += size;
                }
                Ok(out)
            }
            #[cfg(test)] Self::Here(b) => Ok(b[from.min(to)..to].to_vec()),
        }
    }
}

fn client() -> Result<reqwest::Client, String> { reqwest::Client::builder().timeout(Duration::from_secs(120)).connect_timeout(Duration::from_secs(20)).user_agent("TripView").build().map_err(lost) }
fn lost(e: reqwest::Error) -> String { e.without_url().to_string() }

/// Every address is asked for anew: where GitHub sends us to is only good for a while.
async fn range(client: &reqwest::Client, url: &str, from: usize, to: usize) -> Result<Vec<u8>, String> {
    let mut why = String::new();
    for again in 0..4 {
        if again > 0 { tokio::time::sleep(Duration::from_secs(4 * again)).await }
        match client.get(url).header("Range", format!("bytes={from}-{}", to - 1)).send().await {
            // Anything else would be the whole day.
            Ok(r) if r.status().as_u16() == 206 => match r.bytes().await { Ok(b) if b.len() == to - from => return Ok(b.to_vec()), Ok(_) => why = "cut short".into(), Err(e) => why = lost(e) },
            Ok(r) => why = format!("the archive: {}", r.status().as_u16()),
            Err(e) => why = lost(e),
        }
    }
    Err(why)
}

/// None: there is no such day. It is one file, or several that follow each other.
async fn open(client: &reqwest::Client, day: &str, kind: &str) -> Result<Option<Source>, String> {
    let tag = format!("v{day}-planes-readsb-{kind}");
    let base = format!("https://github.com/adsblol/globe_history_{}/releases/download/{tag}/{tag}.tar", &day[..4]);
    let mut parts = vec![];
    for end in ["", ".aa", ".ab", ".ac", ".ad", ".ae", ".af"] {
        let url = format!("{base}{end}");
        let r = client.head(&url).send().await.map_err(lost)?;
        let size = r.headers().get("content-length").and_then(|l| l.to_str().ok()?.parse().ok()).unwrap_or(0);
        match r.status().as_u16() { 200 if size > 0 => parts.push((url, size)), 404 if end.is_empty() => continue, 404 => break, s => return Err(format!("the archive: {s}")) }
        if end.is_empty() { break }
    }
    Ok((!parts.is_empty()).then(|| Source::Web { client: client.clone(), parts }))
}

/// Every file that begins in these bytes, which begin at a multiple of 512: where, its name, its size.
fn files(b: &[u8]) -> Vec<(usize, String, usize)> {
    let word = |b: &[u8]| String::from_utf8_lossy(b.split(|c| *c == 0).next().unwrap_or_default()).into_owned();
    let (mut out, mut i) = (vec![], 0);
    while i + 512 <= b.len() {
        let h = &b[i..i + 512];
        let size = (&h[257..262] == b"ustar").then(|| usize::from_str_radix(match word(&h[124..136]).trim() { "" => "0", s => s }, 8).ok()).flatten();
        let Some(size) = size else { i += 512; continue };
        out.push((i, format!("{}/{}", word(&h[345..500]), word(&h[..100])), size));
        i = i.saturating_add(512).saturating_add(size.div_ceil(512).saturating_mul(512));
    }
    out
}
/// The end of the codes that lie together: "…/traces/7f/trace_full_abcd7f.json".
fn group(name: &str) -> Option<&str> { name.split_once("/traces/").and_then(|(_, r)| r.split_once('/')).filter(|(g, f)| g.len() == 2 && !f.is_empty()).map(|x| x.0) }

/// Where the group lies: first far apart, then closer and closer, for the smallest is not much longer than one step.
async fn place(day: &Arc<Source>, want: &str) -> Result<Option<usize>, String> {
    let spots = |step: usize, from: usize| (from..day.size()).step_by(step).map(|x| x / 512 * 512);
    let order: Vec<usize> = spots(2 * PIECE, 0).chain(spots(2 * PIECE, PIECE)).chain(spots(PIECE, PIECE / 2)).chain(spots(PIECE / 2, PIECE / 4)).collect();
    for some in order.chunks(8) {
        let looks: Vec<_> = some.iter().map(|&a| { let day = day.clone(); tokio::spawn(async move { day.read(a, a + LOOK).await.map(|b| (a, b)) }) }).collect();
        let mut found = None;
        for l in looks {
            let (a, b) = l.await.map_err(|e| e.to_string())??;
            if found.is_none() { found = files(&b).iter().find(|f| group(&f.1) == Some(want)).map(|f| a + f.0) }
        }
        if found.is_some() { return Ok(found) }
    }
    Ok(None)
}

/// What this plane did on this day. It walks from where the group was found to both its ends, and stops as soon as it has it.
async fn plane(day: Arc<Source>, hex: &str) -> Result<Option<Value>, String> {
    let want = &hex[4..];
    let Some(at) = place(&day, want).await? else { return Ok(None) };
    let name = format!("trace_full_{hex}.json");
    let (mut from, mut to, mut b) = (at, at, vec![]);
    let (mut first, mut last) = (false, false);
    while !(first && last) {
        if !last { let z = (to + PIECE).min(day.size()); b.extend(day.read(to, z).await?); to = z; last = to == day.size() || to - at > REACH }
        if !first { let a = from.saturating_sub(PIECE); let mut more = day.read(a, from).await?; more.append(&mut b); b = more; from = a; first = from == 0 || at - from > REACH }
        let all = files(&b);
        if let Some((i, _, size)) = all.iter().find(|f| f.1.ends_with(&name)) && let Some(found) = b.get(i + 512..i + 512 + size) { return unpack(found).map(Some).ok_or_else(|| "the archive: not a track".into()) }
        // Another group before it, or after it: that is its end.
        let other = |f: &&(usize, String, usize)| group(&f.1).is_some_and(|g| g != want);
        first |= all.iter().filter(other).any(|f| from + f.0 < at); last |= all.iter().filter(other).any(|f| from + f.0 > at);
    }
    Ok(None)
}

/// The days of a flight, in UTC: with the way to the gate, and what is needed to be sure it is this one.
fn days(leg: &Leg) -> Vec<String> {
    let mut d: Vec<String> = [leg.leaves - 3600., leg.lands + 3600.].iter().filter_map(|t| Some(jiff::Timestamp::from_second(*t as i64).ok()?.strftime("%Y.%m.%d").to_string())).collect();
    d.dedup(); d
}

/// Everything this plane did on the days of the flight.
pub async fn fetch(hex: &str, leg: &Leg) -> Result<Found, String> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return Ok(Found::Nothing) }
    let client = client()?;
    let (mut out, mut there) = (vec![], false);
    for day in days(leg) {
        // Some days are published more than once, and not every copy is whole.
        let mut heard: BTreeMap<&str, Value> = BTreeMap::new();
        for kind in ["prod-0", "staging-0", "prod-0tmp"] {
            let Some(s) = open(&client, &day, kind).await? else { continue };
            there = true;
            if let Some(v) = plane(Arc::new(s), hex).await? { heard.insert(kind, v); break }
        }
        out.extend(heard.into_values());
    }
    Ok(if !there { Found::NotThere } else if out.is_empty() { Found::Nothing } else { Found::Days(out) })
}

/// Where all planes were, every half hour of a day: which half hour, from where, how long. They lie before all the planes, or after them.
async fn halves(day: &Source) -> Result<BTreeMap<usize, (usize, usize)>, String> {
    let first = walk(day, 0, 0).await?;
    if !first.is_empty() { return Ok(first) }
    // From the end back to the last of the planes: first in long steps, then in short ones.
    let is_plane = |f: &(usize, String, usize)| f.1.contains("/traces/");
    let (mut from, mut to) = (0, day.size());
    for step in [8 * PIECE, PIECE] {
        let mut a = to;
        while a > from {
            a = a.saturating_sub(step).max(from) / 512 * 512;
            if files(&day.read(a, a + LOOK).await?).iter().any(is_plane) { (from, to) = (a, (a + 2 * step).min(to)); break }
            if a == 0 { return Ok(first) }
        }
    }
    let b = files(&day.read(from, from + PIECE + LOOK).await?);
    let Some((at, _, size)) = b.iter().rfind(|f| is_plane(f)) else { return Ok(first) };
    // A look may have hit the middle of a long file: then some planes still follow.
    walk(day, from + at + 512 + size.div_ceil(512) * 512, 500).await
}
/// From one file to the next, until all half hours are found or more planes come than may.
async fn walk(day: &Source, mut at: usize, mut planes: usize) -> Result<BTreeMap<usize, (usize, usize)>, String> {
    let mut out = BTreeMap::new();
    while at < day.size() && out.len() < 48 {
        let h = day.read(at, at + 512).await?;
        let Some((_, name, size)) = files(&h).pop() else { break };
        if group(&name).is_some() { if planes == 0 { break } planes -= 1 }
        if let Some(n) = name.split_once("heatmap/").and_then(|n| n.1.strip_suffix(".bin.ttf")?.parse().ok()) { out.insert(n, (at + 512, size)); }
        at += 512 + size.div_ceil(512) * 512;
    }
    Ok(out)
}
/// Some planes, low near a place in some minutes: when first, when last, and the callsign.
type Low = BTreeMap<u32, (f64, f64, Option<String>)>;
/// `who`: every callsign that is said in it.
fn low(b: &[u8], place: Spot, from: f64, to: f64, out: &mut Low, who: &mut BTreeMap<u32, String>) {
    let mut now = 0.;
    for r in b.chunks_exact(16) {
        let n = |i: usize| i32::from_le_bytes([r[i], r[i + 1], r[i + 2], r[i + 3]]);
        let (hex, lat, lon) = (n(0) as u32, n(4), n(8));
        if hex == 0x0e7f_7c9d { now = f64::from(lon as u32) / 1000. + f64::from(lat as u32) * 4_294_967.296; continue }
        // Not of a real transponder.
        if hex >> 24 != 0 { continue }
        // Who it is, not where.
        if lat >= 1 << 30 { let c: String = r[8..16].iter().filter(|c| c.is_ascii_alphanumeric()).map(|c| *c as char).collect(); if !c.is_empty() { who.insert(hex, c); } continue }
        if now < from || now > to || f64::from(i16::from_le_bytes([r[12], r[13]])) * 25. > 9000. { continue }
        if distance([f64::from(lon) / 1e6, f64::from(lat) / 1e6], [place.0, place.1]) > 40. { continue }
        let e = out.entry(hex).or_insert((now, now, None)); e.1 = now;
    }
}
/// The one plane of that airline that was low near the first airport when the flight left, and near the last when it landed. `brand`: that of the airline. `left`: the hours are the real ones.
/// None: there was none, or more than one.
fn only(there: &Low, here: &Low, who: &BTreeMap<u32, String>, brand: &str) -> Option<String> {
    let mut all = there.iter().filter(|(h, a)| here.get(h).is_some_and(|z| a.0 < z.1 && a.1 < z.1) && who.get(h).and_then(|c| crate::airlines::sold_as(c)) == Some(brand)).map(|(h, _)| format!("{h:06x}"));
    all.next().filter(|_| all.next().is_none())
}
/// Which plane flew it, by the code it sends. Err(true): the days are not there, perhaps not yet.
pub async fn who(leg: &Leg, brand: &str, left: bool) -> Result<Result<Option<String>, bool>, String> {
    let client = client()?;
    let more = if left { 0. } else { 5400. };
    let (mut there, mut here, mut said) = (Low::new(), Low::new(), BTreeMap::new());
    let ends = [(leg.from, leg.leaves - 600., leg.leaves + 2700. + more), (leg.to, leg.lands - 1500., leg.lands + 1200. + more)];
    let mut days: BTreeMap<String, Option<(Source, BTreeMap<usize, (usize, usize)>)>> = BTreeMap::new();
    let mut read: BTreeMap<(String, usize), Vec<u8>> = BTreeMap::new();
    for (i, (place, a, z)) in ends.into_iter().enumerate() {
        for half in (a / 1800.) as i64..=(z / 1800.) as i64 {
            let day = jiff::Timestamp::from_second(half * 1800).map_err(|e| e.to_string())?.strftime("%Y.%m.%d").to_string();
            let n = half.rem_euclid(48) as usize;
            if !days.contains_key(&day) {
                let mut found = None;
                for kind in ["prod-0", "staging-0", "prod-0tmp"] { if let Some(s) = open(&client, &day, kind).await? { let h = halves(&s).await?; if !h.is_empty() { found = Some((s, h)); break } } }
                days.insert(day.clone(), found);
            }
            let Some((s, halves)) = &days[&day] else { return Ok(Err(true)) };
            let key = (day, n);
            if !read.contains_key(&key) {
                let Some((at, size)) = halves.get(&n) else { continue };
                let b = s.read(*at, at + size).await?;
                let b = if b.starts_with(&[0x1f, 0x8b]) { use std::io::Read; let mut o = vec![]; flate2::read::GzDecoder::new(&b[..]).take(200 << 20).read_to_end(&mut o).map_err(|e| e.to_string())?; o } else { b };
                read.insert(key.clone(), b);
            }
            low(&read[&key], place, a, z, if i == 0 { &mut there } else { &mut here }, &mut said);
        }
    }
    Ok(Ok(only(&there, &here, &said, brand)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tar(files: &[(String, Vec<u8>)]) -> Vec<u8> {
        let mut out = vec![];
        for (name, b) in files {
            let mut h = [0u8; 512];
            h[..name.len()].copy_from_slice(name.as_bytes()); h[124..135].copy_from_slice(format!("{:011o}", b.len()).as_bytes()); h[257..262].copy_from_slice(b"ustar");
            out.extend(h); out.extend(b); out.resize(out.len().div_ceil(512) * 512, 0);
        }
        out
    }
    #[test]
    fn a_plane_is_found_among_all_of_its_day() {
        // 60 groups of some 3 MB, in no order, as they are published.
        let mut all = vec![("./heatmap/00.bin.ttf".to_string(), vec![7; 3 << 20])];
        for g in 0..60u32 { let g = g * 37 % 256; for n in 0..12u32 { let hex = format!("{:04x}{g:02x}", 0x4000 + n); all.push((format!("./traces/{g:02x}/trace_full_{hex}.json"), format!("{{\"icao\":\"{hex}\",\"fill\":\"{}\"}}", "x".repeat(260 << 10)).into_bytes())) } }
        let day = Arc::new(Source::Here(tar(&all)));
        let run = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        let get = |hex: &str| run.block_on(plane(day.clone(), hex)).unwrap().map(|v| v["icao"].as_str().unwrap().to_string());
        // The first, the last, and those in the middle, at both ends of their group.
        for g in [0u32, 1, 30, 59] { let g = g * 37 % 256; for n in [0x4000, 0x4005, 0x400b] { let hex = format!("{n:04x}{g:02x}"); assert_eq!(get(&hex), Some(hex)) } }
        assert_eq!((get("400c00"), get("4000ff")), (None, None));
    }
    #[test]
    fn a_flight_over_midnight_needs_two_days() {
        let leg = |leaves: f64, lands: f64| Leg { tail: "XX-ABC".into(), from: (0., 0.), to: (1., 1.), leaves, lands };
        let noon = 1_898_596_800.; // 2030-03-01 12:00 UTC
        assert_eq!(days(&leg(noon, noon + 7200.)), ["2030.03.01"]);
        assert_eq!(days(&leg(noon + 10.5 * 3600., noon + 13. * 3600.)), ["2030.03.01", "2030.03.02"]);
    }
    /// `FLIGHTS=n TRIPVIEW_DATA=…`: the last flights that have a track are looked for again, and must be found the same.
    #[test]
    #[ignore = "fetches some 50 MB for each flight"]
    fn the_archive_gives_what_was_fetched_by_hand() {
        use crate::{data::Data, track::{self, Track}};
        let f = std::path::PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let s = tripview_core::Store::open(&f.join("tripview.db")).unwrap(); let d = Data::from(&s, f).unwrap();
        let run = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        let mut all: Vec<_> = d.trips.iter().flat_map(|t| &t.items).filter_map(|i| { let r = d.get(i)?; Some((d.way_of(r)?, d.path(d.get(&track::id(i))?.get("answer")?["file"].as_str()?)?)) }).collect();
        all.sort_by(|a, b| b.0.leaves.total_cmp(&a.0.leaves));
        let all: Vec<_> = all.into_iter().skip(12).step_by(9).take(std::env::var("FLIGHTS").ok().and_then(|n| n.parse().ok()).unwrap_or(2)).collect();
        for (leg, file) in all {
            let known = Track::open(&std::fs::read(file).unwrap()).unwrap();
            let hex = run.block_on(track::hex(&leg.tail)).unwrap().unwrap(); let t = std::time::Instant::now();
            let Found::Days(days) = run.block_on(fetch(&hex, &leg)).unwrap() else { panic!("{} not found", leg.tail) };
            let new = Track::open(&track::finish(&days, &leg).unwrap()).unwrap();
            println!("{}: {} points, {} by hand, {} s", leg.tail, new.points.len(), known.points.len(), t.elapsed().as_secs());
            assert_eq!(new.points.len(), known.points.len());
        }
    }
    #[test]
    fn the_half_hours_are_found_before_and_after_the_planes() {
        let run = tokio::runtime::Runtime::new().unwrap();
        let half = |n: usize| (format!("./heatmap/{n:02}.bin.ttf"), vec![n as u8; 900_000]);
        let planes = || (0..1500u32).map(|n| (format!("./traces/{:02x}/trace_full_4000{:02x}.json", n / 10, n / 10), vec![1; 30_000 + n as usize * 20]));
        let read = ("./README.txt".to_string(), vec![1; 700]);
        let before: Vec<_> = [read.clone()].into_iter().chain((0..48).map(half)).chain(planes()).collect();
        let after: Vec<_> = [read.clone()].into_iter().chain(planes()).chain([("./LICENSE.txt".to_string(), vec![1; 700])]).chain((0..48).rev().map(half)).collect();
        for all in [before, after] {
            let day = Source::Here(tar(&all));
            let found = run.block_on(halves(&day)).unwrap();
            assert_eq!(found.len(), 48);
            for (n, (at, size)) in found { assert_eq!((run.block_on(day.read(at, at + 1)).unwrap()[0] as usize, size), (n, 900_000)) }
        }
        assert!(run.block_on(halves(&Source::Here(tar(&planes().collect::<Vec<_>>())))).unwrap().is_empty());
    }
    #[test]
    fn the_only_plane_of_that_airline_at_both_ends_is_the_one() {
        let (lin, osl) = ((9.28, 45.45), (11.1, 60.19));
        let row = |hex: u32, a: i32, b: i32, alt: i16| { let mut r = vec![]; r.extend(hex.to_le_bytes()); r.extend(a.to_le_bytes()); r.extend(b.to_le_bytes()); r.extend(alt.to_le_bytes()); r.extend(0i16.to_le_bytes()); r };
        let time = |s: f64| { let ms = (s * 1000.) as u64; row(0x0e7f_7c9d, (ms >> 32) as i32, ms as u32 as i32, 0) };
        let name = |hex: u32, n: &[u8; 8]| { let mut r = vec![]; r.extend(hex.to_le_bytes()); r.extend((1i32 << 30).to_le_bytes()); r.extend(n); r };
        let at = |hex, s: Spot, alt| row(hex, (s.1 * 1e6) as i32, (s.0 * 1e6) as i32, alt);
        // Two of SAS leave, one of them comes; one of another airline does both; one is high above.
        let b: Vec<u8> = [name(1, b"SAS12AB "), name(2, b"SAS34   "), name(3, b"ITY1    "), name(4, b"SAS5    "), time(1.7e9), at(1, lin, 40), at(2, lin, 40), at(3, lin, 40), at(4, lin, 1400), time(1.7e9 + 9000.), at(1, osl, 40), at(3, osl, 40), at(4, osl, 40)].concat();
        let (mut there, mut here, mut who) = (Low::new(), Low::new(), BTreeMap::new());
        low(&b, lin, 1.7e9 - 60., 1.7e9 + 60., &mut there, &mut who); low(&b, osl, 1.7e9 + 8000., 1.7e9 + 9100., &mut here, &mut who);
        assert_eq!((there.len(), here.len()), (3, 3));
        assert_eq!((only(&there, &here, &who, "SK").as_deref(), only(&there, &here, &who, "AZ").as_deref(), only(&there, &here, &who, "FR")), (Some("000001"), Some("000003"), None));
    }
    /// `TRIPVIEW_DATA=folder cargo test --lib who_flew -- --ignored --nocapture`: past flights whose plane is known, as if it were not.
    #[test]
    #[ignore = "asks the archive, needs a folder with data"]
    fn who_flew_is_found_as_it_is_known() {
        let folder = std::path::PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let d = crate::data::Data::from(&tripview_core::Store::look(&folder.join("tripview.db")).unwrap(), folder).unwrap();
        let run = tokio::runtime::Runtime::new().unwrap();
        let mut all: Vec<_> = d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(|r| r.kind() == "flight" && r.moment("departed").is_some() && r.moment("arrived").is_some()).filter_map(|r| Some((d.way_of(r)?, d.airline(r)?.brand.code))).filter(|w| w.0.leaves > SINCE + 86400.).collect();
        all.sort_by(|a, b| b.0.leaves.total_cmp(&a.0.leaves));
        // `TRIP_UNTIL=2026-03-01`: older ones.
        if let Some(t) = std::env::var("TRIP_UNTIL").ok().and_then(|d| format!("{d}T00:00Z").parse::<jiff::Timestamp>().ok()) { all.retain(|w| w.0.leaves < t.as_second() as f64) }
        let some: Vec<_> = all.into_iter().take(4).map(|(l, b)| run.spawn(async move { let hex = crate::track::hex(&l.tail).await; (hex, who(&l, b, true).await, b) })).collect();
        for s in some { println!("{:?}", run.block_on(s).unwrap()) }
    }
}
