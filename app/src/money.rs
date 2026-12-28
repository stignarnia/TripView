//! The money of each country, and what it is worth in the user's own: from the European Central Bank, which gives its reference rates to everyone, once each working day.
//! One file for the whole world is fetched: nothing says which money is wanted, or for which day. A trip that is over keeps the rates of the day it began, for good.
use crate::{data::Data, lacking::Why, words::{Language, language}};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};
use std::time::Duration;
use tripview_core::{airports, kinds::Shape};

pub const ANSWER: &str = "answer:money";
pub const CREDIT: &str = "European Central Bank";
pub const SITE: &str = "https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html";
/// The money the user counts in, the same on every device.
pub const HOME: &str = "setting:money";
const SERVICE: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
/// The same for each working day of the last 90, and since 1999: under 1 MB, packed.
const LATELY: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist-90d.xml";
const EVER: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.xml";
const FIRST: Date = jiff::civil::date(1999, 1, 4);
/// Money that is no more, the country, and the first day it had another. The bank gave a rate for all of them.
const ONCE: [(&str, &str, &str, &str, Date); 12] = {
    use jiff::civil::date;
    [("HR", "HRK", "Croatian Kuna", "kuna croata", date(2023, 1, 1)), ("BG", "BGN", "Bulgarian Lev", "lev bulgaro", date(2026, 1, 1)), ("LT", "LTL", "Lithuanian Litas", "litas lituano", date(2015, 1, 1)),
     ("LV", "LVL", "Latvian Lats", "lats lettone", date(2014, 1, 1)), ("EE", "EEK", "Estonian Kroon", "corona estone", date(2011, 1, 1)), ("SK", "SKK", "Slovak Koruna", "corona slovacca", date(2009, 1, 1)),
     ("CY", "CYP", "Cypriot Pound", "sterlina cipriota", date(2008, 1, 1)), ("MT", "MTL", "Maltese Lira", "lira maltese", date(2008, 1, 1)), ("SI", "SIT", "Slovenian Tolar", "tallero sloveno", date(2007, 1, 1)),
     ("RO", "ROL", "Old Romanian Leu", "vecchio leu rumeno", date(2005, 7, 1)), ("TR", "TRL", "Old Turkish Lira", "vecchia lira turca", date(2005, 1, 1)), ("GR", "GRD", "Greek Drachma", "dracma greca", date(2001, 1, 1))]
};
/// Those the bank gives a rate for.
pub const RATED: &str = "USD JPY CZK DKK GBP HUF PLN RON SEK CHF ISK NOK TRY AUD BRL CAD CNY HKD IDR ILS INR KRW MXN MYR NZD PHP SGD THB ZAR";
/// Minutes after which they are asked again, or where the user asks for it, and days after which they are not shown any more.
pub const FRESH: i64 = 24 * 60;
pub const PRESSED: i64 = 60;
const STALE: i64 = 10;
/// Days before a trip.
const AHEAD: i64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money { pub code: &'static str, english: &'static str, italian: &'static str }
impl Money { pub fn name(&self) -> &'static str { if language() == Language::Italian { self.italian } else { self.english } } }
/// That of a country, by its two letters. From Unicode's CLDR.
pub fn of(land: &str) -> Option<Money> {
    include_str!("money.tsv").lines().find_map(|l| { let mut c = l.split('\t'); let m = Money { code: c.next()?, english: c.next()?, italian: c.next()? }; c.next()?.split(' ').any(|x| x == land).then_some(m) })
}

/// By its code.
pub fn called(code: &str) -> Option<Money> { include_str!("money.tsv").lines().find_map(|l| { let mut c = l.split('\t'); let m = Money { code: c.next()?, english: c.next()?, italian: c.next()? }; (m.code == code).then_some(m) }) }

/// The countries where one stays on a trip: not those where one only changes planes.
pub fn lands(d: &Data, trip: &str) -> Vec<String> {
    let Some(t) = d.trip(trip) else { return vec![] };
    let items: Vec<_> = t.items.iter().filter_map(|i| d.get(i)).filter(|r| r.get("cancelled") != Some(&Value::Bool(true))).collect();
    let rides: Vec<_> = items.iter().filter(|r| d.shape(r) == Shape::Journey).collect();
    let stops = rides.iter().enumerate().filter(|(n, r)| match (d.ends(r), rides.get(n + 1).and_then(|r| d.begins(r))) { (Some(a), Some(b)) => a.day_only || b.day_only || b.order().duration_since(a.order()).as_hours() >= 6, _ => true }).filter_map(|(_, r)| r.text("to"));
    let mut out: Vec<String> = items.iter().filter_map(|r| r.text("place")).chain(stops).filter_map(|p| d.get(p).and_then(|r| r.text("country")).or_else(|| d.code(p).and_then(airports::airport).map(|a| a.country)).map(String::from)).collect();
    out.sort(); out.dedup();
    out
}

/// Whether to ask now: a trip under way or soon goes where the money is another, one that the bank knows.
/// `open`: the country of the airport whose page is open, whether a trip goes there or not.
pub fn due(d: &Data, now: Timestamp, today: Date, fresh: i64, open: Option<&str>) -> bool {
    let asked = d.get(ANSWER).and_then(|a| a.get("answer")?["asked"].as_str()?.parse::<Timestamp>().ok());
    asked.is_none_or(|t| now.duration_since(t).as_secs() >= fresh * 60)
        && (open.and_then(of).is_some_and(|m| foreign(d, m)) || d.trips.iter().filter(|t| near(d, &t.id, today)).any(|t| lands(d, &t.id).iter().filter_map(|l| of(l)).any(|m| foreign(d, m))))
}
fn foreign(d: &Data, m: Money) -> bool { m.code != home(d) && rated(m.code) }
/// The days whose rates a trip that is over still lacks.
pub fn long_ago(d: &Data, today: Date) -> Vec<Date> {
    let all: std::collections::BTreeSet<Date> = d.trips.iter().filter_map(|t| Some((t, began(d, &t.id, today).filter(|b| *b >= FIRST && d.get(&day_id(*b)).is_none())?)))
        .filter(|(t, day)| lands(d, &t.id).iter().filter_map(|l| then(l, *day)).any(|m| foreign(d, m))).map(|x| x.1).collect();
    all.into_iter().collect()
}
/// Whether the bank gives a rate for it, or did once.
pub fn rated(code: &str) -> bool { code == "EUR" || code == "RUB" || RATED.split(' ').any(|c| c == code) || ONCE.iter().any(|o| o.1 == code) }
/// That of a country on that day.
fn then(land: &str, day: Date) -> Option<Money> {
    match ONCE.iter().find(|o| o.0 == land && day < o.4) { Some(o) => Some(Money { code: o.1, english: o.2, italian: o.3 }), None => of(land) }
}
/// The user's own: the euro, unless another was chosen.
pub fn home(d: &Data) -> &str { d.get(HOME).and_then(|r| r.text("value")).filter(|c| rated(c)).unwrap_or("EUR") }
/// A trip that is over: the day it began, whose rates it keeps.
fn began(d: &Data, trip: &str, today: Date) -> Option<Date> { let t = d.trip(trip)?; t.end.or(t.start).filter(|e| *e < today)?; t.start }
fn day_id(day: Date) -> String { format!("answer:rates-{day}") }

/// A trip under way, or that begins soon.
pub fn near(d: &Data, trip: &str, today: Date) -> bool { d.trip(trip).is_some_and(|t| t.end.is_none_or(|e| e >= today) && t.start.is_some_and(|s| s <= today.saturating_add(jiff::Span::new().days(AHEAD)))) }

pub struct Worth { /** "100 DKK = 13.38 €" */ pub text: String, pub day: Date }
/// A money that is not the user's own, and what it is worth, or why that is not known.
pub struct Line { pub money: Money, pub worth: Result<Worth, Why> }
/// Of these countries, today. `near`: it is asked for.
pub fn now_of(d: &Data, lands: &[String], near: bool, now: Timestamp) -> Vec<Line> {
    let fresh = d.get(ANSWER).and_then(|r| r.get("answer")).filter(|a| a["day"].as_str().and_then(|x| x.parse::<Date>().ok()).is_some_and(|x| jiff::tz::TimeZone::UTC.to_datetime(now).date().duration_since(x).as_hours() <= STALE * 24));
    lines(d, lands.iter().filter_map(|l| of(l)), fresh, if near { Why::Again } else { Why::Early })
}
/// Of a trip: as it was when it began, once it is over.
pub fn of_trip(d: &Data, trip: &str, now: Timestamp, today: Date) -> Vec<Line> {
    let lands = lands(d, trip);
    let Some(day) = began(d, trip, today) else { return now_of(d, &lands, near(d, trip, today), now) };
    lines(d, lands.iter().filter_map(|l| then(l, day)), d.get(&day_id(day)).and_then(|r| r.get("answer")), if day < FIRST { Why::Unsaid } else { Why::Again })
}
fn lines(d: &Data, all: impl Iterator<Item = Money>, said: Option<&Value>, without: Why) -> Vec<Line> {
    let home = home(d);
    let rate = |code: &str| if code == "EUR" { Some(1.) } else { said?["rates"][code].as_f64() };
    let all: std::collections::BTreeSet<_> = all.filter(|m| m.code != home).collect();
    all.into_iter().map(|money| Line { money, worth: if !rated(money.code) { Err(Why::Unsaid) } else if let Some(a) = said {
        (|| Some(Worth { text: told(money.code, home, rate(money.code)? / rate(home)?)?, day: a["day"].as_str()?.parse().ok()? }))().ok_or(Why::Unsaid)
    } else { Err(without) } }).collect()
}
/// A round sum of it that is worth one or more of the user's own. `rate`: how much of it is one of those.
fn told(code: &str, home: &str, rate: f64) -> Option<String> {
    if !(rate.is_finite() && rate > 0.) { return None }
    let mut sum = 1u64; while (sum as f64) < rate && sum < 100_000_000 { sum *= 10 }
    let own = format!("{:.2}", sum as f64 / rate);
    Some(format!("{} {code} = {} {}", crate::words::thousands(sum), if language() == Language::Italian { own.replace('.', ",") } else { own }, if home == "EUR" { "€" } else { home }))
}

pub async fn ask(now: Timestamp) -> Result<Value, String> { read(&fetch(SERVICE).await?, now).ok_or_else(|| "not a list of rates".into()) }
/// All at once, in one file that is the same whatever is wanted of it.
pub async fn ask_long_ago(days: &[Date], today: Date, now: Timestamp) -> Result<Vec<(String, Value)>, String> {
    let lately = days.iter().all(|d| today.duration_since(*d).as_hours() < 80 * 24);
    read_long_ago(&fetch(if lately { LATELY } else { EVER }).await?, days, now).ok_or_else(|| "not the rates of those days".into())
}
async fn fetch(service: &str) -> Result<String, String> {
    use std::io::Read;
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(60)).redirect(reqwest::redirect::Policy::none()).user_agent("TripView").build().map_err(lost)?;
    let r = client.get(service).header("Accept-Encoding", "gzip").send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    let bytes = r.bytes().await.map_err(lost)?;
    let mut text = String::new();
    if bytes.starts_with(&[0x1f, 0x8b]) { flate2::read::GzDecoder::new(&bytes[..]).take(64 << 20).read_to_string(&mut text) } else { (&bytes[..]).take(64 << 20).read_to_string(&mut text) }.map_err(|e| e.to_string())?;
    Ok(text)
}
/// For each day its rates, or those of the last working day before it.
fn read_long_ago(text: &str, days: &[Date], now: Timestamp) -> Option<Vec<(String, Value)>> {
    let all: std::collections::BTreeMap<Date, &str> = text.match_indices("<Cube time").filter_map(|(at, _)| { let one = &text[at..]; let one = &one[..one.find("</Cube>")?]; Some((one.get(12..22)?.parse().ok()?, one)) }).collect();
    days.iter().map(|day| {
        let (said, one) = all.range(..=*day).next_back().filter(|(said, _)| day.duration_since(**said).as_hours() <= STALE * 24)?;
        let mut v = read(one, now)?; v["day"] = json!(said.to_string());
        Some((day_id(*day), v))
    }).collect()
}
fn read(text: &str, now: Timestamp) -> Option<Value> {
    let quoted = |t: &str, key: &str| { let t = t.split_once(key)?.1.trim_start().strip_prefix('=')?.trim_start(); let q = t.chars().next().filter(|c| ['\'', '"'].contains(c))?; t[1..].split(q).next().map(String::from) };
    let day: Date = quoted(text, "<Cube time")?.parse().ok()?;
    let rates: serde_json::Map<String, Value> = text.split("<Cube ").filter_map(|c| Some((quoted(c, "currency")?, json!(quoted(c, "rate")?.parse::<f64>().ok()?)))).collect();
    (!rates.is_empty()).then(|| json!({ "by": CREDIT, "asked": now.to_string(), "day": day.to_string(), "rates": rates }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    #[test]
    fn every_country_has_its_money() {
        for l in include_str!("countries.tsv").lines() { assert!(of(&l[..2]).is_some() || &l[..2] == "AQ", "{l}") }
        assert_eq!(["IT", "DK", "MA", "BG", "GB"].map(|l| of(l).unwrap().code), ["EUR", "DKK", "MAD", "EUR", "GBP"]);
        for c in RATED.split(' ') { assert!(include_str!("money.tsv").lines().any(|l| l.starts_with(c)), "{c}") }
    }
    #[test]
    fn money_is_asked_for_only_where_a_trip_needs_it() {
        let now: Timestamp = "2030-03-01T06:00:00Z".parse().unwrap(); let today: Date = "2030-03-01".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for p in ["LIN", "CPH", "OSL", "LIS"] { e.set(&format!("place:{p}"), "code", p)? }
            // Two hours in Copenhagen, then Oslo. The other trip never leaves the euro.
            for (id, t, a, b, x, y) in [("1", "1", "LIN", "CPH", "2030-03-04T08:00", "2030-03-04T10:00"), ("2", "1", "CPH", "OSL", "2030-03-04T12:00", "2030-03-04T13:00"), ("3", "2", "LIN", "LIS", "2030-03-02T08:00", "2030-03-02T11:00")] {
                let at = |t: &str| json!({ "local": t, "zone": "Europe/Oslo" });
                for (k, v) in [("trip", json!(format!("trip:{t}"))), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("departs", at(x)), ("arrives", at(y))] { e.set(&format!("flight:{id}"), k, v)? }
            }
            e.set("trip:1", "name", "North")?; e.set("trip:2", "name", "South")
        }).unwrap();
        let folder = std::env::temp_dir().join(format!("tripview-money-{}", std::process::id()));
        let d = Data::from(&s, folder.clone()).unwrap();
        assert_eq!((lands(&d, "trip:1"), lands(&d, "trip:2")), (vec!["NO".to_string()], vec!["PT".to_string()]));
        assert!(due(&d, now, today, FRESH, None) && !due(&d, now, "2030-01-01".parse().unwrap(), FRESH, None) && !due(&d, now, "2030-04-01".parse().unwrap(), FRESH, None));
        let raw = "<Cube><Cube time='2030-02-28'><Cube currency='NOK' rate='10.6640'/><Cube currency='GBP' rate='0.83718'/></Cube></Cube>";
        s.edit(|e| e.set(ANSWER, "answer", read(raw, now).unwrap())).unwrap();
        let d = Data::from(&s, folder).unwrap();
        assert!(!due(&d, now, today, FRESH, None) && due(&d, now + Duration::from_secs(86400), today, FRESH, None));
        let one = |d: &Data, land: &str, now| now_of(d, &[land.to_string()], true, now).pop().map(|l| l.worth.map(|w| (w.text, w.day.to_string())));
        assert_eq!(one(&d, "NO", now).unwrap().unwrap().1, "2030-02-28");
        assert_eq!((one(&d, "NO", "2030-03-20T00:00:00Z".parse().unwrap()), one(&d, "MA", now), one(&d, "PT", now)), (Some(Err(Why::Again)), Some(Err(Why::Unsaid)), None));
        // One who counts in crowns: they are not foreign any more, and the euro is.
        let mut other = s; other.edit(|e| e.set(HOME, "value", "NOK")).unwrap(); let d = Data::from(&other, std::env::temp_dir()).unwrap();
        assert!(one(&d, "NO", now).is_none() && one(&d, "PT", now).unwrap().unwrap().0.starts_with("1 EUR = 10") && one(&d, "GB", now).unwrap().unwrap().0.starts_with("1 GBP = 12"));
        assert!(read("<html>busy</html>", now).is_none());
        assert!(told("NOK", "EUR", 10.664).unwrap().starts_with("100 NOK = 9") && told("GBP", "EUR", 0.83718).unwrap().starts_with("1 GBP = 1") && told("X", "EUR", 0.).is_none());
    }
    #[test]
    fn a_trip_that_is_over_keeps_the_rates_of_its_first_day() {
        let now: Timestamp = "2030-03-01T06:00:00Z".parse().unwrap(); let today: Date = "2030-03-01".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for p in ["LIN", "ZAG", "OSL", "LIS"] { e.set(&format!("place:{p}"), "code", p)? }
            // Croatia before and after its euro, Norway, a trip too old for the bank, and one that is not over.
            for (t, to, day) in [("1", "ZAG", "2022-05-01"), ("2", "ZAG", "2024-05-05"), ("3", "OSL", "2024-05-05"), ("4", "OSL", "1998-05-05"), ("5", "OSL", "2030-03-01")] {
                let at = |h: &str| json!({ "local": format!("{day}T{h}"), "zone": "Europe/Oslo" });
                for (k, v) in [("trip", json!(format!("trip:{t}"))), ("from", json!("place:LIN")), ("to", json!(format!("place:{to}"))), ("departs", at("08:00")), ("arrives", at("10:00"))] { e.set(&format!("flight:{t}"), k, v)? }
                e.set(&format!("trip:{t}"), "name", "North")?;
            }
            Ok(())
        }).unwrap();
        let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        let d = open(&s); let days = long_ago(&d, today);
        assert_eq!(days.iter().map(Date::to_string).collect::<Vec<_>>(), ["2022-05-01", "2024-05-05"]);
        let why = |d: &Data, t: &str| of_trip(d, t, now, today).pop().map(|l| (l.money.code, l.worth.map(|w| (w.text, w.day.to_string()))));
        assert_eq!((why(&d, "trip:1"), why(&d, "trip:2"), why(&d, "trip:4")), (Some(("HRK", Err(Why::Again))), None, Some(("NOK", Err(Why::Unsaid)))));
        // Both are Sundays: Friday counts. The newest is first in the file.
        let raw = "<Cube><Cube time=\"2024-05-06\"><Cube currency=\"NOK\" rate=\"9\"/></Cube><Cube time=\"2024-05-03\"><Cube currency=\"NOK\" rate=\"12.5\"/></Cube><Cube time=\"2022-04-29\"><Cube currency=\"HRK\" rate=\"8\"/></Cube></Cube>";
        assert!(read_long_ago(raw, &["2021-01-01".parse().unwrap()], now).is_none());
        let got = read_long_ago(raw, &days, now).unwrap();
        s.edit(|e| { for (id, v) in got { e.set(&id, "answer", v)? } Ok(()) }).unwrap();
        let d = open(&s); let said = |t: &str| why(&d, t).unwrap().1.unwrap();
        assert!(long_ago(&d, today).is_empty() && said("trip:1").0.starts_with("10 HRK = 1") && said("trip:3").0.starts_with("100 NOK = 8"));
        assert_eq!((said("trip:1").1, said("trip:3").1), ("2022-04-29".into(), "2024-05-03".into()));
    }
    #[test]
    #[ignore = "asks the bank"]
    fn the_bank_answers() {
        let days = ["2002-08-10", "2022-05-01", "2024-05-05"].map(|d| d.parse().unwrap());
        for (id, v) in tokio::runtime::Runtime::new().unwrap().block_on(ask_long_ago(&days, "2026-12-28".parse().unwrap(), Timestamp::now())).unwrap() { println!("{id} {v}") }
    }
}
