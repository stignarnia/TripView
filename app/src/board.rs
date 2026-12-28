//! Departures and arrivals of an airport, and how late things run there now. SkyLink tells them, for every airport, without gates.
//! The boards are kept on this device alone, for a while (`cache/boards/`). A flight that is opened from there is a record like the user's own,
//! saved and synced, but in no trip: so it counts nowhere, and is asked about only while it is on the page.
use crate::{airlines, live::{self, Key, Trouble}};
use jiff::{Timestamp, civil::{Date, DateTime}, tz::TimeZone};
use serde_json::{Value, json};
use std::path::Path;
use tripview_core::{Record, Store, airports};

/// Two questions each: it is asked again on opening the page after so many seconds, or on pressing sync.
pub const FRESH: i64 = 600;
pub const PRESSED: i64 = 120;
/// How far back it is asked for: what the index counts.
const BACK: i64 = 2 * 3600;
/// Between the gate and the runway: what is known is when it took off, what is planned is when it leaves the gate.
const TAXI: i64 = 15;
/// More than this counts as this, and so does a flight that is cancelled.
const WORST: i64 = 120;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State { Planned, Expected, Gone, Landed, Cancelled, Diverted }
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub plan: DateTime, /// Expected or real, as `state` says.
    pub at: Option<DateTime>, pub state: State, /// The other airport.
    pub code: String, pub town: String, pub number: String, pub airline: String, /// The numbers others sell it under.
    pub also: Vec<String> }
impl Row {
    /// Minutes late. None: nothing is known.
    pub fn late(&self) -> Option<i64> { let m = minutes(self.plan, self.at?); Some(if self.state == State::Gone { if m > 0 { (m - TAXI).max(0) } else { m } } else { m }) }
    /// The code of who flies it: "EC" of "EC5405".
    pub fn carrier(&self) -> &str { code_of(&self.number) }
}
/// A flight number out of what is typed, however it is written: "ec 5427", "ITY1765".
pub fn flight_number(typed: &str) -> Option<String> {
    let all: String = typed.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    let of = |n: usize| {
        let (code, rest) = (all.get(..n)?, all.get(n..)?);
        let digits = rest.trim_end_matches(|c: char| c.is_ascii_uppercase());
        ((1..=4).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()) && rest.len() - digits.len() <= 1).then_some((code, rest))
    };
    // Three letters are those of the radio: only of airlines that are known.
    if let Some((code, rest)) = of(3).filter(|(c, _)| c.bytes().all(|b| b.is_ascii_uppercase())) { return airlines::sold_as(&all).or_else(|| airlines::airline(code, None).map(|a| a.brand.code)).map(|c| format!("{c}{rest}")) }
    let (code, rest) = of(2)?;
    (code.bytes().all(|b| b.is_ascii_alphanumeric()) && code.bytes().any(|b| b.is_ascii_uppercase())).then(|| format!("{code}{rest}"))
}
/// Two signs, one of which may be a digit ("U2"), or three letters.
fn code_of(number: &str) -> &str { let two = number.as_bytes().get(..3).is_none_or(|b| b.iter().any(u8::is_ascii_digit)); number.get(..if two { 2 } else { 3 }).unwrap_or_default() }
fn minutes(a: DateTime, b: DateTime) -> i64 { a.duration_until(b).as_secs() / 60 }

/// How late things run, from 0 to 5.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Index { pub value: f64, /// Minutes, of all that were to go or come in the last two hours.
    pub average: i64, pub flights: usize, /// A quarter of an hour late or more.
    pub late: usize, pub cancelled: usize }
#[derive(Clone, Debug)]
pub struct Board { /// Departures, then arrivals.
    pub sides: [Vec<Row>; 2], pub asked: Timestamp, zone: TimeZone }
impl Board {
    pub fn there(&self, now: Timestamp) -> DateTime { self.zone.to_datetime(now) }
    /// Of those that were to go or come in the last two hours. One of which nothing is known does not count, and of fewer than five nothing is said.
    pub fn index(&self, arrivals: bool, now: Timestamp) -> Option<Index> {
        let now = self.there(now);
        let late: Vec<(i64, bool)> = self.sides[arrivals as usize].iter().filter(|r| (0..=BACK / 60).contains(&minutes(r.plan, now))).filter_map(|r| match r.state {
            State::Cancelled | State::Diverted => Some((WORST, true)),
            // Expected at an hour that is past already: at least now.
            State::Expected => Some((minutes(r.plan, r.at?.max(now)).clamp(0, WORST), false)),
            _ => Some((r.late()?.clamp(0, WORST), false)),
        }).collect();
        if late.len() < 5 { return None }
        let average = late.iter().map(|l| l.0).sum::<i64>() as f64 / late.len() as f64;
        Some(Index { value: (average / 12.).min(5.), average: average.round() as i64, flights: late.len(), late: late.iter().filter(|l| !l.1 && l.0 >= 15).count(), cancelled: late.iter().filter(|l| l.1).count() })
    }
    /// Where the list begins that is of use now: what is still to go or come, or did so a moment ago.
    pub fn first(&self, arrivals: bool, now: Timestamp) -> usize {
        let now = self.there(now);
        self.sides[arrivals as usize].iter().position(|r| match r.state { State::Gone | State::Landed => r.at.is_some_and(|a| minutes(a, now) <= 10), State::Expected => r.at.is_some_and(|a| minutes(a, now) <= 20), _ => minutes(r.plan, now) <= 20 }).unwrap_or(0)
    }
}

/// "28 Dec", of the year that is nearest.
fn date(text: &str, near: Date) -> Option<Date> {
    let (n, month) = text.split_once(' ')?;
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|m| *m == month)? as i8 + 1;
    (-1..=1).filter_map(|y| Date::new(near.year() + y, month, n.parse().ok()?).ok()).min_by_key(|d| (*d - near).get_days().abs())
}
fn rows(reply: &Value, now: DateTime) -> Vec<Row> {
    let mut out: Vec<Row> = vec![];
    for f in reply["flights"].as_array().into_iter().flatten() {
        let text = |k: &str| f[k].as_str().unwrap_or_default().trim().to_string();
        let Some(plan) = date(&text("Date"), now.date()).and_then(|d| Some(d.to_datetime(text("Time").parse().ok()?))) else { continue };
        let said = text("Status");
        let (word, clock) = said.rsplit_once(' ').filter(|c| c.1.contains(':')).unwrap_or((&said, ""));
        // Only the hour is said: the day is the one that brings it nearest to the plan.
        let at = clock.parse::<jiff::civil::Time>().ok().and_then(|t| (-1..=1).filter_map(|d| plan.date().checked_add(jiff::Span::new().days(d)).ok()).map(|d| d.to_datetime(t)).min_by_key(|x| minutes(plan, *x).abs()));
        let past = at.is_some_and(|a| a <= now);
        let state = match word.to_lowercase() {
            w if w.starts_with("cancel") => State::Cancelled, w if w.starts_with("divert") => State::Diverted,
            // It may say so of an hour that is still to come.
            w if w.starts_with("depart") || w.starts_with("en route") => if past { State::Gone } else { State::Expected }, w if w.starts_with("land") || w.starts_with("arriv") => if past { State::Landed } else { State::Expected },
            _ if at.is_some() => State::Expected, _ => State::Planned,
        };
        let also = f["Codeshares"].as_array().into_iter().flatten().filter_map(|c| c["Flight"].as_str().map(String::from)).collect();
        let town = if text("Destination").is_empty() { text("Origin") } else { text("Destination") };
        let row = Row { plan, at, state, code: text("IATA"), town, number: text("Flight"), airline: text("Airline"), also };
        // The same flight stands there twice at times: under the code of a sister, or with an hour of old. The one that says something stays.
        let digits = |n: &str| n[code_of(n).len()..].to_string();
        let same = out.iter().position(|o| o.code == row.code && digits(&o.number) == digits(&row.number) && (o.plan == row.plan || o.number == row.number && minutes(o.plan, row.plan).abs() < 180));
        match same { Some(i) => if out[i].state == State::Planned && row.state != State::Planned { out[i] = row }, None => out.push(row) }
    }
    out.sort_by(|a, b| (a.plan, &a.number).cmp(&(b.plan, &b.number)));
    out
}
/// One side of a board, and the clock there.
pub fn rows_of(said: &Value, code: &str, now: Timestamp) -> Option<(Vec<Row>, DateTime)> { let there = TimeZone::get(airports::airport(code)?.zone).ok()?.to_datetime(now); Some((rows(said, there), there)) }
pub fn read(leaving: &Value, coming: &Value, code: &str, now: Timestamp) -> Option<Board> {
    let zone = TimeZone::get(airports::airport(code)?.zone).ok()?;
    let there = zone.to_datetime(now);
    Some(Board { sides: [rows(leaving, there), rows(coming, there)], asked: now, zone })
}
/// How long a board is worth showing: the index is of the last two hours.
pub const KEPT: i64 = 3 * 3600;
/// The one kept on this device, if it is not too old.
pub fn kept(folder: &Path, code: &str, now: Timestamp) -> Option<Board> {
    let v: Value = serde_json::from_slice(&std::fs::read(folder.join(format!("{code}.json"))).ok()?).ok()?;
    let asked = Timestamp::from_second(v["asked"].as_i64()?).ok()?;
    (0..KEPT).contains(&now.duration_since(asked).as_secs()).then(|| read(&v["departures"], &v["arrivals"], code, asked))?
}
/// Keeps what was said, and takes away what is too old.
pub fn keep(folder: &Path, code: &str, said: &[Value; 2], asked: Timestamp) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    for f in std::fs::read_dir(folder)?.flatten() { if f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() as i64 > KEPT)) { std::fs::remove_file(f.path())? } }
    std::fs::write(folder.join(format!("{code}.json")), json!({ "asked": asked.as_second(), "departures": said[0], "arrivals": said[1] }).to_string())
}
/// What to ask for a board from that moment on. The service takes the hour as that of the clock there, though it is written as one of UTC.
pub fn question(side: &str, code: &str, from: i64) -> String {
    let there = airports::airport(code).and_then(|a| TimeZone::get(a.zone).ok()).zip(Timestamp::from_second(from).ok()).map_or(0, |(z, t)| z.to_offset(t).seconds() as i64);
    format!("schedules/{side}?iata={code}&ts={}", (from + there) * 1000)
}
/// Both boards of an airport, and how many questions that took.
pub async fn ask(key: Key, code: String, now: Timestamp) -> (Result<[Value; 2], Trouble>, u64) {
    let mut got = [Value::Null, Value::Null];
    for (i, side) in ["departures", "arrivals"].into_iter().enumerate() {
        if i > 0 { tokio::time::sleep(std::time::Duration::from_millis(1100)).await }
        match live::sky(&key, &question(side, &code, now.as_second() - BACK)).await { Ok(v) => got[i] = v.unwrap_or_default(), Err(e) => return (Err(e), i as u64 + 1) }
    }
    (Ok(got), 2)
}

pub type Fields = Vec<(String, Value)>;
fn made(fields: &Fields) -> Option<Record> {
    let mut s = Store::in_memory().ok()?;
    s.edit(|e| { for (k, v) in fields { e.set("flight:x", k, v.clone())? } Ok(()) }).ok()?;
    s.get("flight:x").ok()?
}
/// A flight that was only looked at: in no trip.
pub fn looked_at(r: &Record) -> bool { r.kind() == "flight" && r.text("trip").is_none() }
/// The same on every device: its number, and the day and the airport it was found at.
pub fn id(row: &Row, here: &str) -> String { name(&row.number, row.plan.date(), here) }
pub fn name(number: &str, day: jiff::civil::Date, here: &str) -> String { format!("flight:board-{number}-{day}-{here}") }
/// Where it is written when the service was asked about it last, whatever it said.
pub fn asked_id(flight: &str) -> String { format!("answer:board-{}", flight.trim_start_matches("flight:")) }
/// What was planned, as the fields of one's own. How it goes is asked as of every flight.
pub fn fields(row: &Row, here: &str, arrivals: bool) -> Fields {
    let (a, b) = if arrivals { (row.code.as_str(), here) } else { (here, row.code.as_str()) };
    let at = |t: DateTime| json!({ "local": t.to_string(), "zone": airports::airport(here).map(|a| a.zone) });
    let f = vec![("number", json!(row.number)), ("airline", json!(format!("company:{}", row.carrier()))), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), (if arrivals { "arrives" } else { "departs" }, at(row.plan))];
    f.into_iter().map(|(k, v)| (k.into(), v)).collect()
}
/// The board says one of the two hours: without the other it cannot be asked about like any flight. The service speaks only of flights of the day.
pub fn lacks_an_hour(r: &Record, now: Timestamp) -> bool {
    let hour = |k: &str| r.moment(k).is_some_and(|m| !m.day_only);
    let near = ["departs", "arrives"].iter().any(|k| r.moment(k).is_some_and(|m| m.order().duration_since(now).as_hours().abs() < 24));
    looked_at(r) && near && hour("departs") != hour("arrives")
}
/// Found by its plane, which says neither its hours nor always its number: when it took off, by the clock there. The boards go some days back.
pub fn lacks_its_plan(r: &Record, now: Timestamp) -> Option<DateTime> {
    if !looked_at(r) || r.moment("departs").is_some() || r.moment("arrives").is_some() { return None }
    let up = r.moment("took_off").filter(|m| !m.day_only)?;
    (0..4 * 24).contains(&now.duration_since(up.instant()?).as_hours()).then_some(up.local)
}
/// The line of a flight that took off then: the one with its number, else the only one of that airline to that airport about that hour. Two that fit are none.
pub fn line_of<'a>(rows: &'a [Row], number: &str, brand: &str, to: Option<&str>, up: DateTime) -> Option<&'a Row> {
    let brand_of = |c: &str| airlines::airline(c, None).map_or(c.to_string(), |a| a.brand.code.to_string());
    let left: Vec<&Row> = rows.iter().filter(|r| match (r.state, r.at) {
        (State::Cancelled | State::Diverted, _) => false,
        (State::Gone, Some(at)) => minutes(at, up).abs() <= 15,
        // It was not gone yet when the board was asked for.
        _ => (-10..=180).contains(&minutes(r.plan, up)),
    }).collect();
    let only = |all: Vec<&'a Row>| match all[..] { [one] => Some(one), _ => None };
    let named: Vec<_> = left.iter().copied().filter(|r| to.is_none_or(|t| t == r.code) && (r.number == number || r.also.iter().any(|a| a == number))).collect();
    if !named.is_empty() { return only(named) }
    let there: Vec<_> = left.into_iter().filter(|r| to == Some(r.code.as_str()) && brand_of(r.carrier()) == brand_of(brand)).collect();
    // One that is known to have gone at that minute comes before those that might have.
    let gone: Vec<_> = there.iter().copied().filter(|r| r.state == State::Gone).collect();
    only(if gone.is_empty() { there } else { gone })
}
/// What left an airport about that moment, for one question.
pub async fn left(key: Key, code: String, up: Timestamp, now: Timestamp) -> Result<Vec<Row>, Trouble> {
    let said = live::sky(&key, &question("departures", &code, up.as_second() - 90 * 60)).await?.unwrap_or_default();
    Ok(read(&said, &Value::Null, &code, now).map(|b| { let [left, _] = b.sides; left }).unwrap_or_default())
}
/// Both hours of it, and the answer about it, for one question. None: the service speaks of another day, or knows nothing.
pub async fn ask_more(key: Key, flight: Record, now: Timestamp) -> Result<Option<(Fields, Value)>, Trouble> {
    let Some(reply) = live::sky(&key, &format!("flight_status/{}", flight.text("number").unwrap_or_default())).await? else { return Ok(None) };
    Ok(more(&reply, &flight, now))
}
fn more(reply: &Value, f: &Record, now: Timestamp) -> Option<(Fields, Value)> {
    // The board of arrivals does not say when it left, that of departures not when it lands.
    let (here, there) = if f.moment("departs").is_some() { ("departs", "arrives") } else { ("arrives", "departs") };
    let plan = f.moment(here)?;
    let zone = |end: &str| airports::airport(f.text(if end == "departs" { "from" } else { "to" })?.strip_prefix("place:")?).map(|a| a.zone);
    let base: Fields = ["number", "airline", "from", "to", here].iter().filter_map(|k| Some((k.to_string(), f.get(k)?.clone()))).collect();
    let with = |more: Fields| made(&base.iter().cloned().chain(more).collect());
    // The other end is near this one, which is enough to find the year.
    let words = live::sky_words(reply, &with(vec![(there.into(), json!({ "local": plan.local.to_string(), "zone": zone(there)? }))])?, now);
    let hour = |end: &str| { let e = if end == "departs" { "departure" } else { "arrival" }; Some(json!({ "local": words[0][e]["scheduledTime"]["local"].as_str()?.replace(' ', "T") + ":00", "zone": zone(end)? })) };
    // Under the same number there may be the flight of another day.
    if hour(here)?["local"].as_str()?.get(..10)? != plan.local.date().to_string() { return None }
    let out: Fields = vec![(here.into(), hour(here)?), (there.into(), hour(there)?)];
    let answer = live::read(&words, &with(out.clone())?, now)?;
    Some((out, answer))
}

/// A flight that was found by its number alone.
pub struct Found { pub id: String, pub from: &'static str, pub to: String, pub leaves: Timestamp, pub fields: Fields, pub answer: Option<Value> }
/// That of today, and how many questions it took. The service may speak of the one of the day before: once that is over, the board of the airport it leaves tells of today's.
pub async fn find(key: Key, number: String, now: Timestamp) -> (Result<Option<Found>, Trouble>, u64) {
    let said = match live::sky(&key, &format!("flight_status/{number}")).await { Ok(Some(v)) => v, Ok(None) => return (Ok(None), 1), Err(e) => return (Err(e), 1) };
    let Some(f) = found(&said, &number, now) else { return (Ok(None), 1) };
    if !is_over(&f, now) { return (Ok(Some(f)), 1) }
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    let rows = match left(key, f.from.into(), now, now).await { Ok(r) => r, Err(e) => { log::warn!("the board for a flight: {e:?}"); return (Ok(Some(f)), 2) } };
    (Ok(Some(of_today(&rows, &number, f, now))), 2)
}
fn is_over(f: &Found, now: Timestamp) -> bool {
    let day = |t: Timestamp| airports::airport(f.from).and_then(|a| TimeZone::get(a.zone).ok()).map(|z| z.to_datetime(t).date());
    // No flight takes twenty hours: one that is said to be on its way since then has landed.
    day(f.leaves) < day(now) && (now.duration_since(f.leaves).as_hours() >= 20 || f.answer.as_ref().is_none_or(|a| a["status"] != "EnRoute"))
}
fn of_today(rows: &[Row], number: &str, old: Found, now: Timestamp) -> Found {
    let Some(zone) = airports::airport(old.from).and_then(|a| TimeZone::get(a.zone).ok()) else { return old };
    let Some(r) = rows.iter().find(|r| r.plan.date() >= zone.to_datetime(now).date() && (r.number == number || r.also.iter().any(|a| a == number))) else { return old };
    let Ok(leaves) = zone.to_timestamp(r.plan) else { return old };
    Found { id: id(r, old.from), from: old.from, to: r.code.clone(), leaves, fields: fields(r, old.from, false), answer: None }
}
fn found(said: &Value, asked: &str, now: Timestamp) -> Option<Found> {
    let port = |end: &str| airports::airport(said[end]["airport"].as_str()?.split_whitespace().next()?);
    let (from, to) = (port("departure")?, port("arrival")?);
    let number = said["flight_number"].as_str().and_then(flight_number).unwrap_or_else(|| asked.into());
    let zone = TimeZone::get(from.zone).ok()?;
    let d = &said["departure"];
    let plan = date(d["scheduled_date"].as_str()?, zone.to_datetime(now).date())?.to_datetime(d["scheduled_time"].as_str()?.parse().ok()?);
    let row = Row { plan, at: None, state: State::Planned, code: to.code.into(), town: String::new(), number, airline: String::new(), also: vec![] };
    let mut all = fields(&row, from.code, false);
    let answer = more(said, &made(&all)?, now).map(|(hours, answer)| { for h in hours { all.retain(|f| f.0 != h.0); all.push(h) } answer });
    Some(Found { id: id(&row, from.code), from: from.code, to: to.code.into(), leaves: zone.to_timestamp(plan).ok()?, fields: all, answer })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn side(rows: &[(&str, &str, &str, &str, &str)]) -> Value { json!({ "flights": rows.iter().map(|(day, time, number, to, status)| json!({ "Date": day, "Time": time, "Flight": number, "IATA": to, "Destination": to, "Airline": "Some Air", "Status": status, "Codeshares": [{ "Flight": "YY1" }] })).collect::<Vec<_>>() }) }
    #[test]
    fn a_board_is_asked_for_by_the_clock_there() {
        let at = |t: &str| t.parse::<Timestamp>().unwrap().as_second();
        assert_eq!(question("departures", "SFO", at("2030-03-01T05:00:00Z")), format!("schedules/departures?iata=SFO&ts={}", at("2030-02-28T21:00:00Z") * 1000));
        assert_eq!(question("arrivals", "LIN", at("2030-07-01T10:00:00Z")), format!("schedules/arrivals?iata=LIN&ts={}", at("2030-07-01T12:00:00Z") * 1000));
    }
    #[test]
    fn a_number_is_found_however_it_is_typed() {
        for (typed, is) in [("ec5427", Some("EC5427")), ("EC 5427", Some("EC5427")), ("u2-8350", Some("U28350")), ("ity1765", Some("AZ1765")), ("6e12a", Some("6E12A")), ("lin", None), ("roma 2024", None), ("2024", None), ("ec", None), ("ec54271", None), ("milano", None)] { assert_eq!(flight_number(typed).as_deref(), is, "{typed}") }
    }
    #[test]
    fn a_flight_is_found_by_its_number_and_that_of_yesterday_leads_to_todays() {
        let said = |day: &str, status: &str| json!({ "flight_number": "XX8", "status": status, "departure": { "airport": "LIN \u{2022} Milan", "scheduled_time": "11:00", "scheduled_date": day }, "arrival": { "airport": "BRU \u{2022} Brussels", "scheduled_time": "12:30", "scheduled_date": day } });
        let now = NOW.parse().unwrap();
        let f = found(&said("1 Mar", "Scheduled"), "XX8", now).unwrap();
        assert_eq!((f.id.as_str(), f.from, f.to.as_str(), f.answer.is_some(), is_over(&f, now)), ("flight:board-XX8-2030-03-01-LIN", "LIN", "BRU", true, false));
        let hour = |k: &str| f.fields.iter().find(|x| x.0 == k).unwrap().1["local"].clone();
        assert_eq!((hour("departs"), hour("arrives")), (json!("2030-03-01T11:00:00"), json!("2030-03-01T12:30:00")));
        let old = found(&said("28 Feb", "Landed 12:20"), "XX8", now).unwrap();
        assert!(is_over(&old, now));
        assert_eq!(of_today(&board().sides[0], "XX8", old, now).id, f.id);
        assert!(found(&json!({}), "XX8", now).is_none());
    }
    const NOW: &str = "2030-03-01T09:00:00Z"; // ten in Milan
    fn board() -> Board {
        let out = side(&[("1 Mar", "08:10", "EC100", "AMS", "Departed 08:25"), ("1 Mar", "08:10", "U2100", "AMS", "Scheduled"), ("1 Mar", "08:30", "XX2", "FCO", "Departed 09:15"), ("1 Mar", "09:00", "XX3", "FCO", "Cancelled"), ("1 Mar", "09:10", "XX4", "CDG", "Scheduled"),
            ("1 Mar", "09:20", "XX5", "LHR", "Estimated 09:30"), ("1 Mar", "09:30", "XX6", "OSL", "Departed 09:35"), ("1 Mar", "09:55", "XX7", "LIS", "Departed 10:20"), ("1 Mar", "11:00", "XX8", "BRU", "Scheduled"), ("1 Mar", "23:50", "XX9", "BRU", "Estimated 00:20")]);
        read(&out, &side(&[("1 Mar", "09:30", "XX11", "OSL", "Landed 11:00"), ("1 Mar", "09:40", "XX12", "OSL", "Landed 09:35")]), "LIN", NOW.parse().unwrap()).unwrap()
    }
    #[test]
    fn a_flight_found_by_its_plane_has_one_line_or_none() {
        let at = |t: &str| format!("2030-03-01T{t}:00").parse::<DateTime>().unwrap();
        let row = |number: &str, code: &str, plan: &str, gone: Option<&str>| Row { plan: at(plan), at: gone.map(at), state: if gone.is_some() { State::Gone } else { State::Planned }, code: code.into(), town: String::new(), number: number.into(), airline: String::new(), also: vec!["LH9001".into()] };
        let all = [row("SK689", "LIN", "09:20", Some("09:40")), row("SK691", "LIN", "10:00", None), row("SK6023", "MXP", "09:30", Some("09:41")), row("EC5405", "LIN", "09:30", Some("09:44")), row("FR10", "BVA", "09:20", Some("09:38")), row("FR12", "BVA", "09:35", Some("09:45"))];
        let find = |n: &str, brand: &str, to: Option<&str>| line_of(&all, n, brand, to, at("09:43")).map(|r| r.number.as_str());
        assert_eq!((find("SAS63Z", "SK", Some("LIN")), find("SAS63Z", "SK", None), find("SK6023", "SK", None)), (Some("SK689"), None, Some("SK6023")));
        // A sister of the same brand. Two that fit, one that is not there, and a number that all of them share.
        assert_eq!((find("EZY1A", "U2", Some("LIN")), find("RYR1A", "FR", Some("BVA")), find("KLM1A", "KL", Some("LIN")), find("LH9001", "LH", None)), (Some("EC5405"), None, None, None));
    }
    #[test]
    fn a_board_is_read_and_says_each_flight_once() {
        let b = board(); let out = &b.sides[0];
        assert_eq!((out.len(), out[0].number.as_str(), out[0].carrier(), out[0].state), (9, "EC100", "EC", State::Gone));
        assert_eq!(["U25405", "VJT440", "W61", "AZ218", "X"].map(code_of), ["U2", "VJT", "W6", "AZ", ""]);
        // Off the runway a quarter of an hour after its time: it left the gate as planned.
        assert_eq!(out.iter().map(|r| r.late()).collect::<Vec<_>>(), [Some(0), Some(30), None, None, Some(10), Some(5 - TAXI).map(|m| m.max(0)), Some(25), None, Some(30)]);
        assert_eq!((out[8].at.unwrap().to_string().as_str(), out[6].state, b.sides[1][0].state, b.sides[1][1].late()), ("2030-03-02T00:20:00", State::Expected, State::Expected, Some(-5)));
        // One that was expected half an hour ago and never left is no longer of use.
        assert_eq!(out[b.first(false, NOW.parse().unwrap())].number, "XX7");
    }
    #[test]
    fn how_late_things_run_is_counted_from_what_is_known() {
        let b = board();
        // 0, 30, cancelled, 40 by now, 0, 25; of the one that says nothing, nothing.
        assert_eq!(b.index(false, NOW.parse().unwrap()), Some(Index { value: 215. / 6. / 12., average: 36, flights: 6, late: 3, cancelled: 1 }));
        assert_eq!(b.index(true, NOW.parse().unwrap()), None, "two are too few");
    }
    #[test]
    fn a_flight_of_the_board_is_shown_like_ones_own() {
        let b = board();
        let row = &b.sides[0][4];
        let f = made(&fields(row, "LIN", false)).unwrap();
        assert_eq!((id(row, "LIN").as_str(), f.text("from"), f.text("to"), looked_at(&f)), ("flight:board-XX5-2030-03-01-LIN", Some("place:LIN"), Some("place:LHR"), true));
        assert!(lacks_an_hour(&f, NOW.parse().unwrap()) && !lacks_an_hour(&f, "2030-03-03T09:00:00Z".parse().unwrap()));
        let reply = |day: &str| json!({ "status": "Scheduled", "departure": { "airport": "LIN • Milan", "scheduled_time": "09:20", "scheduled_date": day, "actual_time": "--:--", "actual_date": "", "terminal": "T0", "gate": "A18", "checkin": "8" },
            "arrival": { "airport": "LHR • London", "scheduled_time": "10:30", "scheduled_date": day, "estimated_time": "10:41", "estimated_date": day, "terminal": "5", "gate": "--", "baggage": "3" } });
        let (hours, answer) = more(&reply("1 Mar"), &f, NOW.parse().unwrap()).unwrap();
        let known = made(&fields(row, "LIN", false).into_iter().chain(hours.clone()).collect()).unwrap();
        assert!(!lacks_an_hour(&known, NOW.parse().unwrap()) && known.get("from_gate").is_none(), "an answer stays an answer");
        let f = made(&hours.into_iter().chain(answer["fields"].as_object().unwrap().clone()).collect()).unwrap();
        assert_eq!((f.text("from_gate"), f.text("to_terminal"), f.text("belt"), f.moment("arrives").unwrap().zone.as_deref()), (Some("A18"), Some("5"), Some("3"), Some("Europe/London")));
        // It does not say when it is expected to leave: what the board said is not touched.
        assert_eq!((f.get("departs_expected"), f.moment("arrives_expected").unwrap().local.to_string()), (None, "2030-03-01T10:41:00".into()));
        assert!(more(&reply("28 Feb"), &made(&fields(row, "LIN", false)).unwrap(), NOW.parse().unwrap()).is_none());
    }
    #[test]
    fn a_board_is_kept_for_a_while_on_the_device() {
        let folder = std::env::temp_dir().join(format!("tripview-boards-{}", std::process::id()));
        let now: Timestamp = NOW.parse().unwrap();
        keep(&folder, "LIN", &[side(&[("1 Mar", "09:20", "XX5", "LHR", "Scheduled")]), side(&[])], now).unwrap();
        assert_eq!(kept(&folder, "LIN", now + jiff::Span::new().hours(1)).unwrap().sides[0].len(), 1);
        assert!(kept(&folder, "LIN", now + jiff::Span::new().hours(4)).is_none() && kept(&folder, "OSL", now).is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
