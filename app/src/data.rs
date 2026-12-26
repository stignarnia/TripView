//! What the screens show, worked out from the records.
use anyhow::Result;
use jiff::civil::{Date, DateTime};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::PathBuf};
use tripview_core::{Files, Moment, Record, Store, airports::distance, kinds::{self, KINDS, ME, Shape, TRAVELLER, Type}};

pub type Spot = (f64, f64);

pub struct Trip {
    pub id: String, pub name: String, pub start: Option<Date>, pub end: Option<Date>, pub owner: String, pub people: Vec<String>,
    /// In order of time.
    pub items: Vec<String>,
    pub guessed: bool, pub spot: Option<Spot>, pub picture: Option<PathBuf>,
}
pub struct Data { records: BTreeMap<String, Record>, pub trips: Vec<Trip>, pub people: Vec<String>, files: Files, folder: PathBuf, logos: BTreeMap<String, String> }

pub struct Line { pub name: String, pub value: String, pub source: String, pub others: Vec<(String, String)>, pub link: Option<String> }
pub struct Section { pub name: String, pub lines: Vec<Line> }
#[derive(Default, Debug, PartialEq)]
pub struct Count { pub trips: usize, pub flights: usize, pub km: f64, pub airports: usize, pub airlines: usize }

pub fn date(d: Date) -> String { d.strftime("%-d %b %Y").to_string() }
/// "28 Jul – 6 Aug 2026"
pub fn span(a: Option<Date>, b: Option<Date>) -> String {
    match (a, b) {
        (Some(a), Some(b)) if a == b => date(a),
        (Some(a), Some(b)) if (a.year(), a.month()) == (b.year(), b.month()) => format!("{} – {}", a.day(), date(b)),
        (Some(a), Some(b)) if a.year() == b.year() => format!("{} – {}", a.strftime("%-d %b"), date(b)),
        (Some(a), Some(b)) => format!("{} – {}", date(a), date(b)),
        (a, b) => a.or(b).map_or("No date".into(), date),
    }
}
pub fn time(t: DateTime) -> String { t.strftime("%H:%M").to_string() }
fn length(m: u64) -> String { match (m / 60, m % 60) { (0, m) => format!("{m} min"), (h, 0) => format!("{h} h"), (h, m) => format!("{h} h {m} min") } }
fn some(n: usize, one: &str) -> Option<String> { (n > 0).then(|| format!("{n} {one}{}", if n == 1 { "" } else { "s" })) }
fn source(s: &str) -> String { match s { "me" => "You".into(), "kayak" => "KAYAK".into(), "byair" => "byAir".into(), "guess" => "Worked out".into(), "airports" => "OurAirports".into(), s => s.strip_prefix("live:").unwrap_or(s).into() } }

impl Data {
    pub fn load(folder: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&folder)?;
        let store = Store::open(&folder.join("tripview.db"))?;
        let files = Files::open(folder.join("files"))?;
        Self::from(&store, files, folder)
    }

    pub fn from(store: &Store, files: Files, folder: PathBuf) -> Result<Self> {
        let mut records = BTreeMap::new();
        for k in KINDS { for r in store.all(k.id)? { records.insert(r.id.clone(), r); } }
        let mut d = Self { records, trips: vec![], people: vec![], files, folder, logos: BTreeMap::new() };
        for r in d.records.values() { if let (Some(c), Some(l)) = (r.text("airline_code"), r.text("logo")) { d.logos.insert(c.into(), l.into()); } }

        let mut items: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
        for r in d.records.values().filter(|r| kinds::kind(r.kind()).is_some_and(|k| k.item)) { if let Some(t) = r.text("trip") { items.entry(t).or_default().push(r) } }
        let mut trips = Vec::new();
        for t in d.records.values().filter(|r| r.kind() == "trip") {
            let mut own = items.remove(t.id.as_str()).unwrap_or_default();
            own.sort_by_key(|i| (d.begins(i).map(|m| m.order()), i.id.clone()));
            let day = |f| t.text(f).and_then(|x| x.parse::<Date>().ok());
            let (first, last) = (own.iter().filter_map(|i| d.begins(i)).map(|m| m.local.date()).min(), own.iter().filter_map(|i| d.ends(i)).map(|m| m.local.date()).max());
            let spot = t.text("destination").and_then(|p| d.spot(p)).or_else(|| own.iter().find_map(|i| d.spot(i.text("to").or(i.text("place"))?)));
            trips.push(Trip {
                name: t.text("name").unwrap_or("Trip").into(), start: day("start").or(first), end: day("end").or(last), owner: t.text("owner").unwrap_or(ME).into(),
                people: t.members("people").map(Into::into).collect(), guessed: t.get("guessed") == Some(&Value::Bool(true)), spot,
                picture: t.text("cover").and_then(|f| d.path(f)).or_else(|| own.iter().find_map(|i| d.path(i.text("picture")?))),
                items: own.iter().map(|i| i.id.clone()).collect(), id: t.id.clone(),
            });
        }
        trips.sort_by(|a, b| (b.start, &b.id).cmp(&(a.start, &a.id)));
        d.trips = trips;
        let mut people: Vec<_> = d.records.values().filter(|r| r.kind() == "person").map(|r| (r.id != ME, r.id == kinds::UNNAMED, std::cmp::Reverse(d.trips_of(&r.id).len()), r.id.clone())).collect();
        people.sort(); d.people = people.into_iter().map(|p| p.3).collect();
        Ok(d)
    }

    pub fn get(&self, id: &str) -> Option<&Record> { self.records.get(id) }
    pub fn trip(&self, id: &str) -> Option<&Trip> { self.trips.iter().find(|t| t.id == id) }
    pub fn spot(&self, place: &str) -> Option<Spot> { let at = self.get(place)?.get("at")?.as_array()?; Some((at.first()?.as_f64()?, at.get(1)?.as_f64()?)) }
    /// Where a file lies on this device, if it does.
    pub fn path(&self, file: &str) -> Option<PathBuf> { let p = self.folder.join("files").join(file.strip_prefix("file:")?); p.exists().then_some(p) }
    /// The mark of the airline or company. byAir has none, so another flight of the same airline lends its own.
    pub fn logo(&self, item: &Record) -> Option<PathBuf> { self.path(item.text("logo").or_else(|| self.logos.get(item.text("airline_code")?).map(String::as_str))?) }
    pub fn person(&self, id: &str) -> String { self.get(id).and_then(|r| r.text("name")).unwrap_or("Someone").into() }
    pub fn trips_of<'a>(&'a self, person: &'a str) -> Vec<&'a Trip> { self.trips.iter().filter(|t| t.owner == person || t.people.iter().any(|p| p == person)).collect() }
    pub fn shape(&self, r: &Record) -> Shape { kinds::kind(r.kind()).map_or(Shape::None, |k| k.shape) }
    pub fn begins(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "departs" } else { "arrives" }) }
    pub fn ends(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "arrives" } else { "departs" }) }
    /// From, to. A stay is in one place.
    pub fn ends_at(&self, r: &Record) -> (Option<Spot>, Option<Spot>) { let s = |f| r.text(f).and_then(|p| self.spot(p)); if self.shape(r) == Shape::Journey { (s("from"), s("to")) } else { (s("place"), None) } }

    /// The city of an airport, or the name of any other place.
    pub fn town(&self, place: &str) -> String {
        let Some(p) = self.get(place) else { return "?".into() };
        let city = if p.text("code").is_some() { p.text("city") } else { None };
        city.or(p.text("name")).unwrap_or("?").into()
    }
    pub fn code(&self, place: &str) -> Option<&str> { self.get(place)?.text("code") }

    pub fn title(&self, r: &Record) -> String {
        if self.shape(r) == Shape::Journey && r.kind() != "car" { let t = |f| r.text(f).map_or("?".into(), |p| self.town(p)); return format!("{} → {}", t("from"), t("to")) }
        r.text("name").unwrap_or(kinds::kind(r.kind()).map_or("Item", |k| k.name)).into()
    }
    pub fn subtitle(&self, r: &Record) -> String {
        let words: Vec<String> = match r.kind() {
            "stay" => vec![r.get("nights").and_then(|n| some(n.as_u64()? as usize, "night")), self.ends(r).map(|m| format!("until {}", m.local.strftime("%a %-d %b, %H:%M")))],
            "car" => vec![r.text("car_type").or(r.text("details")).map(Into::into), self.ends(r).map(|m| format!("until {}", m.local.strftime("%a %-d %b, %H:%M")))],
            "activity" | "note" => vec![r.text("place").map(|p| self.town(p)), self.ends(r).map(|m| format!("until {}", m.local.strftime("%a %-d %b, %H:%M")))],
            _ => vec![r.text("number").map(Into::into), r.text("airline").or(r.text("company")).map(Into::into), self.minutes(r).map(length)],
        }.into_iter().flatten().collect();
        words.join(" · ")
    }
    pub fn minutes(&self, r: &Record) -> Option<u64> {
        let real = self.begins(r)?.instant().zip(self.ends(r)?.instant()).map(|(a, b)| b.duration_since(a).as_secs() / 60).filter(|m| *m > 0);
        real.map(|m| m as u64).or_else(|| r.get("minutes")?.as_u64())
    }
    /// "2 flights · 1 stay"
    pub fn contents(&self, t: &Trip) -> String {
        KINDS.iter().filter(|k| k.item).filter_map(|k| some(t.items.iter().filter(|i| self.get(i).is_some_and(|r| r.kind() == k.id)).count(), &k.name.to_lowercase())).map(|s| s.replace("activitys", "activities").replace("buss", "buses").replace("ferrys", "ferries")).collect::<Vec<_>>().join(" · ")
    }
    /// Flights already flown: how many, how far, and where.
    pub fn count(&self, person: &str, today: Date) -> Count {
        let trips = self.trips_of(person);
        let mut c = Count { trips: trips.iter().filter(|t| t.start.is_some_and(|s| s <= today)).count(), ..Default::default() };
        let (mut airports, mut airlines) = (BTreeSet::new(), BTreeSet::new());
        for f in trips.iter().flat_map(|t| &t.items).filter_map(|i| self.get(i)).filter(|r| r.kind() == "flight" && r.get("cancelled").is_none() && r.members("people").any(|p| p == person)) {
            if self.begins(f).is_none_or(|m| m.local.date() > today) { continue }
            c.flights += 1;
            for e in ["from", "to"] { airports.extend(f.text(e)) } airlines.extend(f.text("airline_code"));
            if let (Some(a), Some(b)) = self.ends_at(f) { c.km += distance(a.into(), b.into()) }
        }
        (c.airports, c.airlines) = (airports.len(), airlines.len());
        c
    }

    fn write(&self, v: &Value, is: Type) -> Option<String> {
        Some(match (is, v) {
            (Type::Raw | Type::Point | Type::Set(_), _) => return None,
            (Type::Moment, v) => serde_json::from_value::<Moment>(v.clone()).ok()?.local.strftime("%a %-d %b %Y, %H:%M").to_string(),
            (Type::Date, Value::String(s)) => s.parse().map_or(s.clone(), date),
            (Type::Minutes, v) => length(v.as_u64()?),
            (Type::Money, v) => format!("{} {}", v["amount"], v["currency"].as_str()?),
            (Type::Of("file"), Value::String(_)) => return None,
            (Type::Of("place"), Value::String(p)) => { let t = self.town(p); match self.code(p) { Some(c) => format!("{t} ({c})"), None => t } }
            (Type::Of(_), Value::String(r)) => self.get(r).and_then(|r| r.text("name").or(r.text("code"))).map(Into::into)?,
            (_, Value::Bool(b)) => if *b { "Yes" } else { "No" }.into(),
            (_, Value::String(s)) if s.is_empty() => return None,
            (_, Value::String(s)) => s.clone(),
            (_, v) => v.to_string(),
        })
    }
    fn line(&self, r: &Record, key: &str, name: &str, is: Type) -> Option<Line> {
        let value = self.write(r.get(key)?, is)?;
        let link = match is { Type::Link => Some(value.clone()).filter(|v| v.starts_with("https://") || v.starts_with("http://")), Type::Phone => Some(format!("tel:{}", value.replace(' ', ""))), Type::Email => Some(format!("mailto:{value}")), _ => None };
        let mut others: Vec<(String, String)> = r.disputed(key).iter().filter_map(|s| Some((source(&s.source.0), self.write(&s.value, is)?))).filter(|o| o.1 != value).collect(); others.dedup();
        Some(Line { name: name.into(), value, source: source(&r.said(key)[0].source.0), others, link })
    }
    /// Everything known about a record, in the order its kind gives. What no kind describes comes last.
    pub fn sections(&self, r: &Record) -> Vec<Section> {
        let Some(kind) = kinds::kind(r.kind()) else { return vec![] };
        let mut out: Vec<Section> = Vec::new();
        let mut add = |section: &str, line: Line| match out.iter_mut().find(|s| s.name == section) { Some(s) => s.lines.push(line), None => out.push(Section { name: section.into(), lines: vec![line] }) };
        for f in kind.fields.iter().filter(|f| !matches!(f.is, Type::Of("trip" | "booking"))) {
            if f.is == Type::Set("person") {
                for p in r.members("people") {
                    let facts: Vec<Line> = TRAVELLER.iter().filter_map(|t| self.line(r, &format!("people/{p}/{}", t.key), t.name, t.is)).collect();
                    add(f.section, Line { name: self.person(p), value: facts.iter().map(|l| format!("{} {}", l.name.to_lowercase(), l.value)).collect::<Vec<_>>().join(" · "), source: String::new(), others: facts.into_iter().flat_map(|l| l.others).collect(), link: None })
                }
            } else if let Some(l) = self.line(r, f.key, f.name, f.is) { add(f.section, l) }
        }
        for k in r.fields().filter(|k| !k.contains('/') && !kind.fields.iter().any(|f| f.key == *k)) { if let Some(l) = self.line(r, k, k, Type::Text) { add("Other", l) } }
        for n in r.fields().filter_map(|k| Some((k, k.strip_prefix("loyalty/")?))) { if let Some(l) = self.line(r, n.0, n.1, Type::Code) { add("Loyalty", l) } }
        out
    }
    /// Emails and papers of an item and its booking: id, name.
    pub fn papers(&self, r: &Record) -> Vec<(String, String)> {
        let booking = r.text("booking").and_then(|b| self.get(b));
        [Some(r), booking].into_iter().flatten().flat_map(|r| r.members("files")).collect::<BTreeSet<_>>().into_iter().filter_map(|f| { let r = self.get(f)?; Some((f.to_string(), r.text("name").unwrap_or("Document").to_string())) }).collect()
    }
    /// A copy under a name that other programs understand.
    pub fn open(&self, file: &str) -> Result<Option<PathBuf>> {
        let Some(bytes) = self.files.get(file)? else { return Ok(None) };
        let end = match self.get(file).and_then(|r| r.text("type")) { Some("application/pdf") => "pdf", Some("text/html") => "html", Some("text/calendar") => "ics", Some("image/png") => "png", Some("image/jpeg") => "jpg", _ => "bin" };
        let folder = self.folder.join("opened"); std::fs::create_dir_all(&folder)?;
        let path = folder.join(format!("{}.{end}", &file[5..21])); std::fs::write(&path, bytes)?;
        Ok(Some(path))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;
    use tripview_core::Source;
    /// Invented trips.
    pub fn sample() -> Data {
        let mut s = Store::in_memory().unwrap();
        let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
        s.edit(&Source::byair(), |e| { e.set("flight:1", "number", "XX 9")?; e.set("flight:1", "people/person:me/seat", "1A") }).unwrap();
        s.edit(&Source::kayak(), |e| {
            for (p, code, city, x, y) in [("place:a", "OSL", "Oslo", 11.1, 60.2), ("place:b", "NRT", "Tokyo", 140.4, 35.8)] { e.set(p, "code", code)?; e.set(p, "city", city)?; e.set(p, "at", json!([x, y]))? }
            e.set("person:me", "name", "Ann Reed")?; e.set("person:bob", "name", "Bob Stone")?;
            e.set("trip:1", "name", "Tokyo")?; e.set("trip:1", "start", "2030-03-01")?; e.set("trip:1", "end", "2030-03-09")?; e.set("trip:1", "people/person:me", true)?; e.set("trip:1", "people/person:bob", true)?;
            for (k, v) in [("trip", json!("trip:1")), ("number", json!("XX 1")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", at("2030-03-01T12:00", "Europe/Oslo")), ("arrives", at("2030-03-02T08:00", "Asia/Tokyo")), ("people/person:me", json!(true)), ("later", json!("new"))] { e.set("flight:1", k, v)? }
            for (k, v) in [("trip", json!("trip:1")), ("name", json!("Inn")), ("arrives", at("2030-03-02T15:00", "Asia/Tokyo")), ("nights", json!(7))] { e.set("stay:1", k, v)? }
            Ok(())
        }).unwrap();
        let dir = std::env::temp_dir().join(format!("tripview-app-test-{}", std::process::id()));
        Data::from(&s, Files::open(dir.join("files")).unwrap(), dir).unwrap()
    }
    #[test]
    fn a_trip_is_put_together() {
        let d = sample();
        let t = d.trip("trip:1").unwrap();
        assert_eq!((t.items.join(" "), d.contents(t), span(t.start, t.end)), ("flight:1 stay:1".into(), "1 flight · 1 stay".into(), "1 – 9 Mar 2030".into()));
        let f = d.get("flight:1").unwrap();
        assert_eq!((d.title(f), d.minutes(f)), ("Oslo → Tokyo".into(), Some(720))); // the clocks differ by eight hours
        assert_eq!(d.people, [ME, "person:bob"]);
    }
    #[test]
    fn every_field_is_shown_with_its_source_and_what_others_say() {
        let d = sample();
        let s = d.sections(d.get("flight:1").unwrap());
        let find = |n: &str| s.iter().flat_map(|s| &s.lines).find(|l| l.name == n).unwrap();
        let n = find("Flight");
        assert_eq!((n.value.as_str(), n.source.as_str(), &n.others[..]), ("XX 1", "KAYAK", &[("byAir".to_string(), "XX 9".to_string())][..]));
        assert_eq!((find("Ann Reed").value.as_str(), find("later").value.as_str()), ("seat 1A", "new"));
    }
    #[test]
    fn only_flights_already_flown_count_and_only_for_who_was_on_them() {
        let d = sample();
        assert_eq!(d.count(ME, "2030-02-01".parse().unwrap()), Count::default());
        let c = d.count(ME, "2030-04-01".parse().unwrap());
        assert_eq!((c.trips, c.flights, c.airports), (1, 1, 2)); assert!((8300. ..8500.).contains(&c.km), "{}", c.km);
        assert_eq!(d.count("person:bob", "2030-04-01".parse().unwrap()).flights, 0);
    }
}
