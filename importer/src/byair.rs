use crate::{kayak::Found, out::{Out, Seen}, trips::{self, Home, Hop}};
use anyhow::{Context, Result, ensure};
use jiff::civil::DateTime;
use serde_json::{Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path};
use tripview_core::{Moment, Source, airports::airport, kinds::{ME, UNNAMED}};

pub fn read(file: &Path, homes: &[Home], kayak: &Found, out: &mut Out, seen: &mut Seen) -> Result<()> {
    let (byair, table, guess) = (Source::byair(), Source("airports".into()), Source("guess".into()));
    let (mut mine, mut friends, mut known) = (Vec::new(), Vec::new(), BTreeMap::new());
    let mut matched = BTreeSet::new();
    let mut rows = csv::Reader::from_path(file).with_context(|| file.display().to_string())?;
    for row in rows.deserialize() {
        let row: BTreeMap<String, String> = row?;
        let raw = Value::Object(row.iter().map(|(k, v)| (k.clone(), v.clone().into())).collect::<Map<_, _>>());
        seen.all("byAir", &raw);
        let mut get = |k: &str| seen.text("byAir", "", &raw, k);
        let own = get("Ownership"); let yours = own.as_deref() == Some("mine");
        ensure!(yours || own.as_deref() == Some("friend"), "whose is a flight of {own:?}?");
        let (from, to) = (get("Departure Airport Code").context("a flight from nowhere")?, get("Arrival Airport Code").context("a flight to nowhere")?);
        let id = get("byAir Flight ID").context("a flight without an id")?;
        let time = |t: String| -> Result<DateTime> { Ok(DateTime::strptime("%Y-%m-%d %H:%M", &t)?) };
        let departs = time(get("Scheduled Departure").context("a flight without a time")?)?;
        let arrives = get("Scheduled Arrival").map(time).transpose()?;
        let leg = kayak.legs.iter().find(|l| yours && l.from == from && l.to == to && l.date == departs.date().to_string());
        let flight = leg.map_or_else(|| format!("flight:byair-{id}"), |l| l.flight.clone());
        ensure!(leg.is_none() || matched.insert(flight.clone()), "two byAir flights fit {flight}");
        for (field, code) in [("from", &from), ("to", &to)] {
            let place = format!("place:airport-{code}");
            match airport(code) {
                Some(a) => for (f, v) in [("name", Value::from(a.name)), ("city", a.city.into()), ("country", a.country.into()), ("code", a.code.into()), ("zone", a.zone.into()), ("type", "airport".into()), ("at", serde_json::json!([a.lon, a.lat]))] { if out.get(&Source::kayak(), &place, f).is_none() { out.say(&table, &place, f, v) } },
                None => { out.say(&byair, &place, "code", code.clone()); out.note(format!("An airport that is not known: {code}")) }
            }
            out.say(&byair, &flight, field, place);
        }
        let zone = |code: &str| airport(code).map(|a| a.zone);
        let mut at = |field: &str, t: Option<DateTime>, code: &str| -> Result<()> { if let Some(t) = t { out.say(&byair, &flight, field, serde_json::to_value(Moment::new(t, zone(code)))?) } Ok(()) };
        at("departs", Some(departs), &from)?; at("arrives", arrives, &to)?;
        at("departed", get("Actual Departure").map(time).transpose()?, &from)?; at("arrived", get("Actual Arrival").map(time).transpose()?, &to)?;
        let number = get("Flight Code").unwrap_or_default();
        out.say(&byair, &flight, "airline_code", number.get(..if number.chars().take(3).filter(|c| c.is_ascii_alphabetic()).count() == 3 { 3 } else { 2 }).unwrap_or_default());
        out.say(&byair, &flight, "number", number); out.say(&byair, &flight, "raw", raw.clone());
        for (theirs, ours) in [("Purpose", "purpose"), ("Notes", "note"), ("byAir Codeshare ID", "byair_codeshare")] { if let Some(v) = get(theirs) { out.say(&byair, &flight, ours, v) } }
        let seat: Vec<_> = [("Seat Number", "seat"), ("Seat Type", "seat_type"), ("Seat Class", "cabin")].into_iter().filter_map(|(t, o)| Some((o, get(t)?))).collect();
        if yours { out.say(&byair, &flight, &format!("people/{ME}"), true); for (k, v) in seat { out.say(&byair, &flight, &format!("people/{ME}/{k}"), v) } }
        else { for (k, v) in seat { out.say(&byair, &flight, k, v) } }
        if let Some(code) = get("Booking Code") {
            let b = leg.map_or_else(|| format!("booking:byair-{code}"), |l| l.booking.clone());
            out.say(&byair, &b, "code", code); out.say(&byair, &flight, "booking", b);
        }
        let hop = Hop { id: flight.clone(), from, to, departs, arrives: arrives.unwrap_or(departs) };
        known.insert(flight, leg.map(|l| l.trip.clone()));
        if yours { mine.push(hop) } else { friends.push(hop) }
    }
    for l in kayak.legs.iter().filter(|l| !matched.contains(&l.flight)) { out.note(format!("byAir does not have KAYAK's flight {}-{} on {}", l.from, l.to, l.date)) }
    for v in [&mut mine, &mut friends] { v.sort_by_key(|h| h.departs) }

    // Flights of a KAYAK trip have theirs. Others within its dates join it.
    let mut loose = Vec::new();
    for h in &mine {
        if known[&h.id].is_some() { continue }
        let day = h.departs.date().to_string();
        match kayak.trips.iter().find(|t| t.start < day && day < t.end) { Some(t) => { out.say(&guess, &h.id, "trip", t.id.clone()); out.note(format!("{}-{} on {day} is only in byAir, and joined the KAYAK trip of those days", h.from, h.to)) } None => loose.push(h.clone()) }
    }
    let groups = trips::mine(&loose, homes).into_iter().map(|t| (t, true)).chain(trips::friends(&friends).into_iter().map(|t| (t, false)));
    for (t, yours) in groups {
        let trip = format!("trip:{}", t[0].id.trim_start_matches("flight:"));
        for h in &t { out.say(&guess, &h.id, "trip", trip.clone()) }
        let to = if yours { trips::destination(&t, homes) } else { trips::destination(&t, &[]) };
        out.say(&guess, &trip, "name", airport(to).map_or(to, |a| if a.city.is_empty() { a.name } else { a.city }));
        out.say(&guess, &trip, "destination", format!("place:airport-{to}"));
        out.say(&guess, &trip, "start", t[0].departs.date().to_string()); out.say(&guess, &trip, "end", t[t.len() - 1].arrives.date().to_string());
        out.say(&guess, &trip, "guessed", true);
        // byAir does not say which friend: unnamed, until the user does.
        let who = if yours { ME } else { UNNAMED };
        out.say(&guess, &trip, "owner", who); out.say(&guess, &trip, &format!("people/{who}"), true);
        if !yours { out.say(&guess, UNNAMED, "name", "Unnamed friend"); for h in &t { out.say(&guess, &h.id, &format!("people/{who}"), true) } }
    }
    Ok(())
}
