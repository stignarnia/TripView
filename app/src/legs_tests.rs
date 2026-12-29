use super::*;
use tripview_core::Store;

fn ticket() -> Store {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        e.set("trip:1", "name", "Newark")?;
        for (k, v) in [("trip", json!("trip:1")), ("number", json!("EK209")), ("airline", json!("company:EK")), ("from", json!("place:DXB")), ("to", json!("place:EWR")), ("booking", json!("booking:1")), ("people/person:me", json!(true)), ("people/person:me/seat", json!("24A")), ("from_gate", json!("A4")), ("to_terminal", json!("B")),
            ("departs", json!({ "local": "2030-03-01T11:30:00", "zone": "Asia/Dubai" })), ("arrives", json!({ "local": "2030-03-01T21:20:00", "zone": "America/New_York" }))] { e.set("flight:1", k, v)? }
        e.set("answer:live-1-skylink", "answer", json!({ "asked": "2030-03-01T00:00:00Z" }))?;
        e.set(&id("flight:1"), "answer", json!({ "route": ["DXB", "ATH", "EWR"] }))
    }).unwrap();
    s
}
fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir()).unwrap() }

#[test]
fn a_way_counts_only_where_the_flight_agrees() {
    let way = ["DXB", "ATH", "EWR"];
    assert!(holds(&way, "DXB", "EWR") && holds(&way, "DXB", "ATH") && holds(&way, "ATH", "EWR"));
    assert!(!holds(&way, "EWR", "DXB") && !holds(&way, "DXB", "MXP") && !holds(&["DXB", "ATH"], "DXB", "ATH") && !holds(&["ATL", "MIA", "ATL"], "ATL", "MIA"));
}
#[test]
fn a_ticket_from_end_to_end_becomes_its_legs() {
    let mut s = ticket();
    let d = data(&s);
    let r = d.get("flight:1").unwrap();
    let via = d.to_cut(r);
    assert_eq!(via.iter().map(|a| a.code).collect::<Vec<_>>(), ["ATH"]);
    let end = |port: &str, at: &str| json!({ "airport": { "iata": port }, "scheduledTime": { "local": at } });
    let reply = json!([{ "departure": end("ATH", "2030-03-01 17:10+02:00"), "arrival": end("EWR", "2030-03-01 21:20-05:00") }, { "departure": end("DXB", "2030-03-01 11:30+04:00"), "arrival": end("ATH", "2030-03-01 15:05+02:00") }]);
    let h = hours(&reply, r, &via).unwrap();
    assert_eq!(h, [(json!({ "local": "2030-03-01T15:05:00", "zone": "Europe/Athens" }), json!({ "local": "2030-03-01T17:10:00", "zone": "Europe/Athens" }))]);
    assert!(hours(&json!([reply[0]]), r, &via).is_none(), "one leg is not enough");
    let raw = s.get("flight:1").unwrap().unwrap();
    let steps = cut(&d, &raw, &via, &h);
    let undo = crate::edit::apply(&mut s, &steps).unwrap();
    let d = data(&s);
    let (a, b) = (d.get("flight:1").unwrap(), d.get("flight:1-leg2").unwrap());
    assert_eq!((a.text("from"), a.text("to"), b.text("from"), b.text("to")), (Some("place:DXB"), Some("place:ATH"), Some("place:ATH"), Some("place:EWR")));
    assert_eq!((a.text("from_gate"), a.text("to_terminal"), b.text("from_gate"), b.text("to_terminal")), (Some("A4"), None, None, Some("B")));
    assert_eq!((b.text("people/person:me/seat"), b.text("booking"), b.text("trip")), (Some("24A"), Some("booking:1"), Some("trip:1")));
    assert!(d.same_flight(a, b) && d.way("flight:1").len() == 2 && d.via(a).is_empty() && d.route_of(b).len() == 3 && d.get("answer:live-1-skylink").is_none());
    assert_eq!(d.leg_between(a, "ATH", "EWR").unwrap().id, "flight:1-leg2");
    // Undone, it is as it was.
    crate::edit::apply(&mut s, &undo).unwrap();
    let d = data(&s);
    assert!(d.get("flight:1").unwrap().text("to") == Some("place:EWR") && d.get("flight:1-leg2").is_none_or(|r| r.text("to").is_none()), "{:?}", d.trip("trip:1").unwrap().items);
    assert_eq!(d.trip("trip:1").unwrap().items, ["flight:1"]);
}
#[test]
fn skylink_speaks_of_one_leg() {
    let s = ticket(); let d = data(&s);
    let r = d.get("flight:1").unwrap();
    let said = |from: &str, to: &str, day: &str| json!({ "departure": { "airport": format!("{from} \u{2022} X"), "scheduled_time": "11:30", "scheduled_date": day }, "arrival": { "airport": format!("{to} \u{2022} X"), "scheduled_time": "15:05", "scheduled_date": day } });
    let ath = airports::airport("ATH").unwrap();
    assert_eq!(lands(&said("DXB", "ATH", "1 Mar"), r, ath).unwrap().to_string(), "2030-03-01T15:05:00");
    assert!(lands(&said("ATH", "EWR", "1 Mar"), r, ath).is_none() && lands(&said("DXB", "ATH", "28 Feb"), r, ath).is_none());
}
#[test]
#[ignore = "asks the list of routes on the internet"]
fn real_flights_with_a_stop() {
    let dir = std::env::temp_dir().join(format!("tripview-ways-{}", std::process::id()));
    let ask = |n: &str, a: &str, b: &str| tokio::runtime::Runtime::new().unwrap().block_on(crate::routes::whole(&dir, n, a, b)).unwrap();
    for (n, a, b, way) in [("EK209", "DXB", "EWR", "DXB ATH EWR"), ("EK205", "MXP", "JFK", "DXB MXP JFK"), ("TP51", "LIS", "MAO", "LIS BEL MAO"), ("SQ26", "FRA", "JFK", "SIN FRA JFK"), ("QF1", "SYD", "LHR", "SYD SIN LHR"), ("EK146", "AMS", "DXB", "")] { assert_eq!(ask(n, a, b).join(" "), way, "{n}") }
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn a_missing_hour_is_looked_for_at_the_other_end() {
    let mut s = ticket();
    s.edit(|e| { e.set("flight:1", "from", "place:ATH")?; e.set("flight:1", "departs", json!({ "local": "2030-03-01T17:10:00", "zone": "Europe/Athens" }))?; e.set("flight:1", "arrives", Value::Null) }).unwrap();
    let d = data(&s);
    let (there, other, arrivals, field, from) = missing_end(d.get("flight:1").unwrap()).unwrap();
    assert_eq!((there.code, other, arrivals, field), ("EWR", "ATH", true, "arrives"));
    // 15:10 in Greenwich, and some nine hours in the air.
    assert!((8..=10).contains(&from.duration_since("2030-03-01T15:10:00Z".parse::<Timestamp>().unwrap()).as_hours()), "{from}");
    assert!(missing_end(data(&ticket()).get("flight:1").unwrap()).is_none(), "both are known");
}
/// `TRIP_SKY=<key>`: when the EK209 that leaves Athens today is to land.
#[test]
#[ignore = "asks SkyLink"]
fn a_real_landing() {
    let Ok(k) = std::env::var("TRIP_SKY") else { return };
    let now = Timestamp::now();
    let day = jiff::tz::TimeZone::get("Europe/Athens").unwrap().to_datetime(now).date();
    let mut s = ticket();
    s.edit(|e| { e.set("flight:1", "from", "place:ATH")?; e.set("flight:1", "departs", json!({ "local": format!("{day}T17:10:00"), "zone": "Europe/Athens" }))?; e.set("flight:1", "arrives", Value::Null) }).unwrap();
    println!("{:?}", tokio::runtime::Runtime::new().unwrap().block_on(other_hour(&Key::read(&format!("SkyLink {k}")).unwrap(), data(&s).get("flight:1").unwrap(), now)));
}
/// `TRIP_SKY=<key>`: the hours at Athens of the EK209 of today, for some two questions to SkyLink.
#[test]
#[ignore = "asks SkyLink"]
fn a_real_stop() {
    let Ok(k) = std::env::var("TRIP_SKY") else { return };
    let now = Timestamp::now();
    let day = jiff::tz::TimeZone::get("Asia/Dubai").unwrap().to_datetime(now).date();
    let mut s = ticket();
    s.edit(|e| e.set("flight:1", "departs", json!({ "local": format!("{day}T11:30:00"), "zone": "Asia/Dubai" }))).unwrap();
    let d = data(&s); let r = d.get("flight:1").unwrap();
    println!("{:?}", tokio::runtime::Runtime::new().unwrap().block_on(ask(Key::read(&format!("SkyLink {k}")).unwrap(), r.clone(), d.via(r), vec!["EK209".into()], now)));
}
