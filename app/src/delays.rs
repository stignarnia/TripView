//! What may make a flight late, and by how much at least: never a guess of the hour, only what follows from what is known. From six hours before.
//! Where its plane is (adsb.lol), the boards and the notices of both airports (SkyLink), flights held back in the United States (FAA),
//! the forecasts for airports and the warnings of ash and cyclones of the whole world (Aviation Weather Center, public domain, no key).
//! Europe tells which flights it holds back only to airlines: there it shows on the boards, and in the notices of strikes.
use crate::{board::{self, Row, State}, data::{Data, Spot, length}, fly::along, live::{self, Key}, routes, track, weather, words::{say, t}};
use jiff::{Timestamp, civil::{Date, DateTime, Time}, tz::TimeZone};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};
use tripview_core::{Record, airports::{self, Airport, distance}};

/// Seconds before leaving that it begins.
pub const AHEAD: i64 = 6 * 3600;
/// The boards say how it goes now: they are asked for in the last two hours.
pub const NEAR: i64 = 2 * 3600;
const PRESSED: i64 = 120;
/// What was said is of no use after so many seconds.
pub const OLD: i64 = 3 * 3600;
/// Less than this many minutes is not worth a word.
pub const LEAST: i64 = 5;
/// A plane that far away will not be the one: it was changed, and nobody has said so yet.
pub const ANOTHER: i64 = 240;
/// Between the gate and the runway, in minutes.
pub const TAXI: i64 = 15;
/// No airliner flies faster over the ground, but with a strong wind behind it: that is seen then.
const KM_H: f64 = 900.;

pub fn id(flight: &str) -> String { format!("answer:delay-{}", flight.trim_start_matches("flight:")) }

#[derive(Clone, Debug, PartialEq)]
pub struct Reason { /** Which source, and for the weather at which end: for the drawings in `delay_how.rs`. */ pub part: &'static str, pub sign: &'static str, pub text: String, /// Minutes after the plan, at least.
    pub least: Option<i64> }

/// From landing to taking off again, in minutes, runway to runway: 19 of 20 planes of that type take longer. Measured on 17 602 turnarounds of 19, 25 and 26 December 2026.
fn turn(kind: &str) -> i64 {
    match kind {
        "A21N" => 59, "B38M" => 52, "A20N" => 55, "A320" => 52, "B738" => 46, "BCS3" => 61, "B39M" => 78, "E75L" | "E75S" => 56, "E295" => 53, "A359" => 91, "B789" => 87, "AT76" | "AT75" => 37, "B77L" | "B77W" => 85, "A339" => 101,
        "E195" => 44, "B78X" => 77, "A321" => 63, "E190" => 49, "A319" => 48, "B739" => 79, "A333" => 97, "A35K" => 132, "CRJ9" => 43, "E170" => 43, "B744" => 115,
        // Of others only what all of them need.
        _ => 35,
    }
}

/// Whether the FAA speaks of that airport.
pub fn american(a: &Airport) -> bool { airports::about(a.code).is_some_and(|b| b.icao.starts_with(['K', 'P']) && ["US", "PR", "GU", "VI"].contains(&a.country)) }

/// What to ask about a flight now.
pub struct Ask { pub flight: String, plane: Option<(String, Option<String>)>, notices: bool, boards: bool, held: bool, forecast: bool, warnings: bool, from: &'static Airport, to: &'static Airport, leaves: Timestamp, lands: Timestamp, now: Timestamp }
impl Ask {
    fn any(&self) -> bool { self.plane.is_some() || self.notices || self.boards || self.held || self.forecast || self.warnings }
}
fn hours(r: &Record) -> Option<(Timestamp, Timestamp)> {
    let at = |k: &str| r.moment(k).filter(|m| !m.day_only)?.instant();
    Some((at("departs")?, at("arrives")?))
}
/// Not one that is over, in the air, or cancelled.
fn to_come(d: &Data, r: &Record, now: Timestamp) -> bool {
    r.kind() == "flight" && ["departed", "took_off", "landed", "arrived"].iter().all(|k| r.moment(k).is_none()) && r.get("cancelled") != Some(&Value::Bool(true)) && d.state(&[r], now) == crate::data::State::Planned
}
/// Seconds until it leaves, as it is expected now.
pub fn left(r: &Record, now: Timestamp) -> Option<i64> { Some(["departs_expected", "departs"].iter().find_map(|k| r.moment(k).filter(|m| !m.day_only)?.instant())?.duration_since(now).as_secs()) }
/// What is due about this flight. `sky`: whether SkyLink may be asked. `weather` only while the user has it turned on.
pub fn due(d: &Data, r: &Record, sky: bool, pressed: bool, now: Timestamp) -> Option<Ask> {
    let left = left(r, now)?;
    if !to_come(d, r, now) || !(-3600..=AHEAD).contains(&left) { return None }
    let (leaves, lands) = hours(r)?;
    let (from, to) = (d.airport(r.text("from")?)?, d.airport(r.text("to")?)?);
    let said = d.get(&id(&r.id)).and_then(|a| a.get("answer"));
    let age = |what: &str| said.and_then(|s| s[what]["asked"].as_i64()).map_or(i64::MAX, |t| now.as_second() - t);
    let old = |what: &str, minutes: i64| age(what) > if pressed { PRESSED } else { minutes * 60 };
    let hex = || live::SERVICES.iter().find_map(|s| d.get(&live::answer_id(&r.id, s))?.get("answer")?["hex"].as_str().map(str::to_lowercase)).filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let sure = weather::wanted(d);
    // The notices twice: at the beginning, and once more in the last two hours.
    let notices = age("notices") == i64::MAX || pressed && age("notices") > PRESSED || left <= NEAR && age("notices") > NEAR - left.min(NEAR);
    let ask = Ask {
        flight: r.id.clone(), plane: r.text("registration").filter(|t| old("plane", 15) || said.is_some_and(|s| s["plane"]["tail"] != **t)).map(|t| (t.to_string(), hex())),
        notices: sky && notices, boards: sky && left <= NEAR && old("boards", 60), held: (american(from) || american(to)) && old("held", 20), forecast: sure && old("forecast", 60), warnings: sure && old("warnings", 60), from, to, leaves, lands, now,
    };
    ask.any().then_some(ask)
}

/// Asks all that is due, each on its own, and says how many questions SkyLink had, and which parts did not answer. What fails is left out.
pub async fn gather(a: Ask, key: Option<Key>, routes: Option<PathBuf>) -> (Vec<(&'static str, Value)>, u64, Vec<&'static str>) {
    let (now, from, to) = (a.now, a.from, a.to);
    let mut jobs: Vec<(&'static str, tokio::task::JoinHandle<Result<Value, String>>)> = vec![];
    if let Some((tail, hex)) = a.plane { jobs.push(("plane", tokio::spawn(async move { plane(&tail, hex, routes, from, a.leaves, now).await }))) }
    if a.held { jobs.push(("held", tokio::spawn(async move { Ok(json!({ "all": held(&text("https://nasstatus.faa.gov/api/airport-status-information").await?, [from.code, to.code], now) })) }))) }
    if a.forecast { jobs.push(("forecast", tokio::spawn(async move { forecast(from, to).await }))) }
    if a.warnings { jobs.push(("warnings", tokio::spawn(async move { let v = text("https://aviationweather.gov/api/data/isigmet?format=json").await?; Ok(json!({ "all": warnings(&serde_json::from_str(&v).unwrap_or_default(), (from.lon, from.lat), (to.lon, to.lat), a.leaves, a.lands) })) }))) }
    let (mut out, mut asked, mut lost) = (vec![], 0, vec![]);
    if let Some(key) = key {
        let mut questions = vec![];
        for (at, p) in [("from", from), ("to", to)] {
            if a.notices && let Some(b) = airports::about(p.code) { questions.push(("notices", at, p, format!("notams/{}?include_future=true", b.icao))) }
            if a.boards { questions.push(("boards", at, p, board::question(if at == "from" { "departures" } else { "arrivals" }, p.code, now.as_second() - NEAR))) }
        }
        let mut found: [Option<serde_json::Map<String, Value>>; 2] = [None, None];
        for (what, at, p, path) in questions {
            asked += 1;
            match live::sky(&key, &path).await {
                Ok(v) => {
                    let v = v.unwrap_or_default();
                    let said = if what == "notices" { json!(notices(&v, p, if at == "from" { a.leaves } else { a.lands })) } else { board::rows_of(&v, p.code, now).and_then(|(rows, there)| queue(&rows, there)).unwrap_or_default() };
                    found[(what == "boards") as usize].get_or_insert_default().insert(at.into(), said);
                }
                Err(e) => { lost.push(what); log::warn!("what may delay a flight, {what}: {e:?}"); if !matches!(e, live::Trouble::Other(_)) { break } }
            }
        }
        for (what, f) in ["notices", "boards"].into_iter().zip(found) { if let Some(f) = f { out.push((what, Value::Object(f))) } }
    }
    for (what, job) in jobs { match job.await.unwrap_or_else(|e| Err(e.to_string())) { Ok(v) => out.push((what, v)), Err(e) => { lost.push(what); log::warn!("what may delay a flight, {what}: {e}") } } }
    for (_, v) in &mut out { v["asked"] = now.as_second().into() }
    (out, asked, lost)
}
/// Who tells that part.
pub fn who(part: &str) -> &'static str { match part { "plane" => "adsb.lol", "held" => "FAA", "forecast" | "warnings" => "Aviation Weather Center", _ => "SkyLink" } }
/// The weather service answers at once or, now and then, hangs: better asked again soon than waited for.
async fn text(url: &str) -> Result<String, String> {
    let mut lost = String::new();
    for wait in [6, 8, 12] { match text_once(url, wait).await { Ok(t) => return Ok(t), Err((e, true)) => lost = e, Err((e, false)) => return Err(e) } }
    Err(lost)
}
/// And whether it is worth another try: not where it refuses.
async fn text_once(url: &str, seconds: u64) -> Result<String, (String, bool)> {
    let lost = |e: reqwest::Error| (e.without_url().to_string(), true);
    let r = reqwest::Client::builder().timeout(Duration::from_secs(seconds)).user_agent("TripView").build().map_err(lost)?.get(url).send().await.map_err(lost)?;
    match r.status().as_u16() { 200 => r.text().await.map_err(lost), 204 => Ok(String::new()), s => Err((format!("the service said {s}"), s >= 500)) }
}

/// When the plane can be ready at the gate it leaves from, at the earliest.
async fn plane(tail: &str, hex: Option<String>, lists: Option<PathBuf>, home: &'static Airport, leaves: Timestamp, now: Timestamp) -> Result<Value, String> {
    let none = json!({ "tail": tail });
    let Some(f) = track::now_on(tail, hex).await? else { return Ok(none) };
    // It is this very flight.
    if f.from.code == home.code && f.up > leaves.as_second() as f64 - 1800. { return Ok(none) }
    let (Some(last), Some(air)) = (f.track.points.last(), f.track.points.iter().rfind(|p| !p.ground)) else { return Ok(none) };
    let down = last.ground.then_some(air.at);
    let mut goal = f.to;
    if let (None, None, Some(l), Some(c)) = (goal, down, &lists, &f.callsign) { goal = routes::goal(l, c, f.from, (last.lon, last.lat)).await.unwrap_or(None) }
    let speed = last.knots.unwrap_or(0.) * 1.852;
    let way = way(home, f.from.code, goal, down, (last.lon, last.lat), last.at, speed, turn(&f.kind), now.as_second() as f64);
    Ok(json!({ "tail": tail, "ready": ready(&way) as i64, "from": f.from.code, "goal": goal.map(|g| g.code), "down": down.is_some(), "way": way.iter().map(|s| json!([s.0, s.1, s.2, s.3 as i64, s.4 as i64])).collect::<Vec<_>>() }))
}
/// What the plane still has to do, one after the other: "fly" from one airport to another, "turn" around at one, and the last of that, "taxi", which is after it left the gate. From when until when.
type Step = (&'static str, &'static str, &'static str, f64, f64);
/// By the straight way and without a pause: it cannot be sooner. Where it goes may be unknown, then as if it came at once.
#[allow(clippy::too_many_arguments)]
fn way(home: &Airport, from: &'static str, goal: Option<&Airport>, down: Option<f64>, at: Spot, heard: f64, km_h: f64, turn: i64, now: f64) -> Vec<Step> {
    let spot = |a: &Airport| [a.lon, a.lat];
    let (turn, taxi) = (turn as f64 * 60., TAXI as f64 * 60.);
    let (goal, here) = (goal.unwrap_or(home), [at.0, at.1]);
    let mut landed = down.unwrap_or_else(|| heard + distance(here, spot(goal)) / km_h.max(KM_H) * 3600.);
    let mut out = if down.is_none() { vec![("fly", from, goal.code, heard, landed)] } else { vec![] };
    if goal.code != home.code {
        // Elsewhere: it has to turn around there first, and has not left yet.
        let leaves = (landed + turn).max(now);
        out.push(("turn", goal.code, "", landed, leaves));
        landed = leaves + distance(spot(goal), spot(home)) / KM_H * 3600.;
        out.push(("fly", goal.code, home.code, leaves, landed));
    }
    out.extend([("turn", home.code, "", landed, landed + turn), ("taxi", home.code, "", landed + turn - taxi, landed + turn)]);
    out
}
/// When it can leave the gate.
fn ready(way: &[Step]) -> f64 { way.last().map_or(0., |s| s.3) }

/// How late things run there now: 9 of 10 at least so much, and on average. None: too few to say.
fn queue(rows: &[Row], there: DateTime) -> Option<Value> {
    let since = |a: DateTime, b: DateTime| a.duration_until(b).as_secs() / 60;
    let mut late: Vec<i64> = rows.iter().filter(|r| (0..=NEAR / 60).contains(&since(r.plan, there))).filter_map(|r| match r.state {
        State::Gone | State::Landed => r.late(),
        // Still expected at an hour that is past: at least now.
        State::Expected => Some(since(r.plan, r.at?.max(there))),
        _ => None,
    }).map(|m| m.max(0)).collect();
    if late.len() < 10 { return None }
    late.sort();
    // Each tenth of them, from the least late on: how the queue is spread.
    let tenths: Vec<i64> = (0..10).map(|n| late[n * late.len() / 10]).collect();
    Some(json!({ "tenths": tenths, "flights": late.len(), "least": late[late.len() / 10], "average": late.iter().map(|m| m.min(&240)).sum::<i64>() / late.len() as i64 }))
}

fn utc(t: &str) -> Option<Timestamp> { TimeZone::UTC.to_timestamp(DateTime::strptime("%Y%m%d%H%M", t.get(..12)?).ok()?).ok() }
/// The notices that may hold a flight up: the airport or a runway closed, a strike, and what `notices.rs` finds. Most are about cranes, lamps and taxiways.
fn notices(said: &Value, here: &Airport, when: Timestamp) -> Vec<Value> {
    let icao = airports::about(here.code).map_or("", |a| a.icao);
    let mut out = vec![];
    for n in said["notams"].as_array().into_iter().flatten() {
        let word = |k: &str| n[k].as_str().unwrap_or_default();
        let body = word("body").to_uppercase().split_whitespace().collect::<Vec<_>>().join(" ");
        let (Some(from), end) = (utc(word("effective")), word("expiration")) else { continue };
        let until = utc(end).unwrap_or(Timestamp::MAX);
        let near = |a: Timestamp, z: Timestamp| a.as_second() - 12 * 3600 < when.as_second() && when.as_second() < z.as_second().saturating_add(12 * 3600);
        if !near(from, until) { continue }
        let strike = (body.contains("INDUSTRIAL ACTION") || body.contains("STRIKE")) && !["BIRD", "WILDLIFE", "LIGHTNING", "ANIMAL", "NO STRIKE"].iter().any(|w| body.contains(w));
        let own = word("location") == icao && word("scope") != "FIR";
        let kind = if strike { ("strike", String::new()) } else if own && closed(&body, &["AD", "AD AP", "AERODROME", "AIRPORT"]) { ("closed", String::new()) } else if let Some(r) = runway(&body).filter(|_| own) { ("runway", r) } else if let Some(k) = crate::notices::other(n, &body, here, icao) { k } else { continue };
        let times = match n["schedule"].as_str().filter(|s| !s.trim().is_empty()) { None => Some(vec![(from, until)]), Some(s) => times(s, from, until, when) };
        let estimated = end.ends_with("EST") || end == "PERM";
        match times {
            Some(all) => for (a, z) in all.into_iter().filter(|t| near(t.0, t.1)) { out.push(json!({ "kind": kind.0, "name": kind.1, "from": a.as_second(), "until": z.as_second().min(32_503_680_000), "sure": !estimated || z < until })) },
            // Hours that cannot be read: it is said, without a minute.
            None => if kind.0 != "runway" { out.push(json!({ "kind": kind.0, "name": kind.1, "at_times": true })) },
        }
    }
    out.dedup();
    out
}
/// "AD CLSD", but not only to some.
fn closed(body: &str, what: &[&str]) -> bool {
    let Some(rest) = what.iter().flat_map(|w| [format!("{w} CLSD"), format!("{w} CLOSED")]).find_map(|w| { let i = body.find(&w)?; (!body[..i].ends_with(|c: char| c.is_alphanumeric())).then(|| &body[i + w.len()..]) }) else { return false };
    let rest = rest.trim_start();
    if ["TO ", "FOR "].iter().any(|w| rest.starts_with(w)) && !["TO ALL", "FOR ALL"].iter().any(|w| rest.starts_with(w)) { return false }
    !["SKED", "SCHEDULED", "TRANSIENT", "PPR", "PRIOR PERM", "VFR", "HEL", "WINGSPAN", "WING SPAN", "TRAINING", "GENERAL AVIATION", "GA "].iter().any(|w| rest.contains(w))
}
/// "09L/27R" of "RWY 09L/27R CLSD".
fn runway(body: &str) -> Option<String> {
    let name = body.split("RWY ").nth(1)?.split(' ').next()?.trim_end_matches([',', '.', ':']);
    (name.starts_with(|c: char| c.is_ascii_digit()) && name.contains('/') && closed(body, &[&format!("RWY {name}")])).then(|| name.to_string())
}
/// The hours of a notice that is not valid all the time, in the days around that moment: "MON-FRI 0600-1800", "NOV 12-15 1500-2200", "DAILY 2200-0400". None: not understood.
fn times(schedule: &str, from: Timestamp, until: Timestamp, when: Timestamp) -> Option<Vec<(Timestamp, Timestamp)>> {
    const WEEK: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
    const YEAR: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
    let mid = TimeZone::UTC.to_datetime(when).date();
    let days: Vec<Date> = (-1..=1).filter_map(|n| mid.checked_add(jiff::Span::new().days(n)).ok()).collect();
    let clock = |t: &str| -> Option<Time> { if t.len() != 4 { return None } if t == "2400" { return Some(Time::midnight()) } Time::new(t[..2].parse().ok()?, t[2..].parse().ok()?, 0, 0).ok() };
    let (mut month, mut chosen, mut used) = (TimeZone::UTC.to_datetime(from).month(), None::<Vec<Date>>, false);
    let mut out = vec![];
    for w in schedule.to_uppercase().replace([',', ';'], " ").split_whitespace() {
        if !w.is_ascii() { return None }
        if let Some((a, z)) = w.split_once('-').filter(|(a, z)| a.len() == 4 && z.len() == 4) {
            let (a, z) = (clock(a)?, clock(z)?);
            for day in chosen.as_ref().unwrap_or(&days) {
                let end = if z <= a { day.tomorrow().ok()? } else { *day };
                let (a, z) = (TimeZone::UTC.to_timestamp(day.to_datetime(a)).ok()?, TimeZone::UTC.to_timestamp(end.to_datetime(z)).ok()?);
                if a < until && z > from { out.push((a.max(from), z.min(until))) }
            }
            used = true; continue
        }
        // Another day after some hours begins a new list.
        if std::mem::take(&mut used) { chosen = None }
        if matches!(w, "DAILY" | "DLY") { continue }
        if let Some(m) = YEAR.iter().position(|m| *m == w) { month = m as i8 + 1; chosen.get_or_insert_default(); continue }
        let (a, z) = w.split_once('-').unwrap_or((w, w));
        let list = chosen.get_or_insert_default();
        if let (Some(a), Some(z)) = (WEEK.iter().position(|x| *x == a), WEEK.iter().position(|x| *x == z)) {
            list.extend(days.iter().filter(|d| { let n = d.weekday().to_monday_zero_offset() as usize; if a <= z { (a..=z).contains(&n) } else { n >= a || n <= z } }))
        } else {
            let (a, z): (i8, i8) = (a.parse().ok()?, z.parse().ok()?);
            if !(1..=31).contains(&a) || !(a..=31).contains(&z) { return None }
            list.extend(days.iter().filter(|d| d.month() == month && (a..=z).contains(&d.day())))
        }
    }
    used.then_some(out)
}

fn between<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> { xml.split(&format!("<{tag}>")).skip(1).filter_map(|r| r.split(&format!("</{tag}>")).next()).collect() }
/// "2 hours and 31 minutes".
fn long(t: &str) -> Option<i64> {
    let (mut all, mut n) = (0, None);
    for w in t.split_whitespace() { if let Ok(x) = w.parse::<i64>() { n = Some(x) } else if w.starts_with("hour") { all += n.take()? * 60 } else if w.starts_with("min") { all += n.take()? } }
    (all > 0).then_some(all)
}
/// "8:30 pm EST", the next time the clock says so.
fn next(t: &str, now: Timestamp) -> Option<Timestamp> {
    let [clock, half, zone] = t.split_whitespace().collect::<Vec<_>>()[..] else { return None };
    let (h, m) = clock.split_once(':')?;
    let h = h.parse::<i8>().ok()? % 12 + if half.eq_ignore_ascii_case("pm") { 12 } else { 0 };
    let off = match zone.to_uppercase().as_str() { "EDT" => -4, "EST" | "CDT" => -5, "CST" | "MDT" => -6, "MST" | "PDT" => -7, "PST" | "AKDT" => -8, "AKST" => -9, "HST" => -10, "UTC" | "GMT" => 0, _ => return None };
    let tz = TimeZone::fixed(jiff::tz::Offset::constant(off));
    let at = tz.to_timestamp(tz.to_datetime(now).date().to_datetime(Time::new(h, m.parse().ok()?, 0, 0).ok()?)).ok()?;
    Some(if at < now { at.checked_add(jiff::SignedDuration::from_hours(24)).ok()? } else { at })
}
/// What the FAA holds back at these airports now.
fn held(xml: &str, at: [&str; 2], now: Timestamp) -> Vec<Value> {
    let mut out = vec![];
    for (tag, kind) in [("Ground_Delay", "slow"), ("Program", "stop"), ("Delay", "delay")] {
        for b in between(xml, tag) {
            let word = |t: &str| between(b, t).first().map(|w| w.trim().to_string());
            let Some(code) = word("ARPT").filter(|c| at.contains(&c.as_str())) else { continue };
            let leaving = b.contains("Type=\"Departure\"");
            let kind = if kind == "delay" { if leaving { "leaving" } else { "landing" } } else { kind };
            out.push(json!({ "kind": kind, "at": code, "least": word("Min").and_then(|t| long(&t)), "average": word("Avg").and_then(|t| long(&t)), "until": word("End_Time").and_then(|t| next(&t, now)).map(|t| t.as_second()) }));
        }
    }
    out
}

/// What the forecasts for both airports say that holds flights up, by the hour.
async fn forecast(from: &Airport, to: &Airport) -> Result<Value, String> {
    let codes: Vec<_> = [from, to].iter().filter_map(|a| Some((a.code, airports::about(a.code)?.icao))).collect();
    let said = text(&format!("https://aviationweather.gov/api/data/taf?ids={}&format=json", codes.iter().map(|c| c.1).collect::<Vec<_>>().join(","))).await?;
    let all: Value = serde_json::from_str(&said).unwrap_or_default();
    Ok(json!({ "all": all.as_array().into_iter().flatten().filter_map(|f| Some((codes.iter().find(|c| f["icaoId"] == c.1)?.0.to_string(), json!(rough(f))))).collect::<serde_json::Map<_, _>>() }))
}
fn rough(f: &Value) -> Vec<Value> {
    f["fcsts"].as_array().into_iter().flatten().filter_map(|p| {
        // Three in ten is not worth a word.
        if p["probability"].as_f64().is_some_and(|x| x < 40.) { return None }
        let miles = p["visib"].as_f64().or_else(|| { let v = p["visib"].as_str()?; match v.split_once('/') { Some((a, b)) => Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?), None => v.trim_end_matches('+').parse().ok() } });
        let sky = p["wxString"].as_str().unwrap_or_default();
        let low = p["clouds"].as_array().into_iter().flatten().filter(|c| matches!(c["cover"].as_str(), Some("BKN" | "OVC" | "OVX"))).filter_map(|c| c["base"].as_f64()).any(|b| b <= 200.);
        let blows = p["wgst"].as_f64().is_some_and(|g| g >= 40.) || p["wspd"].as_f64().is_some_and(|g| g >= 34.);
        let words: Vec<&str> = [("thunder", sky.contains("TS")), ("ice", sky.contains("FZRA") || sky.contains("FZDZ")), ("snow", sky.contains("SN")), ("fog", miles.is_some_and(|m| m <= 0.5) && !sky.contains("SN")), ("low", low), ("wind", blows)].into_iter().filter(|w| w.1).map(|w| w.0).collect();
        (!words.is_empty()).then(|| json!({ "from": p["timeFrom"], "until": p["timeTo"], "maybe": p["fcstChange"] == "TEMPO" || !p["probability"].is_null(), "words": words }))
    }).collect()
}

/// Ash and cyclones on the way, of all warnings in the world.
fn warnings(all: &Value, a: Spot, z: Spot, leaves: Timestamp, lands: Timestamp) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    for w in all.as_array().into_iter().flatten().filter(|w| w["hazard"] == "VA" || w["hazard"] == "TC") {
        let (Some(from), Some(until)) = (w["validTimeFrom"].as_i64(), w["validTimeTo"].as_i64()) else { continue };
        if until < leaves.as_second() || from > lands.as_second() { continue }
        let area: Vec<Spot> = w["coords"].as_array().into_iter().flatten().filter_map(|c| Some((c["lon"].as_f64()?, c["lat"].as_f64()?))).collect();
        if !(0..=60).any(|n| inside(&area, along(a, z, n as f64 / 60.))) { continue }
        let one = json!({ "kind": w["hazard"], "name": w["qualifier"].as_str().unwrap_or_default() });
        if !out.contains(&one) { out.push(one) }
    }
    out
}
pub fn inside(area: &[Spot], p: Spot) -> bool {
    let mut is = false;
    for (n, a) in area.iter().enumerate() {
        let b = area[(n + 1) % area.len()];
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 { is = !is }
    }
    is
}

/// What the forecast for an airport says of that moment, and whether only at times.
fn words_at(said: &Value, code: &str, at: i64) -> Vec<(String, bool)> {
    let mut words: Vec<(String, bool)> = vec![];
    for p in said["forecast"]["all"][code].as_array().into_iter().flatten().filter(|p| p["from"].as_i64().is_some_and(|a| a <= at) && p["until"].as_i64().is_some_and(|z| z > at)) {
        for w in p["words"].as_array().into_iter().flatten().filter_map(Value::as_str) { let maybe = p["maybe"] == true; match words.iter_mut().find(|x| x.0 == w) { Some(x) => x.1 &= maybe, None => words.push((w.to_string(), maybe)) } }
    }
    words
}
/// Whether a notice of that kind matters: a landing system only where one lands without seeing, de-icing only where one leaves in snow or ice.
pub fn counts(said: &Value, kind: &str, leaving: bool, code: &str, at: i64) -> bool {
    let sky = |of: &[&str]| words_at(said, code, at).iter().any(|w| of.contains(&w.0.as_str()));
    match kind { "ils" => !leaving && sky(&["fog", "low", "snow"]), "deice" => leaving && sky(&["snow", "ice"]), _ => true }
}
/// The kinds of `notices.rs`: their sign, and what they are called in the drawing.
pub const OTHERS: [(&str, &str, &str); 6] = [("fuel", "drop", "Fuel"), ("deice", "snow", "De-icing"), ("ils", "landing", "ILS"), ("atc", "person", "Air traffic control"), ("airspace", "cloud", "Airspace"), ("shorter", "takeoff", "Shorter runway")];

/// Why a flight to come may be late, as far as it is known now, the longest first.
pub fn reasons(d: &Data, r: &Record, now: Timestamp) -> Vec<Reason> {
    let mut out = vec![];
    if !to_come(d, r, now) { return out }
    let said = d.get(&id(&r.id)).and_then(|a| a.get("answer")).cloned().unwrap_or_default();
    let fresh = |what: &str| Some(&said[what]).filter(|v| v["asked"].as_i64().is_some_and(|t| now.as_second() - t < OLD));
    // A plane may be where nobody of the data ever was.
    let name = |code: &str| {
        let place = format!("place:{code}");
        if d.get(&place).is_some() { return d.town(&place) }
        let Some(a) = airports::airport(code) else { return code.to_string() };
        match airports::which(code) { Some(w) if !a.city.contains(w) => format!("{} {w}", a.city), _ => a.city.to_string() }
    };
    let ends = [r.text("from").and_then(|p| d.airport(p)), r.text("to").and_then(|p| d.airport(p))];
    let mut told = [false; 2];
    if let (Some((leaves, lands)), [Some(from), Some(to)]) = (hours(r), ends) {
        let after = |t: i64, plan: Timestamp| Some((t - plan.as_second()).div_euclid(60)).filter(|m| *m >= LEAST);
        if let Some(p) = fresh("plane").filter(|p| p["tail"].as_str() == r.text("registration")) && let Some(m) = p["ready"].as_i64().and_then(|t| after(t, leaves)).filter(|m| *m <= ANOTHER) {
            let (a, b) = (p["from"].as_str().unwrap_or_default(), p["goal"].as_str());
            let text = match (p["down"] == true, b) {
                (true, Some(b)) if b == from.code => say("Your plane has only just landed, and needs time before it can leave again", &[]),
                (true, Some(b)) => say("Your plane is still in {}", &[&name(b)]),
                (_, Some(b)) if b != from.code => say("Your plane is still on its way from {} to {}, and comes here only after that", &[&name(a), &name(b)]),
                _ => say("Your plane is still on its way from {}", &[&name(a)]),
            };
            out.push(Reason { part: "plane", sign: "flight", text, least: Some(m) })
        }
        if let Some(n) = fresh("notices") {
            for (end, port, plan) in [("from", from, leaves), ("to", to, lands)] {
                let all: Vec<&Value> = n[end].as_array().into_iter().flatten().collect();
                let at = plan.as_second();
                let now_on = |k: &str| all.iter().copied().filter(|x| x["kind"] == k && x["from"].as_i64().is_some_and(|a| a <= at) && x["until"].as_i64().is_some_and(|z| z > at)).collect::<Vec<_>>();
                let till = |all: &[&Value], last: bool| { let mut z: Vec<i64> = all.iter().filter_map(|x| if x["sure"] == true { x["until"].as_i64() } else { Some(i64::MAX) }).collect(); z.sort(); (if last { z.last() } else { z.first() }).copied().filter(|t| *t < i64::MAX).and_then(|t| after(t, plan)) };
                let shut = now_on("closed");
                if !shut.is_empty() { out.push(Reason { part: "notices", sign: "warning", text: say("{} is closed at that hour", &[&name(port.code)]), least: till(&shut, true) }) }
                else if all.iter().any(|x| x["kind"] == "closed" && x["at_times"] == true) { out.push(Reason { part: "notices", sign: "warning", text: say("{} is closed at certain hours", &[&name(port.code)]), least: None }) }
                let off = now_on("runway");
                let long: Vec<&str> = airports::about(port.code).map(|a| a.runways.iter().filter(|w| w.metres >= 1500).map(|w| w.name).collect()).unwrap_or_default();
                let off: Vec<&Value> = off.into_iter().filter(|x| long.iter().any(|w| x["name"] == *w)).collect();
                if shut.is_empty() && !off.is_empty() {
                    let mut names: Vec<&str> = off.iter().filter_map(|x| x["name"].as_str()).collect(); names.sort(); names.dedup();
                    // With no runway left nobody leaves, until the first is open again.
                    if names.len() == long.len() { out.push(Reason { part: "notices", sign: "warning", text: say("Every runway of {} is closed at that hour", &[&name(port.code)]), least: till(&off, false) }) }
                    else { out.push(Reason { part: "notices", sign: "warning", text: say("A runway of {} is closed at that hour: {}", &[&name(port.code), &names.join(", ")]), least: None }) }
                }
                if !now_on("strike").is_empty() || all.iter().any(|x| x["kind"] == "strike" && x["at_times"] == true) { out.push(Reason { part: "notices", sign: "person", text: say("A strike is announced for {} or the sky around it", &[&name(port.code)]), least: None }) }
                for (kind, sign, _) in OTHERS {
                    let mine: Vec<&Value> = now_on(kind).into_iter().chain(all.iter().copied().filter(|x| x["kind"] == kind && x["at_times"] == true)).collect();
                    if mine.is_empty() || !counts(&said, kind, end == "from", port.code, at) { continue }
                    let mut names: Vec<&str> = mine.iter().filter_map(|x| x["name"].as_str()).filter(|n| !n.is_empty()).collect(); names.sort(); names.dedup();
                    let (town, names) = (name(port.code), names.join(", "));
                    let text = match kind {
                        "fuel" => say("Fuel is short or missing in {}", &[&town]),
                        "deice" => say("De-icing is limited or missing in {}, with snow or ice at that hour", &[&town]),
                        "ils" => say("A landing system of {} is out of use or limited, with little to be seen at that hour: {}", &[&town, if names.is_empty() { "ILS" } else { &names }]),
                        "atc" => say("Air traffic control of {} is limited at that hour", &[&town]),
                        "airspace" => say("The sky over {} is closed at that hour", &[&town]),
                        _ => say("A runway of {} is shorter at that hour: {}", &[&town, &names]),
                    };
                    out.push(Reason { part: "notices", sign, text, least: None })
                }
            }
        }
        if let Some(b) = fresh("boards") {
            let of = |end: &str| Some((b[end]["least"].as_i64()?, b[end]["average"].as_i64()?));
            if let Some((least, average)) = of("from") {
                if least >= LEAST { out.push(Reason { part: "boards", sign: "clock", text: say("Queues in {}: 9 flights of 10 leave at least so late now", &[&name(from.code)]), least: Some(least) }) }
                else if average >= 30 { out.push(Reason { part: "boards", sign: "clock", text: say("Queues in {}: flights leave {} late now, on average", &[&name(from.code), &length(average as u64)]), least: None }) }
            }
            if let Some((_, average)) = of("to").filter(|q| q.1 >= 30) { out.push(Reason { part: "boards", sign: "clock", text: say("Queues in {}: flights land {} late now, on average", &[&name(to.code), &length(average as u64)]), least: None }) }
        }
        for h in fresh("held").and_then(|h| h["all"].as_array()).into_iter().flatten() {
            let (at, goes) = (h["at"].as_str().unwrap_or_default(), h["at"] == to.code);
            let average = h["average"].as_i64().map(|m| length(m as u64));
            let (text, least) = match (h["kind"].as_str().unwrap_or_default(), goes) {
                ("stop", true) => (say("Air traffic control lets no flight leave for {} now", &[&name(at)]), h["until"].as_i64().and_then(|t| after(t, leaves))),
                ("slow", true) => (match average { Some(m) => say("Air traffic control holds back flights to {}, by {} on average", &[&name(at), &m]), None => say("Air traffic control holds back flights to {}", &[&name(at)]) }, None),
                ("leaving", false) => (say("Air traffic control holds back flights that leave {}", &[&name(at)]), h["least"].as_i64().filter(|m| *m >= LEAST)),
                ("landing", true) => (say("Air traffic control holds back flights to {}", &[&name(at)]), None),
                _ => continue,
            };
            out.push(Reason { part: "held", sign: "warning", text, least })
        }
        if weather::wanted(d) {
            for (n, (port, plan)) in [(from, leaves), (to, lands)].into_iter().enumerate() {
                if fresh("forecast").is_none_or(|f| !f["all"][port.code].is_array()) { continue }
                // The forecast for the airport itself comes before the other one.
                told[n] = true;
                let words = words_at(&said, port.code, plan.as_second());
                for (w, maybe) in words {
                    let (what, sign) = match w.as_str() { "thunder" => (t("Thunderstorm"), "bolt"), "ice" => (t("Freezing rain"), "snow"), "snow" => (t("Snow"), "snow"), "fog" => (t("Fog"), "cloud"), "low" => (t("Very low clouds"), "cloud"), _ => (t("Strong wind"), "wind") };
                    let text = match (n, maybe) { (0, false) => say("{} where you leave from, at that hour", &[what]), (0, true) => say("{} at times where you leave from, at that hour", &[what]), (_, false) => say("{} where you land, at that hour", &[what]), _ => say("{} at times where you land, at that hour", &[what]) };
                    out.push(Reason { part: ["here", "there"][n], sign, text, least: None })
                }
            }
            for w in fresh("warnings").and_then(|w| w["all"].as_array()).into_iter().flatten() {
                let named = w["name"].as_str().unwrap_or_default();
                out.push(Reason { part: "way", sign: "warning", text: if w["kind"] == "VA" { say("Volcanic ash on the way: {}", &[named]) } else { say("A tropical cyclone on the way: {}", &[named]) }, least: None })
            }
        }
    }
    for (end, sign, text, word) in weather::hindrances(d, r, now).into_iter().filter(|h| h.0.is_none_or(|n| !told[n])) { out.push(Reason { part: end.map_or("own", |n| ["here", "there"][n]), sign, text: say(text, &[&word]), least: None }) }
    out.sort_by_key(|r| std::cmp::Reverse(r.least));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    fn ts(t: &str) -> Timestamp { t.parse().unwrap() }
    fn port(c: &str) -> &'static Airport { airports::airport(c).unwrap() }
    #[test]
    fn one_that_hangs_is_asked_again() {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}/", server.local_addr().unwrap());
        // The first is never answered, the second at once.
        std::thread::spawn(move || { let first = server.accept().unwrap(); let (mut s, _) = server.accept().unwrap(); let _ = s.read(&mut [0; 2048]); s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap(); drop(first) });
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        assert_eq!(rt.block_on(super::text(&at)), Ok("ok".into()));
    }
    #[test]
    fn a_plane_is_ready_no_sooner_than_it_can_be() {
        let (lin, fco, pmo) = (port("LIN"), port("FCO"), port("PMO"));
        let spot = |a: &Airport| (a.lon, a.lat);
        let r = |goal, down, at: &Airport, now: f64| ready(&way(lin, "XXX", goal, down, spot(at), 1000., 700., 52, now)) as i64;
        // Landed here a while ago: 52 minutes, less the way to the runway.
        assert_eq!(r(Some(lin), Some(1000.), lin, 5000.), 1000 + 37 * 60);
        // Over Rome, coming here: some 470 km, half an hour. As much when it is not known where it goes.
        let straight = r(Some(lin), None, fco, 1000.);
        assert!((28 * 60..36 * 60).contains(&(straight - 1000 - 37 * 60)), "{straight}"); assert_eq!(r(None, None, fco, 1000.), straight);
        // Going to Palermo first, it turns around there too. One that stands elsewhere has not left before now.
        assert!(r(Some(pmo), None, fco, 1000.) > straight + 52 * 60 + 1800);
        assert_eq!(r(Some(fco), Some(1000.), fco, 9000.) - r(Some(fco), Some(1000.), fco, 8000.), 1000);
    }
    /// `TRIP_NOTAMS=folder`: what is kept of real answers, `<ICAO>.json` each.
    #[test] #[ignore]
    fn what_real_notices_say() {
        let mut all = 0;
        for f in std::fs::read_dir(std::env::var("TRIP_NOTAMS").unwrap()).unwrap().flatten() {
            let icao = f.path().file_stem().unwrap().to_string_lossy().to_string();
            let Some(here) = airports::all().find(|a| airports::about(a.code).is_some_and(|b| b.icao == icao)) else { println!("{icao}?"); continue };
            let v: Value = serde_json::from_slice(&std::fs::read(f.path()).unwrap()).unwrap();
            for n in v["notams"].as_array().into_iter().flatten() {
                all += 1;
                // Each on a day on which it is valid.
                let Some(when) = n["effective"].as_str().and_then(utc) else { continue };
                for k in notices(&json!({ "notams": [n] }), here, when).iter().take(1) { println!("{icao} {} {} | {} | {}", k["kind"], k["name"], n["q_code"], n["body"].as_str().unwrap().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(170).collect::<String>()) }
            }
        }
        println!("of {all}");
    }
    #[test]
    fn of_all_notices_only_those_that_hold_flights_up_are_kept() {
        let (lhr, when) = (port("LHR"), ts("2030-03-06T10:00:00Z"));
        let n = |body: &str, from: &str, until: &str, hours: Option<&str>| json!({ "body": body, "location": "EGLL", "scope": "AERODROME", "effective": from, "expiration": until, "schedule": hours });
        let read = |n: Value| notices(&json!({ "notams": [n] }), lhr, when);
        let day = |b: &str| read(n(b, "203003060800", "203003061200", None));
        assert_eq!(day("AD CLSD DUE TO SNOW"), [json!({ "kind": "closed", "name": "", "from": ts("2030-03-06T08:00:00Z").as_second(), "until": ts("2030-03-06T12:00:00Z").as_second(), "sure": true })]);
        assert_eq!((day("RWY 09L/27R CLSD DUE WIP")[0]["name"].clone(), day("INDUSTRIAL ACTION BY ATC STAFF")[0]["kind"].clone()), (json!("09L/27R"), json!("strike")));
        for no in ["AD AP CLSD TO NON SKED TRANSIENT GA ACFT EXC 24HR PPR", "TWY A CLSD", "RWY 09L/27R CLSD TO ACFT WINGSPAN MORE THAN 65M", "BIRD STRIKE HAZARD", "HELIPAD CLSD", "RWY 27R MANDATORY SIGN REMOVED", "CRANE WILL ONLY OPR WHEN RWY 09R/27L IS CLSD"] { assert!(day(no).is_empty(), "{no}") }
        assert_eq!(read(n("AD CLSD", "203003060800", "203003061200EST", None))[0]["sure"], false);
        assert!(read(n("AD CLSD", "203001010000", "203002010000", None)).is_empty());
        // By night, on some days, and in hours that cannot be read.
        let at = |h: &str| read(n("AD CLSD", "203003010000", "203003312359", Some(h))).iter().map(|x| (x["from"].as_i64().unwrap() - ts("2030-03-06T00:00:00Z").as_second()) / 3600).collect::<Vec<_>>();
        assert_eq!((at("DAILY 2200-0400"), at("MON-FRI 0600-1800"), at("SAT SUN 0600-1800"), at("MAR 05-06 0900-1100, MAR 20 0100-0200")), (vec![-2], vec![6], vec![], vec![9]));
        assert_eq!(read(n("AD CLSD", "203003010000", "203003312359", Some("SR-SS")))[0]["at_times"], true);
    }
    #[test]
    fn what_the_faa_holds_back_is_read() {
        let xml = "<Ground_Delay_List><Ground_Delay><ARPT>SFO</ARPT><Reason>low ceilings</Reason><Avg>48 minutes</Avg><Max>2 hours and 31 minutes</Max></Ground_Delay></Ground_Delay_List><Ground_Stop_List><Program><ARPT>JFK</ARPT><Reason>thunderstorms</Reason><End_Time>8:30 pm EST</End_Time></Program></Ground_Stop_List><Arrival_Departure_Delay_List><Delay><ARPT>BOS</ARPT><Reason>wind</Reason><Arrival_Departure Type=\"Departure\"><Min>16 minutes</Min><Max>30 minutes</Max></Arrival_Departure></Delay></Arrival_Departure_Delay_List>";
        let now = ts("2030-03-06T23:00:00Z");
        assert_eq!(held(xml, ["SFO", "BOS"], now), [json!({ "kind": "slow", "at": "SFO", "least": null, "average": 48, "until": null }), json!({ "kind": "leaving", "at": "BOS", "least": 16, "average": null, "until": null })]);
        assert_eq!(held(xml, ["JFK", "LIN"], now)[0]["until"], ts("2030-03-07T01:30:00Z").as_second());
        assert_eq!((long("1 hour and 25 minutes"), long("soon")), (Some(85), None));
    }
    #[test]
    fn forecasts_and_warnings_count_only_where_they_are_bad() {
        let p = |x: Value| rough(&json!({ "fcsts": [x] })).first().map(|r| r["words"].clone());
        assert_eq!(p(json!({ "visib": "6+", "wspd": 10, "clouds": [{ "cover": "SCT", "base": 200 }] })), None);
        assert_eq!((p(json!({ "visib": 0.25 })), p(json!({ "visib": "1/4", "wxString": "TSRA" })), p(json!({ "visib": 2, "wgst": 45 })), p(json!({ "visib": 0.25, "probability": 30 }))), (Some(json!(["fog"])), Some(json!(["thunder", "fog"])), Some(json!(["wind"])), None));
        let ash = |lon: f64| json!([{ "hazard": "VA", "qualifier": "ETNA", "validTimeFrom": 0, "validTimeTo": 9_000_000_000i64, "coords": [{ "lon": lon, "lat": 40. }, { "lon": lon + 4., "lat": 40. }, { "lon": lon + 4., "lat": 43. }, { "lon": lon, "lat": 43. }] }]);
        let (a, z, t) = ((9.3, 45.4), (13.1, 38.2), ts("2030-03-06T10:00:00Z"));
        assert_eq!((warnings(&ash(10.), a, z, t, t).len(), warnings(&ash(20.), a, z, t, t).len()), (1, 0));
    }
    #[test]
    fn the_queue_is_what_nine_of_ten_wait() {
        let there: DateTime = "2030-03-01T12:00:00".parse().unwrap();
        let row = |late: i64| { let plan = there - jiff::Span::new().hours(1); Row { plan, at: Some(plan + jiff::Span::new().minutes(late + 15)), state: State::Gone, code: String::new(), town: String::new(), number: String::new(), airline: String::new(), also: vec![] } };
        assert_eq!(queue(&(0..9).map(row).collect::<Vec<_>>(), there), None);
        let q = queue(&(0..20).map(|n| row(10 + n)).collect::<Vec<_>>(), there).unwrap();
        assert_eq!((q["least"].as_i64(), q["average"].as_i64()), (Some(12), Some(19)));
    }
    #[test]
    fn reasons_say_the_least_it_will_be_and_only_before_it_leaves() {
        let (now, plan) = (ts("2030-03-01T08:00:00Z"), ts("2030-03-01T10:00:00Z").as_second());
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (k, v) in [("number", json!("XX1")), ("from", json!("place:LIN")), ("to", json!("place:PMO")), ("registration", json!("XX-ABC")), ("trip", json!("trip:1")), ("departs", json!({ "local": "2030-03-01T11:00:00", "zone": "Europe/Rome" })), ("arrives", json!({ "local": "2030-03-01T12:40:00", "zone": "Europe/Rome" }))] { e.set("flight:1", k, v)? }
            e.set("trip:1", "name", "X")
        }).unwrap();
        let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        let d = open(&s); let r = |d: &Data| d.get("flight:1").unwrap().clone();
        let a = due(&d, &r(&d), true, false, now).unwrap();
        assert_eq!((a.plane.is_some(), a.notices, a.boards, a.held), (true, true, true, false));
        let early = due(&d, &r(&d), true, false, ts("2030-03-01T05:00:00Z")).unwrap(); assert_eq!((early.notices, early.boards), (true, false));
        assert!(due(&d, &r(&d), true, false, ts("2030-03-01T03:00:00Z")).is_none());
        let t = now.as_second();
        s.edit(|e| e.set("answer:delay-1", "answer", json!({
            "plane": { "asked": t, "tail": "XX-ABC", "ready": plan + 25 * 60, "from": "FCO", "goal": "LIN", "down": false },
            "notices": { "asked": t, "from": [{ "kind": "closed", "from": plan - 3600, "until": plan + 40 * 60, "sure": true }, { "kind": "strike", "at_times": true }], "to": [{ "kind": "closed", "from": plan - 7200, "until": plan - 3600, "sure": true }] },
            "boards": { "asked": t, "from": { "flights": 20, "least": 12, "average": 30 }, "to": { "flights": 20, "least": 0, "average": 10 } } }))).unwrap();
        let d = open(&s);
        assert_eq!(reasons(&d, &r(&d), now).iter().map(|x| (x.sign, x.least)).collect::<Vec<_>>(), [("warning", Some(40)), ("flight", Some(25)), ("clock", Some(12)), ("person", None)]);
        // Asked again: the plane after a quarter of an hour, the notices not before the last two hours are over once.
        let a = due(&d, &r(&d), true, false, now + jiff::SignedDuration::from_mins(20)).unwrap(); assert_eq!((a.plane.is_some(), a.notices, a.boards), (true, false, false));
        // Another plane now: what was said of the old one does not count.
        s.edit(|e| e.set("flight:1", "registration", "XX-ABD")).unwrap(); let d = open(&s);
        assert!(reasons(&d, &r(&d), now).iter().all(|x| x.sign != "flight"));
        s.edit(|e| e.set("flight:1", "departed", json!({ "local": "2030-03-01T11:05:00", "zone": "Europe/Rome" }))).unwrap(); let d = open(&s);
        assert!(reasons(&d, &r(&d), now).is_empty());
    }
}
