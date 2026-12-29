//! What a notice (NOTAM) speaks of, beyond what is closed: fuel, de-icing, landing systems, air traffic control, airspace, shorter runways.
//! First by its code of five letters (ICAO Doc 8126: Q, two for what it is about, two for its state), then by its words: many say only "other" (XX) in the code, and most of the United States have none.
//! The words are abbreviations, and most notices are about something else that sounds alike, such as military control or drones: what is not sure is dropped.
use crate::data::Spot;
use serde_json::Value;
use tripview_core::airports::{Airport, distance};

/// Out of use, closed, not there, limited.
const GONE: [&str; 5] = ["AS", "AU", "LC", "LT", "LP"];
/// "NOT AVBL" and how else it is said.
fn missing(b: &str) -> bool { ["NOT AVBL", "NOT AVAILABLE", "UNAVBL", "UNAVAILABLE", "U/S", "UNSERVICEABLE", " OTS", "OUT OF SERVICE", "SHORTAGE", "SUSPENDED"].iter().any(|w| b.contains(w)) }
fn any(b: &str, words: &[&str]) -> bool { words.iter().any(|w| b.contains(w)) }
/// "04R" of "ILS RWY 04R CAT III".
fn after_rwy(b: &str) -> String { b.split("RWY ").nth(1).and_then(|r| r.split([' ', ',', '.', ')', ':']).next()).filter(|n| n.starts_with(|c: char| c.is_ascii_digit()) && n.len() <= 7).unwrap_or_default().to_string() }

/// Its kind, and the runway if it is about one. `b`: its words, in capitals, one blank between them.
pub fn other(n: &Value, b: &str, here: &Airport, icao: &str) -> Option<(&'static str, String)> {
    let word = |k: &str| n[k].as_str().unwrap_or_default();
    let code = word("q_code");
    let (about, state) = if code.len() == 5 { (code.get(1..3)?, code.get(3..5)?) } else { ("", "") };
    // What is so for good is known to all, and what announces a change of the books changes nothing yet.
    if word("expiration") == "PERM" || any(b, &["TRIGGER NOTAM", "CHECKLIST"]) { return None }
    let own = word("location") == icao && word("scope") != "FIR";
    let gone = GONE.contains(&state);
    if own {
        // Not the petrol of small planes.
        let small = any(b, &["AVGAS", "100LL", "MOGAS"]) && !b.contains("JET");
        if (about == "FU" && gone || any(b, &["FUEL ", "JET A1", "JET A-1"]) && missing(b)) && !small { return Some(("fuel", String::new())) }
        if about == "FI" && gone || any(b, &["DE-ICING", "DEICING", "DE-ICE"]) && missing(b) { return Some(("deice", String::new())) }
        // All of it, its two beams, or one of its better grades (CAT II and III are for fog).
        let part = ["IC", "ID", "IS", "IT", "IU", "IG", "IL"].contains(&about) && (gone || state == "CG");
        let said = code.is_empty() && b.contains("ILS RWY") && missing(b) && !any(b, &["IAP ", "AMDT", "SIGN", "UNAFFECTED"]);
        if part || said { return Some(("ils", after_rwy(b))) }
        if about == "MD" || any(b, &["TORA", "DECLARED DIST", "THR DISPLACED", "DISPLACED THR"]) && b.contains("RWY ") { let r = after_rwy(b); if !r.is_empty() { return Some(("shorter", r)) } }
    }
    let theirs = any(b, &["MIL ", "MILIT", "MILATCC", "DUTCHMIL", "AIR FORCE", "AIRFORCE", " OAT ", "UAS", "UNMANNED", "VFR", "GLID", "LOWER AIRSPACE", "PARACHUT", "FIS "]);
    if theirs { return None }
    // One for the whole region is about many airports: only if it names this one.
    let named = own || b.contains(icao) || b.contains(&here.city.to_uppercase());
    let held = about == "PF" || ["SC", "SP", "ST", "SU", "SL"].contains(&about) && gone
        || any(b, &["LACK OF STAFF", "LACK OF PERSONNEL", "STAFF SHORTAGE", "SHORTAGE OF STAFF", "STAFFING", "FLOW CONTROL", "FLOW RESTRICTION", "REDUCED CAPACITY", "CAPACITY REDUC", "REDUCTION OF CAPACITY", "DELAYS EXP", "DELAYS ARE EXP", "DELAYS MAY BE EXP", "DELAYS TO BE EXP", "DELAYS SHOULD BE EXP", "EXPECT DELAYS"]);
    if named && held { return Some(("atc", String::new())) }
    let closed = ["AF", "AE", "AT", "AC"].contains(&about) && ["LC", "LP"].contains(&state) || any(b, &["AIRSPACE CLSD", "AIRSPACE CLOSED", "AIRSPACE IS CLOSED"]);
    // Nor one for some only, or with exceptions.
    (closed && !any(b, &["RTE", "ROUTE", "SECTOR", "LIGHT", "MTOM", "EXC", "SCHEDULED", "SKED", "HEL"]) && over(n, b, (here.lon, here.lat))).then(|| ("airspace", String::new()))
}

/// Whether the closed part of the sky lies over that spot, from the ground to where airliners climb. All of it, if no place is named.
fn over(n: &Value, b: &str, spot: Spot) -> bool {
    // "EGTT/QXXLW/IV/BO /AW/000/999/5129N00018W001": from and to which height, in hundreds of feet.
    let line: Vec<&str> = n["qline"].as_str().unwrap_or_default().split('/').collect();
    let height = |i: usize| line.get(i).and_then(|h| h.trim().parse::<u32>().ok());
    if height(5).is_none_or(|h| h > 10) || height(6).is_none_or(|h| h < 100) { return false }
    let at = spots(b);
    match at.len() {
        0 => !any(b, &["RADIUS", "PSN", " AREA", "WI "]),
        1 => radius(b).is_some_and(|km| distance([at[0].0, at[0].1], [spot.0, spot.1]) <= km),
        // An arc between two of its corners is not drawn: where it goes is not sure.
        2 => false,
        _ => !any(b, &[" ARC", "AS FLW"]) && super::delays::inside(&at, spot),
    }
}
/// "RADIUS 5KM", "2.5NM RADIUS", in kilometres.
fn radius(b: &str) -> Option<f64> {
    let i = b.find("RADIUS")?;
    let read = |w: &str| { let (n, k) = if let Some(n) = w.strip_suffix("KM") { (n, 1.) } else { (w.strip_suffix("NM")?, 1.852) }; n.parse::<f64>().ok().map(|n| n * k) };
    b[i + 6..].split_whitespace().take(2).find_map(read).or_else(|| read(b[..i].split_whitespace().last()?))
}
/// "543700N0385800E", "512846N 0001745W", "5129N00018W": degrees, minutes, and seconds if they are there.
fn spots(b: &str) -> Vec<Spot> {
    let angle = |d: &str, whole: usize| -> Option<f64> {
        let (n, rest) = (d.get(..whole)?.parse::<f64>().ok()?, d.get(whole..)?);
        let (m, s) = (rest.get(..2)?.parse::<f64>().ok()?, rest.get(2..).filter(|s| !s.is_empty()).map_or(Some(0.), |s| s.parse::<f64>().ok())?);
        (m < 60. && s < 60.).then_some(n + m / 60. + s / 3600.)
    };
    let digits = |b: &str| b.len() - b.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').len();
    b.match_indices(['N', 'S']).filter_map(|(i, h)| {
        let before = &b[..i];
        let lat = angle(&before[before.len() - digits(before)..], 2)?;
        let after = b[i + 1..].trim_start();
        let end = after.find(['E', 'W'])?;
        let lon = angle(&after[..end], 3)?;
        Some((if after[end..].starts_with('W') { -lon } else { lon }, if h == "S" { -lat } else { lat }))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::{other, spots};
    use serde_json::json;
    use tripview_core::airports::{about, airport};
    /// Words of real notices of 29 December 2026.
    fn kind(port: &str, code: &str, scope: &str, line: &str, body: &str) -> Option<(&'static str, String)> {
        let icao = about(port).unwrap().icao;
        other(&json!({ "q_code": code, "scope": scope, "location": icao, "expiration": "202701312359", "qline": line }), body, airport(port).unwrap(), icao)
    }
    #[test]
    fn what_holds_flights_up_is_told_from_what_only_sounds_like_it() {
        let own = |port: &str, code: &str, body: &str| kind(port, code, "AERODROME", "", body);
        let is = |k: &'static str, r: &str| Some((k, r.to_string()));
        assert_eq!(own("HAV", "QFUAU", "JET A1 FUEL NOT AVBL"), is("fuel", ""));
        assert_eq!(own("BOS", "", "AD AP FUEL JET A UNAVBL"), is("fuel", ""));
        assert_eq!(own("BOS", "", "SVC FUEL 100LL UNAVBL"), None);
        assert_eq!(own("BOS", "QITAU", "BOS NAV ILS RWY 04R CAT III NA"), is("ils", "04R"));
        assert_eq!(own("BOS", "", "BOS NAV ILS RWY 15R U/S"), is("ils", "15R"));
        assert_eq!(own("AMS", "QIUCG", "ILS RWY 36C DOWNGRADED TO I/C1/1 (SUPPORTS CAT I OPERATIONS)."), is("ils", "36C"));
        assert_eq!(own("CPT", "QLAAS", "15X OUTERMOST PALS CAT III ON RWY 01 U/S. REMAINDER PALS AVBL, ILS CAT IIIB OPS UNAFFECTED."), None);
        assert_eq!(own("SVO", "QFIXX", "TERMINAL A APN. DE-ICING OF ACFT WITH ENGINES RUNNING ALLOWED AT : - T1, T2, T3, T4"), None);
        assert_eq!(own("SVO", "QFIAU", "DE-ICING NOT AVBL"), is("deice", ""));
        assert_eq!(own("LIN", "QMDCH", "RWY 17/35 TORA REDUCED TO 1800M"), is("shorter", "17/35"));
        assert_eq!(own("NBO", "QXXXX", "ACFT OPR ON RWY 06/24 TO EXPECT DLA IN LIGHT INTENSITY ADJUSTMENTS."), None);
        // For the whole region: military control, a military field, and one that names the city.
        let region = |port: &str, code: &str, body: &str| kind(port, code, "FIR", "", body);
        assert_eq!(region("AMS", "QSCLC", "DUE TO LACK OF PERSONNEL NO ATC WILL BE PROVIDED BY MILATCC SCHIPHOL BELOW FL095"), None);
        assert_eq!(region("LIN", "QSCAH", "PADOVA SCCAM (ITALIAN AIR FORCE COORDINATION AND CONTROL SERVICE) ATS NOT PROVIDED."), None);
        assert_eq!(region("CDG", "QPFCA", "FLOW MANAGEMENT LIMITED TO 4 MOVES, AFFECTED AREAS : LF-R20, 'AVORD' TMA 1.1"), None);
        assert_eq!(region("CDG", "QSCLT", "PARIS ACC: REDUCED CAPACITY DUE TO STAFF SHORTAGE"), is("atc", ""));
    }
    #[test]
    fn a_closed_sky_counts_only_over_the_airport() {
        let (all, low) = ("UUWV/QRTCA/IV/BO/W/000/999/5558N03725E010", "UUWV/QRTCA/IV/BO/W/000/005/5558N03725E010");
        let sky = |line: &str, body: &str| kind("SVO", "QRTCA", "FIR", line, body).is_some();
        assert!(sky(all, "AIRSPACE CLSD WI CIRCLE RADIUS 10KM CENTRE 555800N0372500E."));
        assert!(!sky(all, "AIRSPACE CLSD WI CIRCLE RADIUS 5KM CENTRE 570300N0340800E.") && !sky(low, "AIRSPACE CLSD WI CIRCLE RADIUS 10KM CENTRE 555800N0372500E."));
        assert!(sky(all, "AIRSPACE CLSD WI AREA: 550000N0360000E-570000N0360000E-570000N0390000E-550000N0390000E-550000N0360000E."));
        assert!(!sky(all, "AIRSPACE CLSD WI AREA: 500318N0393950E-500245N0394145E- 500232N0394200E-500318N0393950E.") && sky(all, "AIRSPACE CLSD"));
        assert!(!sky(all, "AIRSPACE CLSD WI AREA: 550000N0360000E-570000N0360000E-570000N0390000E-550000N0390000E-550000N0360000E. LIGHT (WITH MTOM UP TO 5700KG) AND ULTRA LIGHT (WITH MTOM UP TO 495KG) AEROPLANES FLIGHTS PROHIBITED."));
        assert_eq!(spots("5129N00018W 512846N 0001745W").len(), 2);
    }
}
