use super::*;
use serde_json::json;
use tripview_core::Store;

/// from, to, airline, day, minutes late in leaving and in coming (999: cancelled), and the laws that count, with their sums.
const CASES: &[(&str, &str, &str, &str, i64, i64, &[(&str, f64)])] = &[
    ("LIN", "FCO", "AZ", "2026-03-01", 200, 180, &[("EU", 250.)]), ("LIN", "FCO", "AZ", "2026-03-01", 200, 179, &[]), ("LHR", "FCO", "BA", "2026-03-01", 200, 190, &[("GB", 220.)]), ("LHR", "FCO", "AZ", "2026-03-01", 200, 190, &[("EU", 250.), ("GB", 220.)]), ("FCO", "LHR", "BA", "2019-03-01", 200, 190, &[("EU", 250.)]), ("JFK", "FCO", "BA", "2026-03-01", 200, 190, &[("GB", 260.)]), ("JFK", "FCO", "AZ", "2026-03-01", 999, 0, &[("EU", 600.)]),
   
    ("IST", "ESB", "TK", "2026-03-01", 190, 190, &[("TR", 100.)]), ("IST", "FCO", "TK", "2026-03-01", 190, 190, &[("TR", 250.)]), ("FCO", "IST", "TK", "2026-03-01", 190, 190, &[("EU", 250.), ("TR", 250.)]), ("DXB", "IST", "EK", "2026-03-01", 190, 190, &[]), ("IST", "ESB", "TK", "2024-03-01", 190, 190, &[]), ("IST", "ESB", "TK", "2024-03-01", 999, 0, &[("TR", 100.)]),
    ("YYZ", "YVR", "AC", "2026-03-01", 190, 190, &[("CA", 400.)]), ("YYZ", "YVR", "AC", "2026-03-01", 400, 360, &[("CA", 700.)]), ("YYZ", "YVR", "AC", "2026-03-01", 600, 540, &[("CA", 1000.)]), ("YYZ", "FCO", "AC", "2026-03-01", 200, 200, &[("CA", 400.)]),
    ("YYZ", "DXB", "EK", "2026-03-01", 200, 200, &[("CA", 400.)]),
    ("TLV", "DXB", "EK", "2026-03-01", 480, 100, &[("IL", 2000.)]), ("TLV", "DXB", "EK", "2026-03-01", 479, 479, &[]), ("TLV", "DXB", "EK", "2012-08-15", 480, 480, &[]),
    ("BKK", "HKT", "TG", "2026-03-01", 301, 200, &[("TH", 1200.)]), ("BKK", "SIN", "SQ", "2026-03-01", 301, 200, &[("TH", 1500.)]), ("BKK", "SIN", "SQ", "2026-03-01", 601, 600, &[("TH", 2000.)]), ("BKK", "HKT", "TG", "2026-03-01", 300, 300, &[]), ("SIN", "BKK", "SQ", "2026-03-01", 601, 600, &[]),
    ("HAN", "SGN", "VN", "2026-08-01", 240, 200, &[("VN", 440_000.)]), ("HAN", "BKK", "VN", "2026-08-01", 240, 200, &[("VN", 28.)]), ("HAN", "SGN", "VN", "2026-06-30", 240, 240, &[]),
    ("CGK", "DPS", "GA", "2026-03-01", 10, 241, &[("ID", 300_000.)]), ("CGK", "SIN", "SQ", "2026-03-01", 300, 300, &[]), ("CGK", "DPS", "GA", "2026-03-01", 999, 0, &[]),
    ("MEX", "CUN", "AM", "2026-03-01", 241, 200, &[("MX", 25.)]), ("BOG", "CTG", "AV", "2026-03-01", 301, 200, &[("CO", 30.)]), ("LIM", "CUZ", "LA", "2026-03-01", 361, 200, &[("PE", 25.)]), ("LIM", "CUZ", "LA", "2026-03-01", 999, 0, &[]), ("UIO", "GYE", "LA", "2026-03-01", 361, 200, &[("EC", 25.)]), ("LPB", "VVI", "OB", "2026-03-01", 361, 200, &[("BO", 25.)]),
    ("LOS", "ABV", "P4", "2026-03-01", 361, 200, &[("NG", 25.)]), ("LOS", "ABV", "P4", "2026-03-01", 200, 200, &[]), ("LOS", "DXB", "EK", "2026-03-01", 130, 100, &[("NG", 30.)]),
];
#[test]
fn each_law_counts_where_and_when_it_holds() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (n, (from, to, who, day, left, came, _)) in CASES.iter().enumerate() {
            let id = format!("flight:{n}");
            let at = |h: i64, late: i64| { let t = day.parse::<Date>().unwrap().at(h as i8, 0, 0, 0).checked_add(jiff::Span::new().minutes(late)).unwrap(); json!({ "local": t.strftime("%Y-%m-%dT%H:%M").to_string(), "zone": "UTC" }) };
            for p in [from, to] { let a = airports::airport(p).expect(p); e.set(&format!("place:{p}"), "code", *p)?; e.set(&format!("place:{p}"), "at", json!([a.lon, a.lat]))? }
            for (k, v) in [("airline", json!(format!("company:{who}"))), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(6, 0)), ("arrives", at(9, 0)), ("people/person:me", json!(true))] { e.set(&id, k, v)? }
            if *left == 999 { e.set(&id, "cancelled", true)? } else { e.set(&id, "departed", at(6, *left))?; e.set(&id, "arrived", at(9, *came))? }
        }
        Ok(())
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-laws-{}", std::process::id()))).unwrap();
    for (n, c) in CASES.iter().enumerate() {
        let got: Vec<(&str, f64)> = d.owed(d.get(&format!("flight:{n}")).unwrap()).iter().map(|o| (o.land, match o.sum { Sum::Of(a, _) | Sum::Part(a) => a })).collect();
        assert_eq!(got, c.6, "{} {} {} {}", c.0, c.1, c.2, c.3);
    }
}
#[test]
fn a_part_of_the_price_is_worked_out_and_in_the_users_money() {
    let _turn = crate::words::TURN.lock().unwrap(); crate::words::speak(crate::words::Language::English);
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for p in ["BOG", "CTG", "YYZ", "YVR"] { let a = airports::airport(p).unwrap(); e.set(&format!("place:{p}"), "code", p)?; e.set(&format!("place:{p}"), "at", json!([a.lon, a.lat]))? }
        let at = |t: &str| json!({ "local": format!("2026-03-0{t}"), "zone": "UTC" });
        // There and back for two, and one without a price.
        for (id, from, to, a, b, late, booking) in [("1", "BOG", "CTG", "1T06:00", "1T08:00", "1T12:00", "booking:1"), ("2", "CTG", "BOG", "2T06:00", "2T08:00", "2T06:00", "booking:1"), ("3", "BOG", "CTG", "1T06:00", "1T08:00", "1T12:00", "booking:2"), ("4", "YYZ", "YVR", "1T06:00", "1T08:00", "1T12:00", "booking:2")] {
            let id = format!("flight:{id}");
            for (k, v) in [("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(a)), ("arrives", at(b)), ("departed", at(late)), ("arrived", at(late)), ("booking", json!(booking)), ("people/person:me", json!(true)), ("people/person:x", json!(true))] { e.set(&id, k, v)? }
        }
        e.set("booking:1", "price", json!({ "amount": 800_000, "currency": "COP" }))
    }).unwrap();
    let today = date(2026, 3, 9);
    let open = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
    let show = |d: &Data, n: u8| shown(d, &d.owed(d.get(&format!("flight:{n}")).unwrap())[0]);
    let d = open(&s);
    assert_eq!((show(&d, 1), show(&d, 3), show(&d, 4)), (None, Some(("30%".into(), None)), None), "the rate is not there yet");
    assert_eq!(money::long_ago(&d, today), [date(2026, 3, 1)]);
    s.edit(|e| e.set("answer:rates-2026-03-01", "answer", json!({ "by": money::CREDIT, "day": "2026-02-27", "rates": { "COP": 4000., "CAD": 1.25 } }))).unwrap();
    let d = open(&s);
    // 200 000 pesos for each of two, each way: 50 €, and 30% of it. The Canadian law has two sums, for large airlines and for small ones.
    assert_eq!((show(&d, 1), show(&d, 4)), (Some(("15 €".into(), None)), Some(("320 €".into(), Some("100 €".into())))));
    assert!(money::long_ago(&d, today).is_empty());
    s.edit(|e| e.set(money::HOME, "value", "CAD")).unwrap();
    assert_eq!(show(&open(&s), 1), Some(("18.75 CAD".into(), None)));
}
#[test]
fn what_is_told_of_each_law_is_whole() {
    for l in LAWS {
        assert!(crate::words::is_known(l.who), "{}", l.who);
        assert!(l.site.starts_with("https://") && l.read <= date(2026, 12, 29) && l.late_since >= l.since, "{}", l.name);
        for r in l.rows { assert!(r.sums.last().unwrap().0.is_infinite() && r.sums.windows(2).all(|w| w[0].0 < w[1].0) && (r.after != NEVER || r.off) && (r.money == "%" || money::rated(r.money)), "{}", l.name) }
    }
}
#[test]
fn the_sums_of_israel_rise_with_its_prices() {
    let _turn = crate::words::TURN.lock().unwrap(); crate::words::speak(crate::words::Language::English);
    let now: jiff::Timestamp = "2026-12-29T10:00:00Z".parse().unwrap();
    // As its calculator answered.
    let said = |to: &str, v: f64| json!({ "answer": { "from_index_date": "2011-12", "to_index_date": to, "to_value": v } });
    assert!(prices_of(&said("2025-8", 1e6), 2026, now).is_none() && prices_of(&json!({}), 2026, now).is_none());
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| { e.set(money::HOME, "value", "ILS")?; for (y, v) in [(2018, 1_026_540.), (2019, 1_038_790.), (2024, 1_153_820.), (2026, 1_223_920.)] { e.set(&prices_id(y), "answer", prices_of(&said(&format!("{}-10", y - 1), v), y, now).unwrap())? } Ok(()) }).unwrap();
    let d = Data::from(&s, std::env::temp_dir()).unwrap();
    let law = LAWS.iter().find(|l| l.indexed).unwrap();
    // 2019 and 2026 as published; the others as in notices that do not say their year.
    for (y, sums) in [(2018, ["1 280 ILS", "2 050 ILS", "3 080 ILS"]), (2019, ["1 300 ILS", "2 080 ILS", "3 120 ILS"]), (2024, ["1 440 ILS", "2 310 ILS", "3 460 ILS"]), (2026, ["1 530 ILS", "2 450 ILS", "3 670 ILS"])] {
        assert_eq!([0, 1, 2].map(|n| worth(&d, law, law.rows[0].sums[n].1, "ILS", date(y, 5, 1)).unwrap()), sums);
    }
    assert!(worth(&d, law, 1250., "ILS", date(2027, 5, 1)).is_none());
}
#[test]
#[ignore = "asks Israel's statistics office"]
fn the_prices_of_a_year() { println!("{:?}", tokio::runtime::Runtime::new().unwrap().block_on(ask_prices(2027, jiff::Timestamp::now()))) }
#[test]
fn only_the_laws_of_both_ends_are_told() {
    let of = |a: &str, b: &str, day: &str| LAWS.iter().filter(|l| [a, b].iter().any(|x| l.is_of(airports::airport(x).unwrap(), day.parse().unwrap()))).map(|l| l.lands[0]).collect::<Vec<_>>();
    assert_eq!(of("TLV", "DXB", "2026-03-01"), ["IL"]);
    assert_eq!(of("FCO", "TLV", "2026-03-01"), ["EU", "IL"]);
    assert_eq!(of("FCO", "ZRH", "2026-03-01"), ["EU"]);
    assert_eq!((of("LHR", "FCO", "2026-03-01"), of("LHR", "FCO", "2019-03-01")), (vec!["EU", "GB"], vec!["EU"]));
    assert_eq!(of("LIM", "UIO", "2026-03-01"), ["PE"]);
    assert!(of("JFK", "DXB", "2026-03-01").is_empty());
}
#[test]
fn of_several_laws_the_one_that_gives_most_is_shown() {
    let day = "2026-03-01";
    let of = |land: &'static str, sum: Sum, small: Option<f64>| Owed { land, law: LAWS.iter().find(|l| l.lands.contains(&land)).unwrap(), at: (0, 0), sum, small, flight: "flight:1".into() };
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| { e.set("trip:1", "name", "x")?; e.set("flight:1", "trip", "trip:1")?; e.set("flight:1", "departs", json!({ "local": "2026-03-01T10:00:00", "zone": "UTC" }))?;
        e.set(&format!("answer:rates-{day}"), "answer", json!({ "day": day, "rates": { "GBP": 0.8, "CAD": 1.6 } })) }).unwrap();
    let d = Data::from(&s, std::env::temp_dir()).unwrap();
    let lands = |all: &[Owed]| best(&d, all).iter().map(|o| o.land).collect::<Vec<_>>();
    let (eu, gb) = (of("EU", Sum::Of(250., "EUR"), None), of("GB", Sum::Of(220., "GBP"), None));
    assert_eq!(lands(&[eu.clone(), gb.clone()]), ["GB"]);
    // 1000 dollars are 625 euros, but 500 for a small airline are 312: nobody can say which is more.
    assert_eq!(lands(&[of("EU", Sum::Of(600., "EUR"), None), of("CA", Sum::Of(1000., "CAD"), Some(500.))]), ["EU", "CA"]);
    assert_eq!(lands(&[eu.clone(), of("CA", Sum::Of(1000., "CAD"), Some(500.))]), ["CA"]);
    // A percentage of a price that is not known.
    assert_eq!(lands(&[eu.clone(), of("PE", Sum::Part(25.), None)]), ["EU", "PE"]);
    assert_eq!((lands(&[eu.clone(), eu.clone()]).len(), lands(&[]).len()), (1, 0));
}
