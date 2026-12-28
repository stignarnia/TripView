//! Airlines: their names, and which of them are one brand.
use jiff::civil::{Date, date};

/// `code`: as in flight numbers. Two letters, or three where that is what the data has.
pub struct Airline { pub code: &'static str, pub name: &'static str }
const fn a(code: &'static str, name: &'static str) -> Airline { Airline { code, name } }

static BRANDS: &[Airline] = &[
    a("FR", "Ryanair"), a("U2", "easyJet"), a("AZ", "ITA Airways"), a("AZA", "Alitalia"), a("SK", "SAS"), a("BA", "British Airways"), a("W6", "Wizz Air"),
    a("TP", "TAP Air Portugal"), a("AF", "Air France"), a("VY", "Vueling"), a("AY", "Finnair"), a("AB", "Air Berlin"), a("UX", "Air Europa"), a("VN", "Vietnam Airlines"),
    a("HY", "Uzbekistan Airways"), a("A3", "Aegean"), a("AV", "Avianca"), a("EW", "Eurowings"), a("EK", "Emirates"), a("IB", "Iberia"), a("HV", "Transavia"),
    a("B6", "JetBlue"), a("JA", "JetSMART"), a("DL", "Delta"), a("BT", "airBaltic"), a("P5", "Wingo"), a("WX", "CityJet"), a("LID", "Alidaunia"),
    a("AS", "Alaska Airlines"), a("NK", "Spirit"), a("LH", "Lufthansa"), a("BPA", "Blue Panorama"), a("FA", "FlySafair"), a("KL", "KLM"), a("LX", "Swiss"),
    a("OS", "Austrian"), a("SN", "Brussels Airlines"), a("EN", "Air Dolomiti"), a("TK", "Turkish Airlines"), a("QR", "Qatar Airways"), a("EY", "Etihad"),
    a("EI", "Aer Lingus"), a("DY", "Norwegian"), a("V7", "Volotea"), a("PC", "Pegasus"), a("LO", "LOT"), a("OK", "Czech Airlines"), a("RO", "TAROM"),
    a("FB", "Bulgaria Air"), a("JU", "Air Serbia"), a("OU", "Croatia Airlines"), a("KM", "KM Malta Airlines"), a("FI", "Icelandair"), a("DE", "Condor"), a("X3", "TUI"),
    a("LS", "Jet2"), a("AT", "Royal Air Maroc"), a("TU", "Tunisair"), a("MS", "EgyptAir"), a("ET", "Ethiopian"), a("SA", "South African"), a("SV", "Saudia"),
    a("FZ", "flydubai"), a("G9", "Air Arabia"), a("AA", "American Airlines"), a("UA", "United"), a("WN", "Southwest"), a("F9", "Frontier"), a("AC", "Air Canada"),
    a("WS", "WestJet"), a("LA", "LATAM"), a("AR", "Aerolíneas Argentinas"), a("CM", "Copa"), a("AM", "Aeroméxico"), a("G3", "GOL"), a("AD", "Azul"), a("NH", "ANA"),
    a("JL", "Japan Airlines"), a("KE", "Korean Air"), a("SQ", "Singapore Airlines"), a("TG", "Thai Airways"), a("CX", "Cathay Pacific"), a("CA", "Air China"),
    a("MU", "China Eastern"), a("CZ", "China Southern"), a("AI", "Air India"), a("6E", "IndiGo"), a("AK", "AirAsia"), a("VJ", "VietJet"), a("QF", "Qantas"),
    a("NZ", "Air New Zealand"), a("MH", "Malaysia Airlines"), a("GA", "Garuda Indonesia"),
    a("V3", "Carpatair"), a("KF", "Air Belgium"), a("TF", "Braathens Regional Airlines"),
];

/// Flies as another: code, name, whose brand.
static PARTS: &[(&str, &str, &str)] = &[
    ("RK", "Ryanair UK", "FR"), ("MW", "Malta Air", "FR"), ("AL", "Malta Air", "FR"), ("RR", "Buzz", "FR"), ("OE", "Lauda Europe", "FR"),
    ("EC", "easyJet Europe", "U2"), ("DS", "easyJet Switzerland", "U2"), ("EJU", "easyJet Europe", "U2"), ("EZY", "easyJet", "U2"), ("EZS", "easyJet Switzerland", "U2"),
    ("SL", "SAS Connect", "SK"), ("SZS", "SAS Connect", "SK"), ("SVS", "SAS Link", "SK"), ("N7", "Norra", "AY"), ("CT", "Alitalia CityLiner", "AZA"),
    ("W4", "Wizz Air Malta", "W6"), ("W9", "Wizz Air UK", "W6"), ("5W", "Wizz Air Abu Dhabi", "W6"),
    ("NI", "Portugália", "TP"), ("CJ", "BA CityFlyer", "BA"), ("CL", "Lufthansa CityLine", "LH"), ("VL", "Lufthansa City Airlines", "LH"),
    ("WA", "KLM Cityhopper", "KL"), ("A5", "HOP!", "AF"), ("I2", "Iberia Express", "IB"), ("YW", "Air Nostrum", "IB"),
    ("TO", "Transavia France", "HV"), ("D8", "Norwegian Air Sweden", "DY"), ("E6", "Eurowings Europe", "EW"), ("4U", "Germanwings", "EW"),
    ("BV", "Blue Panorama", "BPA"), ("BY", "TUI Airways", "X3"), ("TB", "TUI fly Belgium", "X3"), ("OR", "TUI fly Netherlands", "X3"),
    ("FD", "Thai AirAsia", "AK"), ("QZ", "Indonesia AirAsia", "AK"), ("VOE", "Volotea", "V7"), ("ITY", "ITA Airways", "AZ"),
];

/// Whose home is where the European rules on passengers' rights hold (EU, Iceland, Norway, Switzerland), by brand, and who is British.
const EUROPEAN: &[&str] = &["FR", "AZ", "AZA", "SK", "W6", "TP", "AF", "VY", "AY", "AB", "UX", "A3", "EW", "IB", "HV", "BT", "WX", "LID", "LH", "BPA", "KL", "LX", "OS", "SN", "EN", "EI", "DY", "V7", "LO", "OK", "RO", "FB", "OU", "KM", "FI", "DE", "V3", "KF", "TF"];
const BRITISH: &[&str] = &["BA", "LS"];
/// easyJet and TUI are both: only their parts say which.
pub fn home(f: Found) -> Option<&'static str> {
    match f.code { "EZY" | "RK" | "W9" | "CJ" | "BY" => Some("GB"), "EC" | "DS" | "TB" | "OR" => Some("EU"), "5W" => None, _ if EUROPEAN.contains(&f.brand.code) => Some("EU"), _ if BRITISH.contains(&f.brand.code) => Some("GB"), _ => None }
}

/// Which part of a brand a plane belongs to, by the country it is registered in: each part is an airline of its own, with planes of its own.
/// Brand, how the tail number begins, code, and since when.
const REGISTERED: &[(&str, &str, &str, Date)] = &[
    ("FR", "EI-", "FR", date(1985, 1, 1)), ("FR", "9H-", "MW", date(2019, 6, 1)), ("FR", "SP-", "RR", date(2020, 1, 1)), ("FR", "G-", "RK", date(2019, 1, 1)),
    ("U2", "OE-", "EC", date(2017, 7, 1)), ("U2", "G-", "EZY", date(1995, 1, 1)), ("U2", "HB-", "DS", date(1999, 1, 1)),
    ("W6", "9H-", "W4", date(2022, 10, 1)), ("W6", "G-", "W9", date(2018, 5, 1)), ("W6", "HA-", "W6", date(2004, 1, 1)),
];
/// `kind`: the code of the type. The A320s that fly for Ryanair are those of Lauda, wherever they are registered.
pub fn by_tail(brand: &str, tail: &str, kind: Option<&str>, on: Date) -> Option<Found> {
    let code = if brand == "FR" && kind == Some("A320") { "OE" } else { REGISTERED.iter().find(|r| r.0 == brand && tail.starts_with(r.1) && r.3 <= on)?.2 };
    airline(code, Some(on))
}
/// Who flies, by the first three letters of what the pilots say on the radio. Only those that tell: Ryanair, SAS, TAP and Finnair lend theirs to whoever flies for them.
const CALLSIGNS: &[(&str, &str)] = &[
    ("MAY", "MW"), ("RYS", "RR"), ("RUK", "RK"), ("LDA", "OE"), ("EJU", "EC"), ("EZS", "DS"), ("WMT", "W4"), ("WUK", "W9"), ("CLH", "CL"), ("CFE", "CJ"), ("PGA", "NI"), ("IBS", "I2"), ("ANE", "YW"), ("ITY", "AZ"),
    ("AFR", "AF"), ("KLM", "KL"), ("DLH", "LH"), ("BAW", "BA"), ("IBE", "IB"), ("SWR", "LX"), ("AUA", "OS"), ("DAL", "DL"), ("AAL", "AA"), ("UAL", "UA"), ("AEA", "UX"), ("VLG", "VY"), ("THY", "TK"), ("QTR", "QR"), ("UAE", "EK"), ("BTI", "BT"), ("AEE", "A3"), ("HVN", "VN"),
];
pub fn by_callsign(said: &str) -> Option<&'static str> { CALLSIGNS.iter().find(|c| said.len() > 3 && said.starts_with(c.0)).map(|c| c.1) }
/// Callsigns that tell who sold the flight, but not who flew it.
const LENT: &[(&str, &str)] = &[("RYR", "FR"), ("EZY", "U2"), ("SAS", "SK"), ("TAP", "TP"), ("FIN", "AY"), ("WZZ", "W6"), ("SHT", "BA"), ("EWG", "EW"), ("TRA", "HV")];
/// Under whose number a flight with this callsign is sold.
pub fn sold_as(said: &str) -> Option<&'static str> { CALLSIGNS.iter().chain(LENT).find(|c| said.len() > 3 && said.starts_with(c.0)).and_then(|c| airline(c.1, None)).map(|a| a.brand.code) }
/// The airline of that name, as it is written in full: the longest that the text begins with, and its code.
pub fn named(text: &str) -> Option<&'static str> {
    let text = text.trim_start().to_lowercase();
    let whole = |n: &str| text.strip_prefix(&n.to_lowercase()).is_some_and(|r| !r.starts_with(char::is_alphanumeric));
    PARTS.iter().map(|p| (p.1, p.0)).chain(BRANDS.iter().map(|b| (b.name, b.code))).filter(|n| whole(n.0)).max_by_key(|n| n.0.len()).and_then(|n| airline(n.1, None)).map(|f| f.code).or_else(|| (whole("ITA")).then_some("AZ"))
}

/// Online check-in, as the airlines' own pages say (December 2026): hours before leaving that it opens, without a seat paid for, and minutes before that it closes.
/// None is not known for sure. To and from the United States it is never open before 24 hours.
const CHECK_IN: &[(&str, Option<i64>, Option<i64>)] = &[("FR", None, Some(120)), ("U2", Some(720), Some(120)), ("AZ", Some(48), Some(60)), ("SK", Some(30), Some(60)), ("W6", Some(24), Some(180)), ("TP", Some(36), None), ("BA", Some(24), None)];
pub fn check_in(brand: &str) -> Option<(Option<i64>, Option<i64>)> { CHECK_IN.iter().find(|c| c.0 == brand).map(|c| (c.1, c.2)) }

/// Where one checks in online, or is told how: pages of the airlines' own sites (December 2026).
const CHECK_IN_PAGES: &[(&str, &str)] = &[
    ("FR", "https://www.ryanair.com/gb/en/check-in"), ("U2", "https://www.easyjet.com/en/help/booking-and-check-in/check-in"),
    ("AZ", "https://www.ita-airways.com/us/en/manage-my-bookings/manage/check-in"), ("SK", "https://www.flysas.com/us-en/checkin"),
    ("W6", "https://www.wizzair.com/en-gb/help-centre/check-in-and-boarding/check-in"), ("TP", "https://www.flytap.com/en-nl/check-in/online-check-in"),
    ("BA", "https://www.britishairways.com/travel/olcilandingpageauthreq/public/en_gb"), ("VY", "https://help.vueling.com/hc/en-gb/articles/19798828851473-Online-Check-in"),
];
pub fn check_in_page(brand: &str) -> Option<&'static str> { CHECK_IN_PAGES.iter().find(|c| c.0 == brand).map(|c| c.1) }

/// Minutes before leaving at which one must be at the gate, and must have handed in the bags, with the page that says so (27 December 2026).
/// Where it depends on the airport, the earliest of them. easyJet, TAP and the bags of Ryanair were read there; the gates of Ryanair, Wizz Air and Vueling as a search engine quotes their help pages, which refuse programs.
/// SAS, ITA Airways and British Airways contradict themselves, or it depends too much on the airport: they are left out.
pub struct Before { pub gate: i64, pub bags: Option<i64>, pub page: &'static str }
static BEFORE: &[(&str, Before)] = &[
    ("FR", Before { gate: 30, bags: Some(60), page: "https://help.ryanair.com/hc/en-gb/sections/12502774638865-Estimated-Times-at-the-Airport" }),
    ("U2", Before { gate: 30, bags: Some(60), page: "https://www.easyjet.com/en/help/booking-and-check-in/check-in" }),
    ("TP", Before { gate: 30, bags: Some(60), page: "https://www.flytap.com/en-us/check-in/check-in-times" }),
    ("W6", Before { gate: 30, bags: None, page: "https://www.wizzair.com/en-gb/help-centre/check-in-and-boarding/boarding/boarding-process" }),
    ("VY", Before { gate: 20, bags: None, page: "https://help.vueling.com/hc/en-gb/articles/19798808253201-Airport-Check-in-Open-and-Closing-Times" }),
];
pub fn before(brand: &str) -> Option<&'static Before> { BEFORE.iter().find(|c| c.0 == brand).map(|c| &c.1) }

/// A bag: its greatest sides in centimetres, handles and wheels with it, and its weight in kilos, where the airline says one.
pub struct Bag { pub sides: [u8; 3], pub kilos: Option<u8> }
/// What may be taken on board: under the seat with every ticket, and above it. `always`: that one too with every ticket in the cheapest class, else it depends on the ticket. `page`: where the airline says so.
pub struct Cabin { pub under: Bag, pub above: Bag, pub always: bool, pub page: &'static str }
const fn bag(a: u8, b: u8, c: u8, kilos: Option<u8>) -> Bag { Bag { sides: [a, b, c], kilos } }
/// As the airlines' own pages say (27 December 2026). An airline that is not here, or a weight that is missing, was not clear there.
static CABIN: &[(&str, Cabin)] = &[
    ("FR", Cabin { under: bag(40, 30, 20, None), above: bag(55, 40, 20, Some(10)), always: false, page: "https://help.ryanair.com/hc/en-gb/articles/12888036565521-Ryanair-s-Bag-Policy" }),
    ("U2", Cabin { under: bag(45, 36, 20, Some(15)), above: bag(56, 45, 25, None), always: false, page: "https://www.easyjet.com/en/help/baggage/cabin-bags" }),
    ("W6", Cabin { under: bag(40, 30, 20, Some(10)), above: bag(55, 40, 23, Some(10)), always: false, page: "https://www.wizzair.com/en-gb/help-centre/booking-information-and-services/baggage/baggage-allowance/cabin-baggage" }),
    ("VY", Cabin { under: bag(40, 30, 20, None), above: bag(55, 40, 20, Some(10)), always: false, page: "https://www.vueling.com/en/prepare-your-trip/luggage/cabin-luggage/" }),
    ("SK", Cabin { under: bag(40, 30, 15, None), above: bag(55, 40, 23, Some(8)), always: false, page: "https://www.flysas.com/en/travel-info/baggage/carry-on" }),
    ("AZ", Cabin { under: bag(40, 30, 15, None), above: bag(55, 40, 23, Some(8)), always: true, page: "https://www.ita-airways.com/us/en/book-and-prepare/travel-information/baggage/carry-on-baggage" }),
    ("TP", Cabin { under: bag(40, 30, 15, Some(2)), above: bag(55, 40, 25, Some(10)), always: true, page: "https://www.flytap.com/en-us/information/baggage/hand-baggage" }),
    ("BA", Cabin { under: bag(40, 30, 15, None), above: bag(56, 45, 25, None), always: true, page: "https://www.britishairways.com/content/information/baggage-essentials" }),
];
pub fn cabin(brand: &str) -> Option<&'static Cabin> { CABIN.iter().find(|c| c.0 == brand).map(|c| &c.1) }
impl std::fmt::Display for Bag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { let [a, b, c] = self.sides; write!(f, "{a} × {b} × {c} cm")?; self.kilos.map_or(Ok(()), |k| write!(f, " · {k} kg")) }
}

/// Which alliance a brand belonged to, from when, until when.
static ALLIED: &[(&str, &[(&str, Date, Option<Date>)])] = &[
    ("SkyTeam", &[("AR", date(2012, 8, 29), None), ("AM", date(2000, 6, 22), None), ("UX", date(2007, 9, 4), None), ("AF", date(2000, 6, 22), None), ("MU", date(2011, 6, 21), None), ("DL", date(2000, 6, 22), None),
        ("GA", date(2014, 3, 5), None), ("KL", date(2004, 9, 13), None), ("KE", date(2000, 6, 22), None), ("SV", date(2012, 5, 29), None), ("SK", date(2024, 9, 1), None), ("RO", date(2010, 6, 25), None), ("VN", date(2010, 6, 10), None),
        ("AZA", date(2001, 7, 27), Some(date(2021, 10, 14))), ("CZ", date(2007, 11, 15), Some(date(2018, 12, 31))), ("OK", date(2001, 3, 25), Some(date(2024, 10, 26))), ("AZ", date(2021, 10, 29), Some(date(2025, 4, 30)))]),
    ("Star Alliance", &[("A3", date(2010, 6, 30), None), ("AC", date(1997, 5, 14), None), ("CA", date(2007, 12, 12), None), ("AI", date(2014, 7, 11), None), ("NZ", date(1999, 5, 3), None), ("NH", date(1999, 10, 15), None), ("OS", date(2000, 3, 26), None),
        ("AV", date(2012, 6, 21), None), ("SN", date(2009, 12, 9), None), ("CM", date(2012, 6, 21), None), ("OU", date(2004, 11, 18), None), ("MS", date(2008, 7, 11), None), ("ET", date(2011, 12, 13), None), ("AZ", date(2026, 4, 1), None),
        ("LO", date(2003, 10, 26), None), ("LH", date(1997, 5, 14), None), ("SQ", date(2000, 4, 1), None), ("SA", date(2006, 4, 10), None), ("LX", date(2006, 4, 1), None), ("TP", date(2005, 3, 14), None), ("TG", date(1997, 5, 14), None),
        ("TK", date(2008, 4, 1), None), ("UA", date(1997, 5, 14), None), ("SK", date(1997, 5, 14), Some(date(2024, 8, 31)))]),
    ("oneworld", &[("AA", date(1999, 2, 1), None), ("BA", date(1999, 2, 1), None), ("CX", date(1999, 2, 1), None), ("QF", date(1999, 2, 1), None), ("AY", date(1999, 9, 1), None), ("IB", date(1999, 9, 1), None), ("JL", date(2007, 4, 1), None),
        ("MH", date(2013, 2, 1), None), ("QR", date(2013, 10, 30), None), ("AT", date(2020, 4, 1), None), ("AS", date(2021, 3, 31), None),
        ("EI", date(2000, 6, 1), Some(date(2007, 3, 31))), ("AB", date(2012, 3, 20), Some(date(2017, 10, 28))), ("LA", date(2000, 6, 1), Some(date(2020, 5, 1)))]),
];
/// The alliance a brand was in on that day.
pub fn alliance(brand: &str, on: Date) -> Option<&'static str> { ALLIED.iter().find(|a| a.1.iter().any(|m| m.0 == brand && m.1 <= on && m.2.is_none_or(|z| on <= z))).map(|a| a.0) }

pub fn brands() -> impl Iterator<Item = &'static str> { BRANDS.iter().map(|b| b.code) }
pub fn parts() -> impl Iterator<Item = &'static str> { PARTS.iter().map(|b| b.0) }

#[derive(Clone, Copy)]
/// `code`: one for each airline, even if it flies under several.
pub struct Found { pub code: &'static str, pub name: &'static str, pub brand: &'static Airline }

/// The airline of a code on a day. AZ was Alitalia until it closed, and is ITA Airways since.
pub fn airline(code: &str, on: Option<Date>) -> Option<Found> {
    let code = if code == "AZ" && on.is_some_and(|d| d < date(2021, 10, 15)) { "AZA" } else { code };
    if let Some(p) = PARTS.iter().find(|p| p.0 == code) { return Some(Found { code: PARTS.iter().find(|q| q.1 == p.1)?.0, name: p.1, brand: BRANDS.iter().find(|b| b.code == p.2)? }) }
    BRANDS.iter().find(|b| b.code == code).map(|brand| Found { code: brand.code, name: brand.name, brand })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_bags_are_those_of_airlines_we_know() {
        for (code, c) in CABIN {
            assert!(BRANDS.iter().any(|b| b.code == *code) && c.page.starts_with("https://"), "{code}");
            // The longest side first, and the one above is never the smaller one.
            assert!([&c.under, &c.above].iter().all(|b| b.sides.is_sorted_by(|a, b| a >= b)) && c.under.sides.iter().zip(c.above.sides).all(|(a, b)| *a <= b), "{code}");
        }
        assert_eq!(cabin("W6").unwrap().under.to_string(), "40 × 30 × 20 cm · 10 kg");
        assert!(cabin("XX").is_none());
    }
    #[test]
    fn bags_are_handed_in_before_the_gate() { for (code, b) in BEFORE { assert!(BRANDS.iter().any(|x| x.code == *code) && b.page.starts_with("https://") && b.bags.is_none_or(|m| m > b.gate), "{code}") } }
    #[test]
    fn every_code_is_one_airline_and_every_part_has_its_brand() {
        let mut seen = std::collections::BTreeSet::new();
        for c in BRANDS.iter().map(|b| b.code).chain(PARTS.iter().map(|p| p.0)) { assert!(seen.insert(c), "{c} twice"); assert!(airline(c, None).is_some(), "{c}") }
    }
    #[test]
    fn who_flew_is_told_by_the_tail_number_and_the_callsign() {
        let by = |b, t, k, y| by_tail(b, t, k, date(y, 5, 1)).map(|f| f.name);
        assert_eq!([by("FR", "9H-ABC", Some("B738"), 2024), by("FR", "SP-ABC", None, 2024), by("FR", "EI-ABC", None, 2024), by("FR", "9H-ABC", Some("A320"), 2024), by("FR", "9H-ABC", None, 2018)], [Some("Malta Air"), Some("Buzz"), Some("Ryanair"), Some("Lauda Europe"), None]);
        assert_eq!([by("U2", "OE-ABC", None, 2024), by("U2", "EI-ABC", None, 2024), by("SK", "EI-ABC", None, 2024)], [Some("easyJet Europe"), None, None]);
        for c in REGISTERED.iter().map(|r| r.2).chain(CALLSIGNS.iter().map(|c| c.1)) { assert!(airline(c, None).is_some(), "{c}") }
        assert_eq!([by_callsign("AFR12AB"), by_callsign("RYR12AB")], [Some("AF"), None]);
        assert_eq!([named("Malta Air. Thank you"), named("ITA | AZ1"), named("SAS Link"), named("Sassy")], [Some("MW"), Some("AZ"), Some("SVS"), None]);
        assert_eq!(["EC", "EZY", "MW", "KF"].map(|c| home(airline(c, None).unwrap())), [Some("EU"), Some("GB"), Some("EU"), Some("EU")]);
    }
    #[test]
    fn alliances_change_over_time() {
        for (c, y, a) in [("SK", 2023, Some("Star Alliance")), ("SK", 2025, Some("SkyTeam")), ("AZ", 2023, Some("SkyTeam")), ("AZ", 2025, None), ("AZ", 2027, Some("Star Alliance")), ("AB", 2015, Some("oneworld")), ("FR", 2020, None)] { assert_eq!(alliance(c, date(y, 11, 1)), a, "{c} {y}") }
        for a in ALLIED { for m in a.1 { assert!(BRANDS.iter().any(|b| b.code == m.0), "{}", m.0) } }
    }
    #[test]
    fn one_brand_and_one_code_over_time() {
        for c in ["U2", "EC", "DS"] { assert_eq!(airline(c, None).unwrap().brand.name, "easyJet") }
        assert_eq!(airline("AZ", Some(date(2018, 1, 1))).unwrap().name, "Alitalia");
        assert_eq!(airline("AZ", Some(date(2022, 1, 1))).unwrap().name, "ITA Airways");
        assert!(airline("??", None).is_none());
    }
}
