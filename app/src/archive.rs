//! One plane out of a whole day of all planes, as adsb.lol publishes them on GitHub since February 2023 (ODbL).
//! A day is a tar of up to 4 GB, but all planes whose code ends alike lie together in it: some looks find the place, then only that is fetched, some 50 MB.
use crate::track::{Leg, unpack};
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
    let client = reqwest::Client::builder().timeout(Duration::from_secs(120)).connect_timeout(Duration::from_secs(20)).user_agent("TripView").build().map_err(lost)?;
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
}
