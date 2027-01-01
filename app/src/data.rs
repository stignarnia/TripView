//! What the screens show, worked out from the records.
use crate::{airlines::{self, Found}, archive, live, logos::Logos, places, track, planes::{Match, Picture, Pictures}, seats::{self, Cabin}, words::{count, date, day, moment, say, short_moment, t}};
use anyhow::Result;
use jiff::civil::Date;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet, HashMap}, path::PathBuf, sync::{Arc, Mutex}};
use tripview_core::{Files, Moment, Record, Store, airports::{self, distance}, kinds::{self, KINDS, ME, Shape, TRAVELLER, Type}};

pub type Spot = (f64, f64);

/// One way from here to there: a flight, or several with changes between them.
pub type Way = Vec<String>;

pub use crate::years::Year;
pub struct Trip {
    /// The year on the server it lies in, if it is not on this device: then only what is said here is known.
    pub away: Option<String>,
    pub id: String, pub name: String, pub start: Option<Date>, pub end: Option<Date>, pub owner: String, pub people: Vec<String>,
    /// In order of time.
    pub items: Vec<String>,
    /// The same, with connecting flights and trains put together.
    pub ways: Vec<Way>,
    pub picture: Option<PathBuf>,
}
pub struct Data { pub(crate) records: BTreeMap<String, Record>, pub trips: Vec<Trip>, /** Years that are not here. */ pub years: Vec<Year>, /** Trips that are here, but are counted with such a year. */ pub summed: BTreeSet<String>, pub people: Vec<String>, files: Files, folder: PathBuf, pictures: Arc<Pictures>, /** Seat maps. */ cabins: Arc<Pictures>, /** What `cabins` found for each flight. */ found: Mutex<HashMap<String, Aboard>>, pub logos: Logos }

/// `of`: the fields this line shows, so that a test can tell whether any is missing.
#[derive(Default)]
pub struct Line { pub name: String, pub value: String, pub link: Option<String>, pub picture: Option<PathBuf>, pub of: Vec<(String, String)> }
/// What a document can be, in the order they are shown: how it is kept, and its name.
pub const SORTS: &[(&str, &str)] = &[("boarding", "Boarding pass"), ("booking", "Booking"), ("insurance", "Insurance"), ("visa", "Visa"), ("other", "Something else")];
/// The airports with a star: a field for each, so that two devices can each add one.
pub const FAVOURITES: &str = "setting:favourites";
/// What to be reminded of: `key` is the same for the same thing, so that it is said once.
#[derive(Debug, PartialEq)]
pub struct Reminder { pub key: String, pub item: String, pub text: &'static str, pub minutes: i64 }
/// A document, or what came attached to the one above it.
pub struct Paper { pub id: String, pub name: String, pub about: String, pub attached: bool, /// Sorted by the user, or an email.
    #[cfg(test)] pub sort: Option<&'static str>, pub picture: Option<PathBuf> }
pub struct Section { pub name: String, pub lines: Vec<Line> }
#[derive(Default, Debug, PartialEq)]
pub struct Count { pub trips: usize, pub flights: usize, pub km: f64, pub airports: usize, pub airlines: usize }

/// One end of a journey, with how it went. `late`: minutes after the plan, less than none if early.
#[derive(Debug, Default)]
pub struct End {
    /// The airport, where it is one that is known.
    pub airport: Option<String>, pub code: Option<String>, pub town: String, pub date: String, pub planned: Option<String>, pub real: Option<String>, pub late: Option<i64>,
    /// What else is known of the times: name, time, minutes late.
    pub steps: Vec<(String, String, Option<i64>)>,
    /// Gate, terminal and the like: which field, name, value.
    pub signs: Vec<(&'static str, String, String)>,
}
/// Someone on board. The type of seat and the class are as in the data, for a drawing.
#[derive(Default)]
pub struct Rider { pub id: String, pub name: String, pub seat: Option<String>, pub seat_type: Option<String>, pub cabin: Option<String>, pub facts: Vec<Line> }
/// The plane of a flight: only what is known of it, never a guess.
pub struct Plane { /** In years, on the day of the flight. */ pub age: Option<f64>, pub model: Option<String>, pub registration: Option<String>, pub flown: usize, pub picture: Option<Picture> }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Cancelled, Planned, Moving, Done }

/// What the cards of a journey show, and the lists below them do not repeat.
const ON_CARDS: &[&str] = &["number", "purpose", "service", "airline", "operator", "company", "cancelled", "from", "to", "departs", "departs_expected", "departed", "took_off", "boarding", "check_in", "from_gate", "from_terminal", "from_platform",
    "arrives", "arrives_expected", "arrived", "landed", "to_gate", "to_terminal", "to_platform", "belt", "aircraft", "registration"];

pub fn between_days(a: Date, b: Date) -> i32 { a.until(b).map_or(0, |s| s.get_days()) }
/// Minutes from one to the other.
pub fn between(a: &Moment, b: &Moment) -> i64 {
    match (a.instant(), b.instant()) { (Some(a), Some(b)) => b.duration_since(a).as_secs() / 60, _ => b.order().duration_since(a.order()).as_secs() / 60 }
}

/// "1 Mar – 6 Apr 2030"
pub fn span(a: Option<Date>, b: Option<Date>) -> String {
    match (a, b) {
        (Some(a), Some(b)) if a == b => date(a),
        (Some(a), Some(b)) if (a.year(), a.month()) == (b.year(), b.month()) => format!("{} – {}", a.day(), date(b)),
        (Some(a), Some(b)) if a.year() == b.year() => format!("{} – {}", day(a), date(b)),
        (Some(a), Some(b)) => format!("{} – {}", date(a), date(b)),
        (a, b) => a.or(b).map_or(t("No date").into(), date),
    }
}
/// "08:00", or nothing where only the day is known.
pub fn time(m: &Moment) -> String { if m.day_only { String::new() } else { m.local.strftime("%H:%M").to_string() } }
pub fn length(m: u64) -> String { match (m / 60, m % 60) { (0, m) => format!("{m} min"), (h, 0) => format!("{h} h"), (h, m) => format!("{h} h {m:02}") } }
/// "UTC+2"
fn offset(m: &Moment) -> Option<String> {
    let there = jiff::tz::Offset::UTC.to_timestamp(m.local).ok()?.duration_since(m.instant()?).as_secs() / 60;
    let (sign, h, min) = (if there < 0 { '-' } else { '+' }, there.abs() / 60, there.abs() % 60);
    Some(if min == 0 { format!("UTC{sign}{h}") } else { format!("UTC{sign}{h}:{min:02}") })
}
/// Seen as a pin, a sign or an offset, and not as a line of text. Everything else is on some page: a test sees to it.
const DRAWN: &[&str] = &["at", "zone", "logo", "colour"];
/// Fields whose words are always the same few, so that they can be translated.
const FIXED: &[&str] = &["seat_type", "cabin", "purpose", "added_by", "changed_by", "ways", "type", "policies", "title"];

/// What a station is called, without its address and country: "Central, Oslo, Norway" is "Oslo Central".
fn station(name: &str) -> String {
    let (mut plain, mut deep) = (String::new(), 0);
    for c in name.chars() { match c { '(' => deep += 1, ')' => deep -= 1, c if deep == 0 => plain.push(c), _ => {} } }
    let mut parts: Vec<&str> = plain.split(", ").map(str::trim).filter(|p| !p.is_empty()).collect();
    if parts.len() > 1 { parts.pop(); }
    let first = parts.first().copied().unwrap_or(name);
    // What has a number is a street.
    let town = parts.iter().skip(1).rfind(|p| !p.contains(|c: char| c.is_ascii_digit())).copied().filter(|t| !first.contains(t));
    let calm = |s: &str| if s.chars().any(char::is_lowercase) { s.to_string() } else { s.split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_string() + &c.as_str().to_lowercase()) }).collect::<Vec<_>>().join(" ") };
    town.map_or_else(|| calm(first), |t| format!("{} {}", calm(t), calm(first)))
}

/// "Airbus A320 (A320)": the name, and the code of its type.
/// "Airbus A320neo (A20N)" and "Airbus A320neo" are both A20N. The 717 was built in one size only. An A330 that does not say which is shown as the -200: the user wants a picture, not none.
fn type_code(r: &Record) -> Option<&str> { type_of(r.text("aircraft")?) }
fn type_of(aircraft: &str) -> Option<&str> {
    let code = match aircraft.rsplit_once('(') { Some((_, c)) => c.strip_suffix(')')?, None => live::type_named(aircraft)? };
    Some(match code { "B717" => "B712", "A330" => "A332", c => c })
}

/// When it leaves, as far as is known now: to the minute, or not at all.
pub fn leaves(r: &Record) -> Option<jiff::Timestamp> { ["departs_expected", "departs"].iter().find_map(|k| r.moment(k))?.instant() }
/// The seats of a plane, and whether they are only those of a similar one. Or the seat that proves the map wrong, and the day of its flight.
pub type Aboard = Result<Vec<(Cabin, bool)>, (String, Option<Date>)>;
impl Data {
    pub fn from(store: &Store, folder: PathBuf) -> Result<Self> {
        let files = Files::open(folder.join("files"))?;
        let mut records = BTreeMap::new();
        for k in KINDS { for r in store.all(k.id)? { records.insert(r.id.clone(), r); } }
        // What a service said of a flight, where the user has said nothing.
        let said: Vec<_> = records.values().filter(|r| r.kind() == "flight").flat_map(|r| live::SERVICES.iter().filter_map(|s| Some((r.id.clone(), records.get(&live::answer_id(&r.id, s))?.clone())))).collect();
        // And what its track shows, where neither has.
        let said: Vec<_> = said.into_iter().chain(records.values().filter(|r| r.kind() == "flight").filter_map(|r| Some((r.id.clone(), records.get(&track::id(&r.id))?.clone())))).collect();
        for (id, a) in said { if let Some((r, f)) = records.get_mut(&id).zip(a.get("answer").and_then(|v| v["fields"].as_object())) { r.fill(&a, f) } }
        // And where a station or hotel was found, as long as it is called what was asked for.
        let found: Vec<_> = records.values().filter(|r| r.kind() == "place" && r.get("at").is_none()).filter_map(|r| Some((r.id.clone(), records.get(&places::answer_id(&r.id))?.clone()))).collect();
        for (id, a) in found { if let Some((r, v)) = records.get_mut(&id).zip(a.get("answer")) && v["for"] == places::words(r).as_str() && let Some(f) = v["fields"].as_object() { r.fill(&a, f) } }
        let mut d = Self { records, trips: vec![], years: vec![], summed: BTreeSet::new(), people: vec![], files, pictures: Pictures::nearby(), cabins: Pictures::beside("seats"), found: Default::default(), logos: Logos::nearby(), folder };

        let mut items: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
        for r in d.records.values().filter(|r| kinds::kind(r.kind()).is_some_and(|k| k.item)) { if let Some(t) = r.text("trip") { items.entry(t).or_default().push(r) } }
        let mut trips = Vec::new();
        for t in d.records.values().filter(|r| r.kind() == "trip") {
            let mut own = items.remove(t.id.as_str()).unwrap_or_default();
            own.sort_by_key(|i| (d.begins(i).map(|m| m.order()), i.id.clone()));
            let on = |f| t.text(f).and_then(|x| x.parse::<Date>().ok());
            let (first, last) = (own.iter().filter_map(|i| d.begins(i)).map(|m| m.local.date()).min(), own.iter().filter_map(|i| d.ends(i)).map(|m| m.local.date()).max());
            trips.push(Trip {
                away: None,
                name: t.text("name").unwrap_or("Trip").into(), start: on("start").or(first), end: on("end").or(last), owner: t.text("owner").unwrap_or(ME).into(),
                people: t.members("people").map(Into::into).collect(),
                picture: t.text("cover").and_then(|f| d.path(f)).or_else(|| own.iter().find_map(|i| d.path(i.text("picture")?))),
                items: own.iter().map(|i| i.id.clone()).collect(), ways: d.ways(&own), id: t.id.clone(),
            });
        }
        let here = crate::sync::here(store)?;
        d.years = d.records.values().filter(|r| r.kind() == "year").filter_map(crate::years::read).filter(|y| !here.contains(&y.year)).collect();
        // One that is here all the same, though its year is not: it is counted with its year. If the year was taken off this device it is shown as such too, for nobody tells of changes to it.
        let (held, today) = (store.held()?, jiff::ZonedDateTime::now().date());
        for t in d.years.iter().flat_map(|y| &y.trips) { if let Some(r) = d.records.get(&t.id) { let p = tripview_core::parcels::of_trip(r, today); if Some(&p) == t.away.as_ref() { if held.contains(&p) { d.summed.insert(t.id.clone()); } else { trips.retain(|x| x.id != t.id) } } } }
        let shown: BTreeSet<String> = trips.iter().map(|t| t.id.clone()).collect();
        for y in &mut d.years { trips.extend(y.trips.drain(..).filter(|t| !shown.contains(&t.id) && (!d.records.contains_key(&t.id) || !held.contains(&y.year)))) }
        trips.sort_by(|a, b| (b.start, &b.id).cmp(&(a.start, &a.id)));
        d.trips = trips;
        let mut people: Vec<_> = d.records.values().filter(|r| r.kind() == "person").map(|r| (r.id != ME, r.id == kinds::UNNAMED, std::cmp::Reverse(d.trips_of(&r.id).len()), r.id.clone())).collect();
        people.sort(); d.people = people.into_iter().map(|p| p.3).collect();
        Ok(d)
    }

    /// Puts together what one changes in between: the next one leaves from where the last arrived, within a day,
    /// and does not go back to where one has been.
    fn ways(&self, items: &[&Record]) -> Vec<Way> {
        let mut out: Vec<Vec<&Record>> = vec![];
        // The same place, or another airport of the same area, such as Malpensa and Linate, or another station of the same town.
        let meet = |a: &Record, b: &Record| self.apart(a, b).is_some_and(|km| km < if a.kind() == "flight" { 120. } else { 15. });
        for r in items {
            let moves = self.shape(r) == Shape::Journey && r.kind() != "car";
            let before = if moves { out.iter_mut().rfind(|w| self.shape(w[0]) == Shape::Journey && w[0].kind() != "car") } else { None };
            let goes_on = |w: &Vec<&Record>| { let l = w[w.len() - 1]; l.kind() == r.kind() && meet(l, r) && w.iter().all(|x| x.text("from") != r.text("to")) && self.wait(l, r).is_some_and(|m| m < 24 * 60) };
            match before { Some(w) if goes_on(w) => w.push(r), _ => out.push(vec![r]) }
        }
        out.into_iter().map(|w| w.into_iter().map(|r| r.id.clone()).collect()).collect()
    }
    /// Kilometres from where one comes to to where the next one leaves, in a straight line.
    fn apart(&self, a: &Record, b: &Record) -> Option<f64> { let (x, y) = (a.text("to")?, b.text("from")?); if x == y { return Some(0.) } Some(distance(self.spot(x)?.into(), self.spot(y)?.into())) }
    /// Whether one changes from this to that of another kind, such as from a flight to a train: near enough, and within half a day. They stay two journeys.
    pub fn changes_over(&self, a: &Record, b: &Record) -> bool {
        let rides = |r: &Record| self.shape(r) == Shape::Journey && r.kind() != "car";
        a.kind() != b.kind() && rides(a) && rides(b) && self.apart(a, b).is_some_and(|km| km < 120.) && self.wait(a, b).is_some_and(|m| m < 12 * 60)
    }
    /// Minutes between arriving and leaving again.
    pub fn wait(&self, a: &Record, b: &Record) -> Option<u64> { let known = |m: &Moment| !m.day_only; u64::try_from(self.begins(b).filter(known)?.order().duration_since(self.ends(a).filter(known)?.order()).as_secs() / 60).ok() }
    pub fn way(&self, first: &str) -> Vec<&Record> { self.trips.iter().flat_map(|t| &t.ways).find(|w| w[0] == first).into_iter().flatten().filter_map(|i| self.get(i)).collect() }
    /// The whole of it, with the time spent changing.
    pub fn way_minutes(&self, way: &[&Record]) -> Option<u64> { let (a, b) = (self.begins(way.first()?)?.instant()?, self.ends(way.last()?)?.instant()?); u64::try_from(b.duration_since(a).as_secs() / 60).ok() }

    pub fn get(&self, id: &str) -> Option<&Record> { self.records.get(id) }
    pub fn trip(&self, id: &str) -> Option<&Trip> { self.trips.iter().find(|t| t.id == id) }
    pub fn spot(&self, place: &str) -> Option<Spot> { let at = self.get(place)?.get("at")?.as_array()?; Some((at.first()?.as_f64()?, at.get(1)?.as_f64()?)) }
    /// The documents and the track of a thing that are not on this device: of a trip, all that is in it.
    pub fn files_away(&self, id: &str) -> Vec<String> {
        let mut all: Vec<&Record> = self.get(id).into_iter().chain(self.trip(id).into_iter().flat_map(|t| &t.items).filter_map(|i| self.get(i))).collect();
        let more: Vec<&Record> = all.iter().flat_map(|r| [r.text("booking").and_then(|b| self.get(b)), self.get(&track::id(&r.id))]).flatten().collect(); all.extend(more);
        let first: BTreeSet<String> = all.into_iter().flat_map(tripview_core::parcels::files_in).collect();
        let inner: Vec<String> = first.iter().filter_map(|f| self.get(f)).flat_map(tripview_core::parcels::files_in).collect();
        first.into_iter().chain(inner).collect::<BTreeSet<_>>().into_iter().filter(|f| self.files.size(f).is_none()).collect()
    }
    pub fn is_here(&self, file: &str) -> bool { self.files.size(file).is_some() }
    /// Where a file lies on this device, if it does.
    pub fn path(&self, file: &str) -> Option<PathBuf> { let p = self.folder.join("files").join(file.strip_prefix("file:")?); p.exists().then_some(p) }
    /// The airline or company of an item.
    fn company(&self, item: &Record) -> Option<&Record> { self.get(item.text("airline").or(item.text("company"))?) }
    /// Its name, or its code while the name is not known.
    fn called(&self, company: &Record) -> Option<String> { company.text("name").or_else(|| airlines::airline(company.id.strip_prefix("company:")?, None).map(|f| f.name)).or(company.text("code")).map(Into::into) }
    /// The name of an airline we have no line for.
    pub fn called_by_airline(&self, r: &Record) -> Option<String> { self.called(self.company(r)?) }
    /// What is known of the airline of a flight, on that day.
    pub fn airline(&self, r: &Record) -> Option<Found> { if r.kind() != "flight" { return None } airlines::airline(r.text("airline")?.strip_prefix("company:")?, self.begins(r).map(|m| m.local.date())) }
    /// The logo an airline has now, by its code.
    pub fn logo_of(&self, code: &str) -> Option<PathBuf> { self.logos.find(airlines::airline(code, None)?.brand.code, None) }
    /// Who flew it, the airline that sold it too, as far as it is certain: as it is said, else by the tail number, else by the code it flew under.
    pub fn flew(&self, r: &Record) -> Option<Found> {
        let on = self.begins(r).map(|m| m.local.date());
        if let Some(o) = r.text("operator") { return airlines::airline(o.strip_prefix("company:")?, on) }
        let sold = self.airline(r)?;
        let part = |f: &Found| f.brand.code == sold.brand.code && f.name != f.brand.name;
        r.text("registration").zip(on).and_then(|(t, on)| airlines::by_tail(sold.brand.code, t, type_code(r), on))
            .or_else(|| { let n = r.text("number")?; [3, 2].into_iter().filter_map(|k| Some((n.get(..k)?, n.get(k..)?))).filter(|(_, d)| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).find_map(|(c, _)| airlines::airline(c, on).filter(part)) })
            .or(Some(sold).filter(part))
    }
    /// The airline that flew it for the one that sold it: its name and logo. None if they are the same, or if it is not known.
    pub fn operated_by(&self, r: &Record) -> Option<(String, Option<PathBuf>)> {
        if r.kind() != "flight" { return None }
        let said = r.text("operator").and_then(|o| self.get(o));
        let flew = self.flew(r);
        let name = flew.map(|f| f.name.to_string()).or_else(|| self.called(said?))?;
        let sold = self.airline(r).map(|f| f.brand.name.to_string()).or_else(|| self.called_by_airline(r));
        if sold.as_ref() == Some(&name) { return None }
        let on = self.begins(r).map(|m| m.local.date());
        Some((name, match flew { Some(f) => self.logos.find(f.code, on).or_else(|| self.logos.find(f.brand.code, on)), None => said.and_then(|c| self.path(c.text("logo")?)) }))
    }
    /// The number as it is sold: MW 1 is FR 1, for Malta Air flies as Ryanair.
    pub fn number(&self, r: &Record) -> Option<String> {
        let n = r.text("number")?;
        let (Some(f), Some(code)) = (self.airline(r), r.text("airline").and_then(|a| a.strip_prefix("company:"))) else { return Some(n.into()) };
        let digits = [code, "EJU", "EZY", "EZS"].iter().filter_map(|c| n.strip_prefix(c)).find(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
        Some(match digits { Some(d) if f.brand.code.len() == 2 => format!("{}{d}", f.brand.code), _ => n.into() })
    }
    /// For the plane of a flight: that of the one that flew it, not of the one that sold it.
    fn nearest(&self, of: &Pictures, r: &Record) -> Option<Picture> { of.find(self.flew(r).or_else(|| self.airline(r)).map(|f| f.brand.code).or_else(|| r.text("airline")?.strip_prefix("company:")), type_code(r), r.text("registration"), self.begins(r).map(|m| m.local.date())) }
    /// The seats of its plane: more than one where the airline had several such cabins at that time. `now`: the seats on this flight as they are being typed.
    /// A cabin that has not all the seats is not the one. If none has, the maps are wrong for that airline and type: then it is that seat, and the day if it was on another flight.
    pub fn cabins(&self, r: &Record, now: &[String]) -> Aboard {
        let found = { let known = self.found.lock().unwrap().get(&r.id).cloned(); known.unwrap_or_else(|| { let c = self.cabins_of(r); self.found.lock().unwrap().insert(r.id.clone(), c.clone()); c }) };
        let Ok(mut all) = found else { return found };
        for s in now.iter().filter_map(|s| seats::typed(s)) {
            if !all.is_empty() && !all.iter().any(|c| c.0.has(&s)) { return Err((s, None)) }
            all.retain(|c| c.0.has(&s));
        }
        Ok(all)
    }
    /// What the map of its plane says of a seat: window, middle or aisle, and what is special about it. And whether it is the map of that very plane, not of a similar one. If several may be meant, only what they agree on. `now` as for `cabins`.
    pub fn by_map(&self, r: &Record, seat: &str, now: &[String]) -> (Option<&'static str>, Option<Vec<&'static str>>, bool) {
        let (Some(seat), Ok(all)) = (seats::typed(seat), self.cabins(r, now)) else { return (None, None, false) };
        if all.is_empty() || all.iter().any(|c| !c.0.has(&seat)) { return (None, None, false) }
        let (kind, special) = (all[0].0.kind(&seat), all[0].0.special(&seat));
        (kind.filter(|_| all.iter().all(|c| c.0.kind(&seat) == kind)), all.iter().all(|c| c.0.special(&seat) == special).then_some(special), !all.iter().any(|c| c.1))
    }
    /// Without anyone looking at it, only the map of that very plane counts.
    fn map_of(&self, r: &Record, person: &str) -> (Option<&'static str>, Option<Vec<&'static str>>) {
        let now: Vec<String> = r.members("people").filter_map(|p| r.text(&format!("people/{p}/seat"))).map(String::from).collect();
        r.text(&format!("people/{person}/seat")).map_or((None, None), |s| { let (kind, special, sure) = self.by_map(r, s, &now); if sure { (kind, special) } else { (None, None) } })
    }
    /// Window, middle or aisle: as the user said, else by the map. None if nobody knows.
    pub fn seat_type(&self, r: &Record, person: &str) -> Option<String> { r.text(&format!("people/{person}/seat_type")).map(String::from).or_else(|| self.map_of(r, person).0.map(Into::into)) }
    /// What is special about the seat, if anything: the same way.
    pub fn seat_is(&self, r: &Record, person: &str) -> Option<Vec<&'static str>> { r.text(&format!("people/{person}/seat_special")).map(seats::meant).or_else(|| self.map_of(r, person).1) }
    fn cabins_of(&self, r: &Record) -> Aboard {
        if r.kind() != "flight" { return Ok(vec![]) }
        let who = |r: &Record| (self.flew(r).or_else(|| self.airline(r)).map(|f| f.brand.code.to_string()).or_else(|| Some(r.text("airline")?.strip_prefix("company:")?.into())), type_code(r).map(String::from));
        let maps = |r: &Record| { let (a, k) = who(r); self.cabins.all(a.as_deref(), k.as_deref(), r.text("registration"), self.begins(r).map(|m| m.local.date())) };
        let read = |p: &Picture| Some((Cabin::read(&std::fs::read_to_string(&p.path).ok()?)?, p.near != Match::Same));
        let had = |o: &Record| o.members("people").filter_map(|w| seats::typed(o.text(&format!("people/{w}/seat"))?)).collect::<Vec<_>>();
        let (mine, files) = (who(r), maps(r));
        let mut all: Vec<_> = files.iter().filter_map(read).collect();
        if all.is_empty() { return Ok(all) }
        for o in self.records.values().filter(|o| o.id != r.id && o.kind() == "flight" && who(o) == mine) {
            let seats = had(o);
            if seats.is_empty() || maps(o).iter().map(|p| &p.path).ne(files.iter().map(|p| &p.path)) { continue }
            let on = self.begins(o).map(|m| m.local.date());
            if let Some(s) = seats.iter().find(|s| !all.iter().any(|c| c.0.has(s))) { return Err((s.clone(), on)) }
            // The same plane, so the same cabin.
            if r.text("registration").is_some() && o.text("registration") == r.text("registration") && all.iter().any(|c| seats.iter().all(|s| c.0.has(s))) { all.retain(|c| seats.iter().all(|s| c.0.has(s))) }
        }
        Ok(all)
    }
    /// Its type, without the livery of any airline.
    pub fn bare(&self, r: &Record) -> Option<Picture> { self.pictures.bare(type_code(r)?) }
    pub fn plane(&self, r: &Record) -> Option<Plane> {
        if r.kind() != "flight" { return None }
        let (aircraft, registration) = (r.text("aircraft"), r.text("registration"));
        let flown = registration.map_or(0, |n| self.records.values().filter(|o| o.id != r.id && o.kind() == "flight" && o.text("registration") == Some(n) && o.members("people").any(|p| p == ME)).count());
        let picture = self.nearest(&self.pictures, r);
        if aircraft.is_none() && registration.is_none() { return None }
        Some(Plane { age: self.age(r), model: aircraft.map(|a| a.split(" (").next().unwrap_or(a).into()), registration: registration.map(Into::into), flown, picture })
    }
    /// How many years the plane had flown on the day of this flight.
    pub fn age(&self, r: &Record) -> Option<f64> {
        let since: Date = self.get(&live::plane_id(r.text("registration")?))?.get("answer")?["since"].as_str()?.parse().ok()?;
        // A plane younger than its flight is another one that has the number today.
        Some(since.until(self.begins(r)?.local.date()).ok()?.get_days() as f64 / 365.25).filter(|a| *a >= 0.)
    }
    /// Every flight, in a trip or in none. Not those of a trip that is gone.
    pub fn flights(&self) -> impl Iterator<Item = &Record> { self.records.values().filter(|r| r.kind() == "flight" && r.text("trip").is_none_or(|t| self.trip(t).is_some())) }
    /// The flights that left from there within three hours of that moment.
    pub fn near_in_time<'a>(&'a self, from: &'a str, at: jiff::Timestamp) -> impl Iterator<Item = &'a Record> { self.flights().filter(move |r| r.text("from") == Some(from) && ["took_off", "departed", "departs_expected", "departs"].iter().find_map(|k| r.moment(k)?.instant()).is_some_and(|t| t.duration_since(at).as_secs().abs() < 3 * 3600)) }
    /// A tail number nobody has looked up yet.
    pub fn plane_unknown(&self) -> Option<&str> {
        self.records.values().filter(|r| r.kind() == "flight").filter_map(|r| r.text("registration")).find(|t| self.get(&live::plane_id(t)).is_none())
    }
    /// Whether it is this service's turn to be asked about a flight. `on`: all that can be asked now, for they share the work.
    pub fn due(&self, r: &Record, shop: &live::Shop, on: &[&live::Shop], now: jiff::Timestamp, pressed: bool) -> bool {
        if self.is_told_by_others(&r.id) { return false }
        let known = |s: &str| self.get(&live::answer_id(&r.id, s));
        let pace = live::pace(shop, on);
        // The one that followed it to the end has said what there is.
        if !shop.today && live::late(r, now) && known("skylink").and_then(|a| a.get("answer")).is_some_and(|a| a["final"] == true) { return false }
        if pressed { live::wanted_now(r, known(shop.service), now, pace) } else { live::next_question(r, known(shop.service), now, pace).is_some_and(|t| t <= now) }
    }
    /// The flight to ask the service about now: of those that are due, the one that leaves first.
    pub fn to_ask(&self, now: jiff::Timestamp, shop: &live::Shop, on: &[&live::Shop], pressed: bool) -> Option<&Record> {
        self.flights()
            .filter(|r| self.due(r, shop, on, now, pressed)).min_by_key(|r| (live::late(r, now), self.begins(r).map(|m| m.order())))
    }
    /// The flight of a trip that is in the air now and whose plane is known, the user's own first: that is shown on the first page.
    pub fn in_the_air(&self, now: jiff::Timestamp) -> Option<&Record> {
        self.flights().filter(|r| r.text("trip").is_some() && r.text("registration").is_some() && self.state(&[r], now) == State::Moving)
            .min_by_key(|r| (!r.members("people").any(|p| p == ME), self.begins(r).map(|m| m.order())))
    }
    /// Whether it leaves within a day: then its page has the button to where its plane is.
    pub fn is_soon(&self, r: &Record, now: jiff::Timestamp) -> bool { r.kind() == "flight" && self.state(&[r], now) == State::Planned && leaves(r).is_some_and(|t| t.duration_since(now).as_secs() < 24 * 3600) }
    /// Flights that landed not long ago: their track is still at hand, and is fetched without being asked for.
    pub fn landed(&self, now: jiff::Timestamp) -> impl Iterator<Item = &Record> {
        self.records.values().filter(move |r| r.kind() == "flight" && self.state(&[r], now) == State::Done && self.ends(r).is_some_and(|m| now.duration_since(m.order()).as_secs() < track::AT_HAND))
    }
    /// What the track of a flight is found by. None: it is not known by which plane it was, or when, or where.
    pub fn way_of(&self, r: &Record) -> Option<track::Leg> { self.way_by(r, r.text("registration")?) }
    /// The same with a plane that is not known: only for the archive, which can tell whose it was if both hours are known.
    pub fn way_unknown(&self, r: &Record) -> Option<track::Leg> { if r.text("registration").is_some() || !["arrived", "arrives_expected", "arrives"].iter().any(|k| r.moment(k).is_some_and(|m| !m.day_only)) { return None } self.airline(r)?; self.way_by(r, "") }
    fn way_by(&self, r: &Record, tail: &str) -> Option<track::Leg> {
        let at = |keys: [&str; 4]| keys.iter().find_map(|k| r.moment(k)?.instant()).map(|t| t.as_second() as f64);
        let leaves = at(["departed", "departs_expected", "departs", "took_off"])?;
        let (from, to) = self.ends_at(r);
        Some(track::Leg { tail: tail.into(), from: from?, to: to.or(from.filter(|_| r.text("to").is_none()))?, leaves, lands: at(["arrived", "arrives_expected", "arrives", "landed"]).unwrap_or(leaves + 3. * 3600.).max(leaves) })
    }
    /// The time zones where it leaves and lands.
    pub fn zones(&self, r: &Record) -> [Option<&str>; 2] { ["from", "to"].map(|k| self.get(r.text(k)?)?.text("zone")) }
    /// The same if the track can be asked for now, and whether the plane is still flying.
    pub fn leg(&self, r: &Record, now: jiff::Timestamp) -> Option<(track::Leg, bool)> {
        if r.kind() != "flight" { return None }
        let flying = match self.state(&[r], now) { State::Moving => true, State::Done => false, _ => return None };
        let (leg, now) = (self.way_of(r)?, now.as_second());
        if now - leg.leaves as i64 > track::AT_HAND { return None }
        // A little after landing, when it is at the gate. One that was not there is looked for again.
        if !flying {
            if now < leg.lands as i64 + 1800 { return None }
            let a = self.get(&track::id(&r.id)).and_then(|a| a.get("answer"));
            if a.is_some_and(|a| a["file"].is_string() || a["asked"].as_str().and_then(|t| t.parse::<jiff::Timestamp>().ok()).is_some_and(|t| now - t.as_second() < 2 * 3600)) { return None }
        }
        Some((leg, flying))
    }
    /// A flight that is long over and has no track, for the archive: the one on the page first, then the last flown. Each is looked for once, unless its plane or its time was corrected since.
    pub fn to_dig(&self, page: Option<&str>, now: jiff::Timestamp) -> impl Iterator<Item = (&Record, track::Leg)> {
        let now_s = now.as_second() as f64;
        let mut all: Vec<_> = self.flights().filter(|r| r.text("to").is_some() && self.state(&[r], now) == State::Done).filter_map(|r| Some((r, self.way_of(r).or_else(|| self.way_unknown(r))?)))
            .filter(|(r, l)| l.leaves > archive::SINCE && l.lands + archive::PUBLISHED < now_s && self.get(&track::id(&r.id)).and_then(|a| a.get("answer")).is_none_or(|a| !a["file"].is_string() && a["archive"].as_str() != Some(&l.sought()))).collect();
        all.sort_by(|a, b| (Some(b.0.id.as_str()) == page).cmp(&(Some(a.0.id.as_str()) == page)).then(b.1.leaves.total_cmp(&a.1.leaves)));
        all.into_iter()
    }
    /// The numbers to ask about it under.
    pub fn known_as(&self, r: &Record, shop: &live::Shop) -> Vec<String> {
        let known = self.get(&live::answer_id(&r.id, shop.service)).and_then(|a| a.get("answer")?["as"].as_str());
        live::numbers(r.text("number").unwrap_or_default(), self.airline(r).map(|f| f.brand.code), known)
    }
    /// What the service itself said last of the units left: how many, of how many, until when, and when it said so. None: it never did, or they were renewed since.
    pub fn told(&self, shop: &live::Shop, now: jiff::Timestamp) -> Option<(u64, u64, Option<jiff::Timestamp>, jiff::Timestamp)> {
        let v = self.get(&live::said_id(shop))?.get("said")?;
        let at = |k: &str| v[k].as_str()?.parse::<jiff::Timestamp>().ok();
        let (until, asked) = (at("until"), at("asked")?);
        // Without a day for the renewal, it holds for the month in which it was said.
        let month = |t: jiff::Timestamp| t.to_zoned_datetime(jiff::tz::TimeZone::UTC).strftime("%Y-%m").to_string();
        if until.map_or(month(asked) != month(now), |u| u <= now) { return None }
        Some((v["left"].as_u64()?, v["of"].as_u64().unwrap_or(shop.month), until, asked))
    }
    /// Units used, and how many there are, to know whether to ask: as the service says, and only until it does by the app's own count, which is not for showing.
    pub fn spent(&self, shop: &live::Shop, month: &str, now: jiff::Timestamp) -> (u64, u64) {
        if let Some((left, of, ..)) = self.told(shop, now) { return (of.saturating_sub(left), of) }
        let Some(b) = self.get(&live::budget_id(shop, month)) else { return (0, shop.month) };
        (b.fields().filter(|f| f.starts_with("calls/")).filter_map(|f| b.get(f)?.as_u64()).sum(), b.get("limit").and_then(Value::as_u64).unwrap_or(shop.month))
    }
    /// Whether a service may still be asked about this flight. A third of the month is left to the flights still to come.
    pub fn room(&self, r: &Record, shop: &live::Shop, month: &str, now: jiff::Timestamp) -> bool {
        let ((own, most), (spent, limit)) = (self.spent(shop, month, now), self.purse(shop, month, now));
        own + shop.cost * self.known_as(r, shop).len() as u64 <= most &&
        spent + shop.cost * self.known_as(r, shop).len() as u64 <= if live::late(r, now) { limit - limit / 3 } else { limit }
    }
    /// The keys there are, in the order they are to be asked: of several shops of one service, first the one that is renewed soonest, for what is left there is lost then, else the one with the most left.
    pub fn in_turn(&self, now: jiff::Timestamp) -> Vec<live::Key> {
        let mut all: Vec<live::Key> = vec![];
        for k in live::SHOPS.iter().filter_map(|s| live::Key::read(self.get(&live::key_id(s))?.text("value")?)) { if !all.iter().any(|a| a.shop == k.shop) { all.push(k) } }
        all.sort_by_key(|k| { let told = self.told(k.shop(), now); (live::SERVICES.iter().position(|s| *s == k.shop().service), told.and_then(|t| t.2).unwrap_or(jiff::Timestamp::MAX), std::cmp::Reverse(told.map_or(0, |t| t.0))) });
        all
    }
    /// The shops of the same service that there is a key for, and this one.
    fn beside(&self, shop: &live::Shop) -> Vec<&'static live::Shop> { let keys = self.in_turn(jiff::Timestamp::UNIX_EPOCH); live::SHOPS.iter().filter(|s| s.service == shop.service && (s.name == shop.name || keys.iter().any(|k| k.shop().name == s.name))).collect() }
    /// Units used and how many there are, in all shops of that service together.
    fn purse(&self, shop: &live::Shop, month: &str, now: jiff::Timestamp) -> (u64, u64) { self.beside(shop).into_iter().map(|s| self.spent(s, month, now)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)) }
    /// Why a service is not asked: nothing is left, or what is left, the last third, is kept for flights to come. A number only where the service itself said one.
    pub fn why_not(&self, shop: &live::Shop, month: &str, now: jiff::Timestamp) -> String {
        let all = self.beside(shop);
        if all.iter().all(|s| { let (n, of) = self.spent(s, month, now); n + s.cost > of }) { return say("{}: no requests left this month", &[shop.service_name()]) }
        let told: Vec<_> = all.iter().filter_map(|s| self.told(s, now)).collect();
        let (left, of) = told.iter().fold((0, 0), |a, t| (a.0 + t.0, a.1 + t.1));
        if told.len() == all.len() { say("Not requested: {} has {} of {} requests left, reserved for upcoming flights", &[shop.service_name(), &left.to_string(), &of.to_string()]) } else { say("Not requested: remaining {} requests are reserved for upcoming flights", &[shop.service_name()]) }
    }
    /// How often AeroDataBox can still be asked something that costs that much, all its keys together, without the last third, and the key to ask with. The last: whether the services themselves said the numbers. None: there is no key.
    pub fn times_left(&self, cost: u64, month: &str, now: jiff::Timestamp) -> Option<(u64, live::Key, bool)> {
        let keys: Vec<_> = self.in_turn(now).into_iter().filter(|k| k.shop().service == "aerodatabox").collect();
        let left = |k: &live::Key| { let (n, of) = self.spent(k.shop(), month, now); of.saturating_sub(n) };
        let first = keys.iter().find(|k| left(k) >= cost).or(keys.first())?.clone();
        let (n, of) = self.purse(first.shop(), month, now);
        Some(((of - of / 3).saturating_sub(n).checked_div(cost)?.min(keys.iter().map(|k| left(k) / cost).sum()), first, keys.iter().all(|k| self.told(k.shop(), now).is_some())))
    }
    /// Whether plenty is left, for what is not about a flight: in all shops of the service together, and something in this one.
    pub fn spare(&self, shop: &live::Shop, month: &str, now: jiff::Timestamp) -> bool { let ((own, most), (n, of)) = (self.spent(shop, month, now), self.purse(shop, month, now)); own + shop.cost <= most && n + of / 3 < of }
    /// What these fields say in all things of a kind, or of any, and how often.
    pub fn used(&self, kind: &str, fields: &[&str]) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for v in self.records.values().filter(|r| kind.is_empty() || r.kind() == kind).flat_map(|r| fields.iter().filter_map(|f| r.text(f))) { *out.entry(v.to_string()).or_default() += 1 }
        out
    }
    /// The currency of every price there is.
    pub fn prices(&self) -> impl Iterator<Item = &str> { self.records.values().filter_map(|r| r.get("price")?["currency"].as_str()) }
    /// Why one travels: said of the whole trip.
    pub fn purpose<'a>(&'a self, r: &'a Record) -> Option<&'a str> { r.text("purpose").or_else(|| self.get(r.text("trip")?)?.text("purpose")) }
    pub fn logo(&self, item: &Record) -> Option<PathBuf> {
        // From `logos/`. A company that is not there has its own in the data.
        match self.airline(item) { Some(f) => self.logos.find(f.brand.code, self.begins(item).map(|m| m.local.date())), None => { let c = self.company(item)?; c.text("name").and_then(|n| self.logos.on_the_ground(n)).or_else(|| self.path(c.text("logo")?)) } }
    }
    pub fn person(&self, id: &str) -> String {
        if id == kinds::UNNAMED { return t("Unnamed friend").into() }
        self.get(id).and_then(|r| r.text("name")).unwrap_or(t("Someone")).into() }
    pub fn trips_of<'a>(&'a self, person: &'a str) -> Vec<&'a Trip> { self.trips.iter().filter(|t| t.owner == person || t.people.iter().any(|p| p == person)).collect() }
    /// A station by its name, however long it was written.
    pub fn station_called(&self, name: &str) -> Option<&Record> { let short = |n: &str| station(n).to_lowercase(); self.records.values().find(|r| r.kind() == "place" && r.text("type") == Some("station") && r.text("name").is_some_and(|n| n.eq_ignore_ascii_case(name) || short(n) == short(&format!("{name}, x")) )) }
    /// Any place that is not an airport, by the whole of its name.
    pub fn place_called(&self, name: &str) -> Option<&Record> { self.records.values().find(|r| r.kind() == "place" && r.text("code").is_none() && r.text("name").is_some_and(|n| n.eq_ignore_ascii_case(name))).or_else(|| self.station_called(name)) }
    pub fn company_name(&self, id: &str) -> String { self.get(id).and_then(|c| self.called(c)).or_else(|| airlines::airline(id.strip_prefix("company:")?, None).map(|f| f.name.into())).unwrap_or_default() }
    pub fn company_called(&self, name: &str) -> Option<&Record> { self.records.values().find(|r| r.kind() == "company" && r.text("name").is_some_and(|n| n.eq_ignore_ascii_case(name))) }
    pub fn town_or(&self, place: &str, name: &str) -> String { if self.get(place).is_some() { self.town(place) } else { name.into() } }
    pub fn shape(&self, r: &Record) -> Shape { kinds::kind(r.kind()).map_or(Shape::None, |k| k.shape) }
    pub fn begins(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "departs" } else { "arrives" }).or_else(|| r.moment("took_off")) }
    pub fn ends(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "arrives" } else { "departs" }).or_else(|| r.moment("landed")) }
    /// From, to. A stay is in one place.
    pub fn ends_at(&self, r: &Record) -> (Option<Spot>, Option<Spot>) { let s = |f| r.text(f).and_then(|p| self.spot(p)); if self.shape(r) == Shape::Journey { (s("from"), s("to")) } else { (s("place"), None) } }

    /// The city of an airport, or the name of any other place. Where a city has several airports, which one: "Milano Linate".
    pub fn town(&self, place: &str) -> String {
        let city = self.city(place);
        match self.code(place).and_then(airports::which) { Some(w) if !city.contains(w) => format!("{city} {w}"), _ => city }
    }
    /// The same without saying which airport.
    pub fn city(&self, place: &str) -> String {
        let Some(p) = self.get(place) else { return "?".into() };
        let city = if p.text("code").is_some() { p.text("city") } else { None };
        if city.is_none() && p.text("type") == Some("station") { return p.text("name").map_or("?".into(), station) }
        city.or(p.text("name")).unwrap_or("?").into()
    }
    pub fn code(&self, place: &str) -> Option<&str> { self.get(place)?.text("code") }

    pub fn title(&self, r: &Record) -> String {
        if self.shape(r) == Shape::Journey && r.kind() != "car" { let town = |f| r.text(f).map_or("?".into(), |p| self.town(p)); return format!("{} → {}", town("from"), town("to")) }
        if let Some(c) = self.company(r).and_then(|c| self.called(c)).filter(|_| r.kind() == "car") { return c }
        r.text("name").unwrap_or(kinds::kind(r.kind()).map_or("Item", |k| t(k.name))).into()
    }
    pub fn subtitle(&self, r: &Record) -> String {
        let words: Vec<String> = match r.kind() {
            "stay" => vec![self.nights(r).map(|n| count(n, "night")), self.ends(r).map(|m| say("until {}", &[&short_moment(&m)]))],
            "car" => vec![r.text("car_type").or(r.text("details")).map(Into::into), self.ends(r).map(|m| say("until {}", &[&short_moment(&m)]))],
            "activity" | "note" => vec![r.text("place").map(|p| self.town(p)), self.ends(r).map(|m| say("until {}", &[&short_moment(&m)]))],
            _ => vec![Some(self.called_by(r)).filter(|n| !n.is_empty()), r.text("number").filter(|n| self.number(r).as_deref() != Some(n)).map(Into::into), self.minutes(r).map(length)],
        }.into_iter().flatten().collect();
        words.join(" · ")
    }
    fn nights(&self, r: &Record) -> Option<usize> { let (a, b) = (self.begins(r)?.local.date(), self.ends(r)?.local.date()); usize::try_from(a.until(b).ok()?.get_days()).ok().filter(|n| *n > 0) }
    pub fn minutes(&self, r: &Record) -> Option<u64> {
        u64::try_from(self.ends(r)?.instant()?.duration_since(self.begins(r)?.instant()?).as_secs() / 60).ok().filter(|m| *m > 0)
    }
    /// "2 flights · 1 stay"
    pub fn contents(&self, trip: &Trip) -> String {
        KINDS.iter().filter(|k| k.item).map(|k| (k.id, trip.items.iter().filter(|i| self.get(i).is_some_and(|r| r.kind() == k.id)).count())).filter(|k| k.1 > 0).map(|(k, n)| count(n, k)).collect::<Vec<_>>().join(" · ")
    }
    /// Everything one might search a trip by, in small letters.
    pub fn words(&self, trip: &Trip) -> String {
        let mut all = vec![trip.name.clone(), span(trip.start, trip.end)];
        all.extend(trip.people.iter().map(|p| self.person(p)));
        for r in trip.items.iter().filter_map(|i| self.get(i)) {
            all.push(self.title(r)); all.push(self.subtitle(r));
            all.extend(["from", "to", "place"].iter().filter_map(|f| self.code(r.text(f)?)).map(String::from));
            if let Some(b) = r.text("booking").and_then(|b| self.get(b)) { all.extend(["code", "reference"].iter().filter_map(|f| b.text(f)).map(String::from)); all.extend(b.text("site").and_then(|c| self.called(self.get(c)?))) }
        }
        all.join(" ").to_lowercase()
    }
    /// The flights a person was to take up to today, those cancelled too.
    pub fn flown<'a>(&'a self, person: &'a str, today: Date) -> impl Iterator<Item = &'a Record> {
        self.trips_of(person).into_iter().flat_map(|t| &t.items).filter_map(|i| self.get(i))
            .filter(move |r| r.kind() == "flight" && r.members("people").any(|p| p == person) && self.begins(r).is_some_and(|m| m.local.date() <= today))
    }
    /// The airport a place is, one nobody has flown to yet too.
    pub fn airport(&self, place: &str) -> Option<&'static airports::Airport> { airports::airport(self.code(place).or_else(|| place.strip_prefix("place:"))?) }
    pub fn airport_town(&self, place: &str) -> String {
        if self.get(place).is_some() { return self.town(place) }
        self.airport(place).map_or("?".into(), |a| match airports::which(a.code) { Some(w) if !a.city.contains(w) => format!("{} {w}", a.city), _ => a.city.into() })
    }
    /// The airports with a star, by their names.
    pub fn favourites(&self) -> Vec<String> {
        let mut all: Vec<_> = self.get(FAVOURITES).into_iter().flat_map(|r| r.fields().filter(|f| r.get(f) == Some(&Value::Bool(true))).map(String::from).collect::<Vec<_>>()).filter(|p| self.airport(p).is_some()).collect();
        all.sort_by_key(|p| self.airport_town(p));
        all
    }
    /// The user's own flights from and to an airport, those to come too, in order of time.
    pub fn at_airport(&self, place: &str) -> Vec<&Record> {
        let mut all: Vec<_> = self.trips_of(ME).into_iter().flat_map(|t| &t.items).filter_map(|i| self.get(i))
            .filter(|r| r.kind() == "flight" && r.members("people").any(|p| p == ME) && r.get("cancelled") != Some(&Value::Bool(true)) && ["from", "to"].iter().any(|k| r.text(k) == Some(place))).collect();
        all.sort_by_key(|r| (self.begins(r).map(|m| m.order()), &r.id));
        all.dedup_by(|a, b| a.id == b.id);
        all
    }
    /// Flights of others that were opened from the board of an airport, the last first. They are in no trip, and count nowhere.
    pub fn looked_at(&self, place: &str) -> Vec<&Record> {
        let mut all: Vec<_> = self.records.values().filter(|r| crate::board::looked_at(r) && ["from", "to"].iter().any(|k| r.text(k) == Some(place))).collect();
        all.sort_by_key(|r| std::cmp::Reverse(self.begins(r).or_else(|| self.ends(r)).map(|m| m.order())));
        all
    }
    /// How late one usually leaves from there, or lands there: the middle one of all that is known, if it is three at least.
    pub fn usually_late(&self, place: &str, leaving: bool) -> Option<i64> {
        let (at, real) = if leaving { ("from", "departed") } else { ("to", "arrived") };
        let mut m: Vec<i64> = self.at_airport(place).into_iter().filter(|r| r.text(at) == Some(place) && r.moment(real).is_some()).filter_map(|r| self.end(r, leaving).late).collect();
        m.sort();
        (m.len() >= 3).then(|| m[m.len() / 2])
    }
    pub fn count(&self, person: &str, today: Date) -> Count {
        let trips = self.trips_of(person);
        let mut c = Count { trips: trips.iter().filter(|t| t.start.is_some_and(|s| s <= today)).count(), ..Default::default() };
        let (mut airports, mut airlines) = (BTreeSet::new(), BTreeSet::new());
        for f in trips.iter().filter(|t| !self.summed.contains(&t.id)).flat_map(|t| &t.items).filter_map(|i| self.get(i)).filter(|r| r.kind() == "flight" && r.get("cancelled").is_none() && r.members("people").any(|p| p == person)) {
            if self.begins(f).is_none_or(|m| m.local.date() > today) { continue }
            c.flights += 1;
            for e in ["from", "to"] { airports.extend(f.text(e)) } airlines.extend(self.airline(f).map(|a| a.brand.code).or(f.text("airline")));
            if let (Some(a), Some(b)) = self.ends_at(f) { c.km += distance(a.into(), b.into()) }
        }
        for s in self.years.iter().filter_map(|y| y.people.get(person)) { c.flights += s.flights; c.km += s.km; airports.extend(s.airports.iter().map(String::as_str)); airlines.extend(s.airlines.iter().map(String::as_str)) }
        (c.airports, c.airlines) = (airports.len(), airlines.len());
        c
    }

    fn write(&self, v: &Value, is: Type, fixed: bool) -> Option<String> {
        Some(match (is, v) {
            (Type::Set(_), _) => return None,
            (Type::Moment, v) => { let m = serde_json::from_value::<Moment>(v.clone()).ok()?; [Some(moment(&m)), offset(&m)].into_iter().flatten().collect::<Vec<_>>().join(" · ") }
            (Type::Point, v) => format!("{:.4}, {:.4}", v.get(1)?.as_f64()?, v.get(0)?.as_f64()?),
            (Type::Link, Value::String(s)) if !s.is_empty() => { let bare = s.split("://").last()?.trim_start_matches("www.").trim_end_matches('/'); if bare.contains('/') { t("Open the page").into() } else { bare.into() } }
            (Type::Of("person"), Value::String(p)) => self.person(p),
            (Type::Date, Value::String(s)) => s.parse().map_or(s.clone(), date),
            (Type::Money, v) => format!("{} {}", v["amount"], v["currency"].as_str()?),
            (Type::Of("file"), Value::String(_)) => return None,
            (Type::Of("place"), Value::String(p)) => { let t = self.town(p); match self.code(p) { Some(c) => format!("{t} ({c})"), None => t } }
            (Type::Of(_), Value::String(r)) => self.called(self.get(r)?)?,
            (_, Value::Bool(b)) => t(if *b { "Yes" } else { "No" }).into(),
            (_, Value::String(s)) if s.is_empty() => return None,
            (_, Value::String(s)) => if fixed { t(s).into() } else { s.clone() },
            (_, v) => v.to_string(),
        })
    }
    fn line(&self, r: &Record, key: &str, name: &str, is: Type) -> Option<Line> {
        let fixed = FIXED.contains(&key.rsplit('/').next().unwrap_or_default());
        let v = r.get(key)?;
        let (name, of) = (t(name).to_string(), vec![(r.id.clone(), key.to_string())]);
        if is == Type::Of("file") { return Some(Line { name, picture: Some(self.path(v.as_str()?)?), of, ..Default::default() }) }
        let mut value = self.write(v, is, fixed)?;
        // In the user's own money first, and as it was paid.
        if is == Type::Money && let (Some(a), Some(c)) = (v["amount"].as_f64(), v["currency"].as_str().filter(|c| *c != crate::money::home(self))) && let Some(own) = self.day_of_price(r).and_then(|day| crate::money::in_own(self, a, c, day)) {
            value = format!("{own} ({value})");
        }
        // A seat that has nothing special about it needs no line.
        if key.ends_with("/seat_special") { if value == seats::NONE { return None } value = seats::told(&value) }
        let link = match is { Type::Link => v.as_str().filter(|v| v.starts_with("https://") || v.starts_with("http://")).map(Into::into), Type::Phone => Some(format!("tel:{}", value.replace(' ', ""))), Type::Email => Some(format!("mailto:{value}")), _ => None };
        Some(Line { name, value, link, of, ..Default::default() })
    }
    /// Everything known about a record, in the order its kind gives. What no kind describes comes last.
    pub fn sections(&self, r: &Record) -> Vec<Section> {
        let Some(kind) = kinds::kind(r.kind()) else { return vec![] };
        let mut out: Vec<Section> = Vec::new();
        let mut add = |section: &str, line: Line| match out.iter_mut().find(|s| s.name == t(section)) { Some(s) => s.lines.push(line), None => out.push(Section { name: t(section).into(), lines: vec![line] }) };
        for f in kind.fields.iter().filter(|f| !matches!(f.is, Type::Of("trip" | "booking")) && !DRAWN.contains(&f.key)) {
            if f.is == Type::Set("person") {
                for p in r.members("people") {
                    let under = format!("people/{p}/");
                    let facts: Vec<Line> = r.fields().filter_map(|k| Some((k, k.strip_prefix(&under)?))).filter_map(|(k, short)| match TRAVELLER.iter().find(|t| t.key == short) { Some(t) => self.line(r, k, t.name, t.is), None => self.line(r, k, short, Type::Text) }).collect();
                    let mut of = vec![(r.id.clone(), format!("people/{p}"))]; of.extend(facts.iter().flat_map(|l| l.of.clone()));
                    add(f.section, Line { name: self.person(p), value: facts.iter().filter(|l| l.picture.is_none()).map(|l| format!("{} {}", l.name.to_lowercase(), l.value)).collect::<Vec<_>>().join(" · "), picture: facts.iter().find_map(|l| l.picture.clone()), of, ..Default::default() })
                }
            } else if let Some(l) = self.line(r, f.key, f.name, f.is) { add(f.section, l) }
        }
        for k in r.fields().filter(|k| !["people/", "files/", "loyalty/"].iter().any(|s| k.starts_with(s)) && !kind.fields.iter().any(|f| f.key == *k)) { if let Some(l) = self.line(r, k, k, Type::Text) { add("Other", l) } }
        for (k, c) in r.fields().filter_map(|k| Some((k, k.strip_prefix("loyalty/")?))) {
            let name = self.get(c).and_then(|c| self.called(c)).unwrap_or(c.into());
            if let Some(l) = self.line(r, k, &name, Type::Code) { add("Loyalty", l) }
        }
        out
    }
    /// A record with all that belongs to it and has no page of its own: its places, its companies and its booking.
    pub fn about(&self, r: &Record) -> Vec<Section> {
        let mut out = self.sections(r);
        let mut seen = BTreeSet::new();
        self.around(r, &mut out, &mut seen);
        for l in r.fields().filter_map(|k| k.strip_prefix("loyalty/")) { self.whole(l, t("Company"), &mut out, &mut seen) }
        if let Some(b) = r.text("booking").and_then(|b| self.get(b)) {
            out.extend(self.sections(b).into_iter().map(|mut s| { if s.name == t("More") { s.name = t("Booking, more").into() } s }));
            self.around(b, &mut out, &mut seen);
        }
        out
    }
    fn around(&self, r: &Record, out: &mut Vec<Section>, seen: &mut BTreeSet<String>) {
        for f in kinds::kind(r.kind()).into_iter().flat_map(|k| k.fields).filter(|f| matches!(f.is, Type::Of("place" | "company"))) { if let Some(id) = r.text(f.key) { self.whole(id, t(f.name), out, seen) } }
    }
    fn whole(&self, id: &str, name: &str, out: &mut Vec<Section>, seen: &mut BTreeSet<String>) {
        let Some(r) = self.get(id).filter(|_| seen.insert(id.into())) else { return };
        let lines: Vec<Line> = self.sections(r).into_iter().flat_map(|s| s.lines).collect();
        let called = if r.kind() == "place" { Some(self.town(id)) } else { self.called(r) };
        if !lines.is_empty() { out.push(Section { name: [Some(name.into()), called].into_iter().flatten().collect::<Vec<_>>().join(" · "), lines }) }
    }
    /// How the time of a flight went, from gate to gate: a name, minutes, and whether in the air. No minutes where a time is missing, or where two do not follow one another.
    pub fn phases(&self, r: &Record) -> [(&'static str, Option<i64>, bool); 3] {
        let at = |k: &str| r.moment(k).filter(|m| !m.day_only);
        let took = |a: &str, z: &str, most: i64| Some(between(&at(a)?, &at(z)?)).filter(|m| *m > 0 && *m < most);
        [("Taxi to runway", took("departed", "took_off", 240), false), ("In the air", took("took_off", "landed", i64::MAX), true), ("Taxi to gate", took("landed", "arrived", 240), false)]
    }
    /// A flight of about now, about which answers still come: what they fill has its place on the page from the start.
    pub fn is_filling(&self, r: &Record, now: jiff::Timestamp) -> bool { r.kind() == "flight" && r.get("cancelled") != Some(&Value::Bool(true)) && leaves(r).or_else(|| r.moment("took_off")?.instant()).is_some_and(|t| t.duration_since(now).as_hours().abs() < 24) }
    pub fn end(&self, r: &Record, leaving: bool) -> End {
        let k = if leaving { ["from", "departs", "departs_expected", "departed", "took_off", "boarding"] } else { ["to", "arrives", "arrives_expected", "arrived", "landed", ""] };
        let [plan, expected, actual, wheels, boarding] = [1, 2, 3, 4, 5].map(|i| r.moment(k[i]));
        let late = |m: &Option<Moment>| Some(between(plan.as_ref().filter(|p| !p.day_only)?, m.as_ref().filter(|m| !m.day_only)?));
        let known = if actual.is_some() { &actual } else if expected.is_none() && plan.is_none() { &wheels } else { &expected };
        // A time on another day than planned says so.
        let clock = |m: &Moment| { let days = plan.as_ref().and_then(|p| p.local.date().until(m.local.date()).ok()).map_or(0, |s| s.get_days()); if days == 0 { time(m) } else { format!("{} {days:+}", time(m)) } };
        let mut steps = vec![];
        if let Some(b) = &boarding { steps.push((t("Boarding").to_string(), clock(b), None)) }
        if let Some(e) = expected.as_ref().filter(|_| actual.is_some()) { steps.push((t("Expected").to_string(), clock(e), late(&expected))) }
        if let Some(w) = &wheels { steps.push((t(if leaving { "Took off" } else { "Landed" }).to_string(), clock(w), None)) }
        let signs: &[(&'static str, &str)] = if leaving { &[("check_in", "Check-in"), ("from_terminal", "Terminal"), ("from_gate", "Gate"), ("from_platform", "Platform")] } else { &[("to_terminal", "Terminal"), ("to_gate", "Gate"), ("to_platform", "Platform"), ("belt", "Baggage belt")] };
        let place = r.text(k[0]);
        End {
            airport: place.filter(|p| self.code(p).and_then(airports::airport).is_some()).map(Into::into), code: place.and_then(|p| self.code(p)).map(Into::into), town: place.map(|p| self.town(p)).unwrap_or_default(),
            date: plan.as_ref().or(wheels.as_ref()).map(|p| [Some(date(p.local.date())), offset(p)].into_iter().flatten().collect::<Vec<_>>().join(" · ")).unwrap_or_default(),
            planned: plan.as_ref().filter(|p| !p.day_only).map(clock), real: known.as_ref().filter(|m| !m.day_only).map(clock), late: late(known), steps,
            signs: signs.iter().filter_map(|(k, n)| Some((*k, t(n).to_string(), r.text(k)?.to_string()))).collect(),
        }
    }
    pub fn riders(&self, r: &Record) -> Vec<Rider> {
        r.members("people").map(|p| {
            let under = format!("people/{p}/"); let own = |k: &str| r.text(&format!("{under}{k}")).map(String::from);
            let mut facts: Vec<Line> = r.fields().filter_map(|k| Some((k, k.strip_prefix(&under)?))).filter(|k| !["seat", "seat_type", "cabin"].contains(&k.1))
                .filter_map(|(k, short)| match TRAVELLER.iter().find(|t| t.key == short) { Some(t) => self.line(r, k, t.name, t.is), None => self.line(r, k, short, Type::Text) }).collect();
            if own("seat_special").is_none() && let Some(all) = self.seat_is(r, p).filter(|a| !a.is_empty()) { facts.insert(0, Line { name: t("Special seat").into(), value: seats::told(&seats::kept(&all)), ..Default::default() }) }
            Rider { id: p.into(), name: self.person(p), seat: own("seat"), seat_type: self.seat_type(r, p), cabin: own("cabin"), facts }
        }).collect()
    }
    /// How far along the whole of a way is.
    pub fn state(&self, way: &[&Record], now: jiff::Timestamp) -> State {
        let (Some(a), Some(z)) = (way.first(), way.last()) else { return State::Planned };
        // Of a plane that was looked for, only what it did itself is known.
        let at = |r: &Record, keys: [&str; 4]| keys.iter().find_map(|k| r.moment(k)).map(|m| m.order());
        let up = at(a, ["departed", "departs_expected", "departs", "took_off"]);
        if way.iter().any(|r| r.get("cancelled") == Some(&Value::Bool(true))) { State::Cancelled }
        else if z.moment("arrived").is_some() || at(z, ["arrived", "arrives_expected", "arrives", "landed"]).or(up.filter(|_| z.kind() == "flight").and_then(|t| t.checked_add(jiff::SignedDuration::from_hours(24)).ok())).is_some_and(|t| t <= now) { State::Done }
        else if a.moment("departed").is_some() || up.is_some_and(|t| t <= now) { State::Moving }
        else { State::Planned }
    }
    /// What comes next, and when: only from times that are known.
    pub fn next(&self, r: &Record, now: jiff::Timestamp) -> Option<(&'static str, i64)> {
        if r.get("cancelled") == Some(&Value::Bool(true)) { return None }
        let left = |keys: &[&str]| { let at = keys.iter().find_map(|k| r.moment(k))?.instant()?; Some(at.duration_since(now).as_secs().div_euclid(60)) };
        let flight = r.kind() == "flight";
        // Whatever has happened is behind, even if it happened early.
        let (gone, there) = (r.moment("departed").is_some() || r.moment("took_off").is_some(), r.moment("arrived").is_some() || r.moment("landed").is_some());
        let boarding = left(&["boarding"]);
        let steps = [
            ("Boarding in {}", boarding.filter(|_| !gone && !there)),
            (if boarding.is_some() { "Boarding now, leaves in {}" } else { "Leaves in {}" }, left(&["departs_expected", "departs"]).filter(|_| !gone && !there)),
            (if flight { "In the air, lands in {}" } else { "On board, arrives in {}" }, left(&["arrives_expected", "arrives"]).filter(|_| !there)),
        ];
        // For three hours after landing: the time of the belt and of the way out.
        steps.into_iter().find_map(|(w, m)| Some((w, m.filter(|m| *m > 0)?)))
            .or_else(|| Some(("Landed {} ago", -left(&["landed", "arrived"]).filter(|m| flight && (-180..0).contains(m))?)))
    }
    /// Online check-in, in minutes before leaving: when it opens and when it closes, as far as known. And how many minutes are left.
    fn check_in_hours(&self, r: &Record, now: jiff::Timestamp) -> Option<(Option<i64>, Option<i64>, i64)> {
        if r.kind() != "flight" || r.get("cancelled") == Some(&Value::Bool(true)) || r.moment("departed").is_some() { return None }
        let (opens, closes) = airlines::check_in(self.airline(r)?.brand.code)?;
        let states = ["from", "to"].iter().any(|k| r.text(k).and_then(|p| self.code(p)).and_then(airports::airport).is_some_and(|a| a.country == "US"));
        // By the timetable: a delay does not move it.
        let left = r.moment("departs")?.instant()?.duration_since(now).as_secs().div_euclid(60);
        Some((opens.map(|h| if states { h.min(24) } else { h } * 60), closes, left))
    }
    /// When online check-in opens, or closes if it is open. Only for airlines whose rule is known.
    pub fn check_in(&self, r: &Record, now: jiff::Timestamp) -> Option<(&'static str, i64)> {
        match self.check_in_hours(r, now)? {
            (Some(o), _, left) if left > o => Some(("Check-in opens in {}", left - o)),
            // Where the opening is not known, nothing is said until the last day.
            (o, Some(c), left) if left > c && (o.is_some() || left <= 1440) => Some(("Check-in closes in {}", left - c)),
            _ => None,
        }
    }
    /// The airline's page for it, while it is open.
    pub fn check_in_page(&self, r: &Record, now: jiff::Timestamp) -> Option<&'static str> {
        let (opens, closes, left) = self.check_in_hours(r, now)?;
        airlines::check_in_page(self.airline(r)?.brand.code).filter(|_| left > closes.unwrap_or(0) && left <= opens.unwrap_or(1440))
    }
    /// What the user should be told of now, on their own trips. Said late rather than not at all, if the app was not running, but never once it is over.
    pub fn reminders(&self, now: jiff::Timestamp) -> Vec<Reminder> {
        let mut out = vec![];
        for r in self.trips.iter().filter(|t| t.people.iter().any(|p| p == ME)).flat_map(|t| &t.items).filter_map(|i| self.get(i)) {
            if self.shape(r) != Shape::Journey || r.get("cancelled") == Some(&Value::Bool(true)) || r.get(&format!("people/{ME}")) == Some(&Value::Bool(false)) { continue }
            let mut add = |what: &str, text, minutes| out.push(Reminder { key: format!("{} {what}", r.id), item: r.id.clone(), text, minutes });
            // Who has the boarding pass has checked in.
            let ready = r.members("files").filter_map(|f| self.get(f)).any(|f| f.text("sort") == Some("boarding")) || r.text(&format!("people/{ME}/boarding_pass")).is_some();
            if let Some((opens, closes, left)) = self.check_in_hours(r, now).filter(|_| !ready) {
                let closes = closes.unwrap_or(60);
                // Two days are early enough, even where it opens a month before.
                if left > closes + 180 && left <= opens.unwrap_or(1440).min(2880) { add("open", "Check-in is open, leaves in {}", left) }
                else if left > closes && left <= closes + 180 { add("closes", "Check-in closes in {}", left - closes) }
            }
            let Some((text, left)) = self.next(r, now) else { continue };
            match text {
                "Boarding in {}" if left <= 30 => add("boarding", text, left),
                "Leaves in {}" if left <= if r.kind() == "flight" { 180 } else { 60 } => add("leaves", text, left),
                _ => {}
            }
        }
        out
    }
    /// That one leaves from another airport, station or terminal than one came to: which, from, to. A station that belongs to the airport is no other place.
    pub fn moved(&self, a: &Record, b: &Record) -> Option<(&'static str, String, String)> {
        let (x, y) = (a.text("to")?, b.text("from")?);
        if x != y {
            let name = |p: &str| self.code(p).map_or_else(|| self.town(p), Into::into);
            let sort = |r: &Record| match r.kind() { "flight" => "airport", "ferry" => "port", _ => "station" };
            let words = match (sort(a), sort(b)) {
                ("airport", "airport") => "Airport change: {} → {}", ("station", "station") => "Station change: {} → {}", ("port", "port") => "Port change: {} → {}",
                ("airport", "station") => "From the airport to the station: {} → {}", ("station", "airport") => "From the station to the airport: {} → {}",
                ("airport", _) => "From the airport to the port: {} → {}", ("port", "airport") => "From the port to the airport: {} → {}",
                ("station", _) => "From the station to the port: {} → {}", _ => "From the port to the station: {} → {}",
            };
            return (sort(a) == sort(b) || self.apart(a, b).is_none_or(|km| km >= 2.)).then(|| (words, name(x), name(y)))
        }
        let (x, y) = (a.text("to_terminal")?, b.text("from_terminal")?);
        (!x.trim().eq_ignore_ascii_case(y.trim())).then(|| ("Terminal change: {} → {}", x.into(), y.into()))
    }
    /// Minutes for changing: as it went if that is known, else as planned.
    pub fn change(&self, a: &Record, b: &Record) -> Option<(i64, bool)> {
        match (a.moment("arrived"), b.moment("departed")) { (Some(x), Some(y)) => Some((between(&x, &y), true)), _ => Some((self.wait(a, b)? as i64, false)) }
    }
    /// How many hours the clock moves on the way, in minutes.
    pub fn clock_change(&self, r: &Record) -> Option<i64> {
        let of = |m: Moment| Some(jiff::tz::Offset::UTC.to_timestamp(m.local).ok()?.duration_since(m.instant()?).as_secs() / 60);
        Some(of(self.ends(r)?)? - of(self.begins(r)?)?)
    }
    pub fn called_by(&self, r: &Record) -> String {
        let number = [r.text("service").map(String::from), self.number(r)].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let name = match (self.airline(r), self.company(r)) {
            // Under its brand, as on the plane. Its own name is in the details.
            (Some(f), Some(c)) if c.id.strip_prefix("company:") != Some(f.brand.code) => Some(f.brand.name.into()),
            (_, c) => c.and_then(|c| self.called(c)),
        };
        [Some(number).filter(|n| !n.is_empty()), name].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
    /// All that is known of a journey or a trip and is nowhere above on its page: notes, prices, phones, websites. Nothing twice, and not the countries.
    pub fn rest(&self, r: &Record) -> Vec<Section> {
        let mut out = self.about(r);
        let booking = r.text("booking").and_then(|b| self.get(b));
        // The towns and names that the page has at its top.
        let mut above: Vec<String> = ["from", "to"].iter().filter_map(|k| r.text(k)).map(|p| self.town(p)).collect();
        if let Some(t) = self.trip(&r.id) { above.push(t.name.clone()); above.extend(t.items.iter().filter_map(|i| self.get(i)).flat_map(|i| ["from", "to", "place"].map(|k| i.text(k).map(|p| self.town(p)))).flatten()) }
        let above: Vec<String> = above.into_iter().map(|t| t.to_lowercase()).collect();
        let twice = |title: &str, l: &Line| l.of.iter().any(|(id, k)| {
            let (said, kind) = (l.value.to_lowercase(), id.split(':').next().unwrap_or_default());
            let seen = || title.to_lowercase().contains(&said) || above.iter().any(|t| t.contains(&said));
            match (kind, k.as_str()) {
                _ if *id == r.id && kind == "trip" => ["name", "start", "end", "owner", "purpose"].contains(&k.as_str()) || k.starts_with("people/") || k == "destination" && r.text(k).is_some_and(|p| { let town = self.town(p).to_lowercase(); above.iter().any(|t| t.contains(&town)) }),
                // The brand is above, and the airline itself only where it has another name.
                _ if *id == r.id => k.starts_with("people/") || k == "coach" || ON_CARDS.contains(&k.as_str()) && !(k == "airline" && self.airline(r).is_some_and(|f| f.name != f.brand.name && self.operated_by(r).is_none_or(|o| o.0 != f.name))),
                ("booking", "code") => true,
                // It stands above where there is no other code.
                ("booking", "reference") => booking.is_some_and(|b| b.text("code").is_none()),
                ("booking", k) => k.starts_with("people/"),
                ("company", "code") | ("place", "code" | "type" | "country") => true,
                // An airport goes by its town and its code.
                // A station has a line of its own only where its name tells more, such as the street.
                ("place", "name" | "city") => self.code(id).is_some() || seen() || { let town = self.town(id).to_lowercase(); said.rsplit_once(", ").map_or(said.as_str(), |x| x.0).split([',', ' ']).all(|w| town.contains(w)) },
                ("company", "name") => seen(),
                _ => false,
            }
        });
        for s in &mut out { let title = s.name.clone(); s.lines.retain(|l| !twice(&title, l)) }
        out.retain(|s| !s.lines.is_empty());
        out
    }

    /// Emails and papers of a record and its booking, each followed by what was attached to it.
    pub fn papers(&self, r: &Record) -> Vec<Paper> {
        let booking = r.text("booking").and_then(|b| self.get(b));
        let mut top: Vec<&str> = std::iter::once(r).chain(booking).flat_map(|r| r.members("files")).collect();
        top.sort(); top.dedup();
        let attached: BTreeSet<&str> = top.iter().filter_map(|f| self.get(f)).flat_map(|f| f.members("files")).collect();
        top.retain(|f| !attached.contains(f));
        top.sort_by_key(|f| self.get(f).map(|f| (Self::sort(f).map_or(SORTS.len(), |s| SORTS.iter().position(|x| x.0 == s).unwrap_or(SORTS.len())), f.text("from").is_none(), f.moment("received").map(|m| m.order()))));
        top.into_iter().flat_map(|f| std::iter::once((f, false)).chain(self.get(f).into_iter().flat_map(|r| r.members("files")).map(|a| (a, true)))).filter_map(|(f, attached)| self.paper(f, attached)).collect()
    }
    /// What the user said it is. An email that is not sorted is about the booking.
    fn sort(r: &Record) -> Option<&'static str> {
        match r.text("sort") { Some(s) => SORTS.iter().find(|x| x.0 == s).map(|x| x.0), None => (r.text("type") == Some("text/html") && r.text("from").is_some()).then_some("booking") }
    }
    fn paper(&self, file: &str, attached: bool) -> Option<Paper> {
        let r = self.get(file)?;
        let mime = r.text("type").unwrap_or_default();
        let what = match mime { "application/pdf" => "PDF", "text/html" => t("Email"), "text/calendar" => t("Calendar"), m if m.starts_with("image/") => t("Picture"), "" => t("Document"), m => m };
        let name = r.text("name").unwrap_or(what);
        let size = r.get("bytes").and_then(|b| b.as_u64()).map(|b| if b < 1000 { format!("{b} B") } else { format!("{} kB", (b + 500) / 1000) });
        let sort = Self::sort(r).filter(|_| !attached);
        let words = [sort.or(r.text("sort")).map(|s| r.text("sort_other").filter(|_| s == "other").unwrap_or_else(|| SORTS.iter().find(|x| x.0 == s).map_or(s, |x| t(x.1))).to_string()), r.text("sort_other").filter(|_| r.text("sort") != Some("other")).map(Into::into), Some(what.to_string()).filter(|w| w != name), r.text("subject").filter(|s| *s != name).map(Into::into), r.text("from").map(Into::into), r.moment("received").map(|m| [Some(moment(&m)), offset(&m)].into_iter().flatten().collect::<Vec<_>>().join(" · ")), size, r.text("note").map(Into::into)];
        Some(Paper { id: file.into(), name: name.into(), about: words.into_iter().flatten().collect::<Vec<_>>().join(" · "), attached, #[cfg(test)] sort, picture: if mime.starts_with("image/") { self.path(file) } else { None } })
    }
    /// Keeps a document. Returns its id.
    pub fn keep(&self, bytes: &[u8]) -> Result<String> { self.files.put(bytes) }
    /// A copy under a name that other programs understand.
    pub fn open(&self, file: &str) -> Result<Option<PathBuf>> {
        let Some(bytes) = self.files.get(file)? else { return Ok(None) };
        let end = match self.get(file).and_then(|r| r.text("type")) { Some("application/pdf") => "pdf", Some("text/html") => "html", Some("text/calendar") => "ics", Some("image/png") => "png", Some("image/jpeg") => "jpg", Some("image/gif") => "gif", Some("message/rfc822") => "eml", _ => "bin" };
        let folder = self.folder.join("opened"); std::fs::create_dir_all(&folder)?;
        let path = folder.join(format!("{}.{end}", &file[5..21])); std::fs::write(&path, bytes)?;
        Ok(Some(path))
    }
}

#[cfg(test)]
#[path = "data_tests.rs"]
pub mod tests;
