//! The money of each country, and what it is worth in euros: from the European Central Bank, which gives its reference rates to everyone, once each working day.
//! One file for the whole world is fetched: nothing says which money is wanted.
use crate::{data::Data, words::{Language, language}};
use jiff::{Timestamp, civil::Date};
use serde_json::{Value, json};
use std::time::Duration;
use tripview_core::{airports, kinds::Shape};

pub const ANSWER: &str = "answer:money";
pub const CREDIT: &str = "European Central Bank";
pub const SITE: &str = "https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html";
const SERVICE: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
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
        && (open.and_then(of).is_some_and(|m| rated(m.code)) || d.trips.iter().filter(|t| near(d, &t.id, today)).any(|t| lands(d, &t.id).iter().filter_map(|l| of(l)).any(|m| rated(m.code))))
}
/// Whether the bank gives a rate for it.
pub fn rated(code: &str) -> bool { RATED.split(' ').any(|c| c == code) }
/// A trip under way, or that begins soon.
pub fn near(d: &Data, trip: &str, today: Date) -> bool { d.trip(trip).is_some_and(|t| t.end.is_none_or(|e| e >= today) && t.start.is_some_and(|s| s <= today.saturating_add(jiff::Span::new().days(AHEAD)))) }

pub struct Worth { /** "100 DKK = 13.38 €" */ pub text: String, pub day: Date }
pub fn worth(d: &Data, code: &str, now: Timestamp) -> Option<Worth> {
    let a = d.get(ANSWER)?.get("answer")?;
    let day: Date = a["day"].as_str()?.parse().ok()?;
    if jiff::tz::TimeZone::UTC.to_datetime(now).date().duration_since(day).as_hours() > STALE * 24 { return None }
    Some(Worth { text: told(code, a["rates"][code].as_f64()?)?, day })
}
/// A round sum of it that is worth a euro or more. `rate`: how much of it is one euro.
fn told(code: &str, rate: f64) -> Option<String> {
    if !(rate.is_finite() && rate > 0.) { return None }
    let mut sum = 1u64; while (sum as f64) < rate && sum < 1_000_000 { sum *= 10 }
    let euro = format!("{:.2}", sum as f64 / rate);
    Some(format!("{sum} {code} = {} €", if language() == Language::Italian { euro.replace('.', ",") } else { euro }))
}

pub async fn ask(now: Timestamp) -> Result<Value, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(25)).redirect(reqwest::redirect::Policy::none()).user_agent("TripView").build().map_err(lost)?;
    let r = client.get(SERVICE).send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    read(&r.text().await.map_err(lost)?, now).ok_or_else(|| "not a list of rates".into())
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
        assert_eq!(worth(&d, "NOK", now).unwrap().day.to_string(), "2030-02-28");
        assert!(worth(&d, "NOK", "2030-03-20T00:00:00Z".parse().unwrap()).is_none() && worth(&d, "MAD", now).is_none());
        assert!(read("<html>busy</html>", now).is_none());
        assert!(told("NOK", 10.664).unwrap().starts_with("100 NOK = 9") && told("GBP", 0.83718).unwrap().starts_with("1 GBP = 1") && told("X", 0.).is_none());
    }
}
