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
];

/// Flies as another: code, name, whose brand.
static PARTS: &[(&str, &str, &str)] = &[
    ("RK", "Ryanair UK", "FR"), ("MW", "Malta Air", "FR"), ("AL", "Malta Air", "FR"), ("RR", "Buzz", "FR"), ("OE", "Lauda Europe", "FR"),
    ("EC", "easyJet Europe", "U2"), ("DS", "easyJet Switzerland", "U2"), ("EJU", "easyJet Europe", "U2"), ("EZY", "easyJet", "U2"), ("EZS", "easyJet Switzerland", "U2"),
    ("SVS", "SAS Connect", "SK"), ("SL", "SAS Connect", "SK"),
    ("W4", "Wizz Air Malta", "W6"), ("W9", "Wizz Air UK", "W6"), ("5W", "Wizz Air Abu Dhabi", "W6"),
    ("NI", "Portugália", "TP"), ("CJ", "BA CityFlyer", "BA"), ("CL", "Lufthansa CityLine", "LH"), ("VL", "Lufthansa City Airlines", "LH"),
    ("WA", "KLM Cityhopper", "KL"), ("A5", "HOP!", "AF"), ("I2", "Iberia Express", "IB"), ("YW", "Air Nostrum", "IB"),
    ("TO", "Transavia France", "HV"), ("D8", "Norwegian Air Sweden", "DY"), ("E6", "Eurowings Europe", "EW"), ("4U", "Germanwings", "EW"),
    ("BV", "Blue Panorama", "BPA"), ("BY", "TUI Airways", "X3"), ("TB", "TUI fly Belgium", "X3"), ("OR", "TUI fly Netherlands", "X3"),
    ("FD", "Thai AirAsia", "AK"), ("QZ", "Indonesia AirAsia", "AK"), ("VOE", "Volotea", "V7"), ("ITY", "ITA Airways", "AZ"),
];

/// Whose home is where the European rules on passengers' rights hold (EU, Iceland, Norway, Switzerland), by brand, and who is British.
const EUROPEAN: &[&str] = &["FR", "AZ", "AZA", "SK", "W6", "TP", "AF", "VY", "AY", "AB", "UX", "A3", "EW", "IB", "HV", "BT", "WX", "LID", "LH", "BPA", "KL", "LX", "OS", "SN", "EN", "EI", "DY", "V7", "LO", "OK", "RO", "FB", "OU", "KM", "FI", "DE"];
const BRITISH: &[&str] = &["BA", "LS"];
/// easyJet and TUI are both: which one depends on the code it flew under, so neither is said here.
pub fn home(brand: &str) -> Option<&'static str> { if EUROPEAN.contains(&brand) { Some("EU") } else if BRITISH.contains(&brand) { Some("GB") } else { None } }

#[derive(Clone, Copy)]
pub struct Found { pub name: &'static str, pub brand: &'static Airline }

/// The airline of a code on a day. AZ was Alitalia until it closed, and is ITA Airways since.
pub fn airline(code: &str, on: Option<Date>) -> Option<Found> {
    let code = if code == "AZ" && on.is_some_and(|d| d < date(2021, 10, 15)) { "AZA" } else { code };
    if let Some(p) = PARTS.iter().find(|p| p.0 == code) { return Some(Found { name: p.1, brand: BRANDS.iter().find(|b| b.code == p.2)? }) }
    BRANDS.iter().find(|b| b.code == code).map(|brand| Found { name: brand.name, brand })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_code_is_one_airline_and_every_part_has_its_brand() {
        let mut seen = std::collections::BTreeSet::new();
        for c in BRANDS.iter().map(|b| b.code).chain(PARTS.iter().map(|p| p.0)) { assert!(seen.insert(c), "{c} twice"); assert!(airline(c, None).is_some(), "{c}") }
    }
    #[test]
    fn one_brand_and_one_code_over_time() {
        for c in ["U2", "EC", "DS"] { assert_eq!(airline(c, None).unwrap().brand.name, "easyJet") }
        assert_eq!(airline("AZ", Some(date(2018, 1, 1))).unwrap().name, "Alitalia");
        assert_eq!(airline("AZ", Some(date(2022, 1, 1))).unwrap().name, "ITA Airways");
        assert!(airline("??", None).is_none());
    }
}
