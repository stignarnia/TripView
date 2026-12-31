use super::*;
use crate::{add, correct, edit::{self, apply}};
use serde_json::json;
use tripview_core::{Store, kinds::ME};

const LINK: &str = "https://c.example.org/f/a/x.json";
fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-same-{}", std::process::id()))).unwrap() }
fn at(day: &str, h: &str) -> Value { json!({ "local": format!("{day}T{h}:00"), "zone": "Europe/Rome" }) }
/// The user on a flight in trip:1 with a hotel, and Ann on the same one in trip:2.
fn store() -> Store {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        e.set(ME, "name", "Eva Reed")?; e.set("person:ann", "name", "Ann Reed")?;
        for (p, c) in [("place:LIN", "LIN"), ("place:LIS", "LIS")] { e.set(p, "code", c)? }
        for (t, who, f) in [("trip:1", ME, "flight:1"), ("trip:2", "person:ann", "flight:2")] {
            for (k, v) in [("name", json!("Lisbon")), ("owner", json!(who)), ("start", json!("2030-03-01")), ("end", json!("2030-03-01"))] { e.set(t, k, v)? }
            for (k, v) in [("trip", json!(t)), ("number", json!("AZ 12")), ("from", json!("place:LIN")), ("to", json!("place:LIS")), ("departs", at("2030-03-01", "10:00"))] { e.set(f, k, v)? }
            for r in [t, f] { e.set(r, &format!("people/{who}"), true)? }
        }
        e.set("flight:1", "people/person:me/seat", "12A")?; e.set("flight:1", "note", "mine")?; e.set("flight:2", "note", "hers")?; e.set("answer:live-1-x", "answer", json!({ "gate": "B1" }))
    }).unwrap(); s
}
fn live(s: &mut Store) { s.edit(|e| e.set("setting:followed", "trip:2", json!({ "link": LINK, "from": { "trip:2": {}, "flight:2": {} } }))).unwrap() }
fn flights(d: &Data) -> Vec<&str> { d.trips.iter().flat_map(|t| &t.items).map(String::as_str).collect() }
/// Takes the steps, looks, and takes them back: then all is as it was.
fn then(s: &mut Store, steps: Vec<Step>, look: impl Fn(&Data)) {
    let was = data(s); let undo = apply(s, &steps).unwrap(); look(&data(s)); apply(s, &undo).unwrap(); let d = data(s);
    assert_eq!((flights(&d), d.trips.len()), (flights(&was), was.trips.len()));
    for r in was.records.values() { for f in r.fields() { assert_eq!(d.get(&r.id).unwrap().get(f), r.get(f), "{} {f}", r.id) } }
}
fn draft(more: impl Fn(&mut add::Draft)) -> add::Checked {
    let mut f = add::Draft { number: "AZ12".into(), date: "1 mar 2030".into(), from: "LIN".into(), to: "LIS".into(), leaves: "10:00".into(), ..Default::default() }; more(&mut f);
    add::New::Flight(f).check(&data(&store()), "2030-02-10".parse().unwrap()).unwrap()
}

#[test]
fn what_is_added_again_only_fills_in() {
    let mut s = store(); let d = data(&s);
    let same = draft(|_| ()); let keep = same.there(&d).unwrap();
    assert_eq!(keep.id, "flight:1");
    s.edit(|e| { e.set("flight:1", "airline", "company:AZ")?; e.set("flight:1", "arrives", at("2030-03-01", "13:00")) }).unwrap(); let d = data(&s); let keep = d.get("flight:1").unwrap();
    assert_eq!(same.news(&d, keep).unwrap(), vec![], "nothing new");
    // A seat and a booking: the booking is new, the seat stays as it is.
    let more = draft(|f| { f.code = "AB12CD".into(); f.seat = "1C".into() });
    let steps = more.news(&d, keep).unwrap();
    then(&mut s, steps, |d| { let r = d.get("flight:1").unwrap(); assert_eq!((r.text("people/person:me/seat"), d.get(r.text("booking").unwrap()).unwrap().text("code"), flights(d).len()), (Some("12A"), Some("AB12CD"), 2)) });
    // With a booking of its own, none is made for nothing.
    s.edit(|e| { e.set("booking:1", "code", "ZZ99ZZ")?; e.set("flight:1", "booking", "booking:1") }).unwrap(); let d = data(&s);
    assert_eq!(more.news(&d, d.get("flight:1").unwrap()).unwrap(), vec![]);
    // The next leg under the same number, from elsewhere, is another flight.
    assert!(draft(|f| { f.from = "LIS".into(); f.to = "JFK".into() }).there(&d).is_none());
}
#[test]
fn different_people_have_their_own_until_one_joins() {
    let mut s = store(); let who = ["person:ann".to_string(), ME.to_string()];
    let d = data(&s); assert_eq!(flights(&d).len(), 2);
    // The user goes with Ann: the one of the user, and the trip that is empty now, are gone, and nothing of it is lost.
    let steps = edit::aboard(&d, "trip:2", &who, "new:").unwrap();
    then(&mut s, steps, |d| { let r = d.get("flight:2").unwrap(); assert_eq!((flights(d), d.trips.len(), r.text("people/person:me/seat"), r.text("note"), d.get("answer:live-2-x").is_some()), (vec!["flight:2"], 1, Some("12A"), Some("hers\n\nmine"), true)); assert!(r.members("people").count() == 2) });
    // A trip with more in it stays.
    s.edit(|e| { e.set("stay:1", "trip", "trip:1")?; e.set("stay:1", "name", "House") }).unwrap(); let d = data(&s);
    then(&mut s, edit::aboard(&d, "trip:2", &who, "new:").unwrap(), |d| assert_eq!((d.trips.len(), d.trip("trip:1").unwrap().items.clone()), (2, vec!["stay:1".to_string()])));
    // Someone else is on the user's as well: that one stays, only without the user.
    s.edit(|e| e.set("flight:1", "people/person:ben", true)).unwrap(); let d = data(&s);
    then(&mut s, edit::aboard(&d, "trip:2", &who, "new:").unwrap(), |d| { assert_eq!(d.get("flight:1").unwrap().members("people").collect::<Vec<_>>(), ["person:ben"]); assert_eq!(d.get("flight:2").unwrap().text("people/person:me/seat"), Some("12A")) });
}
#[test]
fn the_live_one_stays_in_the_trip_that_is_joined() {
    let mut s = store(); live(&mut s); let d = data(&s);
    // Ann, and Ben who is new, come onto the user's own flight.
    let steps = edit::aboard(&d, "flight:1", &[ME.to_string(), "person:ann".into(), "person:ben".into()], "new:").unwrap();
    then(&mut s, steps, |d| { let r = d.get("flight:2").unwrap(); assert_eq!((flights(d), r.text("trip"), r.members("people").count(), d.followed("flight:2").as_deref(), r.text("people/person:me/seat")), (vec!["flight:2"], Some("trip:1"), 3, Some("trip:2"), Some("12A"))) });
}
#[test]
fn a_trip_has_a_journey_once() {
    let mut s = store();
    let d = data(&s); then(&mut s, edit::merge(&d, "trip:1", "trip:2"), |d| assert_eq!((flights(d), d.get("flight:1").unwrap().members("people").count()), (vec!["flight:1"], 2)));
    let d = data(&s); then(&mut s, correct::hand_over(&d, "flight:2", "trip:1"), |d| assert_eq!(flights(d), ["flight:1"]));
    // Two bookings cannot be one.
    s.edit(|e| { for n in ["1", "2"] { e.set(&format!("booking:{n}"), "code", format!("CODE{n}"))?; e.set(&format!("flight:{n}"), "booking", format!("booking:{n}"))? } Ok(()) }).unwrap();
    let d = data(&s); then(&mut s, edit::merge(&d, "trip:1", "trip:2"), |d| assert_eq!(flights(d).len(), 2));
    // One that was only looked at, of a flight the user is on: that one learns from it.
    s.edit(|e| { for (k, v) in [("number", json!("AZ12")), ("from", json!("place:LIN")), ("departs", at("2030-03-01", "10:05")), ("from_gate", json!("A7"))] { e.set("flight:board-1", k, v)? } Ok(()) }).unwrap();
    let d = data(&s); then(&mut s, correct::take_in(&d, "flight:board-1", None, "2030-02-10".parse().unwrap()).unwrap(), |d| assert_eq!((flights(d).len(), d.get("flight:1").unwrap().text("from_gate"), d.get("flight:board-1").is_none()), (2, Some("A7"), true)));
}
#[test]
fn trains_of_another_hour_are_others() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| { for (n, h) in [("1", "08:00"), ("2", "18:00")] { let (t, b) = (format!("trip:{n}"), format!("bus:{n}")); e.set(&t, "name", "x")?; e.set(&t, "owner", ME)?; for (k, v) in [("trip", json!(t)), ("number", json!("9600")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", at("2030-03-01", h))] { e.set(&b, k, v)? } } Ok(()) }).unwrap();
    let d = data(&s); assert!(!is(&d, d.get("bus:1").unwrap(), d.get("bus:2").unwrap()));
}
#[test]
fn adding_ones_own_may_join_a_friend() {
    let mut s = store(); s.edit(|e| { e.delete("flight:1")?; e.delete("trip:1") }).unwrap(); let d = data(&s);
    let mine = draft(|f| { f.code = "AB12CD".into(); f.seat = "3F".into() });
    let (f, t) = mine.of_a_friend(&d).unwrap(); assert_eq!((f.id.as_str(), t.id.as_str()), ("flight:2", "trip:2"));
    let steps = mine.join(&d, f, "trip:2").unwrap().0;
    then(&mut s, steps, |d| { let r = d.get("flight:2").unwrap(); assert_eq!((flights(d), r.members("people").count(), r.text("people/person:me/seat"), d.trips_of(ME).len(), d.trips_of("person:ann").len()), (vec!["flight:2"], 2, Some("3F"), 1, 1)); assert!(mine.of_a_friend(d).is_none() && mine.there(d).is_some()) });
    // With another booking than hers it stands beside hers, in her trip.
    s.edit(|e| { e.set("booking:2", "code", "HERS22")?; e.set("flight:2", "booking", "booking:2") }).unwrap(); let d = data(&s);
    let (f, _) = mine.of_a_friend(&d).unwrap(); let steps = mine.join(&d, f, "trip:2").unwrap().0;
    then(&mut s, steps, |d| { assert_eq!((flights(d).len(), d.trips.len(), d.get("flight:2").unwrap().members("people").count()), (2, 1, 1)); assert_eq!(d.trips_of(ME).len(), 1) });
}
