//! The last days of a flight number: which gate it had, and how late it was. One question to AeroDataBox for a week, asked only when the button is pressed, for it costs three times another.
use crate::{data::Data, live::{self, Key, Trouble}};
use jiff::{Timestamp, ToSpan, civil::Date};
use serde_json::{Value, json};
use tripview_core::Record;

/// What such a question costs.
pub const UNITS: u64 = 6;
/// By its number and not by the flight, so one question serves every day of it and all its legs: `{"asked": …, "rows": [{"from": "DXB", "to": "ATH", "day": …, "gate": "C8", …}]}`.
pub fn id(number: &str) -> String { format!("answer:days-{number}") }

/// One day it flew. Minutes late, negative when early. `wheels`: of leaving only the take-off is known, so the way to the runway is in it.
#[derive(Debug, PartialEq)]
pub struct Row { pub day: Date, pub gate: Option<String>, pub gate_there: Option<String>, pub left: Option<i64>, pub came: Option<i64>, pub wheels: bool, pub cancelled: bool }

/// "A01,A02" is "A1/A2".
fn gate(v: &Value) -> Option<String> {
    let one = |g: &str| { let g = g.trim(); let at = g.find(|c: char| c.is_ascii_digit()).unwrap_or(g.len()); let (a, n) = g.split_at(at); let n = if n.len() > 1 { n.trim_start_matches('0') } else { n }; format!("{a}{n}") };
    let all: Vec<_> = v.as_str()?.split(',').map(one).filter(|g| g.chars().any(char::is_alphanumeric)).collect();
    (!all.is_empty()).then(|| all.join("/"))
}
/// What the service said, made small.
pub fn read(reply: &Value, now: Timestamp) -> Value {
    let at = |e: &Value, k: &str| e[k]["utc"].as_str().or(e[k]["local"].as_str()).and_then(|t| t.parse::<Timestamp>().ok());
    let late = |e: &Value| Some((at(e, "revisedTime").or_else(|| at(e, "runwayTime"))?.duration_since(at(e, "scheduledTime")?).as_secs() as f64 / 60.).round() as i64);
    let rows: Vec<Value> = reply.as_array().into_iter().flatten().filter_map(|f| {
        let (a, z) = (&f["departure"], &f["arrival"]);
        let day = a["scheduledTime"]["local"].as_str()?.get(..10)?;
        let wheels = at(a, "runwayTime").is_some_and(|w| at(a, "revisedTime").is_none_or(|r| w.duration_since(r).as_secs().abs() <= 60));
        Some(json!({ "from": a["airport"]["iata"].as_str()?, "to": z["airport"]["iata"].as_str()?, "day": day, "gate": gate(&a["gate"]), "gate_there": gate(&z["gate"]), "left": late(a), "came": late(z), "wheels": wheels,
            "cancelled": f["status"].as_str().is_some_and(|s| s.eq_ignore_ascii_case("canceled") || s.eq_ignore_ascii_case("cancelled")) }))
    }).collect();
    json!({ "asked": now.to_string(), "rows": rows })
}
/// The gate it had on more than half of the days one was said, or none, with how often, of how many days, and how many different ones there were.
pub fn usual<'a>(gates: impl Iterator<Item = &'a String>) -> Option<(Option<&'a str>, usize, usize, usize)> {
    let mut times = std::collections::BTreeMap::<&str, usize>::new();
    for g in gates { *times.entry(g).or_default() += 1 }
    let all: usize = times.values().sum();
    let (g, n) = times.iter().max_by_key(|t| t.1).map(|(g, n)| (*g, *n))?;
    // One day says nothing of what is usual.
    Some(((n * 2 > all && all > 1).then_some(g), n, all, times.len()))
}
/// Asks for the seven days before today.
pub async fn ask(key: Key, number: String, today: Date, left: &mut Option<Value>) -> Result<Value, Trouble> {
    let ago = |n: i64| today.saturating_sub(n.days());
    live::days(&key, &number, ago(7), ago(1), left).await
}

impl Data {
    /// What is known of the last days of this flight: when it was asked, and the days between these two airports, the newest first.
    pub fn last_days(&self, r: &Record) -> Option<(Timestamp, Vec<Row>)> {
        let answer = self.known_as(r, live::SHOPS.iter().find(|s| s.service == "aerodatabox")?).iter().find_map(|n| self.get(&id(n))?.get("answer"))?;
        let (from, to) = (self.airport(r.text("from")?)?.code, self.airport(r.text("to")?)?.code);
        let words = |v: &Value| v.as_str().map(String::from);
        let mut rows: Vec<Row> = answer["rows"].as_array()?.iter().filter(|x| x["from"] == from && x["to"] == to).filter_map(|x| Some(Row { day: x["day"].as_str()?.parse().ok()?, gate: words(&x["gate"]), gate_there: words(&x["gate_there"]), left: x["left"].as_i64(), came: x["came"].as_i64(), wheels: x["wheels"] == true, cancelled: x["cancelled"] == true })).collect();
        rows.sort_by_key(|x| std::cmp::Reverse(x.day));
        Some((answer["asked"].as_str()?.parse().ok()?, rows))
    }
    /// Whether its last days are of use: until a day after it left. What was asked around then stays.
    pub fn has_last_days(&self, r: &Record, now: Timestamp) -> bool {
        let Some(t) = crate::data::leaves(r).filter(|_| r.kind() == "flight" && r.text("number").is_some()) else { return false };
        t.duration_since(now).as_hours() > -24 || self.last_days(r).is_some_and(|(asked, _)| t.duration_since(asked).as_hours().abs() < 7 * 24)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    fn leg(day: &str, gate: &str, revised: &str, runway: &str) -> Value {
        json!({ "status": "Arrived", "departure": { "airport": { "iata": "OSL" }, "scheduledTime": { "utc": format!("{day} 09:00Z"), "local": format!("{day} 10:00+01:00") }, "revisedTime": { "utc": format!("{day} {revised}Z") }, "runwayTime": { "utc": format!("{day} {runway}Z") }, "gate": gate },
            "arrival": { "airport": { "iata": "LIS" }, "scheduledTime": { "utc": format!("{day} 13:00Z") }, "revisedTime": { "utc": format!("{day} 12:50Z") } } })
    }
    #[test]
    fn the_last_days_are_read_and_counted() {
        let now: Timestamp = "2030-03-10T08:00:00Z".parse().unwrap();
        let said = read(&json!([leg("2030-03-08", "A01,A02", "09:18", "09:18"), leg("2030-03-09", "A01,A02", "09:03", "09:20"), leg("2030-03-07", "B10", "09:00", "09:12")]), now);
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { e.set("flight:1", "number", "XX12")?; e.set("flight:1", "from", "place:OSL")?; e.set("flight:1", "to", "place:LIS")?; e.set("flight:1", "departs", json!({ "local": "2030-03-12T10:00:00", "zone": "Europe/Oslo" }))?; e.set(&id("XX12"), "answer", said) }).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap(); let r = d.get("flight:1").unwrap();
        let (_, rows) = d.last_days(r).unwrap();
        assert_eq!(rows.iter().map(|x| (x.day.day(), x.gate.as_deref(), x.left, x.came, x.wheels)).collect::<Vec<_>>(), [(9, Some("A1/A2"), Some(3), Some(-10), false), (8, Some("A1/A2"), Some(18), Some(-10), true), (7, Some("B10"), Some(0), Some(-10), false)]);
        assert_eq!(usual(rows.iter().filter_map(|x| x.gate.as_ref())), Some((Some("A1/A2"), 2, 3, 2)));
        assert_eq!(usual(["A1", "B2"].map(String::from).iter()).unwrap().0, None);
        assert_eq!(usual([].iter()), None);
        // What was asked for it stays on its page.
        assert!(d.has_last_days(r, now) && d.has_last_days(r, "2030-04-12T08:00:00Z".parse().unwrap()));
        s.edit(|e| e.delete(&id("XX12"))).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap(); let r = d.get("flight:1").unwrap();
        assert!(d.has_last_days(r, now) && !d.has_last_days(r, "2030-04-12T08:00:00Z".parse().unwrap()));
    }
    /// How many are left is what the service says, without the last third, over all its keys, and never below nothing.
    #[test]
    fn the_last_third_is_not_offered() {
        let now: Timestamp = "2030-03-10T08:00:00Z".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        fn say(s: &mut Store, shop: usize, n: u64) { s.edit(|e| { let x = &live::SHOPS[shop]; e.set(&live::key_id(x), "value", format!("{} abc", x.name))?; e.set(&live::said_id(x), "said", json!({ "left": n, "of": 400, "until": "2030-04-01T00:00:00Z", "asked": "2030-03-09T00:00:00Z" })) }).unwrap(); }
        let left = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap().times_left(UNITS, "2030-03", now).map(|t| t.0);
        assert_eq!(left(&s), None);
        say(&mut s, 1, 102); assert_eq!(left(&s), Some(0));
        say(&mut s, 1, 163); assert_eq!(left(&s), Some(5));
        say(&mut s, 2, 400); assert_eq!(left(&s), Some(49));
    }
    /// An answer that was fetched by hand goes into the data, as if the button had been pressed: `TRIPVIEW_DATA=folder DAYS=EK209.json NUMBER=EK209 LEFT=102 cargo test --lib a_saved_answer_of_days -- --ignored`.
    #[test]
    #[ignore = "writes into the folder of data it is given"]
    fn a_saved_answer_of_days() {
        let var = |k: &str| std::env::var(k).unwrap();
        let file = std::path::PathBuf::from(var("DAYS"));
        let asked = Timestamp::try_from(std::fs::metadata(&file).unwrap().modified().unwrap()).unwrap();
        let answer = read(&serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap(), asked);
        assert!(!answer["rows"].as_array().unwrap().is_empty());
        let mut s = Store::open(&std::path::PathBuf::from(var("TRIPVIEW_DATA")).join("tripview.db")).unwrap();
        let shop = &live::SHOPS[1];
        let mut said = s.get(&live::said_id(shop)).unwrap().and_then(|r| r.get("said").cloned()).unwrap();
        said["left"] = var("LEFT").parse::<u64>().unwrap().into(); said["asked"] = asked.to_string().into();
        s.edit(|e| { e.set(&id(&var("NUMBER")), "answer", answer)?; e.set(&live::said_id(shop), "said", said) }).unwrap();
    }
}
