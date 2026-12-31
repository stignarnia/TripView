//! Pictures of planes, seen from the side. They are in `planes/`, in the repo:
//! - `<tail number>-<date>.svg`: that very plane, as it looked on that day.
//! - `blank-<type>.svg`: the type without any livery.
//! - `index.json`: about each picture, and the links to a similar one for planes that have none of their own.
//! The seat maps in `seats/` are found in the same way: there a picture is a text that `seats.rs` reads.
use jiff::civil::Date;
use serde_json::Value;
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// How near the picture is to the plane one flew on. What is not the same is said on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Match { Same, /** The very plane, but on a day no photo proves it looked so: that of the picture. */ Then(Date), Similar, Blank }
/// A place for the tail number, in pixels of the picture. `y` is the line it stands on. `short`: only its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub x: f32, pub y: f32, pub size: f32, pub colour: u32, pub anchor: f32, pub short: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Picture { pub path: PathBuf, pub wide: f32, pub high: f32, pub marks: Vec<Mark>, pub near: Match }

/// The days something holds for. An open end has no limit.
#[derive(Default)]
struct Days(Option<Date>, Option<Date>);
impl Days {
    fn of(v: &Value) -> Option<Self> { let d = |k: &str| match &v[k] { Value::Null => Some(None), x => x.as_str()?.parse().ok().map(Some) }; Some(Self(d("from")?, d("until")?)) }
    /// Without a day, only what holds always.
    fn hold(&self, day: Option<Date>) -> bool { match day { Some(d) => self.0.is_none_or(|a| a <= d) && self.1.is_none_or(|b| d <= b), None => self.0.is_none() && self.1.is_none() } }
}
struct Own { tail: String, day: Date, days: Days, picture: Picture }
/// For one tail number, or for an airline and type.
/// `same`: it is no similar one but the very thing, as the seats of all planes of that airline and type are.
struct Link { tail: Option<String>, kind: Option<(String, String)>, days: Days, same: bool, to: String }
#[derive(Default)]
pub struct Pictures { own: Vec<Own>, /// An airline's type without tail number or name (`like-<airline>-<type>`): only ever linked to.
    like: Vec<Picture>, blank: Vec<(String, Picture)>, links: Vec<Link> }

impl Pictures {
    /// The folder is beside the app, or above it.
    pub fn nearby() -> Arc<Self> { Self::beside("planes") }
    /// Read once, and kept while the app runs: there are thousands of them, and `Data` is made anew at every change.
    pub fn beside(folder: &str) -> Arc<Self> {
        static READ: Mutex<BTreeMap<PathBuf, Arc<Pictures>>> = Mutex::new(BTreeMap::new());
        let Some(p) = crate::beside(folder, "index.json") else { return Default::default() };
        READ.lock().unwrap_or_else(|e| e.into_inner()).entry(p).or_insert_with_key(|p| Arc::new(Self::open(p))).clone()
    }
    pub fn open(folder: &Path) -> Self {
        let index: Value = crate::system::read(&folder.join("index.json")).ok().and_then(|b| serde_json::from_slice(&b).map_err(|e| log::warn!("{}/index.json: {e}", folder.display())).ok()).unwrap_or_default();
        let mut all = Self::default();
        for (name, about) in index["pictures"].as_object().into_iter().flatten() {
            let Some((days, picture)) = Days::of(about).zip(picture(folder, name, about)) else { log::warn!("planes: {name} is not right"); continue };
            if let Some(kind) = name.strip_prefix("blank-") { all.blank.push((kind.into(), Picture { near: Match::Blank, ..picture })) }
            else if name.starts_with("like-") { all.like.push(picture) }
            else if let Some((tail, day)) = tail_and_day(name) { all.own.push(Own { tail: tail.into(), day, days, picture }) }
            else if picture.path.extension().is_some_and(|e| e == "txt") { all.like.push(picture) }
            else { log::warn!("planes: {name} is not a tail number and a date") }
        }
        let names: std::collections::HashSet<String> = all.own.iter().map(|o| &o.picture).chain(&all.like).chain(all.blank.iter().map(|b| &b.1)).filter_map(|p| Some(p.path.file_stem()?.to_str()?.to_string())).collect();
        for l in index["links"].as_array().into_iter().flatten() {
            let s = |k: &str| l[k].as_str().map(String::from);
            let link = Days::of(l).zip(s("to")).map(|(days, to)| Link { tail: s("tail"), kind: s("airline").zip(s("type")), days, same: l["same"] == true, to });
            match link { Some(l) if (l.tail.is_some() || l.kind.is_some()) && names.contains(&l.to) => all.links.push(l), _ => log::warn!("planes: a link leads nowhere: {l}") }
        }
        all
    }
    fn named(&self, name: &str) -> Option<&Picture> {
        let is = |p: &&Picture| p.path.file_stem().is_some_and(|s| s == name);
        self.own.iter().map(|o| &o.picture).chain(&self.like).chain(self.blank.iter().map(|b| &b.1)).find(is)
    }
    /// That very plane, from the day nearest to this one; else the similar one it is linked to; else its type without a livery.
    pub fn find(&self, airline: Option<&str>, kind: Option<&str>, tail: Option<&str>, day: Option<Date>) -> Option<Picture> {
        let far = |o: &&Own| day.map_or(0, |d| (d - o.day).get_days().abs());
        if let Some(o) = self.own.iter().filter(|o| Some(o.tail.as_str()) == tail && o.days.hold(day)).min_by_key(far) { return Some(o.picture.clone()) }
        let link = |l: &&Link| l.days.hold(day) && match (&l.tail, &l.kind) { (Some(t), _) => Some(t.as_str()) == tail, (None, Some((a, k))) => Some(a.as_str()) == airline && Some(k.as_str()) == kind, _ => false };
        // One for this tail number says more than one for the whole airline.
        let mut links: Vec<_> = self.links.iter().filter(link).collect();
        links.sort_by_key(|l| l.tail.is_none());
        if let Some((l, p)) = links.first().and_then(|l| Some((l, self.named(&l.to)?))) {
            let own = self.own.iter().find(|o| Some(o.tail.as_str()) == tail && o.picture.path == p.path);
            return Some(Picture { near: if l.same { Match::Same } else if let Some(o) = own { Match::Then(o.day) } else if p.near == Match::Blank { Match::Blank } else { Match::Similar }, ..p.clone() })
        }
        self.bare(kind?)
    }
    /// A type without the livery of any airline.
    pub fn bare(&self, kind: &str) -> Option<Picture> { self.blank.iter().find(|b| b.0 == kind).map(|b| b.1.clone()) }
    /// Where one airline has several for one type at one time, as with seats: all that may be meant. Those for this very tail number, else those of the type, else a similar one.
    pub fn all(&self, airline: Option<&str>, kind: Option<&str>, tail: Option<&str>, day: Option<Date>) -> Vec<Picture> {
        let mine = |l: &&Link| l.same && l.days.hold(day) && l.kind.as_ref().is_some_and(|(a, k)| Some(a.as_str()) == airline && Some(k.as_str()) == kind);
        let of = |tailed: bool| self.links.iter().filter(mine).filter(|l| if tailed { l.tail.is_some() && l.tail.as_deref() == tail } else { l.tail.is_none() }).filter_map(|l| self.named(&l.to).cloned()).collect::<Vec<_>>();
        [of(true), of(false)].into_iter().find(|a| !a.is_empty()).unwrap_or_else(|| self.find(airline, kind, tail, day).into_iter().collect())
    }
}

/// "XX-ABC-2024-05-01"
fn tail_and_day(name: &str) -> Option<(&str, Date)> {
    let at = name.len().checked_sub(11)?;
    let (tail, day) = name.split_at_checked(at)?;
    Some((tail, day.strip_prefix('-')?.parse().ok()?)).filter(|t| !t.0.is_empty())
}
fn picture(folder: &Path, name: &str, about: &Value) -> Option<Picture> {
    let text = folder.join(format!("{name}.txt"));
    if crate::system::there(&text) { return Some(Picture { path: text, wide: 0., high: 0., marks: vec![], near: Match::Same }) }
    let path = folder.join(format!("{name}.svg"));
    let n = |v: &Value| v.as_f64().map(|v| v as f32);
    let (wide, high) = (n(&about["size"][0])?, n(&about["size"][1])?);
    if !crate::system::there(&path) || wide <= 0. || high <= 0. { return None }
    let marks = about["marks"].as_array().into_iter().flatten().map(|m| Some(Mark {
        x: n(&m["x"])?, y: n(&m["y"])?, size: n(&m["size"])?, short: m["short"] == true,
        colour: u32::from_str_radix(m["colour"].as_str()?.trim_start_matches('#'), 16).ok()?,
        anchor: match m["anchor"].as_str() { Some("end") => 1., Some("middle") => 0.5, _ => 0. },
    })).collect::<Option<_>>()?;
    Some(Picture { path, wide, high, marks, near: Match::Same })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    #[test]
    fn the_very_plane_then_a_similar_one_then_no_livery() {
        let f = std::env::temp_dir().join(format!("tripview-planes-{}", std::process::id()));
        std::fs::create_dir_all(&f).unwrap();
        for n in ["XX-ABC-2010-01-01", "XX-ABC-2020-01-01", "XX-OLD-2005-01-01", "XX-NOW-2018-01-01", "blank-A320"] { std::fs::write(f.join(format!("{n}.svg")), "").unwrap() }
        std::fs::write(f.join("index.json"), r##"{"pictures":{
            "XX-ABC-2010-01-01":{"size":[2400,460],"until":"2016-05-31","marks":[{"x":3,"y":6,"size":4,"colour":"#112233","anchor":"end"}]},
            "XX-ABC-2020-01-01":{"size":[2400,460],"from":"2016-06-01"},
            "XX-OLD-2005-01-01":{"size":[2400,460]}, "XX-NOW-2018-01-01":{"size":[2400,460],"until":"2019-01-01"}, "blank-A320":{"size":[2400,460]}, "XX-GONE-2005-01-01":{"size":[2400,460]}},
            "links":[{"airline":"XX","type":"A320","from":"2008-01-01","to":"XX-ABC-2020-01-01"},{"tail":"XX-DEF","to":"XX-OLD-2005-01-01"},{"tail":"XX-NOW","to":"XX-NOW-2018-01-01"},{"tail":"XX-NOT","to":"XX-GONE-2005-01-01"}]}"##).unwrap();
        let p = Pictures::open(&f);
        let look = |a, k, t, y| p.find(a, k, t, Some(date(y, 5, 1))).map(|p| (p.path.file_stem().unwrap().to_str().unwrap().to_string(), p.near));
        let is = |n: &str, m| Some((n.to_string(), m));
        assert_eq!(look(Some("XX"), Some("A320"), Some("XX-ABC"), 2014), is("XX-ABC-2010-01-01", Match::Same));
        assert_eq!(look(Some("XX"), Some("A320"), Some("XX-ABC"), 2017), is("XX-ABC-2020-01-01", Match::Same));
        assert_eq!(look(Some("XX"), Some("A320"), Some("XX-DEF"), 2017), is("XX-OLD-2005-01-01", Match::Similar));
        assert_eq!(look(Some("XX"), Some("A320"), Some("XX-NOW"), 2026), is("XX-NOW-2018-01-01", Match::Then(date(2018, 1, 1))));
        assert_eq!(look(Some("XX"), Some("A320"), None, 2017), is("XX-ABC-2020-01-01", Match::Similar));
        assert_eq!(look(Some("XX"), Some("A320"), None, 2007), is("blank-A320", Match::Blank));
        assert_eq!(look(Some("YY"), Some("A320"), Some("XX-NOT"), 2017), is("blank-A320", Match::Blank));
        assert_eq!(look(Some("XX"), Some("A319"), None, 2017), None);
        assert_eq!(p.own.iter().find(|o| !o.picture.marks.is_empty()).unwrap().picture.marks[0].colour, 0x112233);
        std::fs::remove_dir_all(f).unwrap();
    }
    /// An airline new to a type gets that type, never another one.
    #[test]
    fn every_type_has_its_blank_and_no_link_leads_to_another_type() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let read = |f: std::path::PathBuf| -> Value { serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap() };
        let of = |name: &str| read(root.join(format!("planes/about/{name}.json")))["type"].clone();
        let p = Pictures::open(&root.join("planes"));
        for kind in read(root.join("tools/planes/types.json")).as_object().unwrap().keys() {
            let found = p.find(Some("no such airline"), Some(kind), Some("XX-NEW"), Some(date(2030, 1, 1))).unwrap_or_else(|| panic!("{kind} has no blank"));
            assert_eq!((found.near, found.path.file_stem().unwrap().to_str().unwrap()), (Match::Blank, format!("blank-{kind}").as_str()));
        }
        for l in &p.links { if let Some((_, kind)) = &l.kind { assert_eq!(of(&l.to), kind.as_str(), "{}", l.to) } }
    }
}
