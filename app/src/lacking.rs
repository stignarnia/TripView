//! What a page could tell and does not, and why: nothing that can be fetched is left out in silence.
//! `Why::Again` is said only where pressing sync really asks for it once more.
use crate::{archive, bags, board, data::{Data, State}, live::{self, Shop}, money, places, track, weather, words::{say, t}};
use jiff::{Timestamp, civil::Date};
use serde_json::Value;
use tripview_core::{Record, kinds::Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Why { Again, Off, NoKey, Spent, Kept, Early, Later, Unsaid, Old, NoTail, NoNumber, NoHour, NoGoal, NoPlan, Type }
impl Why {
    pub fn words(self) -> &'static str {
        match self {
            Why::Again => t("Press sync to try again"),
            Why::Off => t("Turned off in the settings"),
            Why::NoKey => t("It needs the key of a flight service, in the settings"),
            Why::Spent => t("The questions of this month are used up"),
            Why::Kept => t("Not asked: what is left this month is kept for flights to come"),
            Why::Early => t("Too early: it is known closer to the day"),
            Why::Later => t("It is published a day and a half after landing"),
            Why::Unsaid => t("Asked: the service does not know it"),
            Why::Old => t("Too long ago: the service does not go back that far"),
            Why::NoTail => t("The tail number is not known"),
            Why::NoNumber => t("The flight number is not known"),
            Why::NoHour => t("The hour or the place is not known"),
            Why::NoGoal => t("The flight services cannot be asked: it is not known yet where it goes"),
            Why::NoPlan => t("The flight services cannot be asked: the planned hour is not known"),
            Why::Type => t("No service gives it: add it with Edit"),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Lack { pub sign: &'static str, pub name: String, pub why: Why }
fn lack(sign: &'static str, name: impl Into<String>, why: Why) -> Lack { Lack { sign, name: name.into(), why } }

/// What the app knows without the data: the services there are keys for, the month, and what is on the screen already.
pub struct Here<'a> { pub now: Timestamp, pub today: Date, pub shops: &'a [&'static Shop], pub month: &'a str, /// The way of a plane in the air.
    pub seen: bool }

/// Whether anything is left at all: the last third is only for flights to come.
fn remains(d: &Data, s: &Shop, h: &Here) -> bool { let (n, of) = d.spent(s, h.month, h.now); n + s.cost <= of }
/// The places of an item that are not on the map.
fn unplaced(d: &Data, r: &Record, out: &mut Vec<Lack>) {
    for p in ["from", "to", "place"].iter().filter_map(|f| d.get(r.text(f)?)).filter(|p| p.get("at").is_none()) {
        let asked = d.get(&places::answer_id(&p.id)).and_then(|a| a.get("answer")).is_some_and(|a| a["for"] == places::words(p));
        let why = if asked { Why::Unsaid } else if !places::missing(d).iter().any(|s| s.place == p.id) { continue } else if places::service(d).is_none() { Why::Off } else { Why::Again };
        let l = lack("search", say("{} on the map", &[&d.town(&p.id)]), why);
        if !out.contains(&l) { out.push(l) }
    }
}
/// Gate, terminal, belt and the like: why no service said them.
fn unsaid(d: &Data, r: &Record, h: &Here) -> Why {
    if r.text("number").is_none() { return Why::NoNumber }
    // One that was found by its plane: this, and not its age, is why nobody can be asked.
    if r.text("to").is_none() { return Why::NoGoal }
    if r.moment("departs").is_none() { return Why::NoPlan }
    if h.shops.is_empty() { return Why::NoKey }
    let answer = |s: &Shop| d.get(&live::answer_id(&r.id, s.service));
    let open: Vec<_> = h.shops.iter().filter(|s| d.due(r, s, h.shops, h.now, true)).collect();
    if open.iter().any(|s| d.room(r, s, h.month, h.now)) { return Why::Again }
    if !open.is_empty() { return if open.iter().any(|s| remains(d, s, h)) { Why::Kept } else { Why::Spent } }
    let near = crate::data::leaves(r).is_some_and(|t| t.duration_since(h.now).as_hours() < 72);
    if near && h.shops.iter().any(|s| answer(s).is_some()) { Why::Unsaid } else if d.state(&[r], h.now) == State::Planned { Why::Early } else if crate::data::leaves(r).is_some_and(|t| h.now.duration_since(t).as_hours() < 24) { Why::Unsaid } else { Why::Old }
}
/// The planned hours nobody said, and why. Of a flight from a board or found by its plane, the boards are asked again; of any other, only the user can say them.
fn unplanned(d: &Data, r: &Record, h: &Here) -> Option<Lack> {
    let names: Vec<&str> = [("departs", t("planned departure")), ("arrives", t("planned arrival"))].into_iter().filter(|(k, _)| r.moment(k).is_none_or(|m| m.day_only)).map(|x| x.1).collect();
    if names.is_empty() { return None }
    let (hour, plan) = (board::lacks_an_hour(r, h.now), board::lacks_its_plan(r, h.now).is_some());
    let why = if !hour && !plan { if board::looked_at(r) { Why::Old } else { Why::Type } } else {
        let asked = d.get(&board::asked_id(&r.id)).and_then(|a| a.get("answer")?[if hour { "asked" } else { "looked_there" }].as_i64());
        match h.shops.iter().find(|s| s.service == "skylink") {
            None => Why::NoKey,
            Some(s) if !d.spare(s, h.month, h.now) => if remains(d, s, h) { Why::Kept } else { Why::Spent },
            Some(_) if asked.is_some_and(|t| h.now.as_second() - t < board::PRESSED) => Why::Unsaid,
            _ => Why::Again,
        }
    };
    let all = names.join(", ");
    let mut c = all.chars();
    Some(lack("clock", c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default(), why))
}
/// Why there is no track of a flight that has left.
fn untracked(d: &Data, r: &Record, h: &Here) -> Why {
    let Some(way) = d.way_of(r).or_else(|| d.way_unknown(r)) else { return if r.text("registration").is_none() { Why::NoTail } else { Why::NoHour } };
    if d.leg(r, h.now).is_some() || d.to_dig(Some(&r.id), h.now).any(|x| x.0.id == r.id) { return Why::Again }
    if way.leaves <= archive::SINCE { return Why::Old }
    if way.lands + archive::PUBLISHED > h.now.as_second() as f64 { Why::Later } else { Why::Unsaid }
}

pub fn of_item(d: &Data, r: &Record, h: &Here) -> Vec<Lack> {
    let mut out = vec![];
    if r.get("cancelled") == Some(&Value::Bool(true)) { return out }
    unplaced(d, r, &mut out);
    if d.shape(r) == Shape::Journey && r.kind() != "car" && weather::on_arrival(d, r, h.now).is_none()
        && let Some(m) = r.moment("arrives_expected").or_else(|| d.ends(r)).filter(|m| !m.day_only)
        && let Some(why) = r.text("to").and_then(|p| weather::why(d, p, m.local.date(), h.today)) { out.push(lack("cloud", t("Weather on arrival"), why)) }
    if r.kind() != "flight" { return out }
    out.extend(unplanned(d, r, h));
    let state = d.state(&[r], h.now);
    let (left, over) = (state != State::Planned, state == State::Done);
    let names: Vec<&str> = [("aircraft", t("plane"), true), ("registration", t("tail number"), true), ("from_terminal", t("departure terminal"), true), ("from_gate", t("departure gate"), true), ("departed", t("real departure"), left), ("took_off", t("real take-off"), left),
        ("to_terminal", t("arrival terminal"), true), ("to_gate", t("arrival gate"), left), ("landed", t("real landing"), over), ("arrived", t("real arrival"), over), ("belt", t("baggage belt"), left)]
        .into_iter().filter(|(k, _, when)| *when && r.get(k).is_none()).map(|x| x.1).collect();
    if !names.is_empty() {
        let all = names.join(", ");
        let mut c = all.chars();
        out.push(lack("flight", c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default(), unsaid(d, r, h)))
    }
    if left && !h.seen && d.get(&track::id(&r.id)).and_then(|a| a.get("answer")).is_none_or(|a| !a["file"].is_string()) { out.push(lack("flight", t("The way it really flew"), untracked(d, r, h))) }
    if let Some(tail) = r.text("registration") && d.age(r).is_none() {
        let why = if d.get(&live::plane_id(tail)).is_some() { Why::Unsaid } else { { let box_: Vec<_> = h.shops.iter().filter(|s| !s.today).collect(); if box_.is_empty() { Why::NoKey } else if box_.iter().any(|s| d.spare(s, h.month, h.now)) { Why::Again } else if box_.iter().any(|s| remains(d, s, h)) { Why::Kept } else { Why::Spent } } };
        out.push(lack("clock", t("Age of the plane"), why))
    }
    if !left && let Some(a) = d.airline(r) {
        if bags::of(d, a.brand.code).is_none() { out.push(lack("business", t("Hand baggage"), if bags::has_come(d) { Why::Unsaid } else { Why::Again })) }
    }
    out
}

/// Of how the time went from gate to gate: the times nobody said, and why. None while it has not left, or if all are there.
pub fn untimed(d: &Data, r: &Record, h: &Here) -> Option<Lack> {
    let state = d.state(&[r], h.now);
    let (left, over) = (state != State::Planned, state == State::Done);
    let names: Vec<&str> = [("departed", t("real departure"), left), ("took_off", t("real take-off"), left), ("landed", t("real landing"), over), ("arrived", t("real arrival"), over)].into_iter().filter(|(k, _, when)| *when && r.moment(k).is_none_or(|m| m.day_only)).map(|x| x.1).collect();
    (!names.is_empty()).then(|| lack("clock", names.join(", "), unsaid(d, r, h)))
}

/// Of a trip: the weather of its days, its places, and its money.
pub fn of_trip(d: &Data, trip: &str, h: &Here) -> Vec<Lack> {
    let mut out = vec![];
    let Some(tr) = d.trip(trip) else { return out };
    let all = weather::all_days(d, trip);
    let mut days: std::collections::BTreeMap<Why, usize> = Default::default();
    for (day, p) in &all { if weather::on(d, p, *day, h.now).is_none() && let Some(why) = weather::why(d, p, *day, h.today) { *days.entry(why).or_default() += 1 } }
    for (why, n) in days { out.push(lack("cloud", if n == all.len() { t("Weather").to_string() } else { say("Weather of {} of {} days", &[&n.to_string(), &all.len().to_string()]) }, why)) }
    out.extend(of_money(d, money::of_trip(d, trip, h.now, h.today)));
    for r in tr.items.iter().filter_map(|i| d.get(i)) { unplaced(d, r, &mut out) }
    out
}
fn of_money(d: &Data, all: Vec<money::Line>) -> Vec<Lack> {
    all.into_iter().filter_map(|l| Some(lack("business", say("What {} are worth in {}", &[l.money.code, money::home(d)]), l.worth.err()?))).collect()
}
pub fn of_airport(d: &Data, place: &str, land: &str, day: Date, h: &Here) -> Vec<Lack> {
    let mut out = vec![];
    if weather::on(d, place, day, h.now).is_none() { out.push(lack("cloud", t("Weather"), if weather::wanted(d) { Why::Again } else { Why::Off })) }
    out.extend(of_money(d, money::now_of(d, &[land.to_string()], true, h.now)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tripview_core::Store;
    #[test]
    fn nothing_is_left_out_in_silence_and_sync_is_named_only_where_it_helps() {
        let now: Timestamp = "2030-03-10T12:00:00Z".parse().unwrap(); let today: Date = "2030-03-10".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (p, x, y) in [("LIN", 9.28, 45.45), ("OSL", 11.1, 60.19)] { e.set(&format!("place:{p}"), "code", p)?; e.set(&format!("place:{p}"), "at", json!([x, y]))? }
            let at = |t: &str| json!({ "local": t, "zone": "Europe/Oslo" });
            // Just flown, long ago, and far ahead.
            for (id, day) in [("1", "2030-03-08"), ("2", "2028-03-08"), ("3", "2030-07-08")] { for (k, v) in [("trip", json!(format!("trip:{id}"))), ("number", json!("SK4711")), ("from", json!("place:LIN")), ("to", json!("place:OSL")), ("departs", at(&format!("{day}T08:00"))), ("arrives", at(&format!("{day}T10:40")))] { e.set(&format!("flight:{id}"), k, v)? } }
            for n in ["1", "2", "3"] { e.set(&format!("trip:{n}"), "name", "North")? }
            e.set("flight:1", "registration", "XX-ABC")
        }).unwrap();
        let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        let whys = |d: &Data, id: &str, shops: &[&'static Shop], seen| of_item(d, d.get(id).unwrap(), &Here { now, today, shops, month: "2030-03", seen }).into_iter().map(|l| (l.sign, l.why)).collect::<Vec<_>>();
        let shop = [&live::SHOPS[1]];
        let d = open(&s);
        // Without a key, and with the weather turned off, sync would not help, and it is not said.
        assert_eq!(whys(&d, "flight:1", &[], false), [("cloud", Why::Off), ("flight", Why::NoKey), ("flight", Why::Again), ("clock", Why::NoKey)]);
        assert!(whys(&d, "flight:2", &[], true).iter().all(|w| w.1 != Why::NoTail), "what is on the screen is not missing");
        s.edit(|e| e.set(weather::SETTING, "value", "on")).unwrap();
        let d = open(&s);
        assert_eq!(whys(&d, "flight:1", &shop, false), [("cloud", Why::Again), ("flight", Why::Again), ("flight", Why::Again), ("clock", Why::Again)]);
        assert_eq!(whys(&d, "flight:2", &shop, false), [("cloud", Why::Again), ("flight", Why::Old), ("flight", Why::NoTail)]);
        assert_eq!(whys(&d, "flight:3", &shop, false)[0], ("cloud", Why::Early));
        // How the time went: every time nobody said, and why. Nothing of a flight still to come.
        let h = Here { now, today, shops: &shop, month: "2030-03", seen: false };
        assert_eq!([1, 2, 3].map(|n| untimed(&d, d.get(&format!("flight:{n}")).unwrap(), &h).map(|l| (l.name.split(", ").count(), l.why))), [Some((4, Why::Again)), Some((4, Why::Old)), None]);
        // What is said to be asked again is what the weather asks about.
        assert!(weather::due(&d, now, today, weather::PRESSED, None, |_| false).is_some());
        let h = Here { now, today, shops: &shop, month: "2030-03", seen: false };
        assert_eq!((of_trip(&d, "trip:1", &h).len(), of_trip(&d, "trip:2", &h)[0].why), (2, Why::Again));
        let there = of_airport(&d, "place:OSL", "NO", today, &h);
        assert_eq!(there.iter().map(|l| l.why).collect::<Vec<_>>(), [Why::Again, Why::Again]);
        assert!(money::due(&d, now, today, money::PRESSED, Some("NO")) && !money::due(&d, now, today, money::PRESSED, None), "the page that is open is asked for too");
        // Found by its plane, which does not say where it goes: that is the reason, not that it is long ago.
        s.edit(|e| { e.set("flight:4", "number", "KL1")?; e.set("flight:4", "from", "place:LIN")?; e.set("flight:4", "took_off", json!({ "local": "2030-03-10T12:30:00", "zone": "Europe/Rome" })) }).unwrap();
        assert_eq!(whys(&open(&s), "flight:4", &shop, true), [("clock", Why::NoKey), ("flight", Why::NoGoal)]);
        s.edit(|e| e.set("flight:4", "to", "place:OSL")).unwrap();
        assert!(whys(&open(&s), "flight:4", &shop, true).contains(&("flight", Why::NoPlan)));
        // A board says one hour: the other is on the list with the hint to press sync, but for the two minutes in which that would not ask.
        s.edit(|e| { for (k, v) in [("number", json!("EK1")), ("from", json!("place:LIN")), ("to", json!("place:OSL")), ("departs", json!({ "local": "2030-03-10T18:00:00", "zone": "Europe/Rome" }))] { e.set("flight:board-EK1-2030-03-10-LIN", k, v)? } Ok(()) }).unwrap();
        let hour = |s: &Store, shops: &[&'static Shop]| { let d = open(s); of_item(&d, d.get("flight:board-EK1-2030-03-10-LIN").unwrap(), &Here { now, today, shops, month: "2030-03", seen: false }).into_iter().find(|l| l.sign == "clock").map(|l| (l.name.split(", ").count(), l.why)) };
        let sky = [live::SHOPS.iter().find(|s| s.service == "skylink").unwrap()];
        assert_eq!((hour(&s, &sky), hour(&s, &[])), (Some((1, Why::Again)), Some((1, Why::NoKey))));
        for (ago, why) in [(60, Why::Unsaid), (300, Why::Again)] { s.edit(|e| e.set(&board::asked_id("flight:board-EK1-2030-03-10-LIN"), "answer", json!({ "asked": now.as_second() - ago }))).unwrap(); assert_eq!(hour(&s, &sky), Some((1, why))); }
        s.edit(|e| e.set("flight:board-EK1-2030-03-10-LIN", "arrives", json!({ "local": "2030-03-10T21:00:00", "zone": "Europe/Oslo" }))).unwrap();
        assert_eq!(hour(&s, &sky), None);
        // One in a trip: no service gives its planned hours, only the user can.
        s.edit(|e| { for (k, v) in [("trip", json!("trip:1")), ("number", json!("EK1")), ("from", json!("place:LIN")), ("to", json!("place:OSL")), ("departs", json!({ "local": "2030-03-10T18:00:00", "zone": "Europe/Rome" }))] { e.set("flight:6", k, v)? } Ok(()) }).unwrap();
        assert!(whys(&open(&s), "flight:6", &sky, false).contains(&("clock", Why::Type)));
        s.edit(|e| e.delete("flight:6")).unwrap();
        // The one that names the plane is asked on the day of the flight, however early: until then it is not said that nobody knows.
        let both = [&live::SHOPS[0], &live::SHOPS[4]];
        s.edit(|e| { for (k, v) in [("number", json!("KL2")), ("from", json!("place:LIN")), ("to", json!("place:OSL")), ("departs", json!({ "local": "2030-03-10T18:00:00", "zone": "Europe/Rome" })), ("arrives", json!({ "local": "2030-03-10T21:00:00", "zone": "Europe/Oslo" }))] { e.set("flight:5", k, v)? } e.set(&live::answer_id("flight:5", "skylink"), "answer", json!({ "asked": "2030-03-10T11:58:00Z", "status": "Expected", "final": false, "fields": {} })) }).unwrap();
        let of = |s: &Store, now: &str| { let d = open(s); of_item(&d, d.get("flight:5").unwrap(), &Here { now: now.parse().unwrap(), today, shops: &both, month: "2030-03", seen: false }).into_iter().filter(|l| l.sign == "flight").map(|l| l.why).collect::<Vec<_>>() };
        assert_eq!(of(&s, "2030-03-10T12:00:00Z"), [Why::Again]);
        // Once the month is spent, that is the reason.
        s.edit(|e| e.set(&live::budget_id(shop[0], "2030-03"), "calls/a", 400)).unwrap();
        assert_eq!(whys(&open(&s), "flight:1", &shop, false)[1], ("flight", Why::Spent));
        // The service knows better than what was counted here.
        let said = |s: &mut Store, left: u64| s.edit(|e| e.set(&live::said_id(shop[0]), "said", json!({ "left": left, "of": 400, "until": "2030-04-01T00:00:00Z", "asked": "2030-03-09T00:00:00Z" }))).unwrap();
        said(&mut s, 300);
        let d = open(&s);
        assert_eq!((whys(&d, "flight:1", &shop, false)[1].1, d.told(shop[0], now).map(|t| (t.0, t.1)), d.told(shop[0], "2030-04-02T00:00:00Z".parse().unwrap())), (Why::Again, Some((300, 400)), None));
        // The last third is kept, and that is not "used up": with the service's own number.
        said(&mut s, 130);
        let d = open(&s);
        assert_eq!(whys(&d, "flight:1", &shop, false)[3].1, Why::Kept);
        assert!(d.why_not(shop[0], "2030-03", now).contains("AeroDataBox has 130 of 400 left"), "{}", d.why_not(shop[0], "2030-03", now));
        said(&mut s, 0);
        assert_eq!(whys(&open(&s), "flight:1", &shop, false)[1].1, Why::Spent);
    }
}
