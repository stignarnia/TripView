//! Every airport with an IATA code. From OurAirports (public domain), with time zones worked out
//! by `importer/src/bin/airports.rs`.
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn airports_are_complete_and_their_zones_exist() {
        assert_eq!(include_str!("../data/airports.tsv").lines().count(), ALL.len());
        for a in ALL.values() { assert!(jiff::tz::TimeZone::get(a.zone).is_ok(), "{a:?}"); assert!(a.lat.abs() <= 90. && a.lon.abs() <= 180.) }
        let (a, b) = (airport("LHR").unwrap(), airport("JFK").unwrap());
        assert_eq!((a.zone, b.zone), ("Europe/London", "America/New_York"));
        assert!((distance([a.lon, a.lat], [b.lon, b.lat]) - 5540.).abs() < 15.);
    }
}
