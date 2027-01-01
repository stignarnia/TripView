//! What the user corrects in a thing that is there already: its fields as they can be typed, and the steps to write what is not as it was.
//! Only what was changed is written, so nothing that a service said is ever copied into the record.
use crate::{add::{self, clock, day, set, tidy, words}, airlines, seats, data::Data, edit::Step, live, same, track, words::{date, t}};
use anyhow::Result;
use jiff::{ToSpan, civil::Date};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tripview_core::{Moment, Record, airports, kinds::{self, ME, Shape, TRAVELLER, Type}, new_id};

/// How a field is typed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part { Words, /** Several lines. */ Long, Number, Yes, /** One of a few words, kept in English. */ Pick(&'static [&'static str]), /** Any number of them. */ Several(&'static [&'static str]), /** Of a moment: its day. */ Day, /** Its hour, if that is known. */ Hour, Date, Port, Place, Company, Booking, Money, /** Somebody who is not among the people yet. */ Someone }
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub key: String, pub part: Part, pub name: String, pub section: String, /** As it was. */ pub was: String, pub text: String }
impl Entry { pub fn changed(&self) -> bool { self.text.trim() != self.was.trim() } }

const SEATS: &[&str] = &["window", "middle", "aisle"];
const CABINS: &[&str] = &["economy", "premium economy", "business", "first"];
const PURPOSES: &[&str] = &["leisure", "business", "other"];
/// Written in capitals, however they are typed.
const CAPITALS: &[&str] = &["registration", "from_gate", "to_gate", "from_terminal", "to_terminal"];
/// A field is one line: the ends of lines are shown by this sign.
pub const LINE: char = '↵';

fn picks(key: &str) -> Option<&'static [&'static str]> { match key { "seat_type" => Some(SEATS), "cabin" => Some(CABINS), "purpose" => Some(PURPOSES), _ => None } }
fn plain(v: Option<&Value>) -> String { match v { Some(Value::String(s)) => s.replace('\n', &LINE.to_string()), Some(Value::Null) | None => String::new(), Some(Value::Bool(b)) => if *b { "yes".into() } else { String::new() }, Some(v) => v.to_string() } }

/// All that can be corrected in it, in the order of its description, then what is not described.
pub fn entries(d: &Data, r: &Record) -> Vec<Entry> {
    let mut out = vec![];
    let mut put = |key: &str, part, name: &str, section: &str, was: String| out.push(Entry { key: key.into(), part, name: name.into(), section: section.into(), text: was.clone(), was });
    let Some(k) = kinds::kind(r.kind()) else { return out };
    for f in k.fields {
        let (name, section, v) = (t(f.name), t(f.section), r.get(f.key));
        if ["trip", "owner", "status"].contains(&f.key) && k.item || f.key == "owner" { continue }
        match f.is {
            Type::Of("file") | Type::Set(_) | Type::Point => {}
            Type::Moment => {
                let m = r.moment(f.key);
                // Under its section it is only "Scheduled": the hour stands beside the day.
                put(f.key, Part::Day, name, section, m.as_ref().map(|m| date(m.local.date())).unwrap_or_default());
                put(f.key, Part::Hour, t("Hour"), section, m.filter(|m| !m.day_only).map(|m| m.local.strftime("%H:%M").to_string()).unwrap_or_default());
            }
            Type::Date => put(f.key, Part::Date, name, section, r.text(f.key).and_then(|x| x.parse().ok()).map(date).unwrap_or_default()),
            Type::Yes => put(f.key, Part::Yes, name, section, plain(v)),
            Type::Number => put(f.key, Part::Number, name, section, plain(v)),
            Type::Money => put(f.key, Part::Money, name, section, v.map(|v| format!("{} {}", v["amount"], v["currency"].as_str().unwrap_or_default()).trim().to_string()).unwrap_or_default()),
            Type::Of("place") => {
                let port = r.kind() == "flight";
                put(f.key, if port { Part::Port } else { Part::Place }, name, section, r.text(f.key).map(|p| if port { d.code(p).map_or_else(|| d.town(p), Into::into) } else { d.get(p).and_then(|p| p.text("name")).unwrap_or_default().into() }).unwrap_or_default());
                // A hotel or a restaurant has an address, which is corrected here too.
                if f.key == "place" { for (at, name) in [("address", "Address"), ("city", "City")] { put(&format!("@{}/{at}", f.key), if at == "address" { Part::Long } else { Part::Words }, t(name), section, plain(r.text(f.key).and_then(|p| d.get(p)?.get(at)))) } }
            }
            Type::Of("company") => put(f.key, Part::Company, name, section, r.text(f.key).map(|c| d.company_name(c)).unwrap_or_default()),
            Type::Of("booking") => put(f.key, Part::Booking, t("Booking code"), section, r.text(f.key).and_then(|b| d.get(b)).and_then(|b| b.text("code").or(b.text("reference"))).unwrap_or_default().into()),
            Type::Of(_) => {}
            // Said of the whole trip, unless this one has its own.
            _ if f.key == "purpose" => put(f.key, Part::Pick(PURPOSES), name, section, d.purpose(r).unwrap_or_default().into()),
            Type::Long => put(f.key, Part::Long, name, section, plain(v)),
            _ => put(f.key, picks(f.key).map_or(Part::Words, Part::Pick), name, section, plain(v)),
        }
    }
    for key in r.fields().filter(|x| !x.contains('/') && !k.fields.iter().any(|f| f.key == *x) && matches!(r.get(x), Some(Value::String(_)))) { put(key, Part::Words, key, t("Other"), plain(r.get(key))) }
    if r.kind() == "person" { for key in r.fields().filter(|x| x.starts_with("loyalty/")) { put(key, Part::Words, &d.company_name(&key[8..]), t("Loyalty"), plain(r.get(key))) } }
    if k.fields.iter().any(|f| matches!(f.is, Type::Set("person"))) && r.kind() != "booking" {
        // Those on board first.
        let mut people: Vec<&String> = d.people.iter().filter(|p| *p != kinds::UNNAMED || r.members("people").any(|m| m == *p)).collect();
        people.sort_by_key(|p| !r.members("people").any(|m| m == **p));
        for p in people {
            put(&format!("people/{p}"), Part::Yes, &d.person(p), t("Travellers"), plain(r.get(&format!("people/{p}"))));
            // Seats, tickets and the like only where one rides along. A hotel and a rental have members too. What is there already can be corrected anywhere.
            let fits = |key: &str| match key { "coach" => r.kind() == "train", "seat_special" => r.kind() == "flight", "loyalty" => r.kind() != "activity", _ => !matches!(r.kind(), "stay" | "car" | "activity") };
            if k.item { for f in TRAVELLER.iter().filter(|f| !matches!(f.is, Type::Of(_)) && (fits(f.key) || r.get(&format!("people/{p}/{}", f.key)).is_some_and(|v| !v.is_null()))) { let key = format!("people/{p}/{}", f.key);
                // Both as the map of the plane has it, where nobody said otherwise.
                let (part, was) = match f.key {
                    "seat_type" => (Part::Pick(SEATS), d.seat_type(r, p).unwrap_or_default()),
                    "seat_special" => (Part::Several(seats::SPECIAL), r.text(&key).map(String::from).or_else(|| d.seat_is(r, p).map(|a| seats::kept(&a))).unwrap_or_default()),
                    _ => (picks(f.key).map_or(Part::Words, Part::Pick), plain(r.get(&key))),
                };
                put(&key, part, t(f.name), t("Travellers"), was) } }
        }
        put("someone", Part::Someone, t("New person"), t("Travellers"), String::new());
    }
    // Each section once, where it came first.
    let order: Vec<String> = out.iter().fold(vec![], |mut o, e| { if !o.contains(&e.section) { o.push(e.section.clone()) } o });
    out.sort_by_key(|e| order.iter().position(|s| *s == e.section));
    out
}

/// What the map of the plane says of the seats as they are typed now, by the field it is for: `people/<id>/seat_type` or `people/<id>/seat_special`. And whether it is the map of that very plane: that of a similar one is only proposed, and written once the user saves it.
pub fn by_map(d: &Data, id: &str, all: &[Entry]) -> BTreeMap<String, (String, bool)> {
    let Some(r) = d.get(id).filter(|r| r.kind() == "flight") else { return BTreeMap::new() };
    let seats: Vec<(&str, String)> = all.iter().filter_map(|e| Some((e.key.strip_suffix("/seat")?, e.text.clone()))).collect();
    let now: Vec<String> = seats.iter().map(|s| s.1.clone()).collect();
    seats.iter().flat_map(|(who, seat)| { let (kind, special, sure) = d.by_map(r, seat, &now); [kind.map(|k| (format!("{who}/seat_type"), (k.to_string(), sure))), special.map(|s| (format!("{who}/seat_special"), (seats::kept(&s), sure)))] }).flatten().collect()
}
fn by_seat(key: &str) -> bool { key.ends_with("/seat_type") || key.ends_with("/seat_special") }

type No = &'static str;
struct Place { id: Option<String>, zone: Option<String> }

/// What to write. `own`: the record as the user has it, without what services said.
pub fn steps(d: &Data, own: &Record, all: &[Entry], today: Date) -> Result<Result<Vec<Step>, No>> {
    let (id, mut out) = (own.id.as_str(), vec![]);
    let shape = kinds::kind(own.kind()).map_or(Shape::None, |k| k.shape);
    let Some(shown) = d.get(id) else { return Ok(Err("This item no longer exists.")) };
    let changed: Vec<&Entry> = all.iter().filter(|e| e.changed()).collect();
    if changed.is_empty() { return Ok(Ok(vec![])) }
    let of = |key: &str, part: Part| all.iter().find(|e| e.key == key && e.part == part);
    let null = |t: &str| if t.is_empty() { Value::Null } else { json!(t.replace(LINE, "\n")) };

    // Where: the zone of its times depends on it.
    let mut places: BTreeMap<&str, Place> = BTreeMap::new();
    for e in changed.iter().filter(|e| matches!(e.part, Part::Port | Part::Place)) {
        let text = e.text.trim();
        let place = if text.is_empty() {
            if shape == Shape::Journey { return Ok(Err("Enter a departure and an arrival.")) }
            Place { id: None, zone: None }
        } else if e.part == Part::Port {
            let Some(a) = add::place(text).or_else(|| airports::by_words(&text.to_lowercase().split_whitespace().map(String::from).collect::<Vec<_>>())) else { return Ok(Err("Unknown airport. Enter its three-letter code.")) };
            Place { id: Some(add::port(d, a, &mut out)), zone: Some(a.zone.into()) }
        } else if let Some(p) = d.place_called(text) {
            Place { id: Some(p.id.clone()), zone: p.text("zone").map(Into::into) }
        } else {
            // A new one, of the sort of the old one.
            let (new, old) = (new_id("place")?, shown.text(&e.key).and_then(|p| d.get(p)));
            out.extend([Step::Create(new.clone()), set(&new, "name", json!(text))]);
            let sort = old.and_then(|o| o.text("type")).or(match own.kind() { "train" | "bus" | "ferry" => Some("station"), "stay" => Some("hotel"), _ => None });
            if let Some(s) = sort { out.push(set(&new, "type", json!(s))) }
            for at in ["address", "city"] { let key = format!("@{}/{at}", e.key); if let Some(a) = all.iter().find(|a| a.key == key && !a.text.trim().is_empty()) { out.push(set(&new, at, null(a.text.trim()))) } }
            Place { id: Some(new), zone: None }
        };
        out.push(set(id, &e.key, place.id.as_ref().map_or(Value::Null, |p| json!(p))));
        places.insert(&e.key, place);
    }
    for e in changed.iter().filter(|e| e.key.starts_with('@')) {
        let (field, at) = e.key[1..].split_once('/').unwrap_or_default();
        if places.contains_key(field) { continue }
        let Some(p) = shown.text(field) else { return Ok(Err("Enter the place name.")) };
        out.push(set(p, at, null(e.text.trim())));
        // Elsewhere than it was: it is looked for again. Not for a space or a comma.
        if tidy(&e.text) != tidy(&e.was) { out.push(set(p, "at", Value::Null)) }
    }

    // When.
    let side = |key: &str| if shape != Shape::Journey { "place" } else if key.starts_with("depart") || ["took_off", "boarding"].contains(&key) { "from" } else { "to" };
    let begins = if shape == Shape::Journey { "departs" } else { "arrives" };
    let zone = |key: &str, old: Option<&Moment>| match places.get(side(key)) {
        Some(p) => p.zone.clone().or_else(|| old.and_then(|m| m.zone.clone())),
        None => old.and_then(|m| m.zone.clone()).or_else(|| shown.text(side(key)).and_then(|p| d.get(p)?.text("zone")).map(Into::into)),
    };
    let mut moments: BTreeMap<&str, Option<Moment>> = BTreeMap::new();
    let (mut moved, mut timed) = (0, false);
    let keys: Vec<&str> = all.iter().filter(|e| e.part == Part::Day).map(|e| e.key.as_str()).collect();
    for key in &keys {
        let (Some(a), Some(b)) = (of(key, Part::Day), of(key, Part::Hour)) else { continue };
        if !a.changed() && !b.changed() { continue }
        timed = true;
        let old = shown.moment(key);
        let hour = match b.text.trim() { "" => None, h => match clock(&h.replace('.', ":")) { Some(h) => Some(h), None => return Ok(Err("Enter times like this: 9:05.")) } };
        // Without a year, that of before.
        let from = old.as_ref().map_or(today, |m| Date::constant(m.local.year(), 1, 1));
        let on = match a.text.trim() {
            "" if hour.is_none() => { moments.insert(key, None); continue }
            // Only an hour, where nothing was known: on the day it begins.
            "" => match shown.moment(begins) { Some(m) => m.local.date(), None => return Ok(Err("Enter a date.")) },
            _ if !a.changed() => old.as_ref().map_or(today, |m| m.local.date()),
            x => match day(&words(x), from) { Some(x) => x, None => return Ok(Err("Enter the date like this: 1 March 2030.")) },
        };
        if *key == begins && let Some(m) = &old { moved = (on - m.local.date()).get_days() }
        moments.insert(key, Some(Moment { local: on.to_datetime(hour.unwrap_or_default()), day_only: hour.is_none(), zone: zone(key, old.as_ref()) }));
    }
    if shape != Shape::None && moments.get(begins).is_some_and(Option::is_none) { return Ok(Err("Enter a date.")) }
    // The others go with the day, and all with the place. Only what the user has: what a service said of the old day is dropped below.
    for key in &keys {
        if moments.contains_key(key) { continue }
        let Some(m) = own.moment(key) else { continue };
        let new = Moment { local: m.local.checked_add(moved.days())?, day_only: m.day_only, zone: zone(key, Some(&m)) };
        if new != m { moments.insert(key, Some(new)); }
    }
    let at = |key: &str| moments.get(key).cloned().unwrap_or_else(|| shown.moment(key));
    if (timed || !places.is_empty()) && let (Some(a), Some(b)) = (at("departs"), at("arrives")) {
        let (a, b) = if shape == Shape::Journey { (a, b) } else { (b, a) };
        let wrong = if a.day_only || b.day_only { b.local.date() < a.local.date() && (shape != Shape::Journey || (a.local.date() - b.local.date()).get_days() > 1) } else { b.order() < a.order() };
        if wrong { return Ok(Err("The end must be after the start. Check dates and times.")) }
    }
    for (key, m) in &moments { out.push(set(id, key, serde_json::to_value(m)?)) }

    // What the map of that very plane says of a seat is not copied. If the seat is another, what was said of the old one goes.
    let (map, moved_seat) = (by_map(d, id, all), changed.iter().any(|e| e.key.ends_with("/seat")));
    for e in all.iter().filter(|e| by_seat(&e.key) && (e.changed() || moved_seat)) {
        let (text, had) = (e.text.trim(), own.text(&e.key));
        let new = Some(text).filter(|x| !x.is_empty() && map.get(&e.key).is_none_or(|m| m.0 != *x || !m.1));
        if had != Some(text) && had != new { out.push(set(id, &e.key, new.map_or(Value::Null, |x| json!(x)))) }
    }

    // What else there is.
    let mut airline = false;
    for e in changed.iter().filter(|e| !by_seat(&e.key)) {
        let (key, text) = (e.key.as_str(), e.text.trim());
        match e.part {
            Part::Day | Part::Hour | Part::Port | Part::Place => {}
            Part::Words | Part::Long if key.starts_with('@') => {}
            Part::Words | Part::Long | Part::Pick(_) | Part::Several(_) => {
                let text = match key {
                    "number" if own.kind() == "flight" => tidy(text),
                    "aircraft" => live::plane_typed(text),
                    k if CAPITALS.contains(&k) || k.ends_with("/seat") => text.to_uppercase(),
                    _ => text.to_string(),
                };
                out.push(set(id, key, null(&text)));
            }
            Part::Yes => out.push(set(id, key, if text.is_empty() { json!(false) } else { json!(true) })),
            Part::Number => out.push(set(id, key, if text.is_empty() { Value::Null } else { match text.parse::<i64>().map(Value::from).or_else(|_| text.replace(',', ".").parse::<f64>().map(Value::from)) { Ok(n) => n, Err(_) => return Ok(Err("Enter a number.")) } })),
            Part::Date => out.push(set(id, key, if text.is_empty() { Value::Null } else { match day(&words(text), today) { Some(x) => json!(x.to_string()), None => return Ok(Err("Enter the date like this: 1 March 2030.")) } })),
            Part::Money => out.push(set(id, key, if text.is_empty() { Value::Null } else {
                let (n, c): (String, String) = text.chars().filter(|c| !c.is_whitespace()).partition(|c| c.is_ascii_digit() || ".,".contains(*c));
                let n = if n.contains(',') && !n.contains('.') { n.replace(',', ".") } else { n.replace(',', "") };
                let c = match c.as_str() { "€" => "EUR".to_string(), "£" => "GBP".into(), "$" => "USD".into(), c => c.to_uppercase() };
                match n.parse::<f64>() { Ok(n) if c.len() == 3 => json!({ "amount": if n.fract() == 0. { json!(n as i64) } else { json!(n) }, "currency": c }), _ => return Ok(Err("Enter the price like this: 120 EUR.")) }
            })),
            Part::Company => { airline |= key == "airline"; let c = company(d, own.kind(), text, &mut out)?; out.push(set(id, key, c)) }
            Part::Booking => {
                let code = if own.kind() == "flight" { tidy(text) } else { text.to_string() };
                let (trip, old) = (shown.text("trip").unwrap_or_default(), shown.text(key).and_then(|b| d.get(b)));
                let twin = |b: &str| d.get(b).is_some_and(|b| b.text("code") == Some(&code));
                let known = d.trip(trip).into_iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)?.text("booking")).any(twin);
                match old {
                    _ if code.is_empty() => out.push(set(id, key, Value::Null)),
                    // The same booking, whose code was wrong.
                    Some(b) if !known => out.push(set(&b.id, if b.text("code").is_none() && b.text("reference").is_some() { "reference" } else { "code" }, json!(code))),
                    _ => { let owner = d.trip(trip).map_or(kinds::ME.to_string(), |t| t.owner.clone()); if let Some(b) = add::booking(d, trip, &code, &owner, &mut out)? { out.push(set(id, key, json!(b))) } }
                }
            }
            Part::Someone => {
                // The same new name twice is one person.
                let twice = out.iter().any(|s| matches!(s, Step::Set(p, f, Value::String(n)) if p.starts_with("person:") && f == "name" && n.to_lowercase() == text.to_lowercase()));
                if twice { continue }
                let who = match d.people.iter().find(|p| d.person(p).to_lowercase() == text.to_lowercase()) { Some(p) => p.clone(), None => { let p = new_id("person")?; out.extend([Step::Create(p.clone()), set(&p, "name", json!(text))]); p } };
                out.push(set(id, &format!("people/{who}"), json!(true)));
            }
        }
    }
    // Whoever comes on a trip is on everything in it. From a stretch they did not make, the user takes them off.
    if let Some(trip) = d.trip(id) {
        let new: Vec<String> = out.iter().filter_map(|s| match s { Step::Set(r, f, Value::Bool(true)) if r == id => f.strip_prefix("people/").filter(|p| !p.contains('/') && !trip.people.iter().any(|x| x == p)).map(String::from), _ => None }).collect();
        for r in trip.items.iter().filter_map(|i| d.get(i)) { for p in new.iter().filter(|p| !r.members("people").any(|x| x == **p)) { out.push(set(&r.id, &format!("people/{p}"), json!(true))) } }
    }
    // Whoever is on it is on the trip.
    if let Some(trip) = own.text("trip").and_then(|t| d.trip(t)) {
        let new: Vec<String> = out.iter().filter_map(|s| match s { Step::Set(r, f, Value::Bool(true)) if r == id => f.strip_prefix("people/").filter(|p| !p.contains('/') && !trip.people.iter().any(|x| x == p)).map(String::from), _ => None }).collect();
        for p in new { out.push(set(&trip.id, &format!("people/{p}"), json!(true))) }
    }
    if own.kind() == "flight" {
        let is = |key: &str| changed.iter().any(|e| e.key == key);
        // The airline is in the number.
        if is("number") && !airline && let Some(n) = of("number", Part::Words) {
            let n = tidy(&n.text);
            let code = [3, 2].into_iter().find_map(|k| n.get(..k).filter(|a| airlines::airline(a, None).is_some() && n.len() > k && n[k..].bytes().all(|b| b.is_ascii_digit())));
            if let Some(c) = code { let c = company(d, "flight", c, &mut out)?; if shown.text("airline") != c.as_str() { out.push(set(id, "airline", c)) } }
        }
        // It is another flight than the one that was asked about.
        let other = is("number") || is("from") || is("to") || moved != 0;
        another(d, id, other, is("registration"), &mut out);
    }
    if let Some(trip) = own.text("trip") {
        let span = |m: Option<Moment>| m.map(|m| m.local.date());
        let ends = if shape == Shape::Journey { "arrives" } else { "departs" };
        stretch(d, trip, Some((id, span(at(begins)), span(at(ends)).or(span(at(begins))))), &mut out);
        // Whoever joined and was on the same one by themselves is on this one now. If it became another journey, that is for the next time.
        if !out.iter().any(|s| matches!(s, Step::Set(r, f, _) if r == id && ["number", "from", "to", "departs"].contains(&f.as_str()))) && let Some(r) = d.get(id) {
            let come: Vec<String> = out.iter().filter_map(|s| match s { Step::Set(r, f, Value::Bool(true)) if r == id => f.strip_prefix("people/").filter(|p| !p.contains('/')).map(String::from), _ => None }).collect();
            let mut left = std::collections::BTreeSet::new();
            same::joined(d, r, &come.iter().map(String::as_str).collect::<Vec<_>>(), &mut left, &mut out);
            let empty = same::emptied(d, &left, &out); out.extend(empty);
        }
    }
    Ok(Ok(out))
}

/// What services said of a flight that is now another one, or has another plane.
pub(crate) fn another(d: &Data, id: &str, other: bool, plane: bool, out: &mut Vec<Step>) {
    if other { out.extend(live::SERVICES.iter().map(|s| live::answer_id(id, s)).chain([crate::legs::id(id)]).filter(|a| d.get(a).is_some()).map(Step::Delete)) }
    if other || plane { let track = track::id(id); if d.get(&track).is_some() { out.push(Step::Delete(track)) } }
}
/// The few words a field takes, where it is not free.
pub(crate) fn one_of(key: &str) -> Option<&'static [&'static str]> { picks(key.rsplit('/').next().unwrap_or(key)) }

/// The company of that name or code, or a new one.
fn company(d: &Data, kind: &str, text: &str, out: &mut Vec<Step>) -> Result<Value> {
    if text.is_empty() { return Ok(Value::Null) }
    let code = tidy(text);
    let air = (kind == "flight").then(|| airlines::airline(&code, None).filter(|_| code.len() <= 3).map(|_| code.clone()).or_else(|| airlines::named(text).map(String::from))).flatten();
    if let Some(c) = air { let id = format!("company:{c}"); if d.get(&id).is_none() { out.extend([Step::Create(id.clone()), set(&id, "code", json!(c))]) } return Ok(json!(id)) }
    if let Some(c) = d.company_called(text) { return Ok(json!(c.id)) }
    let id = new_id("company")?;
    out.extend([Step::Create(id.clone()), set(&id, "name", json!(text))]);
    Ok(json!(id))
}

/// The days of a trip, after something in it moved, came or went: they follow if they were those of its things, and otherwise only grow.
/// `changed`: a thing with its new first and last day; without any it is no longer in the trip.
fn stretch(d: &Data, trip: &str, changed: Option<(&str, Option<Date>, Option<Date>)>, out: &mut Vec<Step>) {
    let (Some(t), Some(r)) = (d.trip(trip), d.get(trip)) else { return };
    let was: Vec<(&str, Option<Date>, Option<Date>)> = t.items.iter().filter_map(|i| d.get(i)).map(|r| { let on = |m: Option<Moment>| m.map(|m| m.local.date()); (r.id.as_str(), on(d.begins(r)), on(d.ends(r)).or(on(d.begins(r)))) }).collect();
    let mut now: Vec<_> = was.iter().filter(|w| changed.is_none_or(|c| c.0 != w.0)).copied().collect();
    now.extend(changed.filter(|c| c.1.is_some() || c.2.is_some()));
    let kept = |f: &str| r.text(f).and_then(|x| x.parse::<Date>().ok());
    if let (Some(s), Some(new)) = (kept("start"), now.iter().filter_map(|w| w.1).min()) { if new < s || was.iter().filter_map(|w| w.1).min() == Some(s) && new != s { out.push(set(trip, "start", json!(new.to_string()))) } }
    if let (Some(e), Some(new)) = (kept("end"), now.iter().filter_map(|w| w.2).max()) { if new > e || was.iter().filter_map(|w| w.2).max() == Some(e) && new != e { out.push(set(trip, "end", json!(new.to_string()))) } }
}

/// Puts it into another trip, with whoever is on it.
pub fn hand_over(d: &Data, item: &str, trip: &str) -> Vec<Step> {
    let (Some(r), Some(to)) = (d.get(item), d.trip(trip)) else { return vec![] };
    if r.text("trip") == Some(trip) { return vec![] }
    let mut out = match same::in_trip(d, r, trip) { Some(there) => same::one_of(d, there, r), None => vec![set(item, "trip", json!(trip))] };
    out.extend(r.members("people").filter(|p| !to.people.iter().any(|x| x == p)).map(|p| set(trip, &format!("people/{p}"), json!(true))));
    if let Some(old) = r.text("trip") { stretch(d, old, Some((item, None, None)), &mut out) }
    let on = |m: Option<Moment>| m.map(|m| m.local.date());
    let first = on(d.begins(r));
    stretch(d, trip, Some((item, first, on(d.ends(r)).or(first))), &mut out);
    out
}
/// Puts a flight that was only looked at into a trip, with all who are on that, or into a new one of the user's own, named after where it goes.
pub fn take_in(d: &Data, item: &str, trip: Option<&str>, today: Date) -> Result<Vec<Step>> {
    let Some(r) = d.get(item).filter(|r| r.text("trip").is_none()) else { return Ok(vec![]) };
    // The user is on it already, or the trip has it.
    if let Some(there) = trip.and_then(|t| same::in_trip(d, r, t)).or_else(|| same::elsewhere(d, r, ME)) { return Ok(same::one_of(d, there, r)) }
    let (mut out, who) = match trip.and_then(|t| d.trip(t)) {
        Some(t) => (hand_over(d, item, &t.id), t.people.clone()),
        None => {
            let on = |m: Option<Moment>| m.map(|m| m.local.date());
            let (first, last) = (on(d.begins(r)), on(d.ends(r)));
            let first = first.or(last).unwrap_or(today);
            let (to, mut out) = (r.text("to").unwrap_or_default(), vec![]);
            let trip = crate::add::in_trip(d, None, first, last.unwrap_or(first).max(first), d.city(to), to, ME, &mut out)?;
            out.push(set(item, "trip", json!(trip)));
            (out, vec![ME.to_string()])
        }
    };
    out.extend(who.iter().map(|p| set(item, &format!("people/{p}"), json!(true))));
    Ok(out)
}
/// Takes it away, a trip with all that is in it. It can be brought back.
pub fn delete(d: &Data, id: &str) -> Vec<Step> {
    let mut out: Vec<Step> = d.trip(id).into_iter().flat_map(|t| &t.items).cloned().map(Step::Delete).collect();
    if d.trip(id).is_none() && let Some(t) = d.get(id).and_then(|r| r.text("trip")) { stretch(d, t, Some((id, None, None)), &mut out) }
    out.push(Step::Delete(id.into()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::apply;
    use tripview_core::Store;
    fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-correct-{}", std::process::id()))).unwrap() }
    fn store() -> Store {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (c, z) in [("LIN", "Europe/Rome"), ("OSL", "Europe/Oslo")] { let id = format!("place:{c}"); e.set(&id, "code", c)?; e.set(&id, "city", c)?; e.set(&id, "zone", z)? }
            e.set(ME, "name", "Ann")?; e.set("person:b", "name", "Bob")?;
            for (t, a, b) in [("trip:1", "2030-03-01", "2030-03-08"), ("trip:2", "2030-05-01", "2030-05-02")] { e.set(t, "name", t)?; e.set(t, "owner", ME)?; e.set(t, &format!("people/{ME}"), true)?; e.set(t, "start", a)?; e.set(t, "end", b)? }
            e.set("booking:1", "code", "ABC123")?; e.set("company:SK", "code", "SK")?;
            let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
            for (id, n, a, b, x, y) in [("flight:1", "SK1", "LIN", "OSL", at("2030-03-01T08:00", "Europe/Rome"), at("2030-03-01T10:45", "Europe/Oslo")), ("flight:2", "SK2", "OSL", "LIN", at("2030-03-08T08:00", "Europe/Oslo"), at("2030-03-08T10:45", "Europe/Rome"))] {
                for (k, v) in [("trip", json!("trip:1")), ("number", json!(n)), ("airline", json!("company:SK")), ("from", json!(format!("place:{a}"))), ("to", json!(format!("place:{b}"))), ("departs", x), ("arrives", y), ("booking", json!("booking:1"))] { e.set(id, k, v)? }
                e.set(id, &format!("people/{ME}"), true)?;
            }
            e.set("flight:1", "boarding", at("2030-03-01T07:20", "Europe/Rome"))?; e.set("flight:1", "note", "one\ntwo")?;
            e.set(&live::answer_id("flight:1", "aerodatabox"), "answer", json!({ "fields": { "from_gate": "B7" } }))
        }).unwrap();
        s
    }
    /// Types these, and saves.
    fn typed(s: &mut Store, id: &str, new: &[(&str, Part, &str)]) -> Result<Vec<Step>, No> {
        let d = data(s);
        let mut all = entries(&d, d.get(id).unwrap());
        for (k, p, x) in new { all.iter_mut().find(|e| e.key == *k && (e.part == *p || *p == Part::Words && e.part == Part::Long)).unwrap_or_else(|| panic!("no {k}")).text = (*x).into() }
        let own = s.record(id).unwrap().unwrap();
        steps(&d, &own, &all, "2030-01-01".parse().unwrap()).unwrap().map(|x| apply(s, &x).unwrap())
    }
    fn local(s: &Store, id: &str, k: &str) -> String { let m = s.record(id).unwrap().unwrap().moment(k).unwrap(); format!("{} {}", m.local.strftime("%d %H:%M"), m.zone.unwrap_or_default()) }

    #[test]
    fn a_flight_looked_at_goes_into_a_trip() {
        let mut s = store(); let id = "flight:board-XX5-2030-03-09-LIN";
        s.edit(|e| { e.set("trip:1", "people/person:b", true)?; e.set(id, "number", "XX5")?; e.set(id, "from", "place:LIN")?; e.set(id, "to", "place:OSL")?; e.set(id, "departs", json!({ "local": "2030-03-09T10:00:00", "zone": "Europe/Rome" })) }).unwrap();
        let today: Date = "2030-03-09".parse().unwrap();
        let on = |d: &Data| d.get(id).unwrap().members("people").map(String::from).collect::<Vec<_>>();
        // Into one that is there: it grows by a day, and all who are on it are on the flight.
        let steps = take_in(&data(&s), id, Some("trip:1"), today).unwrap(); let undo = apply(&mut s, &steps).unwrap();
        let d = data(&s); let t = d.trip("trip:1").unwrap();
        assert_eq!((t.end.unwrap().to_string().as_str(), t.items.contains(&id.to_string()), on(&d)), ("2030-03-09", true, vec!["person:b".to_string(), ME.to_string()]));
        // One that is in a trip is not taken again.
        assert!(take_in(&d, id, None, today).unwrap().is_empty());
        apply(&mut s, &undo).unwrap();
        let d = data(&s);
        assert!(crate::board::looked_at(d.get(id).unwrap()) && on(&d).is_empty() && d.trip("trip:1").unwrap().end.unwrap().to_string() == "2030-03-08");
        // Into a new one.
        let before = d.trips.len();
        let undo = apply(&mut s, &take_in(&d, id, None, today).unwrap()).unwrap();
        let d = data(&s); let t = d.trip(d.get(id).unwrap().text("trip").unwrap()).unwrap();
        assert_eq!((d.trips.len(), t.name.as_str(), t.owner.as_str(), t.start, t.end, on(&d)), (before + 1, "OSL", ME, Some(today), Some(today), vec![ME.to_string()]));
        apply(&mut s, &undo).unwrap();
        assert_eq!(data(&s).trips.len(), before);
    }
    #[test]
    fn nothing_is_written_that_was_not_changed() {
        let mut s = store(); let before = s.record("flight:1").unwrap();
        assert_eq!(typed(&mut s, "flight:1", &[]), Ok(vec![]));
        let d = data(&s); let all = entries(&d, d.get("flight:1").unwrap());
        assert_eq!(all.iter().find(|e| e.key == "airline").unwrap().text, "SAS");
        // No section is there twice.
        let mut names: Vec<_> = all.iter().map(|e| &e.section).collect(); names.dedup(); let n = names.len(); names.sort(); names.dedup(); assert_eq!(names.len(), n);
        // The gate a service said is on show, and stays the service's when another field is changed.
        let d = data(&s); assert_eq!(entries(&d, d.get("flight:1").unwrap()).iter().find(|e| e.key == "from_gate").unwrap().text, "B7");
        typed(&mut s, "flight:1", &[(&format!("people/{ME}/seat"), Part::Words, "12a")]).unwrap();
        let r = s.record("flight:1").unwrap().unwrap();
        assert_eq!((r.text(&format!("people/{ME}/seat")), r.get("from_gate"), data(&s).get("flight:1").unwrap().text("from_gate")), (Some("12A"), None, Some("B7")));
        assert_ne!(Some(r), before);
    }
    #[test]
    fn the_purpose_of_the_trip_is_on_show_and_written_only_where_it_differs() {
        let mut s = store(); s.edit(|e| { e.set("trip:1", "purpose", "leisure") }).unwrap();
        let d = data(&s); let all = entries(&d, d.get("flight:1").unwrap());
        assert_eq!(all.iter().find(|e| e.key == "purpose").map(|e| (e.text.as_str(), e.part)), Some(("leisure", Part::Pick(PURPOSES))));
        assert_eq!(typed(&mut s, "flight:1", &[]), Ok(vec![]));
        typed(&mut s, "flight:1", &[("purpose", Part::Pick(PURPOSES), "business")]).unwrap();
        let own = |s: &Store, id: &str| s.record(id).unwrap().unwrap().text("purpose").map(String::from);
        assert_eq!((own(&s, "flight:1").as_deref(), own(&s, "trip:1").as_deref()), (Some("business"), Some("leisure")));
    }
    #[test]
    fn a_flight_on_another_day_takes_its_times_and_its_trip_along() {
        let mut s = store(); let before = s.record("flight:1").unwrap();
        let undo = typed(&mut s, "flight:1", &[("departs", Part::Day, "27 Feb"), ("departs", Part::Hour, "9.05")]).unwrap();
        assert_eq!([local(&s, "flight:1", "departs"), local(&s, "flight:1", "arrives"), local(&s, "flight:1", "boarding")], ["27 09:05 Europe/Rome", "27 10:45 Europe/Oslo", "27 07:20 Europe/Rome"]);
        let d = data(&s);
        assert_eq!((d.trip("trip:1").unwrap().start.unwrap().to_string(), d.get("flight:1").unwrap().text("from_gate")), ("2030-02-27".into(), None));
        apply(&mut s, &undo).unwrap();
        let d = data(&s);
        assert_eq!((d.trip("trip:1").unwrap().start.unwrap().to_string(), d.get("flight:1").unwrap().text("from_gate"), local(&s, "flight:1", "departs")), ("2030-03-01".into(), Some("B7"), "01 08:00 Europe/Rome".into()));
        assert!(before.is_some());
    }
    #[test]
    fn who_joins_a_trip_joins_all_that_is_in_it() {
        let mut s = store(); let on = |s: &Store, id: &str| s.record(id).unwrap().unwrap().members("people").map(String::from).collect::<Vec<_>>();
        let undo = typed(&mut s, "trip:1", &[("someone", Part::Someone, "bob")]).unwrap();
        for id in ["trip:1", "flight:1", "flight:2"] { assert_eq!(on(&s, id), ["person:b", ME], "{id}") }
        assert_eq!(on(&s, "trip:2"), [ME]);
        apply(&mut s, &undo).unwrap();
        for id in ["trip:1", "flight:1", "flight:2"] { assert_eq!(on(&s, id), [ME], "{id}") }
        // On one stretch alone: on the trip, but not on the other stretch.
        typed(&mut s, "flight:1", &[("someone", Part::Someone, "Bob")]).unwrap();
        assert_eq!((on(&s, "trip:1").len(), on(&s, "flight:1").len(), on(&s, "flight:2").len()), (2, 2, 1));
    }
    #[test]
    fn several_people_join_at_once() {
        for (id, both) in [("trip:1", true), ("flight:1", false)] {
            let mut s = store(); let d = data(&s);
            let mut all = entries(&d, d.get(id).unwrap());
            let at = all.iter().position(|e| e.part == Part::Someone).unwrap();
            for name in ["Cleo", "Dan", "cleo", "Bob", ""] { let mut e = all[at].clone(); e.text = name.into(); all.insert(at + 1, e) }
            let own = s.record(id).unwrap().unwrap();
            let made = steps(&d, &own, &all, "2030-01-01".parse().unwrap()).unwrap().unwrap(); apply(&mut s, &made).unwrap();
            let d = data(&s); let on = |id: &str| { let mut n: Vec<_> = d.get(id).unwrap().members("people").filter(|p| *p != ME).map(|p| d.person(p).to_lowercase()).collect(); n.sort(); n.join(" ") };
            assert_eq!((on(id), on("trip:1"), on("flight:1")), ("bob cleo dan".into(), "bob cleo dan".into(), "bob cleo dan".into()), "{id}");
            assert_eq!(on("flight:2"), if both { "bob cleo dan" } else { "" });
        }
    }
    #[test]
    fn another_airport_number_and_booking() {
        let mut s = store();
        typed(&mut s, "flight:1", &[("to", Part::Port, "jfk"), ("arrives", Part::Hour, "13:00"), ("number", Part::Words, "dl 12"), ("booking", Part::Booking, "xyz789"), ("aircraft", Part::Words, "a20n"), ("someone", Part::Someone, "Cleo")]).unwrap();
        let d = data(&s); let r = d.get("flight:1").unwrap();
        assert_eq!((r.text("to"), r.text("number"), r.text("airline"), r.text("aircraft"), r.text("from_gate")), (Some("place:JFK"), Some("DL12"), Some("company:DL"), Some("Airbus A320neo (A20N)"), None));
        assert_eq!(local(&s, "flight:1", "arrives"), "01 13:00 America/New_York");
        // Both flights are of that booking, whose code was wrong. And the new one is on the trip.
        assert_eq!((d.get("booking:1").unwrap().text("code"), d.trip("trip:1").unwrap().people.len(), d.people.len()), (Some("XYZ789"), 2, 3));
    }
    #[test]
    fn what_cannot_be_is_said_and_nothing_is_written() {
        let mut s = store();
        for (new, no) in [
            (("arrives", Part::Hour, "7:00"), "The end must be after the start. Check dates and times."), (("arrives", Part::Hour, "soon"), "Enter times like this: 9:05."),
            (("departs", Part::Day, "one day"), "Enter the date like this: 1 March 2030."), (("from", Part::Port, "nowhere"), "Unknown airport. Enter its three-letter code."), (("from", Part::Port, ""), "Enter a departure and an arrival."),
        ] { assert_eq!(typed(&mut s, "flight:1", &[new]), Err(no)) }
        assert_eq!(local(&s, "flight:1", "arrives"), "01 10:45 Europe/Oslo");
        // The end of a line stays one.
        typed(&mut s, "flight:1", &[("note", Part::Words, "one↵three")]).unwrap();
        assert_eq!(s.record("flight:1").unwrap().unwrap().text("note"), Some("one\nthree"));
    }
    #[test]
    fn what_the_map_says_of_a_seat_is_shown_and_not_written() {
        let mut s = store();
        s.edit(|e| { for (k, v) in [("trip", json!("trip:1")), ("airline", json!("company:FR")), ("number", json!("FR 1")), ("aircraft", json!("Boeing 737-800 (B738)")), ("departs", json!({ "local": "2024-05-01T10:00", "zone": "Europe/Rome" }))] { e.set("flight:7", k, v)? } e.set("flight:7", &format!("people/{ME}"), true)?; e.set("flight:7", &format!("people/{ME}/seat"), "16A") }).unwrap();
        let k = |f: &str| format!("people/{ME}/{f}"); let (seat, kind, special) = (k("seat"), k("seat_type"), k("seat_special"));
        let shown = |s: &Store| { let d = data(s); let all = entries(&d, d.get("flight:7").unwrap()); [&kind, &special].map(|k| all.iter().find(|e| e.key == *k).unwrap().text.clone()) };
        let own = |s: &Store| [&kind, &special].map(|k| s.record("flight:7").unwrap().unwrap().text(k).map(String::from));
        assert_eq!(shown(&s), ["window", "more legroom, exit row, over the wing"]);
        // Another seat, and what the map says of that: only the seat is written.
        typed(&mut s, "flight:7", &[(&seat, Part::Words, "7c"), (&kind, Part::Pick(SEATS), "aisle"), (&special, Part::Several(seats::SPECIAL), "none")]).unwrap();
        assert_eq!((shown(&s), own(&s)), (["aisle".into(), "none".into()], [None, None]));
        // The user knows better, then agrees with the map again.
        typed(&mut s, "flight:7", &[(&special, Part::Several(seats::SPECIAL), "more legroom")]).unwrap();
        assert_eq!((shown(&s), own(&s)), (["aisle".into(), "more legroom".into()], [None, Some("more legroom".into())]));
        typed(&mut s, "flight:7", &[(&special, Part::Several(seats::SPECIAL), "none")]).unwrap();
        assert_eq!(own(&s), [None, None]);
        // The map of a similar plane only proposes it, and what is saved is written.
        s.edit(|e| e.set("flight:7", "aircraft", "Boeing 737 MAX 200 (B38M)")).unwrap();
        let proposed = { let d = data(&s); by_map(&d, "flight:7", &entries(&d, d.get("flight:7").unwrap())) };
        assert_eq!((shown(&s), proposed[&kind].clone(), proposed[&special].clone()), ([String::new(), String::new()], ("aisle".into(), false), ("none".into(), false)));
        typed(&mut s, "flight:7", &[(&kind, Part::Pick(SEATS), "aisle"), (&special, Part::Several(seats::SPECIAL), "none")]).unwrap();
        assert_eq!(own(&s), [Some("aisle".into()), Some("none".into())]);
        s.edit(|e| { e.set("flight:7", "aircraft", "Boeing 737-800 (B738)")?; e.set("flight:7", &kind, Value::Null)?; e.set("flight:7", &special, Value::Null) }).unwrap();
        // A seat that is not on the map: both are asked, and what is answered is written, the same as before too.
        typed(&mut s, "flight:7", &[(&seat, Part::Words, "44C"), (&kind, Part::Pick(SEATS), "aisle"), (&special, Part::Several(seats::SPECIAL), "")]).unwrap();
        assert_eq!((shown(&s), own(&s)), (["aisle".into(), String::new()], [Some("aisle".into()), None]));
    }
    #[test]
    fn a_hotel_has_no_seats() {
        let mut s = store();
        s.edit(|e| ["flight:9", "train:9", "stay:9", "car:9", "activity:9"].iter().try_for_each(|r| { e.set(r, "trip", "trip:1")?; e.set(r, &format!("people/{ME}"), true) })).unwrap();
        let asked = |s: &Store, id: &str| { let d = data(s); entries(&d, d.get(id).unwrap()).into_iter().filter_map(|e| e.key.strip_prefix(&format!("people/{ME}/")).map(String::from)).collect::<Vec<_>>().join(" ") };
        assert_eq!(asked(&s, "flight:9"), "seat seat_type seat_special cabin ticket loyalty group");
        assert_eq!(asked(&s, "train:9"), "seat seat_type coach cabin ticket loyalty group");
        assert_eq!([asked(&s, "stay:9"), asked(&s, "car:9"), asked(&s, "activity:9")], ["loyalty", "loyalty", ""]);
        // What is there already is not hidden.
        s.edit(|e| e.set("activity:9", &format!("people/{ME}/seat"), "B7")).unwrap();
        assert_eq!(asked(&s, "activity:9"), "seat");
    }
    #[test]
    fn a_train_and_a_hotel_are_corrected_too() {
        let mut s = store();
        s.edit(|e| {
            for (p, n) in [("place:a", "Milano Centrale"), ("place:b", "Roma Termni")] { e.set(p, "name", n)?; e.set(p, "type", "station")?; e.set(p, "zone", "Europe/Rome")? }
            for (k, v) in [("trip", json!("trip:1")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", json!({ "local": "2030-03-02T08:00", "zone": "Europe/Rome" })), ("arrives", json!({ "local": "2030-03-02T11:00", "zone": "Europe/Rome" }))] { e.set("train:1", k, v)? }
            e.set("place:h", "name", "Hotel")?; e.set("place:h", "address", "Road 1")?; e.set("place:h", "at", json!([1, 2]))?;
            for (k, v) in [("trip", json!("trip:1")), ("place", json!("place:h")), ("arrives", json!({ "local": "2030-03-02" })), ("departs", json!({ "local": "2030-03-04" }))] { e.set("stay:1", k, v)? }
            Ok(())
        }).unwrap();
        typed(&mut s, "train:1", &[("to", Part::Place, "Roma Termini")]).unwrap();
        let d = data(&s); let to = d.get(d.get("train:1").unwrap().text("to").unwrap()).unwrap();
        assert_eq!((to.text("name"), to.text("type"), local(&s, "train:1", "arrives")), (Some("Roma Termini"), Some("station"), "02 11:00 Europe/Rome".into()));
        typed(&mut s, "stay:1", &[("arrives", Part::Day, "3 March"), ("@place/address", Part::Words, "Road 2")]).unwrap();
        let r = |id: &str| s.record(id).unwrap().unwrap();
        assert_eq!((r("stay:1").moment("departs").unwrap().local.day(), r("stay:1").moment("arrives").unwrap().day_only, r("place:h").text("address").map(String::from), r("place:h").get("at").is_none()), (5, true, Some("Road 2".into()), true));
    }
    #[test]
    fn it_goes_to_another_trip_or_away_and_comes_back() {
        let mut s = store();
        let shape = |s: &Store| data(s).trips.iter().map(|t| format!("{} {} {} {:?}", t.id, t.start.unwrap(), t.end.unwrap(), t.items)).collect::<Vec<_>>();
        let before = shape(&s);
        let undo = { let x = hand_over(&data(&s), "flight:2", "trip:2"); apply(&mut s, &x).unwrap() };
        assert_eq!(shape(&s), ["trip:2 2030-03-08 2030-05-02 [\"flight:2\"]", "trip:1 2030-03-01 2030-03-01 [\"flight:1\"]"]);
        apply(&mut s, &undo).unwrap(); assert_eq!(shape(&s), before);
        let undo = { let x = delete(&data(&s), "flight:1"); apply(&mut s, &x).unwrap() };
        assert_eq!(shape(&s)[1], "trip:1 2030-03-08 2030-03-08 [\"flight:2\"]");
        apply(&mut s, &undo).unwrap(); assert_eq!(shape(&s), before);
        let undo = { let x = delete(&data(&s), "trip:1"); apply(&mut s, &x).unwrap() };
        assert_eq!((data(&s).trips.len(), data(&s).get("flight:1").is_none()), (1, true));
        apply(&mut s, &undo).unwrap(); assert_eq!(shape(&s), before);
    }
    #[test]
    fn a_day_is_read_as_it_is_shown() {
        for m in 1..=12 { let x = Date::new(2030, m, 9).unwrap(); assert_eq!(day(&words(&date(x)), "2020-01-01".parse().unwrap()), Some(x), "{}", date(x)) }
    }
}
