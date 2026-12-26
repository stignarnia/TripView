//! Makes `core/data/airports.tsv`: `cargo run -p tripview-importer --bin airports -- airports.csv > core/data/airports.tsv`,
//! with the file from https://ourairports.com/data/ (public domain).
use std::collections::BTreeMap;
/// The city people say, where the airport stands in a smaller town.
const CITIES: &[(&str, &str)] = &[
    ("MXP", "Milan"), ("LIN", "Milan"), ("BGY", "Bergamo"), ("TRN", "Turin"), ("FCO", "Rome"), ("CIA", "Rome"), ("VCE", "Venice"), ("TSF", "Treviso"), ("ATH", "Athens"), ("STN", "London"), ("LTN", "London"), ("LGW", "London"), ("LCY", "London"), ("SEN", "London"),
    ("NRT", "Tokyo"), ("HND", "Tokyo"), ("KIX", "Osaka"), ("ICN", "Seoul"), ("FUE", "Fuerteventura"), ("LPA", "Gran Canaria"), ("ACE", "Lanzarote"), ("TFS", "Tenerife"), ("TFN", "Tenerife"), ("MAH", "Menorca"), ("PMI", "Mallorca"), ("IBZ", "Ibiza"),
    ("ORY", "Paris"), ("CDG", "Paris"), ("BVA", "Paris"), ("CGN", "Cologne"), ("BER", "Berlin"), ("HHN", "Frankfurt"), ("CRL", "Brussels"), ("BRU", "Brussels"), ("EWR", "New York"), ("DFW", "Dallas"), ("MDE", "Medellín"), ("AGP", "Málaga"), ("SAW", "Istanbul"), ("IST", "Istanbul"),
];
fn main() -> anyhow::Result<()> {
    let zones = tzf_rs::DefaultFinder::new();
    let mut out = BTreeMap::new();
    // Closed, so no longer in the list with its code, but it is in people's past.
    let closed = [("SXF", "Berlin Schönefeld Airport", "Berlin", "DE", 13.5225, 52.38)];
    for (code, name, city, country, lon, lat) in closed { out.insert(code.to_string(), [name.into(), city.into(), country.into(), lon.to_string(), lat.to_string(), zones.get_tz_name(lon, lat).to_string()]); }
    let mut file = csv::Reader::from_path(std::env::args().nth(1).expect("the path of airports.csv"))?;
    for row in file.deserialize() {
        let r: BTreeMap<String, String> = row?;
        let clean = |k: &str| r[k].replace(['\t', '\n'], " ").trim().to_string();
        let code = clean("iata_code");
        if code.len() != 3 || r["type"] == "closed" { continue }
        let (lon, lat): (f64, f64) = (r["longitude_deg"].parse()?, r["latitude_deg"].parse()?);
        let zone = zones.get_tz_name(lon, lat);
        if zone.is_empty() { eprintln!("no time zone: {code}"); continue }
        // "Lamezia Terme (CZ)" is a city and its province.
        let city = clean("municipality"); let city = city.split(" (").next().unwrap_or_default().to_string();
        let city = CITIES.iter().find(|c| c.0 == code).map_or(city, |c| c.1.into());
        out.insert(code, [clean("name"), city, clean("iso_country"), format!("{lon:.5}"), format!("{lat:.5}"), zone.to_string()]);
    }
    for (code, rest) in out { println!("{code}\t{}", rest.join("\t")) }
    Ok(())
}
