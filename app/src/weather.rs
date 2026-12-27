//! The weather where a trip goes, for as many days as it can be known: from Open-Meteo, which needs no key (free where nothing is sold, CC BY 4.0, less than 10 000 questions a day).
//! Each day of a trip is kept once it is over, so that one still knows how it was.
//! Only if the user has turned it on. It is told a spot, rounded to some ten kilometres, and nothing else: not whose trip it is, nor when.
use crate::{data::{Data, Spot}, lacking::Why};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet}, time::Duration};
use tripview_core::{Moment, Record, kinds::Shape};

pub const SETTING: &str = "setting:weather";
pub const DEGREES: &str = "setting:degrees";
pub const CREDIT: &str = "Open-Meteo.com, CC BY 4.0";
pub const SITE: &str = "https://open-meteo.com/";
const SERVICE: &str = "https://api.open-meteo.com/v1/forecast";
/// Today and those after it.
const DAYS: i32 = 16;
/// How far back the service goes without being told a day.
const BACK: i32 = 92;
/// Minutes after which it is asked again, or where the user asks for it, and hours after which it is not shown any more.
pub const FRESH: i64 = 360;
pub const PRESSED: i64 = 10;
const STALE: i64 = 36;

/// `code`: as the weather services of the world number it (WMO 4677).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day { pub code: u64, pub low: f64, pub high: f64, /// Of a hundred.
    pub rain: Option<u64> }

pub fn wanted(d: &Data) -> bool { d.get(SETTING).and_then(|r| r.text("value")) == Some("on") }
/// Some ten kilometres: the same for all of a city's hotels.
pub fn key(at: Spot) -> String { format!("{:.1},{:.1}", at.1 + 0., at.0 + 0.).replace("-0.0", "0.0") }
pub fn answer_id(key: &str) -> String { format!("answer:weather-{key}") }
/// One day of a trip there, kept for good.
pub fn day_id(key: &str, day: Date) -> String { format!("answer:sky-{key}-{day}") }
fn later(day: Date, by: i32) -> Date { day.saturating_add(jiff::Span::new().days(by)) }

/// What it is called, and its sign.
pub fn called(code: u64) -> (&'static str, &'static str) {
    match code { 0 => ("Clear", "sun"), 1 => ("Mostly clear", "sun"), 2 => ("Partly cloudy", "cloud"), 3 => ("Overcast", "cloud"), 45 | 48 => ("Fog", "cloud"), 51..=57 => ("Drizzle", "drop"), 61..=67 => ("Rain", "drop"), 71..=77 => ("Snow", "snow"), 80..=82 => ("Showers", "drop"), 85 | 86 => ("Snow showers", "snow"), 95..=99 => ("Thunderstorm", "bolt"), _ => ("", "cloud") }
}

/// Where one is on each day of a trip up to the last that can be known already: where one sleeps, and on the last day where one woke up.
pub fn days(d: &Data, trip: &str, today: Date) -> Vec<(Date, String)> { between(d, trip, Date::MIN, later(today, DAYS - 1)) }
/// All the days of a trip, those still too far ahead too.
pub fn all_days(d: &Data, trip: &str) -> Vec<(Date, String)> { between(d, trip, Date::MIN, Date::MAX) }
/// An airport nobody flew to is not in the data, but it is known where it lies.
fn spot(d: &Data, place: &str) -> Option<Spot> { d.spot(place).or_else(|| d.airport(place).map(|a| (a.lon, a.lat))) }
/// Why the weather of a day is not there. None: it is not known where that is.
pub fn why(d: &Data, place: &str, day: Date, today: Date) -> Option<Why> {
    d.spot(place)?;
    Some(if !wanted(d) { Why::Off } else if day > later(today, DAYS - 1) { Why::Early } else if day < later(today, -BACK) { Why::Old } else { Why::Again })
}
fn between(d: &Data, trip: &str, first: Date, last: Date) -> Vec<(Date, String)> {
    let Some(t) = d.trip(trip) else { return vec![] };
    let (Some(start), Some(end)) = (t.start, t.end) else { return vec![] };
    let items: Vec<&Record> = t.items.iter().filter_map(|i| d.get(i)).filter(|r| r.get("cancelled") != Some(&Value::Bool(true))).collect();
    let known = |p: Option<&str>| p.filter(|p| d.spot(p).is_some()).map(String::from);
    // Where one is when the day ends.
    let on = |day: Date| {
        let bed = items.iter().rfind(|r| d.shape(r) == Shape::Stay && d.begins(r).is_some_and(|m| m.local.date() <= day) && d.ends(r).is_some_and(|m| m.local.date() > day)).and_then(|r| known(r.text("place")));
        bed.or_else(|| items.iter().filter(|r| d.shape(r) == Shape::Journey && r.kind() != "car").rfind(|r| d.ends(r).is_some_and(|m| m.local.date() <= day)).and_then(|r| known(r.text("to"))))
            .or_else(|| items.iter().filter(|r| d.shape(r) == Shape::Journey).find_map(|r| known(r.text("from"))))
    };
    let mut out = vec![];
    let mut day = start.max(first);
    let last = end.min(last);
    while day <= last {
        let where_ = if day == end && end > start { day.yesterday().ok().and_then(on) } else { on(day) };
        if let Some(p) = where_ { out.push((day, p)) }
        let Ok(next) = day.tomorrow() else { break }; day = next;
    }
    out
}

/// What was said last, if it is not too old.
fn answer(d: &Data, place: &str, now: Timestamp) -> Option<Value> {
    if !wanted(d) { return None }
    let a = d.get(&answer_id(&key(spot(d, place)?)))?.get("answer")?;
    let asked: Timestamp = a["asked"].as_str()?.parse().ok()?;
    (now.duration_since(asked).as_hours() < STALE).then(|| a.clone())
}
/// A day that was kept.
fn kept<'a>(d: &'a Data, place: &str, day: Date) -> Option<&'a Value> { d.get(&day_id(&key(spot(d, place)?), day))?.get("answer") }
/// The weather of a day: as it was, once it is over, else as it is said to become.
pub fn on(d: &Data, place: &str, day: Date, now: Timestamp) -> Option<Day> {
    let (old, name) = (kept(d, place, day), day.to_string());
    let said = || answer(d, place, now)?["days"].as_array()?.iter().find(|l| l[0] == name.as_str()).cloned();
    let l = match old.filter(|k| k["over"] == true) { Some(k) => k["day"].clone(), None => said().or_else(|| old.map(|k| k["day"].clone()))? };
    Some(Day { code: l[1].as_u64()?, low: l[2].as_f64()?, high: l[3].as_f64()?, rain: l[4].as_u64() })
}
/// When one arrives: the weather of that hour, and how warm it is.
pub fn on_arrival(d: &Data, r: &Record, now: Timestamp) -> Option<(u64, f64)> {
    if d.shape(r) != Shape::Journey || r.kind() == "car" { return None }
    at_hour(d, r.text("to")?, &r.moment("arrives_expected").or_else(|| d.ends(r))?, now)
}
fn at_hour(d: &Data, place: &str, at: &Moment, now: Timestamp) -> Option<(u64, f64)> {
    if at.day_only { return None }
    if at.order() < now {
        let k = kept(d, place, at.local.date())?;
        let n = ((at.local.hour() as usize * 60 + at.local.minute() as usize + 30) / 60).min(23);
        return Some((k["codes"][n].as_u64()?, k["warm"][n].as_f64()?))
    }
    let a = answer(d, place, now)?;
    let from: jiff::civil::DateTime = a["from"].as_str()?.parse().ok()?;
    let n = usize::try_from((at.local.duration_since(from).as_secs() + 1800).div_euclid(3600)).ok()?;
    Some((a["codes"][n].as_u64()?, a["warm"][n].as_f64()?))
}

/// Weather that holds flights up: fog, freezing or heavy rain, snow, thunder. Not every shower.
fn rough(code: u64) -> bool { matches!(code, 45 | 48 | 56 | 57 | 65..=67 | 71..=77 | 82 | 85 | 86 | 95..=99) }
/// Why a flight to come may be late, as far as it can be known here: the sign, what to say, and the words to put in. Never how likely: that is not known.
pub fn hindrances(d: &Data, r: &Record, now: Timestamp) -> Vec<(&'static str, &'static str, String)> {
    let mut out = vec![];
    if r.kind() != "flight" || d.begins(r).is_none_or(|m| m.order() < now) { return out }
    if wanted(d) {
        let ends = [("from", ["departs_expected", "departs"], "{} where you leave from, at that hour"), ("to", ["arrives_expected", "arrives"], "{} where you land, at that hour")];
        for (place, when, text) in ends {
            let there = r.text(place).zip(when.iter().find_map(|k| r.moment(k))).and_then(|(p, m)| at_hour(d, p, &m, now)).filter(|w| rough(w.0));
            if let Some((code, _)) = there { let (word, sign) = called(code); out.push((sign, text, crate::words::t(word).to_string())) }
        }
    }
    if let Some(m) = r.text("from").and_then(|p| d.usually_late(p, true)).filter(|m| *m >= 15) { out.push(("clock", "Your flights from here usually left {} late", crate::data::length(m as u64))) }
    out
}

/// The spots of these days, and which days for each: where one is, and where one lands.
fn needed(d: &Data, first: Date, last: Date) -> BTreeMap<String, (Spot, BTreeSet<Date>)> {
    let mut out: BTreeMap<String, (Spot, BTreeSet<Date>)> = BTreeMap::new();
    for t in d.trips.iter().filter(|t| t.end.is_none_or(|e| e >= first) && t.start.is_some_and(|s| s <= last)) {
        let lands = t.items.iter().filter_map(|i| d.get(i)).filter(|r| d.shape(r) == Shape::Journey && r.kind() != "car" && r.get("cancelled") != Some(&Value::Bool(true)))
            .filter_map(|r| Some((r.moment("arrives_expected").or_else(|| d.ends(r))?.local.date(), r.text("to")?.to_string()))).filter(|(day, _)| (first..=last).contains(day));
        for (day, p) in between(d, &t.id, first, last).into_iter().chain(lands) { if let Some(s) = d.spot(&p) { out.entry(key(s)).or_insert((s, BTreeSet::new())).1.insert(day); } }
    }
    out
}
/// The days of trips that are over, but not kept yet, as far back as can be asked.
fn missing(d: &Data, today: Date) -> BTreeMap<String, (Spot, BTreeSet<Date>)> {
    let mut all = needed(d, later(today, -BACK), later(today, -1));
    for (k, (_, days)) in &mut all { days.retain(|day| d.get(&day_id(k, *day)).and_then(|r| r.get("answer")).is_none_or(|a| a["over"] != true)) }
    all.retain(|_, (_, days)| !days.is_empty());
    all
}
/// How many days back to ask for. Only a few steps, so that it does not tell the day.
pub fn back(d: &Data, key: &str, today: Date) -> i32 {
    let far = missing(d, today).get(key).and_then(|m| m.1.first().map(|f| (today - *f).get_days())).unwrap_or(0);
    [0, 7, 31].into_iter().find(|n| far <= *n).unwrap_or(BACK)
}
/// What to keep of an answer: that of today and later, which the next one replaces, and each day of a trip up to today, for good.
pub fn keep(d: &Data, key: &str, said: &Value) -> Vec<(String, Value)> {
    let Some(here) = said["here"].as_str().and_then(|h| h.parse::<Date>().ok()) else { return vec![] };
    let list = |k: &str| said[k].as_array().cloned().unwrap_or_default();
    let (all, codes, warm) = (list("days"), list("codes"), list("warm"));
    let date = |l: &Value| l[0].as_str().and_then(|t| t.parse::<Date>().ok());
    let part = |v: &[Value], n: usize| v.iter().skip(n * 24).take(24).cloned().collect::<Vec<_>>();
    let first = all.iter().position(|l| date(l) >= Some(here)).unwrap_or(0);
    let mut out = vec![(answer_id(key), json!({ "by": said["by"], "asked": said["asked"], "days": all[first..], "from": format!("{here}T00:00"), "codes": codes.get(first * 24..), "warm": warm.get(first * 24..) }))];
    let wanted = needed(d, later(here, -BACK), here).remove(key).map(|n| n.1).unwrap_or_default();
    for (n, l) in all.iter().enumerate() {
        let Some(day) = date(l).filter(|day| wanted.contains(day)) else { continue };
        let id = day_id(key, day);
        if d.get(&id).and_then(|r| r.get("answer")).is_some_and(|a| a["over"] == true) { continue }
        let over = day < here;
        // How likely rain was says nothing once the day is over.
        out.push((id, json!({ "by": said["by"], "over": over, "day": [l[0], l[1], l[2], l[3], if over { Value::Null } else { l[4].clone() }], "codes": part(&codes, n), "warm": part(&warm, n) })));
    }
    out
}

/// The next spot to ask about: of those the trips need, one that was not asked, or not lately. Also those of trips just over, for the days to keep.
/// `open`: the airport whose page is open comes first, whether a trip goes there or not.
pub fn due(d: &Data, now: Timestamp, today: Date, fresh: i64, open: Option<&str>, rests: impl Fn(&str) -> bool) -> Option<(String, Spot)> {
    if !wanted(d) { return None }
    let mut spots: BTreeMap<String, Spot> = BTreeMap::new();
    let soon = today.saturating_add(jiff::Span::new().days(DAYS - 1));
    for t in d.trips.iter().filter(|t| t.end.is_none_or(|e| e >= today) && t.start.is_some_and(|s| s <= soon)) {
        let arrivals = t.items.iter().filter_map(|i| d.get(i)).filter(|r| d.shape(r) == Shape::Journey && r.kind() != "car" && d.ends(r).is_some_and(|m| m.order() > now && m.local.date() <= soon)).flat_map(|r| ["from", "to"].into_iter().filter(|k| *k == "to" || r.kind() == "flight").filter_map(|k| r.text(k).map(String::from)));
        for p in days(d, &t.id, today).into_iter().filter(|x| x.0 >= today).map(|x| x.1).chain(arrivals) { if let Some(s) = d.spot(&p) { spots.insert(key(s), s); } }
    }
    spots.extend(missing(d, today).into_iter().map(|(k, m)| (k, m.0)));
    let first = open.and_then(|p| spot(d, p)).map(|s| (key(s), s));
    first.into_iter().chain(spots).find(|(k, _)| !rests(k) && d.get(&answer_id(k)).and_then(|a| a.get("answer")?["asked"].as_str()?.parse::<Timestamp>().ok()).is_none_or(|t| now.duration_since(t).as_secs() >= fresh * 60))
}

/// `back`: days that are over, too.
pub async fn ask(key: &str, now: Timestamp, back: i32) -> Result<Value, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let (lat, lon) = key.split_once(',').ok_or("no spot")?;
    let mut url: reqwest::Url = SERVICE.parse().map_err(|_| "no web address".to_string())?;
    url.query_pairs_mut().append_pair("latitude", lat).append_pair("longitude", lon).append_pair("daily", "weather_code,temperature_2m_min,temperature_2m_max,precipitation_probability_max").append_pair("hourly", "weather_code,temperature_2m").append_pair("timezone", "auto").append_pair("forecast_days", &DAYS.to_string()).append_pair("past_days", &back.to_string());
    let client = reqwest::Client::builder().timeout(Duration::from_secs(25)).redirect(reqwest::redirect::Policy::none()).user_agent("TripView").build().map_err(lost)?;
    let r = client.get(url).send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    read(&serde_json::from_slice(&r.bytes().await.map_err(lost)?).map_err(|e| e.to_string())?, now).ok_or_else(|| "not a forecast".into())
}
/// Only what is shown, so that little goes to the other devices.
fn read(v: &Value, now: Timestamp) -> Option<Value> {
    let (d, h) = (&v["daily"], &v["hourly"]);
    let days: Vec<Value> = d["time"].as_array()?.iter().enumerate().map(|(i, t)| json!([t, d["weather_code"][i], d["temperature_2m_min"][i], d["temperature_2m_max"][i], d["precipitation_probability_max"][i]])).collect();
    // The day it is there.
    let here = jiff::tz::Offset::from_seconds(v["utc_offset_seconds"].as_i64().unwrap_or(0) as i32).ok()?.to_datetime(now).date();
    Some(json!({ "by": "Open-Meteo", "asked": now.to_string(), "here": here.to_string(), "days": days, "from": h["time"][0].as_str()?, "codes": h["weather_code"].as_array()?, "warm": h["temperature_2m"].as_array()? }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    #[test]
    fn it_is_known_where_one_is_and_what_the_weather_is_there() {
        let now: Timestamp = "2030-03-01T06:00:00Z".parse().unwrap(); let today: Date = "2030-03-01".parse().unwrap();
        let hours: Vec<String> = (0..48).map(|h| format!("2030-03-{:02}T{:02}:00", 1 + h / 24, h % 24)).collect();
        let raw = json!({ "daily": { "time": ["2030-03-01", "2030-03-02"], "weather_code": [61, 0], "temperature_2m_min": [3.2, -1.0], "temperature_2m_max": [9.8, 12.0], "precipitation_probability_max": [80, null] }, "hourly": { "time": hours, "weather_code": (0..48).collect::<Vec<_>>(), "temperature_2m": (0..48).map(|n| n as f64 / 2.).collect::<Vec<_>>() } });
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (p, x, y) in [("LIN", 9.28, 45.45), ("LIS", -9.13, 38.77), ("OPO", -8.68, 41.24)] { e.set(&format!("place:{p}"), "code", p)?; e.set(&format!("place:{p}"), "at", json!([x, y]))? }
            e.set("place:h", "at", json!([-9.14, 38.71]))?;
            let at = |t: &str| json!({ "local": t, "zone": "Europe/Lisbon" });
            for (id, a, b, x, y) in [("1", "LIN", "LIS", "2030-03-01T08:00", "2030-03-01T11:10"), ("2", "LIS", "OPO", "2030-03-04T08:00", "2030-03-04T09:00"), ("3", "OPO", "LIN", "2030-03-05T08:00", "2030-03-05T11:00")] {
                let id = format!("flight:{id}"); for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("departs", at(x)), ("arrives", at(y))] { e.set(&id, k, v)? }
            }
            for (k, v) in [("trip", json!("trip:1")), ("place", json!("place:h")), ("arrives", json!({ "local": "2030-03-01" })), ("departs", json!({ "local": "2030-03-04" }))] { e.set("stay:1", k, v)? }
            e.set("trip:1", "name", "South")?; e.set(SETTING, "value", "on")?;
            e.set(&answer_id("38.8,-9.1"), "answer", read(&raw, now).unwrap())?;
            e.set(&answer_id("38.7,-9.1"), "answer", read(&raw, now).unwrap())
        }).unwrap();
        let mut d = Data::from(&s, std::env::temp_dir().join(format!("tripview-weather-{}", std::process::id()))).unwrap();
        // In Lisbon by the hotel, then Porto, and on the last day still Porto.
        assert_eq!(days(&d, "trip:1", today).into_iter().map(|x| x.1).collect::<Vec<_>>(), ["place:h", "place:h", "place:h", "place:OPO", "place:OPO"]);
        assert_eq!(days(&d, "trip:1", "2030-03-04".parse().unwrap()).len(), 5, "those that are over too");
        assert_eq!(days(&d, "trip:1", "2030-02-01".parse().unwrap()).len(), 0);
        assert_eq!(on(&d, "place:h", today, now), Some(Day { code: 61, low: 3.2, high: 9.8, rain: Some(80) }));
        assert_eq!(on(&d, "place:h", "2030-03-02".parse().unwrap(), now).unwrap().rain, None);
        // At ten past eleven, that of eleven. A forecast of long ago says nothing.
        assert_eq!(on_arrival(&d, d.get("flight:1").unwrap(), now), Some((11, 5.5)));
        assert_eq!(on(&d, "place:h", today, "2030-03-03T06:00:00Z".parse().unwrap()), None);
        assert_eq!(on_arrival(&d, d.get("flight:1").unwrap(), "2030-03-01T12:00:00Z".parse().unwrap()), None);
        // Fog where the last one leaves from. Of rain that is not heavy nothing is said, nor of a flight that has left.
        let words = |id: &str, now| hindrances(&d, d.get(id).unwrap(), now).into_iter().map(|h| h.0).collect::<Vec<_>>();
        assert_eq!((words("flight:1", now), rough(61), rough(65)), (vec![], false, true));
        s.edit(|e| { let mut a = d.get(&answer_id("38.8,-9.1")).unwrap().get("answer").unwrap().clone(); a["codes"][11] = json!(45); e.set(&answer_id("38.8,-9.1"), "answer", a) }).unwrap();
        let foggy = Data::from(&s, std::env::temp_dir()).unwrap();
        let of = |now: Timestamp| hindrances(&foggy, foggy.get("flight:1").unwrap(), now);
        assert_eq!((of(now), of("2030-03-01T09:00:00Z".parse().unwrap()).len()), (vec![("cloud", "{} where you land, at that hour", "Fog".to_string())], 0));
        // Lisbon is known. Porto is asked about, then Milan, where one lands. Hours later all of them again, and nothing where it is turned off.
        let next = |d: &Data, now, but: &str| due(d, now, today, FRESH, None, |k| k == but).map(|x| x.0);
        assert_eq!(next(&d, now, ""), Some("41.2,-8.7".into()));
        assert_eq!(next(&d, now, "41.2,-8.7"), Some("45.5,9.3".into()));
        assert_eq!(due(&d, now, today, FRESH, Some("place:LIN"), |_| false).unwrap().0, "45.5,9.3", "the page that is open comes first");
        assert_eq!(due(&d, "2030-03-01T06:20:00Z".parse().unwrap(), today, PRESSED, None, |_| false).unwrap().0, "38.7,-9.1");
        assert_eq!(next(&d, "2030-03-01T13:00:00Z".parse().unwrap(), "").as_deref(), Some("38.7,-9.1"));
        s.edit(|e| e.set(SETTING, "value", "off")).unwrap();
        d = Data::from(&s, std::env::temp_dir()).unwrap();
        assert_eq!(next(&d, now, ""), None);
        assert_eq!(key((-0.02, 51.5)), "51.5,0.0");
    }
    #[test]
    fn a_day_that_is_over_is_kept() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (p, x, y) in [("LIN", 9.28, 45.45), ("OSL", 11.1, 60.19)] { e.set(&format!("place:{p}"), "code", p)?; e.set(&format!("place:{p}"), "at", json!([x, y]))? }
            let at = |t: &str| json!({ "local": t, "zone": "Europe/Oslo" });
            for (k, v) in [("trip", json!("trip:1")), ("from", json!("place:LIN")), ("to", json!("place:OSL")), ("departs", at("2030-03-01T08:00")), ("arrives", at("2030-03-01T10:40"))] { e.set("flight:1", k, v)? }
            for (k, v) in [("trip", json!("trip:1")), ("from", json!("place:OSL")), ("to", json!("place:LIN")), ("departs", at("2030-03-03T08:00")), ("arrives", at("2030-03-03T10:40"))] { e.set("flight:2", k, v)? }
            e.set("trip:1", "name", "North")?; e.set(SETTING, "value", "on")
        }).unwrap();
        let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        let day = |t: &str| t.parse::<Date>().unwrap();
        // Asked on the third, for the first time: the two days before are there as well.
        let (now, today) = ("2030-03-03T06:00:00Z".parse::<Timestamp>().unwrap(), day("2030-03-03"));
        let raw = json!({ "utc_offset_seconds": 3600, "daily": { "time": ["2030-02-28", "2030-03-01", "2030-03-02", "2030-03-03", "2030-03-04"], "weather_code": [0, 71, 3, 61, 0], "temperature_2m_min": [0, -5, -4, 1, 2], "temperature_2m_max": [1, -1, 0, 5, 6], "precipitation_probability_max": [0, 90, 10, 40, 0] },
            "hourly": { "time": ["2030-02-28T00:00"], "weather_code": (0..120).collect::<Vec<_>>(), "temperature_2m": (0..120).collect::<Vec<_>>() } });
        let d = open(&s);
        let osl = "60.2,11.1";
        assert_eq!((back(&d, osl, today), back(&d, "45.5,9.3", today), back(&d, osl, day("2030-04-20"))), (7, 0, 92));
        let all = keep(&d, osl, &read(&raw, now).unwrap());
        assert_eq!(all.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(), ["answer:weather-60.2,11.1", "answer:sky-60.2,11.1-2030-03-01", "answer:sky-60.2,11.1-2030-03-02", "answer:sky-60.2,11.1-2030-03-03"]);
        assert_eq!((all[0].1["days"].as_array().unwrap().len(), &all[0].1["codes"][0]), (2, &json!(72)), "only from today on is it replaced by the next");
        s.edit(|e| { for (id, v) in all { e.set(&id, "answer", v)? } Ok(()) }).unwrap();
        // Years later it is still there, also with the weather turned off. The last day is as it was said to become, until it is asked once more.
        let d = open(&s); let years = "2033-01-01T00:00:00Z".parse().unwrap();
        assert_eq!(on(&d, "place:OSL", day("2030-03-01"), years), Some(Day { code: 71, low: -5., high: -1., rain: None }));
        assert_eq!(on_arrival(&d, d.get("flight:1").unwrap(), years), Some((35, 35.)));
        assert_eq!(on(&d, "place:OSL", today, years).unwrap().rain, Some(40));
        assert!(missing(&d, day("2030-03-05")).contains_key("45.5,9.3"), "Milan, where the last flight landed, was not asked");
        assert_eq!(missing(&d, today).len(), 0);
        s.edit(|e| e.set(SETTING, "value", "off")).unwrap();
        assert_eq!(on(&open(&s), "place:OSL", day("2030-03-02"), years).unwrap().code, 3);
        // What was kept is not written again.
        assert_eq!(keep(&d, osl, &read(&raw, now).unwrap()).len(), 2);
    }
    #[test]
    #[ignore = "asks the real service"]
    fn the_service_answers() {
        let a = tokio::runtime::Runtime::new().unwrap().block_on(ask("45.5,9.3", Timestamp::now(), BACK)).unwrap();
        assert_eq!((a["days"].as_array().unwrap().len(), a["codes"].as_array().unwrap().len()), (108, 2592));
    }
    /// `TRIP_DEMO=folder cargo test --lib a_made_up_trip -- --ignored`: a folder with a trip that begins tomorrow, with the real weather, to look at the app without anyone's data.
    #[test]
    #[ignore = "writes a folder and asks the real service"]
    fn a_made_up_trip() {
        let folder = std::path::PathBuf::from(std::env::var("TRIP_DEMO").unwrap()); std::fs::create_dir_all(&folder).unwrap();
        let mut s = Store::open(&folder.join("tripview.db")).unwrap();
        let day = |n: i64| jiff::ZonedDateTime::now().date().saturating_add(jiff::Span::new().days(n));
        let sky = tokio::runtime::Runtime::new().unwrap();
        let known: Vec<(String, Value)> = ["45.5,9.3", "60.2,11.1", "60.3,5.2"].into_iter().map(|k| (answer_id(k), (0..6).find_map(|_| sky.block_on(ask(k, Timestamp::now(), 0)).ok()).expect("the service"))).collect();
        s.edit(|e| {
            for (p, city, x, y, z) in [("LIN", "Milano", 9.28, 45.45, "Europe/Rome"), ("OSL", "Oslo", 11.1, 60.19, "Europe/Oslo"), ("BGO", "Bergen", 5.22, 60.29, "Europe/Oslo")] { let id = format!("place:{p}"); e.set(&id, "code", p)?; e.set(&id, "city", city)?; e.set(&id, "zone", z)?; e.set(&id, "at", json!([x, y]))? }
            e.set("person:me", "name", "Anna")?; e.set("trip:demo", "name", "North")?; e.set("trip:demo", "owner", "person:me")?; e.set("trip:demo", "people/person:me", true)?;
            for (id, n, a, b, za, zb, x, y, d) in [("1", "SK4711", "LIN", "OSL", "Rome", "Oslo", "08:00", "10:45", 1), ("2", "SK267", "OSL", "BGO", "Oslo", "Oslo", "14:00", "14:55", 4), ("3", "SK4712", "BGO", "LIN", "Oslo", "Rome", "15:00", "18:10", 7)] {
                let id = format!("flight:demo{id}"); let at = |t: &str, z: &str| json!({ "local": format!("{}T{t}", day(d)), "zone": format!("Europe/{z}") });
                for (k, v) in [("trip", json!("trip:demo")), ("number", json!(n)), ("airline", json!("company:SK")), ("aircraft", json!("Airbus A320neo (A20N)")), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("departs", at(x, za)), ("arrives", at(y, zb)), ("people/person:me", json!(true)), ("people/person:me/seat", json!("12A"))] { e.set(&id, k, v)? }
            }
            // Some of years ago, so that there is something to count.
            for (id, a, b, late) in [("8", "LIN", "OSL", 4), ("9", "OSL", "LIN", 31), ("10", "LIN", "OSL", 17), ("11", "LIN", "OSL", 22)] {
                let id = format!("flight:demo{id}"); let at = |h: i32, m: i32| json!({ "local": format!("2024-03-{:02}T{h:02}:{m:02}", late), "zone": "Europe/Rome" });
                for (k, v) in [("trip", json!("trip:old")), ("number", json!("SK4711")), ("airline", json!("company:SK")), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("departs", at(8, 0)), ("departed", at(8, late)), ("arrives", at(10, 45)), ("people/person:me", json!(true))] { e.set(&id, k, v)? }
            }
            for p in ["place:LIN", "place:MXP"] { e.set(crate::data::FAVOURITES, p, true)? }
            e.set("trip:old", "name", "Oslo")?; e.set("trip:old", "people/person:me", true)?;
            e.set(SETTING, "value", "on")?;
            for (id, v) in known { e.set(&id, "answer", v)? }
            Ok(())
        }).unwrap();
    }
}
