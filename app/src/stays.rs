//! A night somewhere: read from the confirmation of a hotel or of a site that sells them, or written by hand.
use crate::{add::{booking, clock, day, in_trip, set, tidy, without_links, words}, data::Data, edit::Step, words::country_named};
use anyhow::Result;
use jiff::civil::{Date, Time};
use serde_json::json;
use tripview_core::{Moment, Record, airports, kinds::ME, new_id};

/// As it stands in the form, and below it what was read besides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stay { pub name: String, pub city: String, pub address: String, pub code: String, pub arrives: String, pub from: String, pub departs: String, pub until: String, pub country: String, pub phone: String, pub guests: u32, pub rooms: u32, pub price: Option<(f64, String)> }

const ARRIVES: &[&str] = &["arrivo", "check-in", "arrival"];
const DEPARTS: &[&str] = &["partenza", "check-out", "checkout", "departure"];

pub fn read(text: &str, today: Date) -> Option<Stay> {
    let clear = without_links(text);
    let lines: Vec<&str> = clear.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    // What stands behind a label, in its line or in those below it.
    let after = |i: usize, labels: &[&str]| -> Option<String> {
        let low = lines[i].to_lowercase();
        let l = labels.iter().find(|l| low.starts_with(**l) && !low[l.len()..].starts_with(char::is_alphanumeric))?;
        // Lower case can be longer than the capitals it comes from: then this line is not for us.
        Some(lines[i].get(l.len()..)?.trim_start_matches([':', ' ', '\t', '.']).to_string())
    };
    let find = |labels: &[&str], fits: &dyn Fn(&str) -> bool| (0..lines.len()).find_map(|i| { let v = after(i, labels)?; std::iter::once(v).chain(lines[i + 1..].iter().take(3).map(|l| l.to_string())).find(|v| fits(v)) });
    let date = |t: &str| { let w = words(t); (0..w.len()).find_map(|i| day(&w[i..], today)) };
    let hours = |t: &str| words(t).iter().filter_map(|w| clock(w)).map(|t| t.strftime("%H:%M").to_string()).collect::<Vec<_>>();
    let (a, b) = (find(ARRIVES, &|t| date(t).is_some())?, find(DEPARTS, &|t| date(t).is_some())?);
    let (first, last) = (date(&a)?, date(&b)?);
    if last <= first { return None }
    let mut out = Stay { arrives: first.to_string(), departs: last.to_string(), from: hours(&a).first().cloned().unwrap_or_default(), until: hours(&b).pop().unwrap_or_default(), ..Default::default() };
    // "Your booking at … is confirmed"
    for (before, behind) in [("prenotazione per ", " è confermat"), ("prenotazione presso ", " è confermat"), ("booking at ", " is confirmed"), ("reservation at ", " is confirmed"), ("stay at ", " is confirmed")] {
        if out.name.is_empty() && let Some(n) = lines.iter().find_map(|l| { let l = &l[l.find(before)? + before.len()..]; Some(l[..l.find(behind)?].trim()) }) { out.name = n.into() }
    }
    if let Some(l) = find(&["posizione", "indirizzo", "location", "address"], &|t| t.contains(',')) {
        // Street, city, post code, country: read from the end.
        let mut p: Vec<&str> = l.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        if let Some(c) = p.last().and_then(|c| country_named(c)) { out.country = c.into(); p.pop(); if p.last().is_some_and(|c| c.bytes().any(|b| b.is_ascii_digit())) { p.pop(); } if p.len() > 1 { out.city = p.pop().unwrap().into() } }
        out.address = l;
    }
    out.code = find(&["conferma", "numero di conferma", "numero di prenotazione", "numero della prenotazione", "confirmation number", "confirmation", "booking number"], &|t| number(t).is_some()).and_then(|t| number(&t)).unwrap_or_default();
    out.phone = find(&["telefono", "phone", "telephone"], &|t| t.starts_with('+')).map(|t| t.chars().take_while(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-' | '(' | ')')).collect::<String>().trim().into()).unwrap_or_default();
    let many = |labels: &[&str], of: &[&str]| find(labels, &|t| count(t, of) > 0).map_or(0, |t| count(&t, of));
    let (booked, whom) = (["la tua prenotazione", "hai prenotato", "your reservation", "you booked"], ["adult", "ospit", "guest", "person"]);
    out.guests = many(&[booked[1], booked[3], "ospiti", "guests"], &whom);
    out.rooms = many(&booked, &["camer", "appartament", "room", "apartment"]);
    out.price = find(&["importo totale", "prezzo totale", "total price", "total"], &|t| money(t).is_some()).and_then(|t| money(&t));
    Some(out)
}
fn number(t: &str) -> Option<String> { t.split_whitespace().next().filter(|w| w.len() >= 5 && w.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')) && w.bytes().filter(u8::is_ascii_digit).count() >= 2).map(tidy) }
fn count(t: &str, of: &[&str]) -> u32 { let w: Vec<String> = t.to_lowercase().split_whitespace().map(String::from).collect(); w.windows(2).find_map(|w| of.iter().any(|o| w[1].starts_with(o)).then(|| w[0].parse().ok())?).unwrap_or(0) }
/// "BGN 1.003,90", "€ 418.44". The dollar is of many countries: only its code counts.
pub(crate) fn money(t: &str) -> Option<(f64, String)> {
    let w: Vec<&str> = t.split_whitespace().collect();
    let sign = |w: &str| match w { "€" => Some("EUR".to_string()), "£" => Some("GBP".into()), w => (w.len() == 3 && w.bytes().all(|b| b.is_ascii_uppercase())).then(|| w.into()) };
    let amount = |w: &str| {
        if !w.starts_with(|c: char| c.is_ascii_digit()) || !w.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',')) { return None }
        // The last sign parts the cents only if two digits follow it.
        let cents = w.rfind(['.', ',']).filter(|i| w.len() - i == 3);
        let whole: String = w[..cents.unwrap_or(w.len())].chars().filter(char::is_ascii_digit).collect();
        format!("{whole}.{}", cents.map_or("0", |i| &w[i + 1..])).parse().ok()
    };
    w.windows(2).find_map(|p| amount(p[1]).zip(sign(p[0])).or_else(|| amount(p[0]).zip(sign(p[1]))))
}

/// Checked, and ready to be written.
#[derive(Debug)]
pub struct Ready { stay: Stay, pub first: Date, pub last: Date, arrives: Moment, departs: Moment }

pub fn check(s: &Stay, today: Date) -> std::result::Result<Ready, &'static str> {
    if s.name.trim().is_empty() { return Err("Enter a name.") }
    let date = |t: &str| { let w = words(t); day(&w, today) };
    let (first, last) = (date(&s.arrives).ok_or("Enter the start date.")?, date(&s.departs).ok_or("Enter the end date.")?);
    if last <= first { return Err("The end is before the start.") }
    let hour = |t: &str| match t.trim() { "" => Ok(None), t => clock(&t.replace('.', ":")).map(Some).ok_or("Enter times like this: 9:05.") };
    // Without a country, the one airport of that city says where it is.
    let zone = airports::zone_of(&s.country, &s.city).or_else(|| airports::only_one_in(&s.city).filter(|_| s.country.is_empty()).map(|a| a.zone));
    let at = |d: Date, t: Option<Time>| Moment { local: d.to_datetime(t.unwrap_or_default()), day_only: t.is_none(), zone: zone.map(Into::into) };
    Ok(Ready { arrives: at(first, hour(&s.from)?), departs: at(last, hour(&s.until)?), stay: Stay { code: tidy(&s.code), ..s.clone() }, first, last })
}
/// The same nights in the same house are there already.
#[cfg(test)]
pub fn twice(d: &Data, r: &Ready) -> bool { there(d, r).is_some() }
pub fn there<'a>(d: &'a Data, r: &Ready) -> Option<&'a Record> {
    d.trips.iter().filter(|t| t.people.iter().any(|p| p == ME)).flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(|x| x.kind() == "stay" && d.begins(x).is_some_and(|m| m.local.date() == r.first)).find(|x| {
        let code = |f| x.text("booking").and_then(|b| d.get(b)?.text(f)).is_some_and(|c| !r.stay.code.is_empty() && c.split(',').any(|c| tidy(c) == r.stay.code));
        code("code") || code("reference") || x.text("name").is_some_and(|n| n.to_lowercase() == r.stay.name.trim().to_lowercase())
    })
}
pub fn steps(d: &Data, r: &Ready, trip: Option<&str>) -> Result<(Vec<Step>, String)> {
    let (s, mut out) = (&r.stay, vec![]);
    let (place, stay) = (new_id("place")?, new_id("stay")?);
    let name = s.name.trim();
    out.extend([Step::Create(place.clone()), set(&place, "name", json!(name)), set(&place, "type", json!("hotel"))]);
    for (f, v) in [("city", &s.city), ("address", &s.address), ("country", &s.country), ("phone", &s.phone)] { if !v.trim().is_empty() { out.push(set(&place, f, json!(v.trim()))) } }
    if let Some(z) = &r.arrives.zone { out.push(set(&place, "zone", json!(z))) }
    out.push(Step::Create(stay.clone()));
    let trip = in_trip(d, trip, r.first, r.last, if s.city.trim().is_empty() { name } else { s.city.trim() }.into(), &place, ME, &mut out)?;
    for (f, v) in [("trip", json!(trip)), ("name", json!(name)), ("place", json!(place)), ("arrives", serde_json::to_value(&r.arrives)?), ("departs", serde_json::to_value(&r.departs)?), (&format!("people/{ME}"), json!(true))] { out.push(set(&stay, f, v)) }
    if !s.phone.is_empty() { out.push(set(&stay, "phone", json!(s.phone))) }
    for (f, n) in [("guests", s.guests), ("rooms", s.rooms)] { if n > 0 { out.push(set(&stay, f, json!(n))) } }
    if let Some(b) = booking(d, &trip, &s.code, ME, &mut out)? {
        if let Some((amount, currency)) = &s.price { let whole = amount.fract() == 0.; out.push(set(&b, "price", json!({ "amount": if whole { json!(*amount as i64) } else { json!(amount) }, "currency": currency }))) }
        out.push(set(&stay, "booking", json!(b)));
    }
    Ok((out, stay))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::apply;
    use tripview_core::Store;
    fn today() -> Date { "2030-02-10".parse().unwrap() }
    const MAIL: &str = "Grazie! La tua prenotazione per Casa Prova è confermata\nConferma: 1234567890\nPIN: 9999\nArrivo venerdì 1 marzo 2030 (15:00 - 20:00)\nPartenza lunedì 4 marzo 2030 (07:00 - 11:00)\nLa tua prenotazione 3 notti, 2 camere\nHai prenotato per 4 adulti\nPosizione\n5 Rua Exemplo, Lisbona, 1000, Portogallo\nTelefono +351 000 000 000 <tel://+351%20000>\nImporto totale\nnella valuta della struttura\nEUR 1.203,90";

    #[test]
    fn a_confirmation_is_understood_in_both_languages() {
        let s = read(MAIL, today()).unwrap();
        assert_eq!(s, Stay { name: "Casa Prova".into(), city: "Lisbona".into(), address: "5 Rua Exemplo, Lisbona, 1000, Portogallo".into(), code: "1234567890".into(), arrives: "2030-03-01".into(), from: "15:00".into(), departs: "2030-03-04".into(), until: "11:00".into(), country: "PT".into(), phone: "+351 000 000 000".into(), guests: 4, rooms: 2, price: Some((1203.9, "EUR".into())) });
        let e = read("Your booking at Test House is confirmed\nConfirmation number: 555.666.777\nCheck-in\nFriday, March 1, 2030\nCheck-out\nSaturday, March 2, 2030 (until 11:00)\nAddress: 1 Test Road, Oslo, 0150, Norway", today()).unwrap();
        assert_eq!((e.name.as_str(), e.code.as_str(), e.arrives.as_str(), e.from.as_str(), e.until.as_str(), e.city.as_str(), e.country.as_str()), ("Test House", "555666777", "2030-03-01", "", "11:00", "Oslo", "NO"));
        assert!(read("Check-in is open. Arrival at the gate: 1 March 2030", today()).is_none()); assert!(read("Arrivo 4 marzo 2030\nPartenza 1 marzo 2030", today()).is_none());
        assert_eq!((money("€ 418,44"), money("12.50 GBP"), money("1.250 EUR"), money("$ 5")), (Some((418.44, "EUR".into())), Some((12.5, "GBP".into())), Some((1250., "EUR".into())), None));
    }
    #[test]
    fn it_is_kept_once_with_its_booking_and_can_be_undone() {
        let mut s = Store::in_memory().unwrap();
        let data = |s: &Store| Data::from(s, std::env::temp_dir().join(format!("tripview-stay-{}", std::process::id()))).unwrap();
        let r = check(&read(MAIL, today()).unwrap(), today()).unwrap();
        let (st, id) = steps(&data(&s), &r, None).unwrap();
        let undo = apply(&mut s, &st).unwrap();
        let d = data(&s);
        assert!(twice(&d, &r));
        assert_eq!((d.trips[0].name.as_str(), d.trips[0].items.as_slice(), d.trips[0].end.unwrap().to_string()), ("Lisbona", &[id.clone()][..], "2030-03-04".into()));
        // Portugal has two time zones: that of the city is not known under its Italian name, and none is made up.
        assert_eq!(d.begins(d.get(&id).unwrap()).unwrap().local.to_string(), "2030-03-01T15:00:00");
        // As a word of its own: an id, which is random, may hold these four too.
        assert!(!st.iter().any(|x| format!("{x:?}").split(|c: char| !c.is_alphanumeric()).any(|w| w == "9999")));
        apply(&mut s, &undo).unwrap(); assert!(data(&s).trips.is_empty());
        assert!(check(&Stay::default(), today()).is_err());
        assert_eq!(check(&Stay { name: "A".into(), city: "Oslo".into(), arrives: "1 mar".into(), departs: "2 mar".into(), ..Default::default() }, today()).unwrap().arrives.zone.as_deref(), airports::only_one_in("Oslo").map(|a| a.zone));
    }
}
