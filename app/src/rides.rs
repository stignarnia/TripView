//! Trains and buses: read from the tickets and confirmations of those that sell them, or written by hand.
use crate::{add::{booking, clock, day, in_trip, set, tidy, without_links, words}, data::Data, edit::Step, words::say};
use anyhow::Result;
use jiff::{ToSpan, civil::{Date, Time}};
use serde_json::json;
use tripview_core::{Moment, Record, airports, kinds::{ME, UNNAMED}, new_id};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ride {
    pub bus: bool, pub number: String, pub date: String, pub from: String, pub to: String, pub leaves: String, pub lands: String, pub coach: String, pub seats: String,
    /// The day it arrives, where the ticket says it.
    pub lands_on: String, pub company: String, pub service: String, pub code: String, pub country: &'static str, pub price: Option<(f64, String)>,
    /// Whose names are on it, each with the seat if that is sure.
    pub riders: Vec<(String, String)>,
}

pub fn read(text: &str, today: Date) -> Vec<Ride> {
    // Signs of a font of its own stand before some lines.
    let clear: String = without_links(text).chars().map(|c| if matches!(c, '\u{e000}'..='\u{f8ff}') { '\u{1}' } else { c }).filter(|c| *c != '\0').collect();
    // The links are gone from the text, but they say whose it is.
    let low = text.to_lowercase();
    let lines: Vec<&str> = clear.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut all = if low.contains("trenitalia") { trenitalia(&lines, today) } else if low.contains("oncf") { oncf(&lines, today) } else if low.contains("flixbus") { flixbus(&lines, today) } else if low.contains("alsa.es") { alsa(&lines, today) } else { vec![] };
    // Everyone has a ticket of their own, and the email says again what the document says.
    let mut out: Vec<Ride> = vec![];
    for r in all.drain(..) {
        let Some(o) = out.iter_mut().find(|o| o.number == r.number && o.date == r.date && o.leaves == r.leaves) else { out.push(r); continue };
        for (name, seat) in r.riders { match o.riders.iter_mut().find(|x| same(&x.0, &name)) { Some(x) => if x.1.is_empty() { x.1 = seat }, None => o.riders.push((name, seat)) } }
        for s in r.seats.split(", ") { if !s.is_empty() && !o.seats.split(", ").any(|x| x == s) { if !o.seats.is_empty() { o.seats.push_str(", ") } o.seats.push_str(s) } }
        for (a, b) in [(&mut o.code, r.code), (&mut o.coach, r.coach), (&mut o.lands_on, r.lands_on)] { if a.is_empty() { *a = b } }
        // What each has paid is not the price of all.
        if o.price != r.price { o.price = None }
    }
    out
}
fn same(a: &str, b: &str) -> bool { let w = |t: &str| { let mut w: Vec<String> = t.to_lowercase().split_whitespace().map(String::from).collect(); w.sort(); w }; w(a) == w(b) }
fn a_day(t: &str, today: Date) -> Option<Date> { let w = words(t); (0..w.len()).find_map(|i| day(&w[i..], today)) }
fn hour(t: &str) -> Option<String> { words(t).iter().find_map(|w| clock(w)).map(|t| t.strftime("%H:%M").to_string()) }
/// "Intercity 1549": the last word is the number.
fn named(t: &str) -> Option<(String, String)> { let w: Vec<&str> = t.split_whitespace().collect(); let (n, s) = w.split_last()?; (!s.is_empty() && s.len() < 5 && n.len() < 7 && n.bytes().all(|b| b.is_ascii_digit())).then(|| (s.join(" "), n.to_string())) }
/// What stands behind a label, whatever parts them.
fn behind<'a>(l: &'a str, label: &str) -> Option<&'a str> { l.get(..label.len()).filter(|a| a.eq_ignore_ascii_case(label)).map(|_| l[label.len()..].trim_start_matches([':', '|', ' ', '\t', '*'])) }
fn seats_of(t: &str) -> String { t.split([',', ' ']).filter(|s| (2..=4).contains(&s.len()) && s.ends_with(|c: char| c.is_ascii_uppercase()) && s[..s.len() - 1].bytes().all(|b| b.is_ascii_digit())).collect::<Vec<_>>().join(", ") }

fn trenitalia(lines: &[&str], today: Date) -> Vec<Ride> {
    let mut out: Vec<Ride> = vec![];
    let new = || Ride { company: "Trenitalia".into(), country: "IT", ..Default::default() };
    // The document has the code above the stations, and what belongs to a train below it.
    let (mut code, mut open) = (String::new(), false);
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        // The emails: "Intercity 1549 del 01/03/2030", then "Milano Centrale (09:30) - Savona (12:10)".
        let head = behind(l, "treno").unwrap_or(l);
        if let Some((what, on)) = head.split_once(" del ") && let (Some((service, number)), Some(date), Some(next)) = (named(what), a_day(on, today), lines.get(i + 1)) {
            let mut p = next.split(['(', ')']);
            if let (Some(a), Some(x), Some(b), Some(y)) = (p.next(), p.next(), p.next(), p.next()) && let (Some(leaves), Some(lands)) = (hour(x), hour(y)) {
                let name = |t: &str| { let t = t.trim_start_matches([';', ' ', '-', '–']).trim(); ["partenza", "arrivo"].iter().find_map(|l| behind(t, l)).unwrap_or(t).trim().to_string() };
                out.push(Ride { service, number, date: date.to_string(), from: name(a), to: name(b), leaves, lands, ..new() });
                open = true; i += 2; continue
            }
        }
        if let Some((_, c)) = l.split_once("PNR:") && l.starts_with("VIAGGIO") { code = tidy(c.split_whitespace().next().unwrap_or_default()) } else if l.starts_with("VIAGGIO") { code.clear() }
        // The documents: a station over one or two lines, then "Ore 09:30 - 01/03/2030".
        if l == "Stazione di Partenza" {
            let mut at = i + 1;
            let mut stop = |last: &str| { let from = at; while at < lines.len() && at < from + 4 && !lines[at].starts_with("Ore ") { at += 1 } let l = lines.get(at)?; let n = lines[from..at].iter().filter(|l| **l != last).copied().collect::<Vec<_>>().join(" "); at += 1; Some((n, hour(l)?, a_day(l, today)?)) };
            if let Some((from, leaves, a)) = stop("") && let Some((to, lands, b)) = stop("Stazione di Arrivo") && !from.is_empty() && !to.is_empty() {
                out.push(Ride { from, to, leaves, lands, date: a.to_string(), lands_on: b.to_string(), code: code.clone(), ..new() });
                open = true; i = at; continue
            }
        }
        if open && let Some(r) = out.last_mut() {
            for p in l.split(';').map(str::trim) {
                if let Some(t) = behind(p, "treno") && r.number.is_empty() && let Some((s, n)) = named(t) { (r.service, r.number) = (s, n) }
                else if let Some(t) = behind(p, "carrozza/posto") { let (c, s) = t.split_once('/').unwrap_or((t, "")); (r.coach, r.seats) = (c.trim().into(), seats_of(s)) }
                else if let Some(t) = behind(p, "carrozza").filter(|t| t.len() < 4) { r.coach = t.trim().into() }
                else if let Some(t) = behind(p, "posti").or_else(|| behind(p, "posto")) { if r.seats.is_empty() { r.seats = seats_of(t) } }
                else if let Some(t) = behind(p, "pnr").or_else(|| behind(p, "codice prenotazione (pnr)")) { if r.code.is_empty() { r.code = tidy(t.split_whitespace().next().unwrap_or_default()) } }
                else if let Some(t) = behind(p, "passeggero").or_else(|| behind(p, "nome viaggiatore")).or_else(|| { let (_, t) = p.split_once("Nome Viaggiatore:")?; Some(t) }) { if !t.trim().is_empty() { r.riders.push((t.trim().into(), String::new())) } }
                else if behind(p, "nome passeggero").is_some() { if let Some(n) = lines.get(i + 1) { r.riders.push((n.trim().into(), String::new())) } }
                else if let Some(t) = behind(p, "importo totale").or_else(|| behind(p, "importo pagato totale")).or_else(|| behind(p, "prezzo totale")).or_else(|| behind(p, "importo")).or_else(|| behind(p, "* importo pagato totale")) && r.price.is_none() { r.price = crate::stays::money(&t.to_uppercase()) }
            }
        }
        i += 1;
    }
    out.retain(|r| !r.number.is_empty());
    // One name and one seat belong together.
    for r in &mut out { if let [one] = r.riders.as_mut_slice() && !r.seats.contains(',') { one.1 = r.seats.clone() } }
    out
}

fn flixbus(lines: &[&str], today: Date) -> Vec<Ride> {
    let mut out = vec![];
    for (i, l) in lines.iter().enumerate() {
        // The day, the two hours, and the station it leaves from.
        let (Some(date), Some(leaves), Some(lands), Some(from)) = (a_day(l, today), lines.get(i + 1).filter(|l| l.len() == 5).and_then(|l| hour(l)), lines.get(i + 2).filter(|l| l.len() == 5).and_then(|l| hour(l)), lines.get(i + 3)) else { continue };
        let rest = &lines[i + 4..];
        let Some(line) = rest.iter().take(8).position(|l| l.contains("Tratta ") || l.contains("Line ")) else { continue };
        let number: String = rest[line].chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_alphanumeric).collect();
        // Behind who runs it stands where it arrives, up to the street with its sign.
        let Some(run) = rest[line..].iter().take(5).position(|l| l.starts_with("Gestito ") || l.starts_with("Operated ")) else { continue };
        let to = rest[line + run + 1..].iter().take(4).take_while(|l| !l.starts_with('\u{1}')).copied().collect::<Vec<_>>().join(" ");
        if to.is_empty() || number.is_empty() { continue }
        let riders = lines.iter().enumerate().filter(|(_, l)| { let l = l.trim_start_matches(['\u{1}', ' ']); l.starts_with("Adulto/a") || l.starts_with("Adult") }).filter_map(|(i, _)| {
            let w: Vec<&str> = lines.get(i + 1)?.split_whitespace().collect();
            let seat = w.last().map(|s| seats_of(s)).unwrap_or_default();
            Some((w[..w.len() - usize::from(!seat.is_empty())].join(" "), seat))
        }).collect::<Vec<_>>();
        let code = lines.iter().find_map(|l| l.split_once("/order/")).map(|c| c.1.chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
        let price = lines.iter().find_map(|l| l.split_once("Tariffa totale:").or(l.split_once("Total fare:"))).and_then(|p| crate::stays::money(p.1));
        out.push(Ride { bus: true, company: "FlixBus".into(), number, date: date.to_string(), from: from.trim_matches(['\u{1}', ' ']).into(), to, leaves, lands, code, price, seats: riders.iter().map(|r| r.1.as_str()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), riders, ..Default::default() });
    }
    out
}

fn alsa(lines: &[&str], today: Date) -> Vec<Ride> {
    // A day alone in its line, the hour below it, then the town and its station. Which of the two is first, the hours say.
    let day_of = |l: &str| Some(l).filter(|l| l.split_whitespace().count() == 3).and_then(|l| a_day(l, today));
    let mut stops: Vec<(Date, String, String)> = (0..lines.len()).filter_map(|i| { let on = day_of(lines[i])?; let at = hour(lines.get(i + 1).filter(|l| l.len() == 5)?)?; let rest: Vec<&str> = lines[i + 2..].iter().take(6).take_while(|l| day_of(l).is_none() && !l.starts_with("Il tuo") && !l.starts_with("Your")).copied().collect(); Some((on, at, rest.join(" "))) }).collect();
    stops.sort();
    let under = |labels: &[&str]| lines.iter().position(|l| labels.contains(l)).and_then(|i| lines.get(i + 1)).filter(|v| v.len() < 5).map(|v| v.to_string()).unwrap_or_default();
    let [a, b] = stops.as_slice() else { return vec![] };
    // "VALENCIA ESTACION DE AUTOBUSES, …": the town alone is enough to know it by.
    let name = |t: &str| t.split(',').next().unwrap_or(t).trim().to_string();
    vec![Ride { bus: true, company: "ALSA".into(), country: "", number: under(&["Autobus", "Bus", "Autobús"]), seats: under(&["Sedile", "Seat", "Asiento"]), date: a.0.to_string(), from: name(&a.2), to: name(&b.2), leaves: a.1.clone(), lands: b.1.clone(), lands_on: b.0.to_string(), ..Default::default() }]
}

fn oncf(lines: &[&str], today: Date) -> Vec<Ride> {
    let latin = |l: &str| l.split_whitespace().take_while(|w| w.is_ascii()).collect::<Vec<_>>().join(" ");
    // "FES 11:35", with the same in Arabic behind it.
    let stop = |l: &str| { let l = latin(l); let (n, h) = l.rsplit_once(' ')?; Some((n.trim().to_string(), hour(h).filter(|_| h.len() == 5)?)).filter(|s| !s.0.is_empty()) };
    let value = |label: &str| lines.iter().find_map(|l| { let (_, v) = l.split_once(label)?; v.split([':', ' ']).find(|w| !w.is_empty()).map(String::from) });
    let mut out = vec![];
    for (i, l) in lines.iter().enumerate() {
        let Some(date) = l.split_once("DEPARTURE ").or(l.split_once("RETURN ")).and_then(|l| a_day(l.1, today)) else { continue };
        let near = &lines[i + 1..(i + 12).min(lines.len())];
        let mut stops = near.iter().filter_map(|l| stop(l));
        let (Some((from, leaves)), Some((to, lands))) = (stops.next(), stops.next()) else { continue };
        let of = |label: &str| near.iter().find_map(|l| Some(l.split_once(label)?.1.trim_start_matches([':', ' ']).split_whitespace().next().filter(|w| w.is_ascii())?.to_string())).unwrap_or_default();
        let name = [value("First Name:"), value("Last Name:")].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let seat = of("/Seat");
        out.push(Ride { company: "ONCF".into(), country: "MA", number: of("Train N°"), date: date.to_string(), from, to, leaves, lands, coach: of("/Coach"), riders: if name.is_empty() { vec![] } else { vec![(name, seat.clone())] }, seats: seat, code: value("Travel folder").unwrap_or_default(),
            price: lines.iter().find_map(|l| l.strip_suffix(" dh")).and_then(|p| crate::stays::money(&format!("{p} MAD"))), ..Default::default() });
    }
    out.retain(|r: &Ride| !r.number.is_empty());
    out
}

/// Checked, and ready to be written.
#[derive(Debug)]
pub struct Ready { ride: Ride, pub first: Date, departs: Moment, arrives: Moment, kind: &'static str }
pub fn check(d: &Data, r: &Ride, today: Date) -> std::result::Result<Ready, &'static str> {
    let (from, to) = (r.from.trim(), r.to.trim());
    if from.is_empty() { return Err("Enter the departure station.") }
    if to.is_empty() { return Err("Enter the arrival station.") }
    if from.eq_ignore_ascii_case(to) { return Err("Departure and arrival must be different.") }
    let w = words(&r.date); let first = day(&w, today).ok_or("Enter the departure date.")?;
    let time = |t: &str| match t.trim() { "" => Ok(None), t => clock(&t.replace('.', ":")).map(Some).ok_or("Enter times like this: 9:05.") };
    let (leaves, lands) = (time(&r.leaves)?, time(&r.lands)?);
    // One that arrives earlier than it leaves arrives the next day.
    let last = r.lands_on.parse().ok().filter(|l: &Date| *l >= first && (*l - first).get_days() < 4).unwrap_or(if let (Some(a), Some(b)) = (leaves, lands) && b < a { first.checked_add(1.day()).unwrap_or(first) } else { first });
    let at = |d_: Date, t: Option<Time>, place: &str| Moment { local: d_.to_datetime(t.unwrap_or_default()), day_only: t.is_none(), zone: d.station_called(place).and_then(|p| p.text("zone").map(String::from)).or_else(|| airports::zone_of(r.country, "").map(Into::into)) };
    Ok(Ready { departs: at(first, leaves, from), arrives: at(last, lands, to), kind: if r.bus { "bus" } else { "train" }, ride: Ride { from: from.into(), to: to.into(), number: tidy(&r.number), code: tidy(&r.code), ..r.clone() }, first })
}
impl Ready {
    /// Those on the ticket whom the app knows. Without names it is the user's own.
    fn known(&self, d: &Data) -> Vec<(String, String)> {
        if self.ride.riders.is_empty() { return vec![(ME.into(), self.ride.seats.clone())] }
        self.ride.riders.iter().filter_map(|(n, s)| Some((d.people.iter().find(|p| d.get(p).and_then(|p| p.text("name")).is_some_and(|x| same(x, n)))?.clone(), s.clone()))).collect()
    }
    /// Whose trip it is: the user's if their name is on it, else a friend's.
    pub fn owner(&self, d: &Data) -> String { let k = self.known(d); if k.iter().any(|p| p.0 == ME) { ME.into() } else { k.into_iter().next().map_or(UNNAMED.into(), |p| p.0) } }
}
pub fn is(d: &Data, r: &Ready, x: &Record) -> bool {
    x.kind() == r.kind && d.begins(x).is_some_and(|m| m.local.date() == r.first && (m.local == r.departs.local || m.day_only || r.departs.day_only))
        && (!r.ride.number.is_empty() && x.text("number").is_some_and(|n| tidy(n) == r.ride.number) || r.ride.number.is_empty() && x.text("from").is_some_and(|p| d.station_called(&r.ride.from).is_some_and(|s| s.id == p)))
}
#[cfg(test)]
pub fn twice(d: &Data, r: &Ready) -> bool { there(d, r).is_some() }
pub fn there<'a>(d: &'a Data, r: &Ready) -> Option<&'a Record> {
    // Only among the trips of the one it is for: a friend on the same train has a ticket of their own.
    let owner = r.owner(d);
    d.trips.iter().flat_map(|t| t.items.iter().map(move |i| (t, i))).filter_map(|(t, i)| Some((t, d.get(i)?))).filter(|(t, x)| t.owner == owner || x.members("people").any(|p| p == owner)).map(|f| f.1).find(|x| is(d, r, x))
}
pub fn steps(d: &Data, r: &Ready, trip: Option<&str>) -> Result<(Vec<Step>, String)> {
    let (x, mut out) = (&r.ride, vec![]);
    let mut place = |name: &str| -> Result<String> {
        if let Some(p) = d.station_called(name) { return Ok(p.id.clone()) }
        let id = new_id("place")?;
        out.extend([Step::Create(id.clone()), set(&id, "name", json!(name)), set(&id, "type", json!("station"))]);
        if !x.country.is_empty() { out.push(set(&id, "country", json!(x.country))) }
        if let Some(z) = airports::zone_of(x.country, "") { out.push(set(&id, "zone", json!(z))) }
        Ok(id)
    };
    let (from, to) = (place(&x.from)?, place(&x.to)?);
    let ride = new_id(r.kind)?;
    out.push(Step::Create(ride.clone()));
    let (who, owner) = (r.known(d), r.owner(d));
    let trip = in_trip(d, trip, r.first, r.arrives.local.date(), d.town_or(&to, &x.to), &to, &owner, &mut out)?;
    for (f, v) in [("trip", json!(trip)), ("from", json!(from)), ("to", json!(to)), ("departs", serde_json::to_value(&r.departs)?), ("arrives", serde_json::to_value(&r.arrives)?)] { out.push(set(&ride, f, v)) }
    let on = d.trip(&trip).map(|t| t.people.clone()).unwrap_or_default();
    for (p, seat) in who.iter().cloned().chain(who.is_empty().then(|| (owner.clone(), String::new()))) {
        out.push(set(&ride, &format!("people/{p}"), json!(true)));
        if !seat.is_empty() && !seat.contains(',') { out.push(set(&ride, &format!("people/{p}/seat"), json!(seat))) }
        if p != owner && !on.contains(&p) { out.push(set(&trip, &format!("people/{p}"), json!(true))) }
    }
    // Whose these are, the ticket does not say: a note, which the user can change.
    let unsaid = x.seats.split(", ").filter(|s| !s.is_empty() && !who.iter().any(|w| w.1 == *s)).collect::<Vec<_>>().join(", ");
    let unsaid = if unsaid.is_empty() { unsaid } else { say("Seats on the ticket: {}", &[&unsaid]) };
    for (f, v) in [("number", &x.number), ("service", &x.service), ("coach", &x.coach), ("note", &unsaid)] { if !v.trim().is_empty() { out.push(set(&ride, f, json!(v.trim()))) } }
    if !x.company.is_empty() {
        let id = match d.company_called(&x.company) { Some(c) => c.id.clone(), None => { let id = new_id("company")?; out.extend([Step::Create(id.clone()), set(&id, "name", json!(x.company))]); id } };
        out.push(set(&ride, "company", json!(id)));
    }
    if let Some(b) = booking(d, &trip, &x.code, &owner, &mut out)? {
        if let Some((amount, currency)) = &x.price { out.push(set(&b, "price", json!({ "amount": if amount.fract() == 0. { json!(*amount as i64) } else { json!(amount) }, "currency": currency }))) }
        out.push(set(&ride, "booking", json!(b)));
    }
    Ok((out, ride))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::apply;
    use tripview_core::Store;
    fn today() -> Date { "2030-02-10".parse().unwrap() }
    fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-ride-{}", std::process::id()))).unwrap() }
    const EMAIL: &str = "Trenitalia\nConferma di acquisto\nIntercity 999 del 01/03/2030\nMilano Centrale (09:30) - Savona\u{2009}(12:10)\nPasseggero | Ann Reed\nCarrozza/Posto | 3/5D\nPNR | ABCDEF\n----------\nImporto | Eur 23.50\nIntercity 999 del 01/03/2030\nMilano Centrale (09:30) - Savona (12:10)\nPasseggero | BEN REED\nCarrozza/Posto | 3/5C\nPNR | ABCDEF\nImporto | Eur 23.50\nRegionale 9998 del 01/03/2030\nSavona (12:55) - Laigueglia (13:53)\nPasseggero | Ann Reed\nImporto | Eur 7.30";

    #[test]
    fn the_emails_and_documents_of_trenitalia_are_understood() {
        let a = read(EMAIL, today());
        assert_eq!(a.len(), 2, "{a:?}");
        assert_eq!((a[0].service.as_str(), a[0].number.as_str(), a[0].date.as_str(), a[0].from.as_str(), a[0].to.as_str(), a[0].leaves.as_str(), a[0].lands.as_str(), a[0].coach.as_str(), a[0].seats.as_str(), a[0].code.as_str()), ("Intercity", "999", "2030-03-01", "Milano Centrale", "Savona", "09:30", "12:10", "3", "5D, 5C", "ABCDEF"));
        assert_eq!(a[0].riders, [("Ann Reed".to_string(), "5D".to_string()), ("BEN REED".into(), "5C".into())]);
        assert_eq!((a[1].number.as_str(), a[1].code.as_str(), a[1].price.clone()), ("9998", "", Some((7.3, "EUR".into()))));
        let old = read("Trenitalia\nTreno:  Intercity  998  del  01/03/2030\nPartenza: Melito Di Porto (Ore: 12:35);  Arrivo: Taranto (Ore: 18:50)\nCarrozza: 3; Posto: 2A, (Posti a sedere con prenotazione) ;\nTariffa: Super;  2ª CLASSE  Nome Viaggiatore: ANN REED;\nCodice prenotazione (PNR): ZZZZZZ\nPrezzo Totale: EUR 16.90", today());
        assert_eq!((old.len(), old[0].from.as_str(), old[0].to.as_str(), old[0].lands.as_str(), old[0].coach.as_str(), old[0].riders.clone(), old[0].code.as_str(), old[0].price.clone()), (1, "Melito Di Porto", "Taranto", "18:50", "3", vec![("ANN REED".into(), "2A".into())], "ZZZZZZ", Some((16.9, "EUR".into()))));
        let pdf = read("Trenitalia\nVIAGGIO da Milano Centrale a Reggio Centrale il 01/03/2030 alle ore 20:30 PNR: QQQQQQ\nStazione di Partenza\nMilano Centrale\nOre 20:30 - 01/03/2030\nStazione di Arrivo\nReggio Di Calabria\nCentrale\nOre 07:09 - 02/03/2030\nTreno: Frecciarossa 997\nServizio: 2° Standard\nCarrozza:  7\nPosti: 9A, 9B\nImporto totale* 51.00 €\nNome Passeggero (Adulto)\nANN REED\nNome Passeggero (Adulto)\nBen Reed\nVIAGGIO da Savona a Alassio\nStazione di Partenza\nSavona\nOre 12:55 - 02/03/2030\nStazione di Arrivo\nAlassio\nOre 13:53 - 02/03/2030\nTreno: Regionale 9996", today());
        assert_eq!((pdf.len(), pdf[0].to.as_str(), pdf[0].lands_on.as_str(), pdf[0].seats.as_str(), pdf[0].code.as_str(), pdf[0].riders.len(), pdf[0].riders[0].1.as_str(), pdf[0].price.clone(), pdf[1].code.as_str(), pdf[1].number.as_str()), (2, "Reggio Di Calabria Centrale", "2030-03-02", "9A, 9B", "QQQQQQ", 2, "", Some((51., "EUR".into())), "", "9996"));
    }
    #[test]
    fn buses_and_other_railways_are_understood() {
        let b = read("Oslo - Bergen\nvenerdì 1 mar 2030\n20:45\n22:40\nStazione di Oslo Nord\n\u{e996} Street 1\n\u{e884} Tratta 823 FlixBus\nDirezione Bergen\nGestito da FlixBus B.V.\nBergen - Stazione (King\nStreet)\n\u{e996} Street 2\n\u{e986} Adulto/a Posto a sedere\nAnn Reed 25B\n\u{e8a4} Tariffa totale: 8,98\u{a0}EUR\nwww.flixbus.it/track/order/1112223334", today());
        assert_eq!((b.len(), b[0].bus, b[0].number.as_str(), b[0].from.as_str(), b[0].to.as_str(), b[0].leaves.as_str(), b[0].lands.as_str(), b[0].riders.clone(), b[0].code.as_str(), b[0].price.clone()), (1, true, "823", "Stazione di Oslo Nord", "Bergen - Stazione (King Street)", "20:45", "22:40", vec![("Ann Reed".into(), "25B".into())], "1112223334", Some((8.98, "EUR".into()))));
        let o = read("ONCF\nNom/ Last Name: REED : \u{627} Dossier Voyage/Travel folder : ABC123 :\nPrénom/ First Name: ANN :\n59,00 dh\nALLER LE/DEPARTURE 01/03/2030 \u{627}\nFES 11:35 \u{627}\nTrain N° 120 \u{627}\nVoiture/Coach: 24 :\nPlace/Seat: 14 :\n02:58 GRAND PUBLIC\nRABAT VILLE 14:33 \u{627}", today());
        assert_eq!((o.len(), o[0].from.as_str(), o[0].to.as_str(), o[0].lands.as_str(), o[0].number.as_str(), o[0].coach.as_str(), o[0].riders.clone(), o[0].code.as_str(), o[0].price.clone()), (1, "FES", "RABAT VILLE", "14:33", "120", "24", vec![("ANN REED".into(), "14".into())], "ABC123", Some((59., "MAD".into()))));
        let a = read("Sedile\n4\nAutobus\n1\n1 marzo 2030\n16:45\nTOLEDO\nESTACION DEL SUR,\nCALLE MAYOR 80\n1 marzo 2030\n12:30\nOVIEDO\n(NORD)\nIl tuo biglietto\nwww.alsa.es", today());
        assert_eq!((a.len(), a[0].from.as_str(), a[0].to.as_str(), a[0].leaves.as_str(), a[0].lands.as_str(), a[0].number.as_str(), a[0].seats.as_str()), (1, "OVIEDO (NORD)", "TOLEDO ESTACION DEL SUR", "12:30", "16:45", "1", "4"));
        assert!(read("Trenitalia: fino al 50% di sconto del 01/03/2030", today()).is_empty());
    }
    #[test]
    fn a_ticket_for_someone_else_is_no_trip_of_the_users() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { e.set(ME, "name", "Ben Reed")?; e.set("person:ann", "name", "Ann Reed") }).unwrap();
        let all = read(EMAIL, today());
        let d = data(&s);
        let (both, hers) = (check(&d, &all[0], today()).unwrap(), check(&d, &all[1], today()).unwrap());
        assert_eq!((both.owner(&d).as_str(), hers.owner(&d).as_str()), (ME, "person:ann"));
        let (st, id) = steps(&d, &both, None).unwrap(); let undo = apply(&mut s, &st).unwrap();
        let d = data(&s); let r = d.get(&id).unwrap();
        assert!(twice(&d, &both) && !twice(&d, &hers));
        assert_eq!((r.text(&format!("people/{ME}/seat")), r.text("people/person:ann/seat"), r.moment("departs").unwrap().zone.as_deref(), d.trips[0].people.len()), (Some("5C"), Some("5D"), Some("Europe/Rome"), 2));
        // Each has their own, so nothing is said of all together. Without names it is.
        assert_eq!(r.text("note"), None);
        let nameless = Ride { riders: vec![], seats: "5C, 5D".into(), ..all[0].clone() };
        assert!(steps(&d, &check(&d, &nameless, today()).unwrap(), None).unwrap().0.iter().any(|s| format!("{s:?}").contains("5C, 5D")));
        // The station it arrived at is the one the next leaves from.
        let (st, id2) = steps(&d, &hers, None).unwrap(); apply(&mut s, &st).unwrap();
        let d = data(&s);
        assert_eq!((d.trips.len(), d.get(&id2).unwrap().text("from"), d.trips_of(ME).len()), (2, d.get(&id).unwrap().text("to"), 1));
        // She has it already. The user, on the same train with a ticket of their own, has not.
        let mine = Ride { riders: vec![("Ben Reed".into(), String::new())], ..all[1].clone() };
        assert!(twice(&d, &hers) && !twice(&d, &check(&d, &mine, today()).unwrap()));
        apply(&mut s, &undo).unwrap();
        let stranger = Ride { riders: vec![("Cat Moe".into(), String::new())], ..all[1].clone() };
        let d = data(&s); assert_eq!(check(&d, &stranger, today()).unwrap().owner(&d), UNNAMED);
        assert!(check(&d, &Ride::default(), today()).is_err());
    }
}
