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

/// What else is known of an airport with regular flights. From OurAirports as well.
pub struct About { /** Four letters, for pilots. */ pub icao: &'static str, /** Metres over the sea. */ pub height: Option<i64>, /** The longest first. */ pub runways: Vec<Runway> }
/// `ends`: metres east and north of the middle of them all, the end of the first name first. Unknown for some.
#[derive(Debug, Clone, PartialEq)]
pub struct Runway { pub name: &'static str, pub metres: u32, pub ends: Option<[f32; 4]> }
pub fn about(code: &str) -> Option<About> {
    let line = include_str!("../data/about.tsv").lines().find(|l| l.split('\t').next() == Some(code))?;
    let mut c = line.split('\t').skip(1);
    Some(About { icao: c.next()?, height: c.next()?.parse().ok(), runways: c.next()?.split(' ').filter_map(|r| { let (name, m) = r.split_once(':')?; let (m, at) = m.split_once('@').unwrap_or((m, "")); let at: Vec<f32> = at.split(',').filter_map(|v| v.parse().ok()).collect(); Some(Runway { name, metres: m.parse().ok()?, ends: at.try_into().ok() }) }).collect() })
}
pub fn airport(code: &str) -> Option<&'static Airport> { ALL.get(code) }
pub fn all() -> impl Iterator<Item = &'static Airport> { ALL.values() }
/// The time zone of a place far from any airport we know of: that of its city, or of its country if that has only one.
pub fn zone_of(country: &str, city: &str) -> Option<&'static str> {
    let of = |all: Vec<&'static str>| all.first().copied().filter(|z| all.iter().all(|x| x == z));
    let there: Vec<&Airport> = ALL.values().filter(|a| a.country == country).collect();
    of(there.iter().map(|a| a.zone).collect()).or_else(|| of(there.iter().filter(|a| a.city.to_lowercase() == city.to_lowercase()).map(|a| a.zone).collect()))
}
/// All the words by which each may be called. The list is in English: these are the names on Italian and other tickets.
static NAMES: LazyLock<Vec<(Vec<String>, &'static Airport)>> = LazyLock::new(|| {
    const ALSO: &[(&str, &str)] = &[("milan", "milano"), ("rome", "roma"), ("venice", "venezia"), ("naples", "napoli"), ("turin", "torino"), ("florence", "firenze"), ("genoa", "genova"), ("lisbon", "lisbona"), ("lisbon", "lisboa"), ("paris", "parigi"), ("london", "londra"), ("barcelona", "barcellona"), ("seville", "siviglia"), ("seville", "sevilla"),
        ("marrakesh", "marrakech"), ("prague", "praga"), ("brussels", "bruxelles"), ("copenhagen", "copenaghen"), ("stockholm", "stoccolma"), ("athens", "atene"), ("berlin", "berlino"), ("munich", "monaco"), ("cologne", "colonia"), ("zurich", "zurigo"), ("geneva", "ginevra"), ("nice", "nizza"), ("marseille", "marsiglia"), ("warsaw", "varsavia"), ("krakow", "cracovia"), ("bucharest", "bucarest"), ("dublin", "dublino"), ("edinburgh", "edimburgo"), ("tokyo", "tokio"), ("beijing", "pechino")];
    ALL.values().map(|a| {
        let mut w: Vec<String> = format!("{} {}", a.city, a.name).to_lowercase().split([' ', '-', '–', '/', '(', ')']).filter(|w| !w.is_empty()).map(String::from).collect();
        for (en, other) in ALSO { if w.iter().any(|x| x == en) { w.push((*other).into()) } }
        (w, a)
    }).collect()
});
/// The word, in small letters, is in the name of this airport or of its city.
pub fn is_called(code: &str, word: &str) -> bool { NAMES.iter().any(|n| n.1.code == code && n.0.iter().any(|x| x == word)) }
/// The one airport whose name and city have all these words, in small letters: "milano linate", "casablanca mohammed v". None if several do.
pub fn by_words(words: &[String]) -> Option<&'static Airport> {
    const COMMON: &[&str] = &["airport", "arpt", "apt", "aeroporto", "international", "intl"];
    let words: Vec<&str> = words.iter().map(String::as_str).filter(|w| !COMMON.contains(w)).collect();
    if words.is_empty() { return None }
    let mut all = NAMES.iter().filter(|n| words.iter().all(|w| n.0.iter().any(|x| x == w))).map(|n| n.1);
    all.next().filter(|_| all.next().is_none())
}
/// Those that may be meant while somebody types, at most so many: the one with that code first, then those whose city begins so, then all that have words beginning so.
pub fn search(typed: &str, most: usize) -> Vec<&'static Airport> {
    let typed = typed.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    if typed.chars().count() < 3 { return vec![] }
    let mut all: Vec<_> = NAMES.iter().filter(|n| n.1.code.eq_ignore_ascii_case(&typed) || words.iter().all(|w| n.0.iter().any(|x| x.starts_with(w)))).map(|n| n.1).collect();
    all.sort_by_key(|a| (!a.code.eq_ignore_ascii_case(&typed), !a.city.to_lowercase().starts_with(&typed), a.city, a.code));
    all.truncate(most);
    all
}
/// The airport of a city, by its name in English. None if there is none, or more than one.
pub fn only_one_in(city: &str) -> Option<&'static Airport> {
    let city = city.to_lowercase();
    let mut all = ALL.values().filter(|a| !city.is_empty() && a.city.to_lowercase() == city);
    all.next().filter(|_| all.next().is_none())
}

/// The airport one is at: the nearest within these kilometres.
pub fn nearest(at: [f64; 2], km: f64) -> Option<&'static Airport> { ALL.values().map(|a| (a, distance([a.lon, a.lat], at))).filter(|a| a.1 <= km).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0) }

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
    #[test]
    fn what_is_known_of_an_airport_makes_sense() {
        for l in include_str!("../data/about.tsv").lines() {
            let (code, parts) = l.split_once('\t').unwrap(); let a = about(code).unwrap();
            assert!(airport(code).is_some() && parts.split('\t').count() == 3, "{l}");
            assert!(a.runways.is_sorted_by(|a, b| a.metres >= b.metres) && a.runways.iter().all(|r| (300..6000).contains(&r.metres) && r.ends.is_none_or(|e| ((e[2] - e[0]).hypot(e[3] - e[1]) / r.metres as f32 - 1.).abs() < 0.21)), "{l}");
        }
        let a = about("OSL").unwrap(); assert_eq!((a.icao, a.runways[0].clone()), ("ENGM", Runway { name: "01L/19R", metres: 3600, ends: Some([-1394., -1059., -399., 2399.]) }));
        assert!(about("???").is_none());
    }
    #[test]
    fn one_is_found_while_typing() {
        let of = |t: &str| super::search(t, 5).iter().map(|a| a.code).collect::<Vec<_>>();
        assert_eq!(of("osl")[0], "OSL");
        assert!(of("milano").contains(&"LIN") && of("milano").contains(&"MXP") && of("milan lin") == ["LIN"]);
        assert_eq!((of("mi"), of("no such place"), of("san").len()), (vec![], vec![], 5));
    }
}
