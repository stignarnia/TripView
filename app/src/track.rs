//! The way a plane really flew, point by point, as adsb.lol heard it (its data is under the ODbL, and it is named beside it).
//! It is cut to the flight, and kept as a file as it was received, with everything the plane said.
//! Their API is free without a key for 500 questions a day, and knows about the last day. Never ask their website instead: it is for people, and it refuses programs.
//! Older flights are in the archive they publish, whole days of all planes: `days_of_recordings` takes them from there.
use crate::words::{miles, t};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use jiff::{Timestamp, tz::TimeZone};
use serde_json::{Value, json};
use std::{io::{Read, Write}, ops::Range, sync::Arc};
use tripview_core::airports::distance;

type Spot = (f64, f64);
const FEET: f64 = 0.3048;
const HOUR: f64 = 3600.;

/// Where the plane was at one moment, in the units it speaks: feet, knots, feet a minute.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    /// Seconds since 1970.
    pub at: f64, pub lon: f64, pub lat: f64, pub ground: bool, pub feet: Option<f64>, pub knots: Option<f64>, pub way: Option<f64>, pub climb: Option<f64>,
    gps: Option<f64>, indicated: Option<f64>, roll: Option<f64>, source: Option<String>, new_leg: bool,
    /// The rest of what it said, now or a little before: it does not repeat it every time.
    more: Option<Arc<Value>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track { pub points: Vec<Point> }

/// The flight a track is looked for.
#[derive(Clone, Debug)]
pub struct Leg { pub tail: String, pub from: Spot, pub to: Spot, pub leaves: f64, pub lands: f64 }

/// Where it is written down which file holds the track of a flight, and under which code a plane sends.
pub fn id(flight: &str) -> String { format!("answer:track-{}", flight.trim_start_matches("flight:")) }
pub fn hex_id(tail: &str) -> String { format!("answer:hex-{tail}") }
/// For so many seconds after leaving a flight is still in what the API knows.
pub const AT_HAND: i64 = 20 * 3600;

const API: &str = "https://api.adsb.lol";
fn plain(s: &str) -> String { s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase() }
fn km(p: &Point, at: Spot) -> f64 { distance([p.lon, p.lat], [at.0, at.1]) }

fn unpack(bytes: &[u8]) -> Option<Value> {
    if !bytes.starts_with(&[0x1f, 0x8b]) { return serde_json::from_slice(bytes).ok() }
    let mut out = vec![]; GzDecoder::new(bytes).take(200 << 20).read_to_end(&mut out).ok()?;
    serde_json::from_slice(&out).ok()
}

/// The rows of a recording. What each place in a row holds is said in readsb's README-json.md.
fn points(v: &Value) -> Vec<Point> {
    let start = v["timestamp"].as_f64().unwrap_or(0.);
    let mut last: Option<(f64, Arc<Value>)> = None;
    v["trace"].as_array().into_iter().flatten().filter_map(|r| {
        let n = |i: usize| r.get(i).and_then(Value::as_f64);
        let at = start + n(0)?;
        let flags = r.get(6).and_then(Value::as_u64).unwrap_or(0);
        if let Some(m) = r.get(8).filter(|m| m.is_object()) { last = Some((at, Arc::new(m.clone()))) }
        let from_gps = |bit: u64| flags & bit != 0;
        Some(Point { at, lat: n(1)?, lon: n(2)?, ground: r.get(3).is_some_and(|a| a == "ground"), feet: n(3).filter(|_| !from_gps(8)), knots: n(4), way: n(5), climb: n(7),
            gps: n(10).or(n(3).filter(|_| from_gps(8))), indicated: n(12), roll: n(13), source: r.get(9).and_then(Value::as_str).map(Into::into), new_leg: from_gps(2),
            more: last.as_ref().filter(|l| at - l.0 < 180.).map(|l| l.1.clone()) })
    }).collect()
}

/// The part of all that this plane did which is this flight. None if it cannot be said for sure: the plane must have been where the flight was, when it was.
fn part(p: &[Point], leg: &Leg) -> Option<Range<usize>> {
    // Each time in the air.
    let mut runs: Vec<Range<usize>> = vec![];
    let mut flying = false;
    for (i, x) in p.iter().enumerate() {
        if x.ground { flying = false; continue }
        if flying && !x.new_leg { runs.last_mut()?.end = i + 1 } else { runs.push(i..i + 1); flying = true }
    }
    // High up at its end, it was only no longer heard.
    let high = |x: &Point| x.feet.or(x.gps).is_none_or(|f| f > 8000.);
    let starts = |r: &Range<usize>| km(&p[r.start], leg.from) < 60.;
    let ends = |r: &Range<usize>| km(&p[r.end - 1], leg.to) < 60.;
    let about = |a: f64, b: f64| (a - b).abs() < 5. * HOUR;
    let fits = |(i, r): (usize, &Range<usize>)| {
        let (a, z) = (&p[r.start], &p[r.end - 1]);
        let whole = starts(r) && ends(r) && about(a.at, leg.leaves);
        // Lost over the sea and heard again on the other side.
        let next = runs.get(i + 1).filter(|n| starts(r) && !ends(r) && high(z) && high(&p[n.start]) && ends(n) && p[n.start].at - z.at < 12. * HOUR);
        if let Some(n) = next.filter(|_| about(a.at, leg.leaves)) { return Some((r.start..n.end, (a.at - leg.leaves).abs())) }
        let begun = starts(r) && high(z) && about(a.at, leg.leaves);
        let ended = ends(r) && high(a) && about(z.at, leg.lands);
        // Still climbing or on its way elsewhere: only if it left at the very time.
        let same = starts(r) && (a.at - leg.leaves).abs() < 1.5 * HOUR;
        (whole || begun || same).then_some((r.clone(), (a.at - leg.leaves).abs() + if whole { 0. } else { 6. * HOUR })).or(ended.then_some((r.clone(), (z.at - leg.lands).abs() + 6. * HOUR)))
    };
    let mut r = runs.iter().enumerate().filter_map(fits).min_by(|a, b| a.1.total_cmp(&b.1))?.0;
    // With the way from the gate and to the gate.
    let (off, on) = (p[r.start].at, p[r.end - 1].at);
    while r.start > 0 && p[r.start - 1].ground && off - p[r.start - 1].at < 0.75 * HOUR { r.start -= 1; if p[r.start].new_leg { break } }
    while r.end < p.len() && p[r.end].ground && !p[r.end].new_leg && p[r.end].at - on < 0.75 * HOUR { r.end += 1 }
    (r.len() > 5).then_some(r)
}

/// Cuts the flight out of whole days of its plane, still as they were received.
fn cut(days: &[Value], leg: &Leg) -> Option<Value> {
    // The code may have belonged to another plane.
    let days: Vec<&Value> = days.iter().filter(|d| d["r"].as_str().is_some_and(|r| plain(r) == plain(&leg.tail))).collect();
    let first = days.first()?;
    let start = first["timestamp"].as_f64()?;
    let mut rows: Vec<Value> = vec![];
    for d in &days {
        let shift = d["timestamp"].as_f64()? - start;
        let last = rows.last().and_then(|r| r[0].as_f64()).unwrap_or(f64::MIN);
        rows.extend(d["trace"].as_array()?.iter().filter_map(|r| { let at = r.get(0)?.as_f64()? + shift; (at > last && r.get(1)?.is_number() && r.get(2)?.is_number()).then(|| { let mut r = r.clone(); r[0] = json!((at * 100.).round() / 100.); r }) }));
    }
    let mut all = json!({ "from": "adsb.lol", "icao": first["icao"], "r": first["r"], "t": first["t"], "desc": first["desc"], "timestamp": start, "trace": rows });
    let r = part(&points(&all), leg)?;
    let kept = all["trace"].as_array_mut()?.drain(r).collect::<Vec<_>>();
    all["trace"] = kept.into();
    Some(all)
}

/// As it goes into a file: a fifth of its size.
fn pack(v: &Value) -> Vec<u8> { let mut z = GzEncoder::new(vec![], Compression::best()); let _ = z.write_all(v.to_string().as_bytes()); z.finish().unwrap_or_default() }

async fn get(url: &str) -> Result<Option<Vec<u8>>, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(40)).user_agent("TripView").build().map_err(lost)?;
    let r = client.get(url).send().await.map_err(lost)?;
    match r.status().as_u16() { 200 => Ok(Some(r.bytes().await.map_err(lost)?.to_vec())), 404 => Ok(None), s => Err(format!("{}: {s}", url.split('/').nth(2).unwrap_or_default())) }
}

/// The code a plane sends, from its tail number. It is only a way to the recording, which says itself whose it is.
pub async fn hex(tail: &str) -> Result<Option<String>, String> {
    let tail: String = tail.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let good = |h: &str| (h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())).then(|| h.to_lowercase());
    // Only while it is heard somewhere.
    if let Some(h) = get(&format!("{API}/v2/reg/{tail}")).await?.and_then(|b| good(serde_json::from_slice::<Value>(&b).ok()?["ac"].get(0)?["hex"].as_str()?)) { return Ok(Some(h)) }
    Ok(get(&format!("https://hexdb.io/reg-hex?reg={tail}")).await?.and_then(|b| good(std::str::from_utf8(&b).ok()?.trim())))
}

/// The whole track of a flight that has landed, as a file to keep. None: nobody heard it, or it is not surely this flight.
pub async fn fetch(hex: &str, leg: &Leg) -> Result<Option<Vec<u8>>, String> {
    Ok(get(&format!("{API}/1/trace/full/{hex}")).await?.and_then(|b| unpack(&b)).and_then(|v| cut(&[v], leg)).map(|v| pack(&v)))
}

/// While it flies: all so far, or with `recent` only the last minutes, which are much less to fetch.
pub async fn follow(hex: &str, leg: &Leg, recent: bool) -> Result<Option<Track>, String> {
    let kind = if recent { "recent" } else { "full" };
    let Some(v) = get(&format!("{API}/1/trace/{kind}/{hex}")).await?.and_then(|b| unpack(&b)) else { return Ok(None) };
    if recent { return Ok(v["r"].as_str().filter(|r| plain(r) == plain(&leg.tail)).map(|_| Track { points: points(&v) })) }
    Ok(cut(&[v], leg).map(|v| Track { points: points(&v) }))
}

fn thousands(n: f64) -> String {
    let s = (n.abs().round() as u64).to_string();
    let sign = if n.round() < 0. { "−" } else { "" };
    s.bytes().enumerate().fold(sign.to_string(), |mut o, (i, b)| { if i > 0 && (s.len() - i) % 3 == 0 { o.push(' ') } o.push(b as char); o })
}
/// "57° NE"
fn towards(d: f64) -> String { let d = d.rem_euclid(360.); format!("{:.0}° {}", d, t(["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((d + 22.5) / 45.) as usize % 8])) }

impl Track {
    pub fn open(bytes: &[u8]) -> Option<Self> { let points = points(&unpack(bytes)?); (points.len() > 1).then_some(Self { points }) }
    /// Newer points take the place of what was known of the same time.
    pub fn grow(&mut self, newer: Track) {
        let Some(from) = newer.points.first().map(|p| p.at) else { return };
        // Too much is missing between them: the whole has to be fetched again.
        if self.points.last().is_none_or(|l| from - l.at > 60.) { return }
        self.points.retain(|p| p.at < from); self.points.extend(newer.points);
    }
    /// Whether the plane was heard all the way from this point to the next.
    pub fn heard(&self, i: usize) -> bool { self.points.get(i + 1).is_some_and(|n| n.at - self.points[i].at < 300. || distance([n.lon, n.lat], [self.points[i].lon, self.points[i].lat]) < 3.) }

    /// Everything the plane said at one point: what it is, and the value. `zone`: that of the airport it left from.
    pub fn told(&self, i: usize, zone: Option<&str>) -> (String, Vec<(&'static str, String)>) {
        let Some(p) = self.points.get(i) else { return Default::default() };
        let clock = |z: TimeZone| Timestamp::from_second(p.at as i64).map(|x| x.to_zoned_datetime(z).strftime("%H:%M:%S").to_string()).unwrap_or_default();
        let time = match zone.and_then(|z| TimeZone::get(z).ok()) { Some(z) => format!("{} · {} UTC", clock(z), clock(TimeZone::UTC)), None => format!("{} UTC", clock(TimeZone::UTC)) };
        let more = |k: &str| p.more.as_ref().and_then(|m| m[k].as_f64());
        let word = |k: &str| p.more.as_ref().and_then(|m| m[k].as_str()).map(str::trim).filter(|s| !s.is_empty() && *s != "none");
        let height = |f: f64| format!("{} ft · {} m", thousands(f), thousands(f * FEET));
        let speed = |k: f64| if miles() { format!("{k:.0} kt · {:.0} mph", k * 1.150779) } else { format!("{k:.0} kt · {:.0} km/h", k * 1.852) };
        let signed = |v: f64, s: String| if v.round() > 0. { format!("+{s}") } else { s };
        let climb = |v: f64| signed(v, format!("{} ft/min · {:.1} m/s", thousands(v), v * FEET / 60.).replace('-', "−"));
        let warm = |v: f64| if miles() { format!("{:.0} °F", v * 1.8 + 32.) } else { format!("{v:.0} °C") }.replace('-', "−");
        let mut out: Vec<(&'static str, Option<String>)> = vec![
            (t("Height"), if p.ground { Some(t("On the ground").into()) } else { p.feet.map(height) }),
            (t("Height by GPS"), p.gps.or(more("alt_geom")).filter(|_| !p.ground).map(height)),
            (t("Climb"), p.climb.or(more("baro_rate")).filter(|_| !p.ground).map(climb)),
            (t("Speed over ground"), p.knots.map(speed)),
            (t("Speed through the air"), more("tas").map(speed)),
            (t("Indicated speed"), p.indicated.or(more("ias")).map(speed)),
            (t("Mach"), more("mach").map(|m| format!("{m:.3}"))),
            (t("Direction of flight"), p.way.map(towards)),
            (t("Nose points to"), more("true_heading").map(towards)),
            (t("Magnetic heading"), more("mag_heading").map(towards)),
            (t("Bank"), p.roll.or(more("roll")).map(|r| match r.round() { r if r > 0. => format!("{r:.0}° {}", t("to the right")), r if r < 0. => format!("{:.0}° {}", -r, t("to the left")), _ => "0°".into() })),
            (t("Turning"), more("track_rate").filter(|r| r.abs() >= 0.05).map(|r| format!("{:.1}°/s {}", r.abs(), if r > 0. { t("to the right") } else { t("to the left") }))),
            (t("Wind"), more("ws").zip(more("wd")).map(|(s, d)| format!("{} {} {}", speed(s), t("from"), towards(d)))),
            (t("Air outside"), more("oat").map(warm)),
            (t("Air on the skin"), more("tat").map(warm)),
            (t("Height set"), more("nav_altitude_mcp").or(more("nav_altitude_fms")).map(height)),
            (t("Heading set"), more("nav_heading").map(towards)),
            (t("Autopilot"), p.more.as_ref().and_then(|m| m["nav_modes"].as_array()).map(|m| m.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).filter(|m| !m.is_empty())),
            (t("Pressure set"), more("nav_qnh").map(|q| format!("{q:.1} hPa"))),
            (t("Callsign"), word("flight").map(Into::into)),
            (t("Transponder code"), word("squawk").map(Into::into)),
            (t("Emergency"), word("emergency").map(Into::into)),
            (t("Position"), Some(format!("{:.4}° {}, {:.4}° {}", p.lat.abs(), if p.lat < 0. { "S" } else { "N" }, p.lon.abs(), if p.lon < 0. { t("W") } else { "E" }))),
            (t("Precision"), more("rc").filter(|r| *r > 0.).map(|r| format!("{} m", thousands(r)))),
            (t("Heard by"), p.source.as_deref().map(|s| match s { s if s.starts_with("adsb") => "ADS-B".into(), s if s.starts_with("mlat") => "MLAT".into(), s if s.starts_with("adsc") => format!("ADS-C, {}", t("by satellite")), s if s.starts_with("tisb") => "TIS-B".into(), s if s.starts_with("adsr") => "ADS-R".into(), s => s.replace('_', " ").to_uppercase() })),
        ];
        out.retain(|o| o.1.is_some());
        (time, out.into_iter().filter_map(|(k, v)| Some((k, v?))).collect())
    }
}

/// From the ground to high up: grey, yellow, green, blue, violet.
pub fn colour(p: &Point) -> [f32; 3] {
    const STEPS: [(f64, [f32; 3]); 6] = [(0., [1., 0.72, 0.]), (5_000., [0.55, 0.80, 0.10]), (12_000., [0.06, 0.74, 0.50]), (22_000., [0.05, 0.62, 0.90]), (32_000., [0.25, 0.36, 0.98]), (42_000., [0.66, 0.22, 0.96])];
    let Some(f) = p.feet.or(p.gps).filter(|_| !p.ground) else { return [0.50, 0.55, 0.62] };
    let i = STEPS.iter().rposition(|s| s.0 <= f).unwrap_or(0).min(STEPS.len() - 2);
    let (a, b) = (STEPS[i], STEPS[i + 1]);
    let k = ((f - a.0) / (b.0 - a.0)).clamp(0., 1.) as f32;
    std::array::from_fn(|n| a.1[n] + (b.1[n] - a.1[n]) * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Spot = (9., 45.);
    const B: Spot = (12., 45.);
    const C: Spot = (12., 48.);
    /// A plane that flies from place to place, half an hour on the ground at each, a row a minute. `lost`: minutes of the flight when nobody hears it.
    fn day(start: f64, stops: &[Spot], lost: Range<i32>) -> Value {
        let (mut rows, mut m) = (vec![], 0.);
        for (n, w) in stops.windows(2).enumerate() {
            for i in 0..30 { rows.push(json!([m * 60., w[0].1, w[0].0, "ground", 5., 90., if i == 15 && n > 0 { 2 } else { 0 }, null, null, "adsb_icao"])); m += 1. }
            for i in 0..=60 {
                let k = i as f64 / 60.;
                if !lost.contains(&i) { rows.push(json!([m * 60., w[0].1 + (w[1].1 - w[0].1) * k, w[0].0 + (w[1].0 - w[0].0) * k, (36000. * (k.min(1. - k) * 4.).min(1.)).round() + 500., 400., 90., 0, 0, if i % 4 == 0 { json!({ "flight": "XXX12  ", "ws": 30, "wd": 270, "oat": -58, "true_heading": 88.2, "emergency": "none" }) } else { Value::Null }, "adsb_icao"])) }
                m += 1.;
            }
        }
        json!({ "icao": "abcdef", "r": "XX-ABC", "timestamp": start, "trace": rows })
    }
    const T: f64 = 1_900_000_000.;
    fn leg(from: Spot, to: Spot, leaves: f64) -> Leg { Leg { tail: "XX-ABC".into(), from, to, leaves: T + leaves * 60., lands: T + (leaves + 60.) * 60. } }
    fn ends(v: &Option<Value>) -> Option<(f64, f64, usize)> { let p = points(v.as_ref()?); Some(((p[0].at - T) / 60., (p.last()?.at - T) / 60., p.len())) }

    #[test]
    fn a_flight_is_cut_out_of_the_day_of_its_plane() {
        // A to B, B to C, C to B, B to A: leaving after 30, 121, 212 and 303 minutes.
        let d = [day(T, &[A, B, C, B, A], 0..0)];
        assert_eq!(ends(&cut(&d, &leg(A, B, 30.))), Some((0., 105., 106)));
        // From the middle of the stop before, to the middle of the one after, even when it is two hours late.
        assert_eq!(ends(&cut(&d, &leg(B, C, 0.))), Some((106., 196., 91)));
        assert_eq!(ends(&cut(&d, &leg(B, A, 303.))).unwrap().0, 288.);
        // It never flew this, or not then, or it is another plane.
        assert!(cut(&d, &leg(A, C, 900.)).is_none() && cut(&d, &leg((50., 10.), (60., 10.), 30.)).is_none() && cut(&d, &leg(A, B, 900.)).is_none());
        assert!(cut(&d, &Leg { tail: "XX-ABD".into(), ..leg(A, B, 30.) }).is_none() && cut(&[], &leg(A, B, 30.)).is_none());
    }
    #[test]
    fn a_flight_over_midnight_or_with_a_silence_is_whole() {
        let whole = day(T, &[A, B], 0..0);
        let rows = whole["trace"].as_array().unwrap();
        let later: Vec<Value> = rows[50..].iter().map(|r| { let mut r = r.clone(); r[0] = json!(r[0].as_f64().unwrap() - 3000.); r }).collect();
        let two = [json!({ "r": "XX-ABC", "timestamp": T, "trace": rows[..50] }), json!({ "r": "XXABC", "timestamp": T + 3000., "trace": later })];
        assert_eq!(ends(&cut(&two, &leg(A, B, 30.))), ends(&cut(&[whole.clone()], &leg(A, B, 30.))));
        let gap = cut(&[day(T, &[A, B], 25..40)], &leg(A, B, 30.)).unwrap();
        let track = Track::open(&pack(&gap)).unwrap();
        assert_eq!((0..track.points.len() - 1).filter(|i| !track.heard(*i)).count(), 1);
    }
    #[test]
    fn everything_the_plane_said_is_told() {
        let _turn = crate::words::TURN.lock().unwrap();
        let track = Track::open(&pack(&cut(&[day(T, &[A, B], 0..0)], &leg(A, B, 30.)).unwrap())).unwrap();
        let (time, all) = track.told(60, Some("Europe/Rome"));
        assert_eq!(time.len(), "10:00:00 · 09:00:00 UTC".len());
        let get = |k: &str| all.iter().find(|a| a.0 == k).map(|a| a.1.as_str());
        assert_eq!((get("Height"), get("Speed over ground"), get("Nose points to")), (Some("36 500 ft · 11 125 m"), Some("400 kt · 741 km/h"), Some("88° E")));
        assert_eq!((get("Wind"), get("Air outside"), get("Callsign"), get("Emergency")), (Some("30 kt · 56 km/h from 270° W"), Some("−58 °C"), Some("XXX12"), None));
        assert_eq!(track.told(3, None).1[0].1, "On the ground");
        assert!(track.told(9999, None).1.is_empty() && Track::open(b"no").is_none());
    }
    #[test]
    fn a_track_grows_while_the_plane_flies() {
        let all = points(&day(T, &[A, B], 0..0));
        let mut t = Track { points: all[..60].to_vec() };
        t.grow(Track { points: all[55..70].to_vec() }); assert_eq!(t.points, all[..70]);
        t.grow(Track { points: all[80..].to_vec() }); assert_eq!(t.points.len(), 70); // a hole: not joined
    }
    /// `HEX=abcdef`: a plane that is flying now.
    #[test]
    #[ignore = "asks adsb.lol twice"]
    fn a_plane_flying_now_is_followed() {
        let h = std::env::var("HEX").unwrap();
        let (full, recent) = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(async {
            (get(&format!("{API}/1/trace/full/{h}")).await.unwrap().unwrap(), get(&format!("{API}/1/trace/recent/{h}")).await.unwrap().unwrap())
        });
        let mut t = Track::open(&full).unwrap(); let (n, last) = (t.points.len(), t.points[t.points.len() - 1].at);
        t.grow(Track::open(&recent).unwrap());
        println!("{n} points, then {}, {:.0} s newer; {:?}", t.points.len(), t.points[t.points.len() - 1].at - last, t.told(t.points.len() - 1, None).0);
        assert!(t.points.len() >= n && t.points.windows(2).all(|w| w[0].at <= w[1].at));
    }
    /// Puts the tracks of past flights into the data, from whole days taken out of adsb.lol's archive: files as `2030.03.01-abcdef.json`, by day in UTC.
    /// `TRIPVIEW_DATA=… TRACKS=folder cargo test --lib days_of_recordings -- --ignored --nocapture`. Flights that have one are left alone.
    #[test]
    #[ignore = "writes into the folder of data it is given"]
    fn days_of_recordings() {
        use {crate::data::Data, std::{collections::BTreeMap, path::PathBuf}, tripview_core::{Files, Store}};
        let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let mut s = Store::open(&folder.join("tripview.db")).unwrap(); let files = Files::open(folder.join("files")).unwrap();
        // By tail number, as the files say it themselves.
        let mut days: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
        for f in std::fs::read_dir(std::env::var("TRACKS").unwrap()).unwrap().flatten() {
            let mut head = [0; 200]; let n = std::fs::File::open(f.path()).unwrap().read(&mut head).unwrap();
            let head = String::from_utf8_lossy(&head[..n]).into_owned();
            if let Some(tail) = head.split("\"r\":\"").nth(1).and_then(|r| r.split('"').next()) { days.entry(plain(tail)).or_default().push(f.path()) }
        }
        let d = Data::from(&s, folder.clone()).unwrap();
        let flights: Vec<(String, Leg)> = d.trips.iter().flat_map(|t| &t.items).filter_map(|i| { let r = d.get(i)?; (r.kind() == "flight" && d.get(&id(i)).and_then(|a| a.get("answer")?["file"].as_str()).is_none()).then_some((i.clone(), d.way_of(r)?)) }).collect();
        let (mut asked, mut found) = (0, 0);
        for (flight, leg) in flights {
            let day = |t: f64| Timestamp::from_second(t as i64).unwrap().strftime("%Y.%m.%d").to_string();
            let near: Vec<String> = [leg.leaves - HOUR, leg.lands + 3. * HOUR].map(day).into();
            let mut of: Vec<PathBuf> = days.get(&plain(&leg.tail)).into_iter().flatten().filter(|p| { let n = p.file_name().unwrap().to_string_lossy(); near.iter().any(|d| n.starts_with(d)) }).cloned().collect();
            if of.is_empty() { continue }
            of.sort(); asked += 1;
            let whole: Vec<Value> = of.iter().filter_map(|p| unpack(&std::fs::read(p).ok()?)).collect();
            let Some(v) = cut(&whole, &leg) else { println!("not surely this flight: {} {}", leg.tail, near[0]); continue };
            let (bytes, points) = (pack(&v), points(&v)); let f = files.put(&bytes).unwrap(); found += 1;
            println!("{} {}: {} points, {} silences, {} kB, {:.0} km from the first airport, {:.0} km from the last", leg.tail, near[0], points.len(), { let t = Track { points: points.clone() }; (0..points.len() - 1).filter(|i| !t.heard(*i)).count() }, bytes.len() / 1024, km(&points[0], leg.from), km(points.last().unwrap(), leg.to));
            s.edit(|e| { e.set(&f, "name", format!("Track {} {}", leg.tail, near[0]))?; e.set(&f, "type", "application/gzip")?; e.set(&f, "bytes", bytes.len())?; e.set(&id(&flight), "answer", json!({ "asked": Timestamp::now().to_string(), "by": "adsb.lol", "file": f })) }).unwrap();
        }
        println!("{found} of {asked}");
    }
    /// On real days of real planes: each time a plane flew between two places, asking for that finds just that.
    #[test]
    #[ignore = "needs a folder of recordings"]
    fn real_recordings_are_understood() {
        let (mut flights, mut same) = (0, 0);
        for f in std::fs::read_dir(std::env::var("TRACKS").unwrap()).unwrap().flatten().step_by(6) {
            let v = unpack(&std::fs::read(f.path()).unwrap()).unwrap(); let p = points(&v);
            let Some(tail) = v["r"].as_str() else { continue };
            for (a, z) in p.windows(2).enumerate().filter(|(_, w)| w[0].ground && !w[1].ground).filter_map(|(i, _)| Some((i, i + 1 + p[i + 1..].iter().position(|x| x.ground)?))) {
                // A long silence in between is a landing nobody heard: those are two flights.
                if p[z].at - p[a].at < 1500. || p[a + 2..z].iter().any(|x| x.new_leg) { continue }
                let leg = Leg { tail: tail.into(), from: (p[a].lon, p[a].lat), to: (p[z].lon, p[z].lat), leaves: p[a].at - 600., lands: p[z].at };
                flights += 1;
                if let Some(c) = cut(std::slice::from_ref(&v), &leg) { let c = points(&c); if c.iter().any(|x| (x.at - p[a + 1].at).abs() < 0.1) && c.iter().any(|x| (x.at - p[z - 1].at).abs() < 0.1) { same += 1; continue } }
                println!("{} {:.0}..{:.0}: {:.0} min, {:.0} km", f.path().display(), p[a].at, p[z].at, (p[z].at - p[a].at) / 60., distance([leg.from.0, leg.from.1], [leg.to.0, leg.to.1]));
            }
        }
        println!("{same} of {flights}"); assert!(flights > 100 && same * 100 >= flights * 97);
    }
}
