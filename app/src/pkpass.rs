//! Boarding passes for the wallet of a phone (`.pkpass`): a zip with the fields of the pass in `pass.json`. Unlike a bar code they say when boarding begins.
//! The fields have whatever name and label the airline gave them, so an hour counts where name or label says what it is.
use crate::add::{BOARDING, Draft, boarding_pass, clock};
use jiff::{Timestamp, civil::{Date, Time}, tz::TimeZone};
use serde_json::Value;
use std::io::{Cursor, Read};
use tripview_core::airports;

pub const KIND: &str = "application/vnd.apple.pkpass";
/// More than any pass needs.
const MOST: u64 = 2 << 20;

/// The `pass.json` of a pass, or of each in a bundle of several (`.pkpasses`).
fn all(bytes: &[u8], deep: bool) -> Vec<Value> {
    if !bytes.starts_with(b"PK") { return vec![] }
    let Ok(mut z) = zip::ZipArchive::new(Cursor::new(bytes)) else { return vec![] };
    let mut read = |name: &str| { let mut b = vec![]; z.by_name(name).ok()?.take(MOST).read_to_end(&mut b).ok()?; Some(b) };
    if let Some(v) = read("pass.json").and_then(|b| serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)).ok()) { return vec![v] }
    if !deep { return vec![] }
    let names: Vec<String> = z.file_names().filter_map(|n| Some(n.ok()?.into_owned())).filter(|n| n.ends_with(".pkpass")).take(20).collect();
    names.iter().filter_map(|n| { let mut b = vec![]; z.by_name(n).ok()?.take(MOST * 4).read_to_end(&mut b).ok()?; Some(b) }).flat_map(|b| all(&b, false)).collect()
}
pub fn is(bytes: &[u8]) -> bool { !all(bytes, true).is_empty() }

/// The flights of all passes in a file.
pub fn read(bytes: &[u8], today: Date) -> Vec<Draft> { all(bytes, true).iter().flat_map(|p| flights(p, today)).collect() }

fn flights(pass: &Value, today: Date) -> Vec<Draft> {
    if pass["boardingPass"]["transitType"] != "PKTransitTypeAir" { return vec![] }
    let codes = std::iter::once(&pass["barcode"]).chain(pass["barcodes"].as_array().into_iter().flatten());
    let mut out = codes.filter_map(|c| boarding_pass(c["message"].as_str()?, today)).next().unwrap_or_default();
    // Without a bar code of the usual kind, only what Apple's own names say.
    if out.is_empty() && let Some(f) = named(pass) { out.push(f) }
    // The hours are of the flight the pass is for. One with several flights does not say of which.
    if let [f] = &mut out[..] {
        let zone = airports::airport(&f.from).map(|a| a.zone);
        f.boarding = hour(pass, zone, "BoardingDate", BOARDING);
        if f.leaves.is_empty() { f.leaves = hour(pass, zone, "DepartureDate", &["departure", "departs", "partenza", "salida", "départ", "depart", "abflug", "partida"]) }
    }
    out
}
/// From the "semantic tags", which say what a field is in the same words for every airline.
fn named(pass: &Value) -> Option<Draft> {
    let text = |k: &str| semantics(pass).find_map(|s| match &s[k] { Value::String(t) => Some(t.trim().to_string()), Value::Number(n) => Some(n.to_string()), _ => None }).filter(|t| !t.is_empty());
    let (from, to) = (text("departureAirportCode")?, text("destinationAirportCode")?);
    let zone = airports::airport(&from)?.zone;
    let day = ["originalDepartureDate", "currentDepartureDate"].iter().find_map(|k| local(&text(k)?, Some(zone))?.0)?;
    Some(Draft { number: text("flightCode").or_else(|| Some(format!("{}{}", text("airlineCode")?, text("flightNumber")?)))?, date: day.to_string(), from, to, ..Default::default() })
}
/// They stand in the pass itself, and in its fields.
fn semantics(pass: &Value) -> impl Iterator<Item = &Value> { std::iter::once(&pass["semantics"]).chain(fields(pass).map(|f| &f["semantics"])) }
fn fields(pass: &Value) -> impl Iterator<Item = &Value> {
    ["headerFields", "primaryFields", "secondaryFields", "auxiliaryFields", "backFields"].into_iter().flat_map(|k| pass["boardingPass"][k].as_array().into_iter().flatten())
}
/// The hour something begins, on the clock of the airport. Empty where nothing says it.
fn hour(pass: &Value, zone: Option<&str>, tag: &str, words: &[&str]) -> String {
    let show = |t: Time| t.strftime("%H:%M").to_string();
    for k in ["current", "original"] { if let Some(t) = semantics(pass).find_map(|s| local(s[format!("{k}{tag}")].as_str()?, zone)) { return show(t.1) } }
    let mut found: Vec<Time> = fields(pass).filter(|f| {
        let what = format!("{} {}", f["key"].as_str().unwrap_or_default(), f["label"].as_str().unwrap_or_default()).to_lowercase();
        // When it ends is another hour.
        words.iter().any(|w| what.contains(w)) && !["close", "end", "until", "chiu", "fine ", "cierre", "ferm", "arriv"].iter().any(|w| what.contains(w))
    }).filter_map(|f| local(f["value"].as_str()?, zone)).map(|t| t.1).collect();
    found.sort();
    // Where two say it, it begins with the first.
    found.first().map(|t| show(*t)).unwrap_or_default()
}
/// "2030-03-01T09:20+01:00", "09:20" or "9:20 AM": the day where it is said, and the hour there.
fn local(t: &str, zone: Option<&str>) -> Option<(Option<Date>, Time)> {
    let t = t.trim();
    if let Ok(at) = t.parse::<Timestamp>() && let Some(z) = zone.and_then(|z| TimeZone::get(z).ok()) { let d = z.to_datetime(at); return Some((Some(d.date()), d.time())) }
    if let Ok(d) = t.parse::<jiff::civil::DateTime>() && t.contains('T') { return Some((Some(d.date()), d.time())) }
    let low = t.to_lowercase();
    let (digits, late) = match (low.strip_suffix("am"), low.strip_suffix("pm")) { (Some(d), _) => (d.trim(), Some(false)), (_, Some(d)) => (d.trim(), Some(true)), _ => (low.as_str(), None) };
    let at = clock(digits)?;
    Some((None, match late { None => at, Some(_) if !(1..=12).contains(&at.hour()) => return None, Some(pm) => Time::new(at.hour() % 12 + if pm { 12 } else { 0 }, at.minute(), 0, 0).ok()? }))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    const CODE: &str = "M1REED/ANN            EABC123 LINLISAZ 1234 060Y012A0001 100";
    pub fn zipped(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (n, b) in files { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b).unwrap() }
        z.finish().unwrap().into_inner()
    }
    pub fn pass(fields: Value, more: Value) -> Vec<u8> {
        let mut p = json!({ "barcodes": [{ "message": CODE }], "boardingPass": { "transitType": "PKTransitTypeAir", "auxiliaryFields": fields } });
        for (k, v) in more.as_object().unwrap() { p[k] = v.clone() }
        zipped(&[("pass.json", p.to_string().into_bytes())])
    }
    fn today() -> Date { "2030-02-20".parse().unwrap() }
    fn one(b: &[u8]) -> [String; 5] { let mut a = read(b, today()); assert_eq!(a.len(), 1, "{a:?}"); let f = a.remove(0); [f.number, f.date, f.seat, f.leaves, f.boarding] }
    #[test]
    fn the_hour_of_boarding_is_read() {
        let is = |leaves: &str, boarding: &str| ["AZ1234".to_string(), "2030-03-01".into(), "12A".into(), leaves.into(), boarding.into()];
        let none = json!({});
        assert_eq!(one(&pass(json!([{ "key": "boardingTime", "label": "BOARDING", "value": "09:20" }, { "key": "gate", "label": "GATE", "value": "B12" }, { "key": "dep", "label": "Departure", "value": "10:00" }]), none.clone())), is("10:00", "09:20"));
        // Whatever the clock it is written by: it is shown by that of the airport.
        assert_eq!(one(&pass(json!([{ "key": "aux1", "label": "Imbarco", "value": "2030-03-01T08:20:00Z" }]), none.clone())), is("", "09:20"));
        assert_eq!(one(&pass(json!([{ "key": "aux1", "label": "Boarding time", "value": "1:05 PM" }]), none.clone())), is("", "13:05"));
        // Groups are no hours, the end is not the beginning, and of two the first counts.
        assert_eq!(one(&pass(json!([{ "key": "group", "label": "Boarding group", "value": "3" }, { "key": "x", "label": "Boarding closes", "value": "09:40" }]), none.clone())), is("", ""));
        assert_eq!(one(&pass(json!([{ "key": "a", "label": "Boarding", "value": "09:20" }, { "key": "b", "label": "Boarding", "value": "09:25" }]), none)), is("", "09:20"));
        // Apple's own names come first.
        assert_eq!(one(&pass(json!([{ "key": "a", "label": "Boarding", "value": "09:20" }]), json!({ "semantics": { "currentBoardingDate": "2030-03-01T09:30+01:00" } }))), is("", "09:30"));
    }
    #[test]
    fn several_in_one_file_and_those_without_the_usual_code() {
        let a = pass(json!([{ "key": "boarding", "value": "09:20" }]), json!({}));
        assert_eq!(read(&zipped(&[("a.pkpass", a.clone()), ("b.pkpass", a)]), today()).len(), 2);
        let b = pass(json!([]), json!({ "barcodes": [{ "message": "https://example.com/x" }], "semantics": { "departureAirportCode": "LIN", "destinationAirportCode": "LIS", "airlineCode": "AZ", "flightNumber": 1234, "originalDepartureDate": "2030-03-01T10:00+01:00", "originalBoardingDate": "2030-03-01T09:20+01:00" } }));
        assert_eq!(one(&b), ["AZ1234", "2030-03-01", "", "10:00", "09:20"]);
        let train = pass(json!([]), json!({ "boardingPass": { "transitType": "PKTransitTypeTrain" } }));
        assert!(read(&train, today()).is_empty() && is(&train) && !is(b"PK") && !is(&zipped(&[("x.txt", vec![1])])));
    }
}
