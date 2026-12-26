//! Every airport with an IATA code. From OurAirports (public domain), with time zones
//! worked out from their position.
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, PartialEq)]
pub struct Airport {
    pub code: &'static str, pub name: &'static str, pub city: &'static str,
    /// Two letters, ISO 3166.
    pub country: &'static str,
    pub lon: f64, pub lat: f64, pub zone: &'static str,
}

static ALL: LazyLock<HashMap<&'static str, Airport>> = LazyLock::new(|| {
    include_str!("../data/airports.tsv").lines().filter_map(|l| {
        let mut c = l.split('\t'); let mut next = || c.next();
        Some(Airport { code: next()?, name: next()?, city: next()?, country: next()?, lon: next()?.parse().ok()?, lat: next()?.parse().ok()?, zone: next()? })
    }).map(|a| (a.code, a)).collect()
});

pub fn airport(code: &str) -> Option<&'static Airport> { ALL.get(code) }

/// Kilometres over the surface, from `[longitude, latitude]` to another.
pub fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let (p, q) = (a.map(f64::to_radians), b.map(f64::to_radians));
    let h = ((q[1] - p[1]) / 2.).sin().powi(2) + p[1].cos() * q[1].cos() * ((q[0] - p[0]) / 2.).sin().powi(2);
    2. * 6371.0088 * h.sqrt().min(1.).asin()
}

/// What tells an airport from the others of its city: "Linate". Only for cities that have, or had, more than one.
/// A new one is one more entry here.
const ONE_OF_MANY: &[(&str, &str)] = &[
    ("LIN", "Linate"), ("MXP", "Malpensa"), ("FCO", "Fiumicino"), ("CIA", "Ciampino"), ("CDG", "Charles de Gaulle"), ("ORY", "Orly"),
    ("BVA", "Beauvais"), ("LHR", "Heathrow"), ("LGW", "Gatwick"), ("STN", "Stansted"), ("LTN", "Luton"), ("LCY", "City"),
    ("SEN", "Southend"), ("ARN", "Arlanda"), ("BMA", "Bromma"), ("BER", "Brandenburg"), ("SXF", "Schönefeld"), ("TXL", "Tegel"),
    ("THF", "Tempelhof"), ("NRT", "Narita"), ("HND", "Haneda"), ("KIX", "Kansai"), ("ITM", "Itami"), ("CTS", "New Chitose"),
    ("OKD", "Okadama"), ("JFK", "JFK"), ("LGA", "LaGuardia"), ("ORD", "O'Hare"), ("MDW", "Midway"), ("IAD", "Dulles"),
    ("DCA", "Reagan"), ("IAH", "Bush"), ("HOU", "Hobby"), ("DAL", "Love Field"), ("DFW", "Fort Worth"), ("MCO", "International"),
    ("SFB", "Sanford"), ("YYZ", "Pearson"), ("YTZ", "Billy Bishop"), ("MEX", "Benito Juárez"), ("NLU", "Felipe Ángeles"), ("DXB", "International"),
    ("DWC", "Al Maktoum"), ("IST", "Airport"), ("SAW", "Sabiha Gökçen"), ("ISL", "Atatürk"), ("SVO", "Sheremetyevo"), ("DME", "Domodedovo"),
    ("VKO", "Vnukovo"), ("ZIA", "Zhukovsky"), ("KBP", "Boryspil"), ("IEV", "Zhuliany"), ("WAW", "Chopin"), ("OTP", "Otopeni"),
    ("BBU", "Băneasa"), ("TFN", "Norte"), ("TFS", "Sur"), ("BFS", "International"), ("BHD", "City"), ("BRU", "Zaventem"),
    ("CRL", "Charleroi"), ("GOT", "Landvetter"), ("GSE", "Säve"), ("MDE", "Rionegro"), ("EOH", "Olaya Herrera"), ("GIG", "Galeão"),
    ("SDU", "Santos Dumont"), ("GRU", "Guarulhos"), ("CGH", "Congonhas"), ("EZE", "Ezeiza"), ("AEP", "Aeroparque"), ("CNF", "Confins"),
    ("PLU", "Pampulha"), ("PTY", "Tocumen"), ("BLB", "Panamá Pacífico"), ("BKK", "Suvarnabhumi"), ("DMK", "Don Mueang"), ("ICN", "Incheon"),
    ("GMP", "Gimpo"), ("PVG", "Pudong"), ("SHA", "Hongqiao"), ("PEK", "Capital"), ("PKX", "Daxing"), ("CTU", "Shuangliu"),
    ("TFU", "Tianfu"), ("TPE", "Taoyuan"), ("TSA", "Songshan"), ("CGK", "Soekarno-Hatta"), ("HLP", "Halim"), ("JNB", "O. R. Tambo"),
    ("HLA", "Lanseria"), ("IKA", "Imam Khomeini"), ("THR", "Mehrabad"), ("NBO", "Jomo Kenyatta"), ("WIL", "Wilson"),
];
pub fn which(code: &str) -> Option<&'static str> { ONE_OF_MANY.iter().find(|a| a.0 == code).map(|a| a.1) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn airports_of_one_city_are_told_apart() {
        assert_eq!((which("LIN"), which("MXP"), which("REG")), (Some("Linate"), Some("Malpensa"), None));
        let codes: std::collections::HashSet<_> = ONE_OF_MANY.iter().map(|a| a.0).collect();
        assert_eq!(codes.len(), ONE_OF_MANY.len());
        // Two in Berlin are closed, and no longer in the list.
        for (c, _) in ONE_OF_MANY { assert!(airport(c).is_some() || ["TXL", "THF"].contains(c), "{c}") }
    }
    #[test]
    fn airports_are_complete_and_their_zones_exist() {
        assert_eq!(include_str!("../data/airports.tsv").lines().count(), ALL.len());
        for a in ALL.values() { assert!(jiff::tz::TimeZone::get(a.zone).is_ok(), "{a:?}"); assert!(a.lat.abs() <= 90. && a.lon.abs() <= 180.) }
        let (a, b) = (airport("LHR").unwrap(), airport("JFK").unwrap());
        assert_eq!((a.zone, b.zone), ("Europe/London", "America/New_York"));
        assert!((distance([a.lon, a.lat], [b.lon, b.lat]) - 5540.).abs() < 15.);
    }
}
