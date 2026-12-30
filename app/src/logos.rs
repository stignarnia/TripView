//! Logos. They are in `logos/`, in the repo: one for each brand of `airlines.rs`, under its code, `FR.png`, and one for each of the railways, buses and ferries below, in small letters, `sj.png`.
//! `AZA-2005.png` is how it looked from then on, `AZA.png` how it looked before. Nothing is fetched.
use jiff::civil::Date;
use std::{collections::BTreeMap, path::{Path, PathBuf}};

/// Railways, buses and ferries have no codes that everyone uses: they are known by any of their names, without spaces, accents and capitals.
const GROUND: &[(&str, &[&str])] = &[
    ("trenitalia", &["trenitalia", "frecciarossa", "frecciargento", "frecciabianca"]), ("fs", &["fs", "ferroviedellostato", "ferroviedellostatoitaliane", "fsitaliane"]), ("italo", &["italo", "ntv", "nuovotrasportoviaggiatori"]), ("trenord", &["trenord"]), ("arenaways", &["arenaways"]),
    ("sj", &["sj", "sjab", "statensjarnvagar"]), ("oncf", &["oncf"]), ("sncf", &["sncf", "sncfvoyageurs", "sncfconnect"]), ("ouigo", &["ouigo"]), ("db", &["db", "deutschebahn", "dbfernverkehr", "bahn"]), ("oebb", &["obb", "oebb", "osterreichischebundesbahnen"]),
    ("sbb", &["sbb", "cff", "ffs", "sbbcffffs"]), ("renfe", &["renfe", "renfeoperadora"]), ("iryo", &["iryo"]), ("eurostar", &["eurostar"]), ("ns", &["ns", "nederlandsespoorwegen"]), ("sncb", &["sncb", "nmbs", "sncbnmbs"]), ("cp", &["cp", "comboiosdeportugal"]),
    ("dsb", &["dsb"]), ("vy", &["vy", "vygruppen"]), ("vr", &["vr", "vrgroup"]), ("pkp", &["pkp", "pkpintercity"]), ("cd", &["cd", "ceskedrahy"]), ("regiojet", &["regiojet"]), ("lner", &["lner"]), ("amtrak", &["amtrak"]),
    ("flixbus", &["flixbus", "flixtrain"]), ("alsa", &["alsa"]),
    ("irish", &["irishferries"]), ("scandlines", &["scandlines"]), ("tallink", &["tallink"]), ("trasmediterranea", &["trasmediterranea", "transmediterranea"]), ("balearia", &["balearia"]),
    ("silja", &["siljaline", "tallinksilja", "silja"]), ("ttline", &["ttline"]), ("bcferries", &["bcferries"]), ("wightlink", &["wightlink"]),
    ("caronte", &["carontetourist", "caronte", "carontetouristisoleminori", "caronteandtourist", "caronteetourist"]), ("blujet", &["blujet", "blujetsrl"]), ("bluferries", &["bluferries"]), ("libertylines", &["libertylines"]), ("siremar", &["siremar"]), ("gnv", &["gnv", "grandinaviveloci"]), ("moby", &["moby", "mobylines"]),
    ("tirrenia", &["tirrenia", "tirreniadinavigazione", "tirrenianavigazione"]), ("toremar", &["toremar"]), ("grimaldi", &["grimaldi", "grimaldilines"]), ("snav", &["snav"]), ("corsicaferries", &["corsicaferries", "sardiniaferries", "corsicaferriessardiniaferries"]), ("corsicalinea", &["corsicalinea"]), ("medmar", &["medmar", "medmarnavi"]),
    ("nlg", &["nlg", "navigazioneliberadelgolfo"]), ("dfds", &["dfds", "dfdsseaways"]), ("po", &["poferries", "po"]), ("brittany", &["brittanyferries"]), ("color", &["colorline"]), ("minoan", &["minoanlines", "minoan"]), ("bluestar", &["bluestarferries"]),
    ("seajets", &["seajets"]), ("calmac", &["calmac", "calmacferries", "caledonianmacbrayne"]), ("stena", &["stenaline"]), ("finnlines", &["finnlines"]), ("fjordline", &["fjordline"]), ("redfunnel", &["redfunnel", "redfunnelferries"]),
];
fn plain(name: &str) -> String {
    name.chars().flat_map(char::to_lowercase).filter_map(|c| Some(match c { 'à' | 'á' | 'ä' | 'å' => 'a', 'è' | 'é' | 'ě' => 'e', 'ö' | 'ó' => 'o', 'ü' => 'u', 'č' => 'c', c if c.is_alphanumeric() => c, _ => return None })).collect()
}

#[derive(Default)]
pub struct Logos(BTreeMap<(String, String), PathBuf>);

impl Logos {
    /// The folder is beside the app, or above it.
    pub fn nearby() -> Self {
        crate::beside("logos", "LICENSE").map(|p| Self::open(&p)).unwrap_or_default()
    }
    pub fn open(folder: &Path) -> Self {
        let all = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "png"));
        Self(all.filter_map(|p| { let (code, from) = p.file_stem()?.to_str()?.split_once('-').unwrap_or((p.file_stem()?.to_str()?, "")); Some(((code.to_string(), from.to_string()), p.clone())) }).collect())
    }
    /// Of a railway, a bus or a ferry, by its name.
    pub fn on_the_ground(&self, name: &str) -> Option<PathBuf> { let n = plain(name); self.find(GROUND.iter().find(|g| g.1.contains(&n.as_str()))?.0, None) }
    /// The one it had on that day, or has now.
    pub fn find(&self, brand: &str, day: Option<Date>) -> Option<PathBuf> {
        let day = day.map_or("9".into(), |d| d.to_string());
        self.0.iter().filter(|((code, from), _)| code == brand && *from <= day).next_back().map(|l| l.1.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_brand_has_its_logo_and_every_logo_its_brand() {
        let all = Logos::nearby();
        let missing: Vec<_> = crate::airlines::brands().filter(|b| all.find(b, Some(Date::ZERO)).is_none()).collect();
        assert!(missing.is_empty(), "no logo for {missing:?}");
        for (file, names) in GROUND { for n in *names { assert!(plain(n) == *n && all.on_the_ground(n).is_some_and(|p| p.file_stem().unwrap() == *file), "{n}") } }
        assert_eq!(["Statens Järnvägar", "Trenitalia", "ÖBB", "ONCF"].map(|n| all.on_the_ground(n).unwrap().file_stem().unwrap().to_str().unwrap().to_string()), ["sj", "trenitalia", "oebb", "oncf"]);
        assert_eq!(all.on_the_ground("Somebody"), None);
        let alitalia = |d: &str| all.find("AZA", Some(d.parse().unwrap())).unwrap().file_stem().unwrap().to_str().unwrap().to_string();
        assert_eq!(["2003-05-01", "2008-05-01", "2016-05-01"].map(alitalia), ["AZA", "AZA-2005", "AZA-2015-06"]);
        for ((code, _), p) in &all.0 {
            assert!(crate::airlines::brands().chain(crate::airlines::parts()).any(|b| b == code) || GROUND.iter().any(|g| g.0 == code), "nobody is {code}");
            assert!(std::fs::read(p).unwrap().starts_with(b"\x89PNG"), "{code} is not a picture");
        }
    }
}
