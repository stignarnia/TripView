use super::*;
use serde_json::json;
/// Invented trips.
pub fn sample() -> Data {
    let mut s = Store::in_memory().unwrap();
    let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
    s.edit(|e| {
        e.set("flight:1", "people/person:me/seat", "1A")?;
        for (p, code, city, x, y) in [("place:a", "OSL", "Oslo", 11.1, 60.2), ("place:b", "NRT", "Tokyo", 140.4, 35.8)] { e.set(p, "code", code)?; e.set(p, "city", city)?; e.set(p, "at", json!([x, y]))? }
        e.set("person:me", "name", "Ann Reed")?; e.set("person:bob", "name", "Bob Stone")?;
        e.set("trip:1", "name", "Tokyo")?; e.set("trip:1", "start", "2030-03-01")?; e.set("trip:1", "end", "2030-03-09")?; e.set("trip:1", "people/person:me", true)?; e.set("trip:1", "people/person:bob", true)?;
        for (k, v) in [("trip", json!("trip:1")), ("number", json!("XX 1")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", at("2030-03-01T12:00", "Europe/Oslo")), ("arrives", at("2030-03-02T08:00", "Asia/Tokyo")), ("people/person:me", json!(true)), ("later", json!("new"))] { e.set("flight:1", k, v)? }
        for (k, v) in [("trip", json!("trip:1")), ("name", json!("Inn")), ("arrives", at("2030-03-02T15:00", "Asia/Tokyo")), ("departs", at("2030-03-09T11:00", "Asia/Tokyo"))] { e.set("stay:1", k, v)? }
        Ok(())
    }).unwrap();
    let dir = std::env::temp_dir().join(format!("tripview-app-test-{}", std::process::id()));
    Data::from(&s, dir).unwrap()
}
#[test]
fn stations_have_short_names() {
    for (long, short) in [("Central, Oslo, Norway", "Oslo Central"), ("Bodø, Bodø, Norway", "Bodø"), ("Bergen Centrale, Norway", "Bergen Centrale"), ("ESTACION DEL SUR, CALLE MAYOR 80, TOLEDO, Spain", "Toledo Estacion Del Sur"),
        ("Station North (Long Street 2, 1030 Town / Stad), Belgium", "Station North"), ("Utrecht - Bus (X), Some Lane 2, 5612 AB Utrecht, Netherlands", "Utrecht - Bus"), ("Oslo S", "Oslo S")] { assert_eq!(super::station(long), short) }
}
#[test]
fn a_trip_is_put_together() {
    let d = sample();
    let t = d.trip("trip:1").unwrap();
    assert_eq!((t.items.join(" "), d.contents(t), span(t.start, t.end)), ("flight:1 stay:1".into(), "1 flight · 1 stay".into(), "1 – 9 Mar 2030".into()));
    let f = d.get("flight:1").unwrap();
    assert_eq!((d.title(f), d.minutes(f)), ("Oslo → Tokyo Narita".into(), Some(720))); // the clocks differ by eight hours
    assert_eq!(d.people, [ME, "person:bob"]);
}
#[test]
fn a_change_of_planes_is_one_way_but_coming_back_is_not() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (i, f, to, a, b) in [("1", "x", "y", "2030-03-01T08:00", "2030-03-01T10:00"), ("2", "y", "z", "2030-03-01T12:30", "2030-03-01T18:00"), // changes in y
            ("3", "z", "y", "2030-03-02T08:00", "2030-03-02T10:00"), // turns back: another way, though it left within a day
            ("4", "y", "x", "2030-03-05T08:00", "2030-03-05T10:00")] { // three days in y
            let id = format!("flight:{i}");
            e.set(&id, "trip", "trip:1")?; e.set(&id, "from", format!("place:{f}"))?; e.set(&id, "to", format!("place:{to}"))?;
            e.set(&id, "departs", json!({ "local": a, "zone": "UTC" }))?; e.set(&id, "arrives", json!({ "local": b, "zone": "UTC" }))?;
        }
        e.set("trip:1", "name", "Round")
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-ways-{}", std::process::id()))).unwrap();
    assert_eq!(d.trips[0].ways.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1, 1]);
    let w = d.way("flight:1");
    assert_eq!((d.wait(w[0], w[1]), d.way_minutes(&w)), (Some(150), Some(600)));
}
/// Two stations of a town are one change, two towns are not. From a flight to a train is a change between two journeys, and a station at the airport is no other place.
#[test]
fn a_change_knows_airports_from_stations() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (p, x, y) in [("MXP", 8.72, 45.63), ("garibaldi", 9.187, 45.484), ("centrale", 9.204, 45.486), ("malpensa", 8.711, 45.627), ("torino", 7.678, 45.062), ("porto", 8.92, 44.41)] { e.set(&format!("place:{p}"), "at", json!([x, y]))?; e.set(&format!("place:{p}"), "name", p)? }
        for (id, f, to, a, b) in [("flight:1", "x", "MXP", 8, 10), ("train:2", "garibaldi", "centrale", 12, 13), ("train:3", "garibaldi", "torino", 14, 15), ("train:4", "malpensa", "porto", 12, 13), ("train:5", "torino", "porto", 14, 15), ("ferry:6", "porto", "x", 23, 23)] {
            e.set(id, "from", format!("place:{f}"))?; e.set(id, "to", format!("place:{to}"))?; e.set(id, "trip", if id == "train:4" { "trip:2" } else { "trip:1" })?;
            e.set(id, "departs", json!({ "local": format!("2030-03-01T{a:02}:00"), "zone": "UTC" }))?; e.set(id, "arrives", json!({ "local": format!("2030-03-01T{b:02}:30"), "zone": "UTC" }))?;
        }
        e.set("trip:2", "name", "B")?; e.set("trip:1", "name", "A")
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-change-{}", std::process::id()))).unwrap();
    let r = |i: &str| d.get(i).unwrap(); let moved = |a: &str, b: &str| d.moved(r(a), r(b)).map(|m| m.0);
    assert_eq!(d.trips.iter().find(|t| t.id == "trip:1").unwrap().ways.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 1, 1]);
    assert_eq!(moved("train:2", "train:3"), Some("Station change: {} → {}"));
    assert_eq!(moved("flight:1", "train:2"), Some("From the airport to the station: {} → {}"));
    assert_eq!(moved("flight:1", "train:4"), None);
    assert_eq!(moved("train:5", "ferry:6"), None);
    assert!(d.changes_over(r("flight:1"), r("train:2")) && d.changes_over(r("flight:1"), r("train:4")) && !d.changes_over(r("train:2"), r("train:3")) && d.changes_over(r("train:5"), r("ferry:6")));
}
/// Every value in the data that no page shows, as "record field: value".
fn unseen(d: &Data) -> Vec<String> {
    let mut shown: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut papers: BTreeMap<String, String> = BTreeMap::new();
    let items = d.trips.iter().flat_map(|t| std::iter::once(&t.id).chain(&t.items));
    for r in items.chain(&d.people).filter_map(|i| d.get(i)) {
        for l in d.about(r).into_iter().flat_map(|s| s.lines) { for of in l.of { let v = shown.entry(of).or_default(); v.push(l.value.clone()); if let Some(p) = &l.picture { v.push(p.display().to_string()) } } }
        for p in d.papers(r) { papers.insert(p.id, format!("{} {}", p.name, p.about)); }
    }
    let pictures: BTreeSet<&str> = d.records.values().flat_map(|r| ["picture", "logo", "cover"].iter().filter_map(|f| r.text(f)).chain(r.get("answer").and_then(|a| a.as_str().or(a["file"].as_str())))).collect(); // logos and tracks are drawn
    let mut out = vec![];
    for r in d.records.values().filter(|r| !["setting", "answer", "budget", "year"].contains(&r.kind())) {
        let is = |k: &str| { let last = k.rsplit('/').next().unwrap(); kinds::kind(r.kind()).unwrap().fields.iter().find(|f| f.key == k).or(TRAVELLER.iter().find(|f| k.starts_with("people/") && f.key == last)).map_or(Type::Text, |f| f.is) };
        for k in r.fields().filter(|k| !DRAWN.contains(k)) {
            let v = r.get(k).unwrap();
            let ok = match k {
                _ if *v == json!("") || *v == json!(false) && k.starts_with("people/") => true,
                // The app names what it draws only for itself.
                "name" if r.kind() == "file" && pictures.contains(r.id.as_str()) && ["Logo ", "Track "].iter().any(|n| v.as_str().unwrap().starts_with(n)) => true,
                "trip" => d.trip(v.as_str().unwrap()).is_some_and(|t| t.items.contains(&r.id)),
                "booking" => d.get(v.as_str().unwrap()).is_some(),
                k if k.starts_with("files/") => papers.contains_key(&k[6..]),
                // What a picture is made of is seen in the picture.
                "bytes" | "type" if pictures.contains(r.id.as_str()) => true,
                _ if r.kind() == "file" => papers.get(&r.id).is_some_and(|p| match k { "bytes" => p.contains(" B") || p.contains(" kB"), "type" => true, "received" => p.contains(&d.write(v, Type::Moment, false).unwrap()), _ => p.contains(v.as_str().unwrap()) }),
                _ => shown.get(&(r.id.clone(), k.to_string())).is_some_and(|all| match is(k) {
                    Type::Of("file") => d.path(v.as_str().unwrap()).is_some_and(|p| all.contains(&p.display().to_string())),
                    _ if k.starts_with("people/") && k.matches('/').count() == 1 => true,
                    x => d.write(v, x, FIXED.contains(&k.rsplit('/').next().unwrap())).is_some_and(|w| all.iter().any(|a| *a == w || k.starts_with("people/") && a.contains(&w))),
                }),
            };
            if !ok { out.push(format!("{} {k}: {v}", r.id)) }
        }
    }
    out
}
/// One of every kind, with every field it can have.
#[test]
fn a_flight_with_only_its_day_shows_no_hour() {
    let dir = std::env::temp_dir().join(format!("tripview-day-{}", std::process::id()));
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        e.set("trip:1", "name", "Lisbon")?;
        for (i, at) in [("flight:1", "2030-03-01"), ("flight:2", "2030-03-01T00:00:00")] {
            e.set(i, "trip", "trip:1")?; e.set(i, "from", "place:LIS")?; e.set(i, "to", "place:OPO")?;
            for k in ["departs", "arrives"] { e.set(i, k, serde_json::json!({ "local": at, "zone": "Europe/Lisbon" }))? }
        }
        e.set("flight:1", "took_off", serde_json::json!({ "local": "2030-03-01T09:10:00", "zone": "Europe/Lisbon" }))
    }).unwrap();
    let d = Data::from(&s, dir).unwrap();
    let (day, night) = (d.get("flight:1").unwrap(), d.get("flight:2").unwrap());
    let (a, b) = (d.end(day, true), d.end(night, true));
    assert_eq!((a.planned, a.date.as_str(), a.late), (None, "1 Mar 2030", None));
    assert_eq!((b.planned.as_deref(), d.minutes(day), d.wait(day, night)), (Some("00:00"), None, None));
}
#[test]
fn a_flight_has_three_parts_once_all_its_times_are_known() {
    let mut s = Store::in_memory().unwrap();
    let mut put = |k: &str, t: &str, z: &str| { s.edit(|e| e.set("flight:1", k, serde_json::json!({ "local": format!("2030-03-01T{t}:00"), "zone": z }))).unwrap(); Data::from(&s, std::env::temp_dir().join(format!("tripview-phases-{}", std::process::id()))).unwrap() };
    put("departed", "10:00", "Europe/Lisbon"); put("took_off", "10:14", "Europe/Lisbon");
    let d = put("landed", "13:20", "Europe/Rome"); assert!(d.phases(d.get("flight:1").unwrap())[2].1.is_none());
    let d = put("arrived", "13:26", "Europe/Rome"); assert_eq!(d.phases(d.get("flight:1").unwrap()).map(|p| p.1), [Some(14), Some(126), Some(6)]);
    // At the gate before it landed: one of them is wrong, and nobody knows which.
    let d = put("arrived", "13:10", "Europe/Rome"); assert!(d.phases(d.get("flight:1").unwrap())[2].1.is_none());
}
#[test]
fn a_flight_added_late_is_looked_for_once() {
    let dir = std::env::temp_dir().join(format!("tripview-dig-{}", std::process::id()));
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        e.set("trip:1", "name", "Lisbon")?;
        for (p, at) in [("place:LIS", [-9.13, 38.77]), ("place:OPO", [-8.68, 41.24])] { e.set(p, "at", serde_json::json!(at))? }
        // Too old, two that fit, one of today, and one without a plane.
        for (i, day, tail) in [("flight:1", "2022-03-01", "XX-AAA"), ("flight:2", "2028-03-01", "XX-BBB"), ("flight:3", "2029-03-01", "XX-CCC"), ("flight:4", "2030-03-01", "XX-DDD"), ("flight:5", "2029-04-01", "")] {
            e.set(i, "trip", "trip:1")?; e.set(i, "from", "place:LIS")?; e.set(i, "to", "place:OPO")?;
            if !tail.is_empty() { e.set(i, "registration", tail)? }
            for (k, h) in [("departs", "10"), ("arrives", "11")] { e.set(i, k, serde_json::json!({ "local": format!("{day}T{h}:00:00"), "zone": "Europe/Lisbon" }))? }
        }
        Ok(())
    }).unwrap();
    let now = "2030-03-01T18:00:00Z".parse().unwrap();
    let dig = |s: &Store, page: Option<&str>| Data::from(s, dir.clone()).unwrap().to_dig(page, now).map(|(r, _)| r.id.clone()).collect::<Vec<_>>();
    assert_eq!((dig(&s, None), dig(&s, Some("flight:2"))), (vec!["flight:3".into(), "flight:2".to_string()], vec!["flight:2".into(), "flight:3".to_string()]));
    // Nobody heard it: never again, until its plane is corrected.
    let sought = { let d = Data::from(&s, dir.clone()).unwrap(); d.way_of(d.get("flight:3").unwrap()).unwrap().sought() };
    s.edit(|e| e.set("answer:track-3", "answer", serde_json::json!({ "file": null, "archive": sought, "fields": {} }))).unwrap();
    assert_eq!(dig(&s, None), ["flight:2"]);
    s.edit(|e| e.set("flight:3", "registration", "XX-EEE")).unwrap();
    assert_eq!(dig(&s, None), ["flight:3", "flight:2"]);
}
#[test]
fn no_field_of_any_kind_stays_hidden() {
    let dir = std::env::temp_dir().join(format!("tripview-all-{}", std::process::id()));
    let picture = Files::open(dir.join("files")).unwrap().put(b"picture").unwrap();
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for k in KINDS.iter().filter(|k| !["setting", "answer", "budget", "year"].contains(&k.id)) {
            let id = if k.id == "file" { picture.clone() } else if k.id == "person" { ME.into() } else { format!("{}:1", k.id) };
            for f in k.fields {
                let v = match f.is {
                    Type::Set("person") => { e.set(&id, &format!("people/{ME}"), true)?; for t in TRAVELLER.iter().filter(|t| t.is != Type::Of("file")) { e.set(&id, &format!("people/{ME}/{}", t.key), format!("my {}", t.key))? } continue }
                    Type::Set(_) => { if k.id != "file" { e.set(&id, &format!("files/{picture}"), true)? } continue }
                    Type::Of("file") => json!(picture), Type::Of("person") => json!(ME), Type::Of(o) => json!(format!("{o}:1")),
                    Type::Number => json!(61), Type::Yes => json!(true), Type::Money => json!({ "amount": 5, "currency": "EUR" }), Type::Date => json!("2030-03-01"),
                    Type::Moment => json!({ "local": "2030-03-01T10:00", "zone": "Asia/Kolkata" }), Type::Point => json!([1, 5]), Type::Link => json!("https://example.org"),
                    _ => json!(format!("a {}", f.key)),
                };
                e.set(&id, f.key, v)?;
            }
            if k.id != "file" { e.set(&id, "from_the_future", "new")? }
        }
        e.set(ME, "loyalty/company:1", "123")
    }).unwrap();
    let d = Data::from(&s, dir).unwrap();
    assert_eq!(unseen(&d), Vec::<String>::new());
    assert!(d.about(d.get("flight:1").unwrap()).iter().flat_map(|s| &s.lines).any(|l| l.value.ends_with("UTC+5:30")));
}
/// What the lists leave to the cards must be on the cards.
#[test]
// The purpose is on the ticket, put there by the page itself.
fn the_cards_show_what_the_lists_leave_out() {
    let mut s = Store::in_memory().unwrap();
    let journeys: Vec<_> = KINDS.iter().filter(|k| k.shape == Shape::Journey).collect();
    s.edit(|e| {
        e.set("company:1", "name", "The company")?;
        for (p, n) in [("place:from", "Fromtown"), ("place:to", "Totown")] { e.set(p, "name", n)? }
        for k in &journeys { for (i, f) in k.fields.iter().filter(|f| ON_CARDS.contains(&f.key) && !["cancelled", "purpose"].contains(&f.key)).enumerate() {
            let v = match f.is { Type::Moment => json!({ "local": format!("2030-03-01T10:{i:02}"), "zone": "UTC" }), Type::Of("place") => json!(format!("place:{}", f.key)), Type::Of(_) => json!("company:1"), _ => json!(format!("<{}>", f.key)) };
            e.set(&format!("{}:1", k.id), f.key, v)?;
        } }
        Ok(())
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-cards-{}", std::process::id()))).unwrap();
    for k in journeys {
        let r = d.get(&format!("{}:1", k.id)).unwrap();
        let plane = d.plane(r).map(|p| [p.model, p.registration]);
        let cards = format!("{:?} {:?} {} {plane:?}", d.end(r, true), d.end(r, false), d.called_by(r)) + &d.operated_by(r).map(|o| o.0).unwrap_or_default();
        for f in k.fields.iter().filter(|f| ON_CARDS.contains(&f.key) && !["cancelled", "purpose"].contains(&f.key)) {
            let want = match f.is { Type::Moment => time(&r.moment(f.key).unwrap()), Type::Of("place") => d.town(r.text(f.key).unwrap()), Type::Of(_) => "The company".into(), _ => r.text(f.key).unwrap().to_string() };
            assert!(cards.contains(&want), "{} {}: {want}", k.id, f.key);
        }
    }
}
#[test]
fn parts_of_a_brand_fly_as_one() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (i, code, number, day) in [(1, "U2", "U21", "2030-01-01"), (2, "EC", "EC2", "2030-01-02"), (3, "MW", "MW3", "2030-01-03"), (4, "AZ", "AZ4", "2019-01-04"), (5, "AZ", "AZ5", "2030-01-05"), (6, "ZZ", "ZZ6", "2030-01-06")] {
            let f = format!("flight:{i}"); e.set(&format!("company:{code}"), "code", code)?;
            for (k, v) in [("airline", json!(format!("company:{code}"))), ("number", json!(number)), ("departs", json!({ "local": format!("{day}T10:00"), "zone": "UTC" })), ("trip", json!("trip:1")), ("people/person:me", json!(true)), ("registration", json!("XX-ABC"))] { e.set(&f, k, v)? }
        }
        e.set("trip:1", "people/person:me", true)?; e.set("trip:1", "purpose", "leisure")
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-brands-{}", std::process::id()))).unwrap();
    let by = |i: usize| d.called_by(d.get(&format!("flight:{i}")).unwrap());
    assert_eq!([1, 2, 3, 4, 5, 6].map(by), ["U21 · easyJet", "U22 · easyJet", "FR3 · Ryanair", "AZ4 · Alitalia", "AZ5 · ITA Airways", "ZZ6 · ZZ"]);
    assert_eq!(d.count(ME, "2031-01-01".parse().unwrap()).airlines, 5);
    let logo = |i: usize| d.logo(d.get(&format!("flight:{i}")).unwrap()).map(|p| p.file_name().unwrap().to_str().unwrap().to_string());
    assert_eq!([1, 2, 3, 4, 5, 6].map(logo), ["U2.png", "U2.png", "FR.png", "AZA-2015-06.png", "AZ.png", ""].map(|n| Some(n.to_string()).filter(|n| !n.is_empty())));
    let f = d.get("flight:2").unwrap();
    assert_eq!((d.plane(f).unwrap().flown, d.purpose(f)), (5, Some("leisure")));
}
/// Who flew the flights of long ago, looked up by hand, where nothing is said yet: `OPERATORS=file` with `{"flight:…": "XX"}`.
#[test]
#[ignore = "writes into the folder of data it is given"]
fn operators_found_by_hand() {
    let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
    let all: BTreeMap<String, String> = serde_json::from_slice(&std::fs::read(std::env::var("OPERATORS").unwrap()).unwrap()).unwrap();
    let mut s = Store::open(&folder.join("tripview.db")).unwrap(); let d = Data::from(&s, folder.clone()).unwrap();
    let new: Vec<_> = all.iter().filter(|(f, _)| d.get(f).is_some_and(|r| r.text("operator").is_none())).collect();
    s.edit(|e| { for (f, c) in &new { let id = format!("company:{c}"); if d.get(&id).is_none() { e.set(&id, "code", c.as_str())? } e.set(f, "operator", id)? } Ok(()) }).unwrap();
    let d = Data::from(&s, folder).unwrap();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)) { if let Some((name, logo)) = d.operated_by(r) { *counts.entry(format!("{name}{}", if logo.is_some() { "" } else { " (no logo)" })).or_default() += 1 } }
    println!("{} written, {counts:?}", new.len());
}
#[test]
fn who_flew_it_is_said_where_it_is_another() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (i, airline, number, tail, operator) in [(1, "FR", "FR1", "9H-ABC", ""), (2, "FR", "FR2", "EI-ABC", ""), (3, "MW", "MW3", "SP-ABC", ""), (4, "MW", "MW4", "", ""), (5, "U2", "EJU5", "", ""), (6, "BT", "BT6", "YR-XXX", "V3"), (7, "AZ", "AZ7", "", "AZ"), (8, "BT", "BT8", "", "?"), (9, "BT", "BT9", "", "")] {
            let f = format!("flight:{i}"); e.set(&format!("company:{airline}"), "code", airline)?;
            for (k, v) in [("airline", json!(format!("company:{airline}"))), ("number", json!(number)), ("departs", json!({ "local": format!("2030-01-0{i}T10:00"), "zone": "UTC" })), ("trip", json!("trip:1")), ("people/person:me", json!(true))] { e.set(&f, k, v)? }
            if !tail.is_empty() { e.set(&f, "registration", tail)? } if !operator.is_empty() { e.set(&f, "operator", format!("company:{operator}"))? }
        }
        e.set("company:?", "name", "Somebody")?; e.set("trip:1", "people/person:me", true)
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-flew-{}", std::process::id()))).unwrap();
    let by = |i: usize| d.operated_by(d.get(&format!("flight:{i}")).unwrap());
    assert_eq!([1, 2, 3, 4, 5, 6, 7, 8, 9].map(|i| by(i).map(|o| o.0)), [Some("Malta Air"), None, Some("Buzz"), Some("Malta Air"), Some("easyJet Europe"), Some("Carpatair"), None, Some("Somebody"), None].map(|n| n.map(String::from)));
    assert_eq!([1, 5, 6].map(|i| by(i).unwrap().1.unwrap().file_name().unwrap().to_str().unwrap().to_string()), ["MW.png", "U2.png", "V3.png"]);
    let s = d.stats(ME, "2031-01-01".parse().unwrap(), &Default::default());
    assert_eq!(s.airlines.iter().map(|g| g.flights.len()).sum::<usize>(), 9);
    assert_eq!(s.operators.iter().map(|g| (g.name.as_str(), g.flights.len())).collect::<Vec<_>>(), [("Malta Air", 2), ("Buzz", 1), ("Carpatair", 1), ("ITA Airways", 1), ("Ryanair", 1), ("Somebody", 1), ("airBaltic", 1), ("easyJet Europe", 1)]);
}
#[test]
fn lateness_counts_across_midnight_and_zones() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (k, t, z) in [("departs", "2030-03-01T23:50", "Europe/Oslo"), ("departed", "2030-03-02T00:20", "Europe/Oslo"), ("arrives", "2030-03-02T10:00", "Asia/Tokyo"), ("arrived", "2030-03-02T09:48", "Asia/Tokyo")] { e.set("flight:1", k, json!({ "local": t, "zone": z }))? }
        Ok(())
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-late-{}", std::process::id()))).unwrap();
    let r = d.get("flight:1").unwrap();
    let (a, z) = (d.end(r, true), d.end(r, false));
    assert_eq!((a.late, a.real.as_deref(), z.late), (Some(30), Some("00:20 +1"), Some(-12)));
    assert_eq!(d.clock_change(r), Some(480));
    assert_eq!(d.state(&[r], "2030-03-01T12:00:00Z".parse().unwrap()), State::Done);
}
#[test]
fn what_comes_next_and_what_may_be_owed() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for c in ["MXP", "LHR", "JFK", "FCO"] { e.set(&format!("place:{c}"), "code", c)? }
        let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
        for (id, who, from, to, day, arrived) in [("a", "FR", "MXP", "LHR", "2024-03-01", "15:10"), ("b", "DL", "JFK", "MXP", "2024-03-01", "18:00"), ("c", "AZ", "JFK", "FCO", "2024-03-01", "15:30"), ("d", "BA", "LHR", "JFK", "2024-03-01", "18:00"), ("e", "BA", "LHR", "JFK", "2019-03-01", "18:00"), ("f", "FR", "MXP", "FCO", "2024-03-01", "14:59")] {
            let id = format!("flight:{id}");
            for (k, v) in [("airline", json!(format!("company:{who}"))), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(&format!("{day}T10:00"), "UTC")), ("arrives", at(&format!("{day}T12:00"), "UTC")), ("arrived", at(&format!("{day}T{arrived}"), "UTC"))] { e.set(&id, k, v)? }
        }
        for (k, t) in [("boarding", "09:20"), ("departs", "10:00"), ("arrives", "12:00")] { e.set("flight:n", k, at(&format!("2030-01-01T{t}"), "UTC"))? }
        Ok(())
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-owed-{}", std::process::id()))).unwrap();
    let sum = |all: Vec<crate::owed::Owed>| all.first().map(|o| match o.sum { crate::owed::Sum::Of(a, c) => (a, c), _ => panic!() });
    let owed = |id: &str| sum(d.owed(d.get(&format!("flight:{id}")).unwrap()));
    assert_eq!(["a", "b", "c", "d", "e", "f"].map(owed), [Some((250., "EUR")), None, Some((300., "EUR")), Some((520., "GBP")), Some((600., "EUR")), None]);
    let (a, f) = (d.get("flight:a").unwrap(), d.get("flight:f").unwrap());
    assert_eq!(d.moved(a, f), Some(("Airport change: {} → {}", "LHR".into(), "MXP".into())));
    assert_eq!(d.moved(d.get("flight:b").unwrap(), f), None);
    let next = |t: &str| d.next(d.get("flight:n").unwrap(), format!("2030-01-01T{t}:00Z").parse().unwrap());
    assert_eq!(["09:00", "09:30", "11:15", "13:00"].map(next), [Some(("Boarding in {}", 20)), Some(("Boarding now, leaves in {}", 30)), Some(("In the air, lands in {}", 45)), None]);
}
#[test]
fn an_airport_knows_the_flights_one_had_there() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for c in ["LIN", "OSL"] { e.set(&format!("place:{c}"), "code", c)? }
        for (n, day, from, to, late, who) in [(1, 1, "LIN", "OSL", 5, "me"), (2, 2, "OSL", "LIN", 90, "me"), (3, 3, "LIN", "OSL", 40, "me"), (4, 4, "LIN", "OSL", 12, "me"), (5, 5, "LIN", "OSL", 50, "x")] {
            let id = format!("flight:{n}"); let at = |h: u32, m: u32| json!({ "local": format!("2024-03-{day:02}T{h:02}:{m:02}"), "zone": "UTC" });
            for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(10, 0)), ("departed", at(10 + late / 60, late % 60)), ("arrives", at(13, 0))] { e.set(&id, k, v)? }
            e.set(&id, &format!("people/person:{who}"), true)?;
        }
        e.set("trip:1", "name", "North")?; e.set("trip:1", "people/person:me", true)
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-airport-{}", std::process::id()))).unwrap();
    assert_eq!(d.at_airport("place:LIN").iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["flight:1", "flight:2", "flight:3", "flight:4"]);
    assert_eq!([d.usually_late("place:LIN", true), d.usually_late("place:OSL", true), d.usually_late("place:LIN", false)], [Some(12), None, None]);
    assert_eq!(d.end(d.get("flight:1").unwrap(), true).airport.as_deref(), Some("place:LIN"));
    // One nobody flew to has a page as well, and a star taken away is gone.
    assert_eq!((d.airport("place:MXP").unwrap().code, d.airport_town("place:MXP").contains("Malpensa"), d.airport("place:hotel").is_none()), ("MXP", true, true));
    s.edit(|e| { for (p, on) in [("place:OSL", true), ("place:MXP", true), ("place:LIN", false), ("place:hotel", true)] { e.set(FAVOURITES, p, on)? } Ok(()) }).unwrap();
    let mut stars = Data::from(&s, std::env::temp_dir()).unwrap().favourites(); stars.sort();
    assert_eq!(stars, ["place:MXP", "place:OSL"]);
}
#[test]
fn a_missed_connection_counts_to_the_end_of_the_booking() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (c, x, y) in [("MXP", 8.73, 45.63), ("LHR", -0.45, 51.47), ("JFK", -73.78, 40.64), ("CDG", 2.55, 49.01)] { e.set(&format!("place:{c}"), "code", c)?; e.set(&format!("place:{c}"), "at", json!([x, y]))? }
        // By trip: a, both flown, the second late. b, missed, and there by another flight five hours late. c, missed, and nothing said of how one went on. d, as b, on two bookings. e, as b, with someone else on the other flight.
        for (trip, code, late, to_paris, new) in [("a", "1", "14:00", "22:30", None), ("b", "1", "16:30", "18:30", Some("me")), ("c", "1", "16:30", "18:30", None), ("d", "2", "16:30", "18:30", Some("me")), ("e", "1", "16:30", "18:30", Some("x"))] {
            let mut fly = |n: &str, booking: &str, from: &str, to: &str, leaves: &str, lands: &str, landed: &str, who: &str| {
                let id = format!("flight:{trip}{n}");
                for (k, v) in [("trip", json!(format!("trip:{trip}"))), ("booking", json!(format!("booking:{booking}"))), ("airline", json!("company:AF")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}")))] { e.set(&id, k, v)? }
                for (k, t) in [("departs", leaves), ("arrives", lands), ("arrived", landed)] { if !t.is_empty() { e.set(&id, k, json!({ "local": format!("2024-03-01T{t}"), "zone": "UTC" }))? } }
                e.set(&id, &format!("people/person:{who}"), true)
            };
            fly("1", "1", "MXP", "CDG", "12:00", "13:30", late, "me")?;
            fly("2", code, "CDG", "JFK", "15:00", "18:30", if new.is_none() && trip == "a" { to_paris } else { "" }, "me")?;
            if let Some(who) = new { fly("3", "1", "CDG", "JFK", "20:00", "23:30", "23:30", who)? }
            e.set(&format!("trip:{trip}"), "name", trip)?;
        }
        Ok(())
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-missed-{}", std::process::id()))).unwrap();
    let of = |t: &str| { let legs = d.way(&format!("flight:{t}1")); assert_eq!(legs.len(), 2, "{t}"); (d.missed(&legs).is_some(), d.owed_on_the_way(&legs).first().map(|o| o.sum)) };
    let most = Some(crate::owed::Sum::Of(600., "EUR"));
    assert_eq!(["a", "b", "c", "d", "e"].map(of), [(false, most), (true, most), (true, None), (true, None), (true, None)]);
}
#[test]
fn another_airport_of_the_same_city_is_a_change_too() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (c, x, y) in [("MXP", 8.73, 45.63), ("LIN", 9.28, 45.45), ("BRI", 16.76, 41.14), ("OSL", 11.1, 60.2)] { e.set(&format!("place:{c}"), "code", c)?; e.set(&format!("place:{c}"), "at", json!([x, y]))? }
        for (id, from, to, a, b) in [("1", "OSL", "MXP", "08:00", "11:00"), ("2", "LIN", "BRI", "15:00", "16:30")] {
            let id = format!("flight:{id}");
            for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", json!({ "local": format!("2030-03-01T{a}"), "zone": "Europe/Rome" })), ("arrives", json!({ "local": format!("2030-03-01T{b}"), "zone": "Europe/Rome" }))] { e.set(&id, k, v)? }
        }
        e.set("trip:1", "name", "South")
    }).unwrap();
    let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-moved-{}", std::process::id()))).unwrap();
    assert_eq!(d.trips[0].ways, vec![vec!["flight:1".to_string(), "flight:2".into()]]);
    assert_eq!(d.moved(d.get("flight:1").unwrap(), d.get("flight:2").unwrap()).unwrap().1, "MXP");
}
#[test]
fn a_type_is_known_by_code_or_by_name() {
    assert_eq!(["Airbus A320neo (A20N)", "Boeing 737-800", "Boeing 717 (B717)", "Airbus A330 (A330)", "Something else"].map(type_of), [Some("A20N"), Some("B738"), Some("B712"), Some("A332"), None]);
}
/// The same for real data: `TRIPVIEW_DATA=folder cargo test --lib -- --ignored --nocapture`
#[test]
#[ignore = "needs a folder with data"]
fn every_flight_has_its_plane() {
    let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
    let d = Data::from(&Store::open(&folder.join("tripview.db")).unwrap(), folder).unwrap();
    let (mut count, mut missing) = (BTreeMap::<String, usize>::new(), BTreeSet::new());
    for r in d.records.values().filter(|r| r.kind() == "flight") {
        let near = d.plane(r).map(|p| p.picture.map(|p| p.near));
        *count.entry(match near { None => "nothing known of it".into(), Some(None) => "no picture".into(), Some(Some(n)) => format!("{n:?}") }).or_default() += 1;
        if near == Some(None) { missing.insert(format!("{} {} {}", d.airline(r).map_or("?", |f| f.brand.code), r.text("aircraft").unwrap_or("?"), r.text("registration").unwrap_or(""))); }
    }
    println!("{count:#?}");
    assert!(missing.is_empty(), "{missing:#?}");
}
#[test]
#[ignore = "needs a folder with data"]
fn nothing_in_this_data_stays_hidden() {
    let f = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
    let d = Data::from(&Store::open(&f.join("tripview.db")).unwrap(), f).unwrap();
    let u = unseen(&d); for x in u.iter().take(80) { println!("{x}") }
    println!("{} of {} are hidden", u.len(), d.records.values().map(|r| r.fields().count()).sum::<usize>());
    assert!(u.is_empty());
}
#[test]
fn every_field_is_shown_even_one_from_a_newer_version() {
    let d = sample();
    let s = d.sections(d.get("flight:1").unwrap());
    let find = |n: &str| s.iter().flat_map(|s| &s.lines).find(|l| l.name == n).unwrap().value.as_str();
    assert_eq!((find("Flight"), find("Ann Reed"), find("later")), ("XX 1", "seat 1A", "new"));
    assert_eq!(d.subtitle(d.get("stay:1").unwrap()).split(" · ").next(), Some("7 nights"));
}
#[test]
fn it_reminds_once_each_and_never_late() {
    let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        e.set("trip:n", "owner", ME)?; e.set("trip:n", &format!("people/{ME}"), true)?; e.set("company:AZ", "code", "AZ")?;
        for (f, no) in [("flight:n", "AZ 1"), ("flight:c", "AZ 2")] { e.set(f, "trip", "trip:n")?; e.set(f, "number", no)?; e.set(f, "airline", "company:AZ")?; e.set(f, "departs", at("2030-01-05T10:00", "UTC"))?; e.set(f, "arrives", at("2030-01-05T12:00", "UTC"))?; }
        e.set("flight:n", "boarding", at("2030-01-05T09:20", "UTC"))?; e.set("flight:c", "cancelled", true)?;
        e.set("bus:n", "trip", "trip:n")?; e.set("bus:n", "departs", at("2030-01-06T10:00", "UTC"))?; e.set("bus:n", "arrives", at("2030-01-06T12:00", "UTC"))?;
        e.set("trip:f", "owner", "person:x")?; e.set("trip:f", "people/person:x", true)?; e.set("bus:f", "trip", "trip:f")?; e.set("bus:f", "departs", at("2030-01-06T10:00", "UTC"))?;
        Ok(())
    }).unwrap();
    s.edit(|e| { e.set("flight:n", "from_gate", "B12")?; e.set("flight:n", &format!("people/{ME}/seat"), "12A") }).unwrap();
    let time = |t: &str| format!("2030-01-{t}:00Z").parse::<jiff::Timestamp>().unwrap();
    let all = |s: &Store, t: &str| Data::from(s, std::env::temp_dir().join(format!("tripview-remind-{}", std::process::id()))).unwrap().reminders(time(t));
    let due = |s: &Store, t: &str| all(s, t).into_iter().filter(|r| r.at <= time(t)).map(|r| r.key).collect::<Vec<_>>();
    // All there is to come, each at its hour, for a phone that keeps its own clock.
    assert_eq!(all(&s, "01T00:00").into_iter().map(|r| (r.key, r.at, r.until)).collect::<Vec<_>>(), [("flight:n check-in".into(), time("04T10:00"), time("05T07:00")), ("flight:n boarding".into(), time("05T08:50"), time("05T09:20")), ("bus:n leaves".into(), time("06T09:00"), time("06T10:00"))]);
    assert_eq!(all(&s, "01T00:00").into_iter().map(|r| r.text).collect::<Vec<_>>(), ["Leaves on 5 Jan at 10:00. Checked in?", "Boarding at 09:20 · Gate B12 · Seat 12A", "Leaves at 10:00"]);
    let none: [&str; 0] = [];
    assert_eq!(due(&s, "04T09:59"), none);
    assert_eq!(due(&s, "04T10:00"), ["flight:n check-in"]);
    assert_eq!(due(&s, "05T06:59"), ["flight:n check-in"]);
    assert_eq!(due(&s, "05T07:00"), none);
    assert_eq!(due(&s, "05T08:55"), ["flight:n boarding"]);
    assert_eq!(due(&s, "05T10:01"), none);
    assert_eq!((due(&s, "06T08:59"), due(&s, "06T09:15"), due(&s, "06T10:00")), (vec![], vec!["bus:n leaves".to_string()], vec![]));
    // With the boarding pass there is nothing left to check in for. Without an hour for boarding, the one that it leaves is said, and a delay moves it.
    s.edit(|e| { e.set("file:b", "sort", "boarding")?; e.set("flight:n", "files/file:b", true)?; e.set("flight:n", "boarding", Value::Null)?; e.set("flight:n", "departs_expected", at("2030-01-05T11:00", "UTC")) }).unwrap();
    assert_eq!((due(&s, "04T10:00"), due(&s, "05T07:59"), due(&s, "05T08:00")), (vec![], vec![], vec!["flight:n leaves".to_string()]));
    // What left early is behind.
    s.edit(|e| e.set("flight:n", "departed", at("2030-01-05T09:55", "UTC"))).unwrap();
    assert_eq!(due(&s, "05T09:56"), none);
}
#[test]
fn only_flights_already_flown_count_and_only_for_who_was_on_them() {
    let d = sample();
    assert_eq!(d.count(ME, "2030-02-01".parse().unwrap()), Count::default());
    let c = d.count(ME, "2030-04-01".parse().unwrap());
    assert_eq!((c.trips, c.flights, c.airports), (1, 1, 2)); assert!((8300. ..8500.).contains(&c.km), "{}", c.km);
    assert_eq!(d.count("person:bob", "2030-04-01".parse().unwrap()).flights, 0);
}

/// A seat that is not on the map proves it wrong for that airline and type, until it is corrected. What is special about a seat is counted only by a sure map.
#[test]
fn a_seat_that_is_not_there_rules_the_map_out() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (i, day, kind, seat) in [("1", "2024-05-01", "Boeing 737-800 (B738)", "16A"), ("2", "2024-06-01", "Boeing 737-800 (B738)", "7C"), ("3", "2024-07-01", "Boeing 737 MAX 200 (B38M)", "16A"), ("4", "2024-08-01", "Boeing 737 MAX 200 (B38M)", "34C")] {
            for (k, v) in [("trip", json!("trip:1")), ("airline", json!("company:FR")), ("number", json!("FR 1")), ("aircraft", json!(kind)), ("departs", json!({ "local": format!("{day}T10:00"), "zone": "Europe/Rome" })), (&format!("people/{ME}"), json!(true)), (&format!("people/{ME}/seat"), json!(seat))] { e.set(&format!("flight:{i}"), k, v)? }
        }
        e.set("trip:1", "name", "Example")?; e.set("trip:1", &format!("people/{ME}"), true)
    }).unwrap();
    let data = |s: &Store| Data::from(s, std::env::temp_dir().join(format!("tripview-seat-{}", std::process::id()))).unwrap();
    let at = |d: &Data, i: &str, now: &[String]| match d.cabins(d.get(&format!("flight:{i}")).unwrap(), now) { Ok(all) if all.is_empty() => "none".to_string(), Ok(all) => format!("map, similar {}", all[0].1), Err((seat, day)) => format!("{seat} {}", day.is_some()) };
    let d = data(&s);
    // 34C of the fourth flight says nothing about the 737-800, but it does about every MAX.
    assert_eq!((at(&d, "1", &[]), at(&d, "3", &[]), at(&d, "4", &["34C".into()])), ("map, similar false".into(), "34C true".into(), "34C false".into()));
    assert_eq!(at(&d, "1", &["40A".into()]), "40A false");
    let st = d.stats(ME, jiff::civil::date(2026, 1, 1), &Default::default());
    assert_eq!((st.mapped.len(), st.special.iter().map(|g| (g.name.as_str(), g.flights.len())).collect::<Vec<_>>().len()), (2, 3));
    // Window, middle or aisle goes by the same map, and is asked where that is not sure.
    let of = |d: &Data, i: &str| { let r = d.get(&format!("flight:{i}")).unwrap(); (d.seat_type(r, ME), d.seat_is(r, ME)) };
    assert_eq!((of(&d, "1"), of(&d, "2"), of(&d, "3")), ((Some("window".into()), Some(vec!["More legroom", "Exit row", "Over the wing"])), (Some("aisle".into()), Some(vec![])), (None, None)));
    assert_eq!(st.seats.iter().map(|g| g.flights.len()).sum::<usize>(), 2);
    // What the user says counts in both, with a map and without.
    s.edit(|e| { for (i, k, v) in [("1", "seat_type", "aisle"), ("1", "seat_special", "none"), ("3", "seat_type", "window"), ("3", "seat_special", "exit row")] { e.set(&format!("flight:{i}"), &format!("people/{ME}/{k}"), v)? } Ok(()) }).unwrap();
    let d = data(&s); let st = d.stats(ME, jiff::civil::date(2026, 1, 1), &Default::default());
    assert_eq!((of(&d, "1"), of(&d, "3"), st.mapped.len(), st.special.iter().map(|g| (g.name.as_str(), g.flights.len())).collect::<Vec<_>>()), ((Some("aisle".into()), Some(vec![])), (Some("window".into()), Some(vec!["Exit row"])), 3, vec![("Exit row", 1)]));
    s.edit(|e| e.set("flight:4", &format!("people/{ME}/seat"), "33C")).unwrap();
    assert_eq!(at(&data(&s), "3", &[]), "map, similar true");
}
/// `TRIPVIEW_DATA=$PWD/../data cargo test --lib which_flights_have_a_seat_map -- --ignored --nocapture`: by airline and type, how many have their own map, a similar one, one ruled out by a seat, or none.
#[test]
#[ignore]
fn which_flights_have_a_seat_map() {
    let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
    let d = Data::from(&Store::open(&folder.join("tripview.db")).unwrap(), folder).unwrap();
    let mut all: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for r in d.records.values().filter(|r| r.kind() == "flight") {
        let how = match d.cabins(r, &[]) { Err((s, _)) => format!("ruled out by {s}"), Ok(a) if a.is_empty() => "none".into(), Ok(a) => format!("{}{}", if a[0].1 { "similar" } else { "own" }, if a.len() > 1 { format!(", {} to choose from", a.len()) } else { String::new() }) };
        *all.entry((d.flew(r).map_or("?", |f| f.brand.code), format!("{} {how}", type_code(r).unwrap_or("?")))).or_default() += 1;
    }
    for ((a, k), n) in all { println!("{n:3} {a} {k}") }
}
#[test]
fn after_the_documents_nothing_is_twice_and_nothing_missing() {
    let mut s = Store::in_memory().unwrap();
    s.edit(|e| {
        for (r, k, v) in [("trip:1", "name", "Palermo"), ("trip:1", "destination", "place:PMO"), ("trip:1", "start", "2030-01-01"), ("trip:1", "note", "sun"), ("flight:1", "trip", "trip:1"), ("flight:1", "airline", "company:AZ"), ("flight:1", "number", "AZ1"), ("flight:1", "note", "n"), ("flight:1", "booking", "booking:1"), ("flight:1", "from", "place:LIN"), ("flight:1", "to", "place:PMO"),
            ("place:PMO", "name", "Falcone Borsellino"), ("place:PMO", "city", "Palermo"), ("place:PMO", "code", "PMO"), ("place:PMO", "type", "airport"), ("place:PMO", "country", "IT"), ("booking:1", "code", "ABC123"), ("booking:1", "reference", "777"), ("booking:1", "phone", "1"),
            ("company:AZ", "name", "ITA Airways"), ("company:AZ", "code", "AZ"), ("company:AZ", "phone", "+39 1"), ("company:AZ", "website", "https://a.example")] { e.set(r, k, v)? }
        e.set("booking:1", "price", json!({ "amount": 90, "currency": "EUR" }))?; e.set("booking:1", "people/person:me", true)
    }).unwrap();
    let left = |s: &Store, id: &str| { let d = Data::from(s, std::env::temp_dir()).unwrap(); let mut v: Vec<String> = d.rest(d.get(id).unwrap()).into_iter().flat_map(|s| s.lines).flat_map(|l| l.of).map(|(id, k)| format!("{} {k}", id.split(':').next().unwrap())).collect(); v.sort(); v };
    assert_eq!(left(&s, "flight:1"), ["booking phone", "booking price", "booking reference", "company phone", "company website", "flight note"]);
    assert_eq!(left(&s, "trip:1"), ["trip note"]);
    // Without a code of the airline the other one is above.
    s.edit(|e| e.set("booking:1", "code", Value::Null)).unwrap();
    assert!(!left(&s, "flight:1").contains(&"booking reference".to_string()));
}
