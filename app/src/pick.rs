//! What helps to fill in a field besides typing: a calendar, a clock, and what may be meant. All of it writes into the field, which can always be typed in.
use crate::{add, airlines, correct::Part, data::Data, live, money};
use jiff::{ToSpan, civil::Date};
use std::{collections::BTreeMap, path::PathBuf};
use tripview_core::airports;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rich { Day, Hour, Port, Airline, /** Of things of this kind. */ Company(&'static str), /** Where things of this kind begin and end. */ Place(&'static str), Plane, Money, /** One more or one less. */ Count, Stars, /** On the map of the plane. */ Seat }
/// The kind as it is written in the program, for those that have stations or companies of their own.
fn known(kind: &str) -> &'static str { ["train", "bus", "ferry", "transfer", "car", "stay", "activity", "note", "booking"].into_iter().find(|k| *k == kind).unwrap_or("") }

pub fn of(part: Part, key: &str, kind: &str) -> Option<Rich> {
    Some(match part {
        Part::Day | Part::Date => Rich::Day,
        Part::Hour => Rich::Hour,
        Part::Port => Rich::Port,
        Part::Place => Rich::Place(known(kind)),
        Part::Company => if kind == "flight" { Rich::Airline } else { Rich::Company(known(kind)) },
        Part::Money => Rich::Money,
        Part::Number if key == "stars" => Rich::Stars,
        Part::Number if ["guests", "rooms"].contains(&key) => Rich::Count,
        Part::Words if key == "aircraft" => Rich::Plane,
        Part::Words if kind == "flight" && key.ends_with("/seat") => Rich::Seat,
        _ => return None,
    })
}

/// Something that may be meant: `text` goes into the field.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer { pub text: String, pub name: String, pub about: String, pub logo: Option<PathBuf>, /** A flag. */ pub flag: String }
const MOST: usize = 6;

/// Every word typed begins one of these.
fn fits(typed: &str, said: &str) -> bool {
    let said = said.to_lowercase();
    let words: Vec<&str> = said.split(|c: char| !c.is_alphanumeric()).collect();
    typed.to_lowercase().split(|c: char| !c.is_alphanumeric()).all(|t| words.iter().any(|w| w.starts_with(t)))
}
/// `typed`: what is in the field, or nothing while it is as it was: then what is used most.
pub fn offers(d: &Data, what: Rich, typed: &str) -> Vec<Offer> {
    let typed = typed.trim();
    let most = |used: BTreeMap<String, usize>| { let mut all: Vec<_> = used.into_iter().collect(); all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); all.into_iter().map(|u| u.0) };
    let mut out: Vec<Offer> = vec![];
    match what {
        Rich::Port => {
            let port = |a: &airports::Airport| Offer { text: a.code.into(), name: format!("{} · {}", d.airport_town(&format!("place:{}", a.code)), a.code), about: a.name.into(), logo: None, flag: crate::words::flag(a.country) };
            let used: Vec<_> = most(d.used("flight", &["from", "to"])).filter_map(|p| d.airport(&p)).collect();
            let found = airports::search(typed, MOST);
            // The exact code first, then those one knows, then the rest.
            let mut all: Vec<&airports::Airport> = found.iter().filter(|a| a.code.eq_ignore_ascii_case(typed)).copied().collect();
            all.extend(used.into_iter().filter(|a| fits(typed, &format!("{} {} {} {}", a.code, a.city, a.name, d.airport_town(&format!("place:{}", a.code)))) || found.contains(a)));
            all.extend(found);
            for a in all { let o = port(a); if !out.contains(&o) { out.push(o) } }
        }
        Rich::Airline => {
            let used = most(d.used("flight", &["airline"])).filter_map(|c| c.strip_prefix("company:").map(String::from));
            for f in used.chain(airlines::brands().chain(airlines::parts()).map(String::from)).filter_map(|c| airlines::airline(&c, None)) {
                if out.iter().any(|o| o.name == f.name) || !(fits(typed, f.name) || typed.eq_ignore_ascii_case(f.brand.code)) { continue }
                out.push(Offer { text: f.name.into(), name: f.name.into(), about: if f.name == f.brand.name { String::new() } else { f.brand.name.into() }, logo: d.logos.find(f.brand.code, None), flag: String::new() });
            }
        }
        Rich::Company(kind) => for c in most(d.used(kind, &["company", "site"])) {
            let name = d.company_name(&c);
            if !name.is_empty() && fits(typed, &name) && out.iter().all(|o| o.name != name) { out.push(Offer { text: name.clone(), logo: d.logos.on_the_ground(&name).or_else(|| d.path(d.get(&c)?.text("logo")?)), name, about: String::new(), flag: String::new() }) }
        },
        Rich::Place(kind) => for p in most(d.used(kind, &["from", "to", "place"])).filter_map(|p| d.get(&p)) {
            let (name, city) = (p.text("name").unwrap_or_default().to_string(), p.text("city").unwrap_or_default());
            if !name.is_empty() && fits(typed, &format!("{name} {city}")) && out.iter().all(|o| o.name != name) { out.push(Offer { text: name.clone(), name, about: [p.text("address").unwrap_or_default(), city].into_iter().find(|t| !t.is_empty()).unwrap_or_default().replace('\n', ", "), logo: None, flag: crate::words::flag(p.text("country").unwrap_or_default()) }) }
        },
        Rich::Plane => for name in most(d.used("flight", &["aircraft"])).chain(live::planes()) {
            if fits(typed, &name) && out.iter().all(|o| o.text != name) { out.push(Offer { text: name.clone(), name, about: String::new(), logo: None, flag: String::new() }) }
        },
        _ => {}
    }
    out.truncate(MOST);
    out
}

/// The six weeks on the page of a month, from a Monday.
pub fn weeks(first: Date) -> Vec<Date> { let from = first.saturating_sub((first.weekday().to_monday_zero_offset() as i32).days()); (0..42).map(|n| from.saturating_add(n.days())).collect() }
/// So many months later, or earlier.
pub fn months_on(first: Date, by: i32) -> Date { first.first_of_month().checked_add(by.months()).unwrap_or(first) }
/// The day that is typed, if it is one already.
pub fn day_typed(text: &str, today: Date) -> Option<Date> { add::day(&add::words(text), today) }
/// The hour and the minutes that are typed.
pub fn hour_typed(text: &str) -> Option<(i8, i8)> { add::clock(&text.trim().replace('.', ":")).map(|t| (t.hour(), t.minute())) }
/// So many minutes later, around the clock.
pub fn minutes_on(text: &str, by: i32) -> String { let (h, m) = hour_typed(text).unwrap_or((12, 0)); let n = (h as i32 * 60 + m as i32 + by).rem_euclid(1440); format!("{:02}:{:02}", n / 60, n % 60) }

/// Those paid with before, then the usual ones, then all the others with a rate.
pub fn currencies(d: &Data) -> Vec<String> {
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for c in d.prices() { *used.entry(c.into()).or_default() += 1 }
    let mut all: Vec<_> = used.into_iter().collect(); all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out: Vec<String> = all.into_iter().map(|u| u.0).collect();
    for c in ["EUR", "GBP", "USD", "CHF"].into_iter().chain(money::USUAL.split(' ')) { if !out.iter().any(|o| o == c) { out.push(c.into()) } }
    out
}
pub fn currency_typed(text: &str) -> String { let c: String = text.chars().filter(|c| !c.is_ascii_digit() && !c.is_whitespace() && !".,".contains(*c)).collect(); match c.as_str() { "€" => "EUR".into(), "£" => "GBP".into(), "$" => "USD".into(), c => c.to_uppercase() } }
pub fn with_currency(text: &str, code: &str) -> String { let n: String = text.chars().filter(|c| c.is_ascii_digit() || ".,".contains(*c)).collect(); format!("{n} {code}").trim().into() }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tripview_core::Store;
    #[test]
    fn what_is_used_most_comes_first_and_all_that_is_offered_is_understood() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for p in ["LIN", "OSL", "BGO"] { e.set(&format!("place:{p}"), "code", p)? }
            for (i, a, b, l) in [("1", "LIN", "OSL", "SK"), ("2", "OSL", "BGO", "SK"), ("3", "BGO", "OSL", "FR")] { for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("airline", json!(format!("company:{l}"))), ("aircraft", json!("ATR 72-600 (AT76)"))] { e.set(&format!("flight:{i}"), k, v)? } }
            for (k, v) in [("trip", json!("trip:1")), ("place", json!("place:h"))] { e.set("stay:1", k, v)? }
            e.set("place:h", "name", "Hotel Aurora")?; e.set("place:h", "city", "Bergen")?;
            e.set("booking:1", "price", json!({ "amount": 5, "currency": "NOK" }))?;
            e.set("trip:1", "name", "North")
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap();
        let of = |what, typed: &str| offers(&d, what, typed).into_iter().map(|o| o.text).collect::<Vec<_>>();
        assert_eq!(of(Rich::Port, ""), ["OSL", "BGO", "LIN"]);
        assert_eq!((of(Rich::Port, "mil")[0].as_str(), of(Rich::Port, "os")[0].as_str(), of(Rich::Port, "jfk")[0].as_str()), ("LIN", "OSL", "JFK"));
        assert_eq!(of(Rich::Airline, "")[..2], ["SAS", "Ryanair"]);
        assert_eq!(of(Rich::Airline, "luft")[0], "Lufthansa");
        assert_eq!(of(Rich::Plane, "")[0], "ATR 72-600 (AT76)");
        assert!(of(Rich::Plane, "a320").iter().any(|p| p == "Airbus A320 (A320)"));
        assert_eq!((of(Rich::Place("stay"), "ber"), of(Rich::Place("stay"), "xyz").len(), of(Rich::Place("train"), "").len()), (vec!["Hotel Aurora".to_string()], 0, 0));
        assert_eq!(currencies(&d)[..2], ["NOK", "EUR"]);
        // What is chosen is found again when it is kept.
        for c in airlines::brands().chain(airlines::parts()) { let n = airlines::airline(c, None).unwrap().name; assert_eq!(airlines::named(n).and_then(|c| airlines::airline(c, None)).map(|f| f.name), Some(n)) }
        for p in live::planes() { assert_eq!(live::plane_typed(&p), p) }
    }
    #[test]
    fn days_hours_and_prices_are_put_into_the_words_of_the_field() {
        let d = |t: &str| t.parse::<Date>().unwrap();
        let w = weeks(d("2030-03-01"));
        assert_eq!((w.len(), w[0], w[4], w[41]), (42, d("2030-02-25"), d("2030-03-01"), d("2030-04-07")));
        assert_eq!((months_on(d("2030-01-31"), 1), months_on(d("2030-01-01"), -12)), (d("2030-02-01"), d("2029-01-01")));
        for n in 0..12 { let x = months_on(d("2030-01-01"), n); assert_eq!(day_typed(&crate::words::date(x), d("2026-01-01")), Some(x)) }
        assert_eq!((hour_typed("9.05"), hour_typed(""), minutes_on("23:59", 1), minutes_on("0:00", -1), minutes_on("", 0)), (Some((9, 5)), None, "00:00".into(), "23:59".into(), "12:00".into()));
        assert_eq!((with_currency("120,50 EUR", "NOK"), with_currency("", "NOK"), currency_typed("12 €")), ("120,50 NOK".into(), "NOK".into(), "EUR".to_string()));
    }
}
