//! The licences of all that is built into the app. The libraries come from `licences.py`, which reads what Cargo really builds in.
use serde_json::Value;
use std::{io::Read, sync::LazyLock};

pub struct Library { pub name: &'static str, pub version: &'static str, pub licence: &'static str, pub from: &'static str, texts: Vec<usize> }
struct All { texts: Vec<String>, libraries: Vec<Library>, #[cfg(test)] left: Vec<String> }
static ALL: LazyLock<All> = LazyLock::new(|| {
    let mut raw = String::new();
    flate2::read::GzDecoder::new(&include_bytes!("licences.json.gz")[..]).read_to_string(&mut raw).expect("our own file");
    // It is needed as long as the app runs, once somebody looks at it.
    let v: &'static Value = Box::leak(Box::new(serde_json::from_str(&raw).expect("our own file")));
    let words = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)).collect();
    let libraries = v["libraries"].as_array().into_iter().flatten().map(|l| Library { name: l[0].as_str().unwrap_or_default(), version: l[1].as_str().unwrap_or_default(), licence: l[2].as_str().unwrap_or_default(), from: l[3].as_str().unwrap_or_default(), texts: l[4].as_array().into_iter().flatten().filter_map(|n| n.as_u64().map(|n| n as usize)).collect() }).collect();
    All { texts: words("texts"), libraries, #[cfg(test)] left: words("left") }
});
pub fn libraries() -> &'static [Library] { &ALL.libraries }
/// By the letter they begin with: which letter, and how many.
pub fn letters() -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = vec![];
    for l in libraries() { let c = letter(l); match out.last_mut() { Some(o) if o.0 == c => o.1 += 1, _ => out.push((c, 1)) } }
    out
}
pub fn letter(l: &Library) -> char { l.name.chars().next().unwrap_or('?').to_ascii_uppercase() }
impl Library { pub fn texts(&self) -> impl Iterator<Item = &'static str> { self.texts.iter().filter_map(|i| ALL.texts.get(*i).map(String::as_str)) } }

/// The lines of a text as it means them: those that were only broken to fit a page are put together again.
pub fn lines(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![]; let mut full = false;
    for l in text.lines() {
        let word = l.trim();
        match out.last_mut() { Some(o) if full && !word.is_empty() => { o.push(' '); o.push_str(word) } _ => out.push(word.into()) }
        full = l.trim_end().chars().count() >= 55;
    }
    out
}

/// The app itself.
pub const OURS: &str = include_str!("../../LICENSE");
pub const LETTERS: &str = include_str!("../fonts/LICENSE.txt");
pub const LOGOS: &str = include_str!("../../logos/LICENSE");
/// What is not a library: what it is, whose it is and under what, and where it is from.
pub const THANKS: &[(&str, &str, &str)] = &[
    ("Maps", "© OpenStreetMap contributors, ODbL · © OpenMapTiles, CC BY 4.0 · OpenFreeMap", "https://www.openstreetmap.org/copyright"),
    ("Aircraft illustrations", "Based on manufacturer drawings or on drawings by Julien Scavini (CC BY-SA 3.0), as noted in each image. Licensed under CC BY-SA 3.0", "https://creativecommons.org/licenses/by-sa/3.0/"),
    ("Weather", crate::weather::CREDIT, crate::weather::SITE),
    ("Airport forecasts, volcanic ash and cyclones", "Aviation Weather Center, NOAA, public domain", "https://aviationweather.gov"),
    ("US air traffic delays", "Federal Aviation Administration", "https://nasstatus.faa.gov"),
    ("Signs", "Material Design Icons, Google, Apache-2.0", "https://github.com/google/material-design-icons"),
    ("Fonts", "Inter, The Inter Project Authors, SIL Open Font License 1.1", "https://github.com/rsms/inter"),
    ("Airports", "OurAirports, public domain", "https://ourairports.com/data/"),
    ("Flight routes", "Virtual Radar Server, CC0", "https://github.com/vradarserver/standing-data"),
    ("Time zones of airports", "timezone-boundary-builder, from OpenStreetMap, ODbL", "https://github.com/evansiroky/timezone-boundary-builder"),
    ("Continent outlines", "Natural Earth, public domain", "https://www.naturalearthdata.com"),
    ("Hand baggage", crate::bags::CREDIT, crate::bags::SITE),
    ("Airline websites", crate::sites::CREDIT, crate::sites::SITE),
    ("Exchange rates", crate::money::CREDIT, crate::money::SITE),
    ("Israeli inflation data for compensation amounts", crate::owed::PRICES, "https://www.cbs.gov.il/en/Pages/Enduser-license.aspx"),
    ("Country and currency names", "Unicode CLDR, Unicode-3.0", "https://cldr.unicode.org"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn the_letters_come_along_in_both_weights() {
        let mut all = resvg::usvg::fontdb::Database::new();
        for f in crate::FONTS { all.load_font_data(f.to_vec()) }
        let mut have: Vec<_> = all.faces().map(|f| (f.families[0].0.clone(), f.weight.0)).collect(); have.sort();
        assert_eq!(have, [("Inter".into(), 400), ("Inter".into(), 700)]);
        assert!(LETTERS.contains("SIL OPEN FONT LICENSE"));
    }
    #[test]
    fn a_text_flows_again_as_it_was_written() {
        assert_eq!(lines("MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software\n\n  1. Short\n  2. Short"), ["MIT License", "", "Permission is hereby granted, free of charge, to any person obtaining a copy of this software", "", "1. Short", "2. Short"]);
    }
    #[test]
    fn every_library_is_there_with_its_licence() {
        let lock = include_str!("../../Cargo.lock");
        let mut lines = lock.lines();
        let mut locked = BTreeSet::new();
        while let Some(l) = lines.next() { if let Some(n) = l.strip_prefix("name = \"") { locked.insert(format!("{} {}", n.trim_end_matches('"'), lines.next().unwrap().trim_start_matches("version = \"").trim_end_matches('"'))); } }
        locked.retain(|n| !n.starts_with("tripview ") && !n.starts_with("tripview-core "));
        let ours: BTreeSet<String> = libraries().iter().map(|l| format!("{} {}", l.name, l.version)).chain(ALL.left.iter().cloned()).collect();
        assert_eq!(ours.symmetric_difference(&locked).collect::<Vec<_>>(), Vec::<&String>::new(), "Cargo.lock has changed: run `python3 -I app/licences.py`");
        for l in libraries() { assert!(l.texts().next().is_some_and(|t| t.len() > 100) && l.texts().count() == l.texts.len(), "{} has no licence", l.name) }
        assert!(["gpui", "wgpu", "rxing", "gpui-mobile", "jni", "pdf-extract"].iter().all(|n| libraries().iter().any(|l| l.name == *n)));
        assert_eq!(letters().iter().map(|l| l.1).sum::<usize>(), libraries().len());
        assert!(letters().is_sorted());
    }
}
