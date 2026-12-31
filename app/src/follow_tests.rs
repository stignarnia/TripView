use super::*;
use tripview_core::Store;

const LINK: &str = "https://c.example.org/f/a/x.json";
fn at(h: &str) -> Value { json!({ "local": format!("2030-03-01T{h}:00"), "zone": "Europe/Rome" }) }
/// Who shares: a trip with two flights, and things that are private.
fn theirs() -> Store {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (k, v) in [("name", json!("Lisbon")), ("start", json!("2030-03-01")), ("end", json!("2030-03-08")), ("owner", json!(ME))] { e.set("trip:1", k, v)? }
        for id in ["flight:1", "flight:2"] { for (k, v) in [("trip", json!("trip:1")), ("number", json!("XX 12")), ("from", json!("place:LIN")), ("to", json!("place:LIS")), ("departs", at("10:00")), ("arrives", at("12:00")), ("note", json!("SECRET"))] { e.set(id, k, v)? } }
        for (p, x) in [("place:LIN", 9.27), ("place:LIS", -9.13)] { e.set(p, "code", &p[6..])?; e.set(p, "at", json!([x, 40.]))? }
        e.set("answer:delay-1", "answer", json!({ "a": 1 }))
    }).unwrap(); s
}
fn file(s: &Store) -> Vec<u8> { let d = data(s); let mut v = links::for_others(&d, d.trip("trip:1").unwrap()).unwrap(); v["updated"] = json!("2030-03-01T08:00:00Z"); v.to_string().into_bytes() }
fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-follow-{}", std::process::id()))).unwrap() }
fn take(s: &mut Store, from: &Store, begin: bool) -> Vec<Step> { let c = read(&file(from)).unwrap(); let t = steps(|id| s.record(id).unwrap(), &c, LINK, begin); crate::edit::apply(s, &t).unwrap() }
fn text(s: &Store, id: &str, f: &str) -> Option<String> { s.get(id).unwrap()?.text(f).map(Into::into) }

#[test]
fn a_shared_trip_lives_among_ones_own() {
    let (mut a, mut b) = (theirs(), Store::in_memory().unwrap());
    b.edit(|e| { e.set("place:LIN", "at", json!([9.5, 45.5]))?; e.set("person:ann", "name", "Ann") }).unwrap();
    let undo = take(&mut b, &a, true);
    let d = data(&b); let t = d.trip("trip:1").unwrap();
    assert_eq!((t.name.as_str(), t.owner.as_str(), t.items.len(), d.trips_of(ME).len(), d.trips_of(UNNAMED).len()), ("Lisbon", UNNAMED, 2, 0, 1));
    assert_eq!((d.followed("trip:1").as_deref(), d.followed("flight:1").as_deref(), d.followed("place:LIN"), d.is_told_by_others("flight:1")), (Some("trip:1"), Some("trip:1"), None, false));
    assert_eq!((d.spot("place:LIN"), d.spot("place:LIS")), (Some((9.5, 45.5)), Some((-9.13, 40.))), "a place of the user's own stays as it is");
    assert!(d.get("answer:delay-1").is_some() && !b.entries().unwrap().iter().any(|e| e.value.to_string().contains("SECRET")));
    // The same again is no news.
    assert!(steps(|id| b.record(id).unwrap(), &read(&file(&a)).unwrap(), LINK, false).is_empty());
    // It is Ann's, and the user goes too, with a seat and a gate they typed.
    let who = ["person:ann".to_string(), ME.to_string()]; let s = crate::edit::aboard(&d, "trip:1", &who, "new:").unwrap(); crate::edit::apply(&mut b, &s).unwrap();
    b.edit(|e| { e.set("flight:1", "people/person:me/seat", "12A")?; e.set("flight:1", "from_gate", "B1") }).unwrap();
    a.edit(|e| { e.set("flight:1", "departs_expected", at("10:40"))?; e.set("flight:1", "belt", "4")?; e.set("flight:3", "trip", "trip:1")?; e.set("flight:3", "departs", at("20:00")) }).unwrap();
    take(&mut b, &a, false); let d = data(&b);
    assert_eq!((d.trips_of(ME).len(), d.trips_of("person:ann").len(), d.trip("trip:1").unwrap().items.len()), (1, 1, 3));
    assert_eq!((text(&b, "flight:1", "from_gate").as_deref(), text(&b, "flight:1", "people/person:me/seat").as_deref(), text(&b, "flight:1", "belt").as_deref()), (Some("B1"), Some("12A"), Some("4")));
    assert!(d.is_told_by_others("flight:1") && d.get("flight:3").unwrap().members("people").eq(["person:ann", ME].into_iter()) && d.get("flight:1").unwrap().moment("departs_expected").is_some());
    // What the user typed stays, whatever is said over there. What is emptied there goes.
    a.edit(|e| { e.set("flight:1", "from_gate", "C7")?; e.set("flight:1", "belt", Value::Null) }).unwrap(); take(&mut b, &a, false);
    assert_eq!((text(&b, "flight:1", "from_gate").as_deref(), text(&b, "flight:1", "belt")), (Some("B1"), None));
    crate::edit::apply(&mut b, &undo).unwrap(); assert!(data(&b).trip("trip:1").is_none());
    // Added once more after that, it is as it is over there now.
    a.edit(|e| e.set("trip:1", "name", "Porto")).unwrap(); take(&mut b, &a, true); assert_eq!(text(&b, "trip:1", "name").as_deref(), Some("Porto"));
}
#[test]
fn what_is_deleted_or_moved_here_stays_so() {
    let (mut a, mut b) = (theirs(), Store::in_memory().unwrap()); take(&mut b, &a, true);
    // Deleted here, and taken out over there.
    b.edit(|e| e.delete("flight:2")).unwrap(); a.edit(|e| e.set("flight:2", "from_gate", "A1")).unwrap(); take(&mut b, &a, false); assert!(b.get("flight:2").unwrap().is_none());
    // Into a trip of the user's own, and the shared one is gone: the flight stays live, and what is new comes there.
    b.edit(|e| { e.set("trip:mine", "name", "Mine")?; e.set("trip:mine", "people/person:me", true)?; e.set("flight:1", "trip", "trip:mine")?; e.delete("trip:1") }).unwrap();
    a.edit(|e| { e.set("flight:1", "from_gate", "A9")?; e.set("flight:3", "trip", "trip:1")?; e.set("flight:3", "departs", at("20:00")) }).unwrap(); take(&mut b, &a, false);
    let d = data(&b); assert_eq!((d.trips.len(), d.trip("trip:mine").unwrap().items.len(), text(&b, "flight:1", "from_gate").as_deref(), d.followed("flight:1").as_deref(), d.follows("trip:1", "2030-03-02".parse().unwrap())), (1, 2, Some("A9"), Some("trip:1"), Some(true)));
    // Both are taken out over there: the one with something of the user's own stays.
    b.edit(|e| e.set("flight:1", "people/person:me", true)).unwrap(); b.edit(|e| e.set("flight:3", "people/person:me", false)).unwrap();
    a.edit(|e| { e.delete("flight:1")?; e.delete("flight:3") }).unwrap(); take(&mut b, &a, false);
    assert!(b.get("flight:1").unwrap().is_some() && b.get("flight:3").unwrap().is_none());
}
#[test]
fn the_link_is_cut_and_taken_up_again() {
    let (mut a, mut b) = (theirs(), Store::in_memory().unwrap()); take(&mut b, &a, true);
    let c = cut(b.get(FOLLOWED).unwrap().as_ref(), "trip:1"); crate::edit::apply(&mut b, &c).unwrap();
    let d = data(&b); assert!(d.trip("trip:1").is_some() && d.followed("trip:1").is_none() && d.followed("flight:1").is_none() && all(d.get(FOLLOWED)).is_empty() && cut(d.get(FOLLOWED), "trip:1").is_empty());
    b.edit(|e| e.set("trip:1", "name", "Ann in Lisbon")).unwrap();
    a.edit(|e| { e.set("flight:1", "from_gate", "A9")?; e.set("flight:1", "number", "XX 13") }).unwrap(); take(&mut b, &a, true);
    assert_eq!((text(&b, "trip:1", "name").as_deref(), text(&b, "flight:1", "number").as_deref()), (Some("Ann in Lisbon"), Some("XX 13")));
    assert_eq!((text(&b, "flight:1", "from_gate").as_deref(), data(&b).followed("flight:1").as_deref(), data(&b).trips.len()), (Some("A9"), Some("trip:1"), 1));
}
#[test]
fn a_stranger_gets_nothing_else_in() {
    let mut a = theirs();
    a.edit(|e| e.set("trip:own", "name", "Own")).unwrap(); let mut v: Value = serde_json::from_slice(&file(&a)).unwrap();
    let f = |x: Value| json!({ "value": x, "by": "you", "changed": "2000-01-01T00:00:00.000Z-000000-shared" });
    v["records"].as_array_mut().unwrap().extend([json!({ "id": "setting:key-x", "kind": "setting", "value": f(json!("evil")) }), json!({ "id": "person:me", "kind": "person", "name": f(json!("evil")) }), json!({ "id": "place:ZZZ", "kind": "place", "name": f(json!("evil")) }), json!({ "id": "answer:delay-9", "kind": "answer", "answer": f(json!({ "evil": 1 })) })]);
    v["items"].as_array_mut().unwrap().extend([json!({ "id": "flight:own", "kind": "flight", "trip": f(json!("trip:1")), "note": f(json!("evil")), "number": f(json!("evil")) }), json!({ "id": "flight:else", "kind": "flight", "trip": f(json!("trip:own")), "number": f(json!("evil")) }), json!({ "id": "flight:../x", "kind": "flight", "trip": f(json!("trip:1")) })]);
    v["trip"]["start"] = f(json!({ "no": "date" }));
    let c = read(v.to_string().as_bytes()).unwrap();
    let mut b = Store::in_memory().unwrap(); b.edit(|e| { e.set("flight:own", "number", "ZZ 1")?; e.set("flight:own", "trip", "trip:own") }).unwrap();
    let t = steps(|id| b.record(id).unwrap(), &c, LINK, true); crate::edit::apply(&mut b, &t).unwrap();
    assert_eq!((text(&b, "flight:own", "number").as_deref(), text(&b, "trip:1", "start")), (Some("ZZ 1"), None));
    for id in ["setting:key-x", "person:me", "place:ZZZ", "answer:delay-9", "flight:else", "flight:../x"] { assert!(b.record(id).unwrap().is_none(), "{id}") }
    assert!(read(b"{}").is_err() && read(b"<html>").is_err());
}
#[test]
fn only_links_to_shared_trips_open() {
    for t in ["tripview://share/c.example.org/f/a/x.json", "https://stignarnia.github.io/TripView/#c.example.org/f/a/x.json", "Lisbon: https://stignarnia.github.io/TripView/#c.example.org/f/a/x.json see you"] { assert_eq!(address(t).as_deref(), Some(LINK), "{t}") }
    for t in ["", "AZ1234 1 march", "https://c.example.org/f/a/x.json", "tripview://share/", "tripview://share/c.example.org/g/a/x.json", "tripview://share/me:pw@c.example.org/f/a/x.json", "tripview://share/c.example.org/f/a/x.json?x=1", "tripview://share/http://127.0.0.1:80/f/a/x.json"] { assert_eq!(address(t), None, "{t}") }
}
