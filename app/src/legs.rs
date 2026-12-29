//! A flight that lands on the way and goes on under the same number: Dubai, Athens, Newark. No service says so: each speaks of one leg as if it were all.
//! The way of a number is in the list of Virtual Radar Server (`routes.rs`), and it counts only where the flight itself agrees with it.
//! A ticket that names only both ends becomes the legs that are really flown, once a service has said the hours at the stop: all else in the app knows a flight as one leg.
use crate::{board::{self, Row}, data::Data, edit::Step, live::{self, Key, Trouble}};
use jiff::{Timestamp, ToSpan, civil::DateTime};
use serde_json::{Value, json};
use tripview_core::{Record, airports::{self, Airport}};

/// What is known of the way of a flight: `{"asked": …, "route": ["DXB", "ATH", "EWR"], "cut": true}`. Empty: it has no stop, or the list does not know it.
pub fn id(flight: &str) -> String { format!("answer:legs-{}", flight.trim_start_matches("flight:")) }
/// When it is landed at the stop, and when it goes on.
pub type Hours = (Value, Value);

/// Whether a flight between these two may be on that way: one leg of it, or several.
pub fn holds(route: &[&str], from: &str, to: &str) -> bool {
    let at = |c: &str| route.iter().position(|r| *r == c);
    let twice = (1..route.len()).any(|n| route[..n].contains(&route[n]));
    route.len() > 2 && !twice && at(from).zip(at(to)).is_some_and(|(a, b)| a < b)
}
fn plain(n: &str) -> String { n.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase() }

impl Data {
    /// All the airports of the way, if it has a stop.
    pub fn route_of(&self, r: &Record) -> Vec<&'static Airport> {
        let ends = || Some((self.airport(r.text("from")?)?.code, self.airport(r.text("to")?)?.code));
        let said = self.get(&id(&r.id)).and_then(|a| a.get("answer")).and_then(|a| a["route"].as_array());
        let route: Vec<&str> = said.into_iter().flatten().filter_map(Value::as_str).collect();
        if !ends().is_some_and(|(a, b)| holds(&route, a, b)) { return vec![] }
        route.into_iter().filter_map(airports::airport).collect()
    }
    /// Where it lands in between, though it is written as one: such as Athens, on a ticket from Dubai to Newark.
    pub fn via(&self, r: &Record) -> Vec<&'static Airport> {
        let route = self.route_of(r);
        let at = |k: &str| { let c = self.airport(r.text(k)?)?.code; route.iter().position(|a| a.code == c) };
        match (at("from"), at("to")) { (Some(a), Some(b)) => route[a + 1..b].to_vec(), _ => vec![] }
    }
    /// Whether one stays with the same flight from one leg to the next.
    pub fn same_flight(&self, a: &Record, b: &Record) -> bool { a.kind() == "flight" && b.kind() == "flight" && a.text("to") == b.text("from") && self.number(a).is_some_and(|n| self.number(b).is_some_and(|m| plain(&n) == plain(&m))) }
    /// The leg of this flight between those two, if it is among the records.
    pub fn leg_between(&self, r: &Record, from: &str, to: &str) -> Option<&Record> {
        let (n, at) = (plain(&self.number(r)?), self.begins(r).or_else(|| self.ends(r))?.order());
        self.flights().filter(|x| self.number(x).is_some_and(|m| plain(&m) == n) && x.text("from").and_then(|p| self.airport(p)).is_some_and(|a| a.code == from) && x.text("to").and_then(|p| self.airport(p)).is_some_and(|a| a.code == to))
            .filter(|x| self.begins(x).or_else(|| self.ends(x)).is_some_and(|m| m.order().duration_since(at).as_hours().abs() < 30)).min_by_key(|x| (board::looked_at(x), x.id != r.id))
    }
    /// A flight whose way was not looked up yet: the one that is open, else those still to come. The list tells how it is now, so old flights are not looked up.
    pub fn lacks_its_way(&self, open: Option<&str>, now: Timestamp) -> Option<&Record> {
        let wants = |r: &&Record| r.text("number").is_some() && self.get(&id(&r.id)).is_none() && ["from", "to"].iter().all(|k| r.text(k).is_some_and(|p| self.airport(p).is_some()))
            && self.begins(r).or_else(|| self.ends(r)).is_some_and(|m| now.duration_since(m.order()).as_hours() < 72);
        open.and_then(|i| self.get(i)).filter(|r| r.kind() == "flight").filter(wants).or_else(|| self.flights().filter(|r| r.text("trip").is_some()).filter(wants).min_by_key(|r| self.begins(r).map(|m| m.order())))
    }
    /// One that is still written as one, and was not put together again by the user.
    pub fn to_cut(&self, r: &Record) -> Vec<&'static Airport> { if self.get(&id(&r.id)).is_some_and(|a| a.get("answer").is_some_and(|a| a["cut"] == true)) { vec![] } else { self.via(r) } }
}

/// The hours at every stop. Like `live::ask`, with how often it asked and what the service says is left.
pub async fn ask(key: Key, flight: Record, via: Vec<&'static Airport>, numbers: Vec<String>, now: Timestamp) -> (Result<Option<Vec<Hours>>, Trouble>, u64, Option<Value>) {
    let (mut asked, mut left) = (0, None);
    for n in numbers {
        if asked > 0 { tokio::time::sleep(std::time::Duration::from_millis(1100)).await }
        asked += 1;
        let got = if key.shop().service == "skylink" { by_boards(&key, &plain(&n), &flight, &via, now, &mut asked).await } else { live::legs(&key, &n, &flight, now, &mut left).await.map(|r| hours(&r, &flight, &via)) };
        match got { Ok(None) => {} other => return (other, asked, left) }
    }
    (Ok(None), asked, left)
}
/// Out of an answer that has every leg.
fn hours(reply: &Value, flight: &Record, via: &[&'static Airport]) -> Option<Vec<Hours>> {
    let code = |k: &str| flight.text(k)?.strip_prefix("place:").map(String::from);
    let ports: Vec<String> = [code("from")?].into_iter().chain(via.iter().map(|a| a.code.to_string())).chain([code("to")?]).collect();
    let at = |v: &Value| v["scheduledTime"]["local"].as_str()?.get(..16)?.replace(' ', "T").parse::<DateTime>().ok();
    let mut after = flight.moment("departs")?.local.date().to_datetime(jiff::civil::Time::midnight());
    let mut legs = vec![];
    for w in ports.windows(2) {
        let leg = reply.as_array()?.iter().filter(|f| f["departure"]["airport"]["iata"] == *w[0] && f["arrival"]["airport"]["iata"] == *w[1])
            .filter_map(|f| Some((at(&f["departure"])?, at(&f["arrival"])?))).filter(|l| l.0 >= after && l.0 < after + 30.hours()).min()?;
        after = leg.1; legs.push(leg);
    }
    Some(legs.windows(2).zip(via).map(|(w, a)| (moment(w[0].1, a), moment(w[1].0, a))).collect())
}
fn moment(at: DateTime, there: &Airport) -> Value { json!({ "local": at.to_string(), "zone": there.zone }) }
/// SkyLink speaks of the leg that is flown now. When it goes on is on the board of the stop. With two stops it cannot be told.
async fn by_boards(key: &Key, number: &str, flight: &Record, via: &[&'static Airport], now: Timestamp, asked: &mut u64) -> Result<Option<Vec<Hours>>, Trouble> {
    let [stop] = via else { return Ok(None) };
    let Some(said) = live::sky(key, &format!("flight_status/{number}")).await? else { return Ok(None) };
    let Some(comes) = lands(&said, flight, stop) else { return Ok(None) };
    let Some(from) = zoned(comes, stop) else { return Ok(None) };
    let (row, n) = seek(key, stop.code, false, number, from, now).await?;
    *asked += n;
    Ok(row.filter(|r| flight.text("to") == Some(&format!("place:{}", r.code))).map(|r| vec![(moment(comes, stop), moment(r.plan, stop))]))
}
fn zoned(at: DateTime, a: &Airport) -> Option<Timestamp> { jiff::tz::TimeZone::get(a.zone).ok()?.to_timestamp(at).ok() }
/// When it is to land at the stop, if that is the leg of this day it speaks of.
fn lands(said: &Value, flight: &Record, stop: &Airport) -> Option<DateTime> {
    let port = |end: &str| said[end]["airport"].as_str()?.split_whitespace().next();
    let plan = flight.moment("departs")?.local.date();
    let at = |end: &str| Some(board::date(said[end]["scheduled_date"].as_str()?, plan)?.to_datetime(said[end]["scheduled_time"].as_str()?.parse().ok()?));
    (flight.text("from")?.strip_prefix("place:") == port("departure") && port("arrival") == Some(stop.code) && at("departure")?.date() == plan).then(|| at("arrival"))?
}
/// Its line on a board, from that moment on. A board of a large airport holds little more than an hour, so it may take several questions: four at most.
pub async fn seek(key: &Key, code: &str, arrivals: bool, number: &str, from: Timestamp, now: Timestamp) -> Result<(Option<Row>, u64), Trouble> {
    let (mut from, end, mut asked) = (from.as_second(), from.as_second() + 7 * 3600, 0);
    while asked < 4 && from < end {
        asked += 1;
        let side = if arrivals { "arrivals" } else { "departures" };
        let Some(said) = live::sky(key, &board::question(side, code, from)).await? else { break };
        let Some((rows, _)) = board::rows_of(&said, code, now) else { break };
        if let Some(r) = rows.iter().find(|r| r.number == number || r.also.iter().any(|a| a == number)) { return Ok((Some(r.clone()), asked)) }
        let Some(last) = rows.last().and_then(|r| zoned(r.plan, airports::airport(code)?)) else { break };
        if last.as_second() <= from { break }
        from = last.as_second();
    }
    Ok((None, asked))
}

/// Where to look for the hour that is missing: which airport, whether among its arrivals, and from when on. As the crow flies, at the speed of a jet: an hour before that.
fn missing_end(flight: &Record) -> Option<(&'static Airport, &'static str, bool, &'static str, Timestamp)> {
    let port = |k: &str| airports::airport(flight.text(k)?.strip_prefix("place:")?);
    let (from, to) = (port("from")?, port("to")?);
    let hour = |k: &str| flight.moment(k).filter(|m| !m.day_only).and_then(|m| m.instant());
    let flies = jiff::SignedDuration::from_mins((airports::distance([from.lon, from.lat], [to.lon, to.lat]) / 850. * 60.) as i64 + 30);
    let early = jiff::SignedDuration::from_mins(60);
    match (hour("departs"), hour("arrives")) { (Some(t), None) => Some((to, from.code, true, "arrives", t + flies - early)), (None, Some(t)) => Some((from, to.code, false, "departs", t - flies - early)), _ => None }
}
/// The hour that neither the board it was found on nor the service says, for it speaks of another leg: it is on the board of the airport at the other end.
pub async fn other_hour(key: &Key, flight: &Record, now: Timestamp) -> Result<(Option<(String, Value)>, u64), Trouble> {
    let (Some((there, other, arrivals, field, from)), Some(number)) = (missing_end(flight), flight.text("number").map(plain)) else { return Ok((None, 0)) };
    let (row, asked) = seek(key, there.code, arrivals, &number, from, now).await?;
    Ok((row.filter(|r| r.code == other).map(|r| (field.into(), moment(r.plan, there))), asked))
}

/// What belongs to the end of a flight, and goes with its last leg.
const LANDING: [&str; 7] = ["to", "to_terminal", "to_gate", "belt", "arrives", "arrived", "landed"];
/// `r`: as it is in the store, without what the services said, for that is never copied.
/// One flight becomes its legs: the first stays what it was, but ends at the stop. The others have the same travellers, seats and booking.
pub fn cut(d: &Data, r: &Record, via: &[&'static Airport], hours: &[Hours]) -> Vec<Step> {
    let mut out = vec![];
    let route = d.get(&id(&r.id)).and_then(|a| a.get("answer")).cloned().unwrap_or(Value::Null);
    for a in via { crate::add::port(d, a, &mut out); }
    let place = |a: &Airport| json!(format!("place:{}", a.code));
    // The live answers are about another flight now.
    out.extend(live::SERVICES.iter().map(|s| live::answer_id(&r.id, s)).filter(|a| d.get(a).is_some()).map(Step::Delete));
    let early = ["departs", "from_terminal", "from_gate", "check_in", "departed", "took_off"];
    for n in 0..via.len() {
        let leg = format!("{}-leg{}", r.id, n + 2);
        out.push(Step::Create(leg.clone()));
        for (k, v) in r.fields().filter(|k| *k != "from" && !early.contains(k) && !LANDING.contains(k)).filter_map(|k| Some((k, r.get(k)?))) { out.push(Step::Set(leg.clone(), k.into(), v.clone())) }
        out.push(Step::Set(leg.clone(), "from".into(), place(via[n]))); out.push(Step::Set(leg.clone(), "departs".into(), hours[n].1.clone()));
        if n + 1 < via.len() { out.push(Step::Set(leg.clone(), "to".into(), place(via[n + 1]))); out.push(Step::Set(leg.clone(), "arrives".into(), hours[n + 1].0.clone())) }
        else { for k in LANDING { if let Some(v) = r.get(k) { out.push(Step::Set(leg.clone(), k.into(), v.clone())) } } }
        out.push(Step::Set(id(&leg), "answer".into(), route.clone()));
    }
    for k in LANDING { if r.get(k).is_some() { out.push(Step::Set(r.id.clone(), k.into(), Value::Null)) } }
    out.push(Step::Set(r.id.clone(), "to".into(), place(via[0]))); out.push(Step::Set(r.id.clone(), "arrives".into(), hours[0].0.clone()));
    out
}

#[cfg(test)]
#[path = "legs_tests.rs"]
mod tests;
