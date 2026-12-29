use super::*;
use serde_json::json;
use tripview_core::Store;

/// from, to, airline, day, minutes late in leaving and in coming (999: cancelled), and the laws that count, with their sums.
const CASES: &[(&str, &str, &str, &str, i64, i64, &[(&str, f64)])] = &[
    ("LIN", "FCO", "AZ", "2026-03-01", 200, 180, &[("EU", 250.)]), ("LIN", "FCO", "AZ", "2026-03-01", 200, 179, &[]), ("LHR", "FCO", "BA", "2026-03-01", 200, 190, &[("GB", 220.)]),
    ("IST", "ESB", "TK", "2026-03-01", 190, 190, &[("TR", 100.)]), ("IST", "FCO", "TK", "2026-03-01", 190, 190, &[("TR", 250.)]), ("FCO", "IST", "TK", "2026-03-01", 190, 190, &[("EU", 250.), ("TR", 250.)]), ("DXB", "IST", "EK", "2026-03-01", 190, 190, &[]), ("IST", "ESB", "TK", "2024-03-01", 190, 190, &[]), ("IST", "ESB", "TK", "2024-03-01", 999, 0, &[("TR", 100.)]),
    ("YYZ", "YVR", "AC", "2026-03-01", 190, 190, &[("CA", 400.)]), ("YYZ", "YVR", "AC", "2026-03-01", 400, 360, &[("CA", 700.)]), ("YYZ", "YVR", "AC", "2026-03-01", 600, 540, &[("CA", 1000.)]), ("YYZ", "FCO", "AC", "2026-03-01", 200, 200, &[("CA", 400.)]),
    ("YEG", "YZF", "5T", "2026-03-01", 200, 200, &[("CA", 125.)]), ("YYZ", "DXB", "EK", "2026-03-01", 200, 200, &[("CA", 400.)]),
    ("TLV", "DXB", "EK", "2026-03-01", 480, 100, &[("IL", 2450.)]), ("TLV", "DXB", "EK", "2026-03-01", 479, 479, &[]), ("TLV", "DXB", "EK", "2025-03-01", 480, 480, &[]),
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
    // 200 000 pesos for each of two, each way: 50 €, and 30% of it. Nobody said who flew the last one, so it may be a small one.
    assert_eq!((show(&d, 1), show(&d, 4)), (Some(("15 €".into(), None)), Some(("320 €".into(), Some("100 €".into())))));
    assert!(money::long_ago(&d, today).is_empty());
    s.edit(|e| e.set(money::HOME, "value", "CAD")).unwrap();
    assert_eq!(show(&open(&s), 1), Some(("18.75 CAD".into(), None)));
}
