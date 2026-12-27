//! What the screens show, worked out from the records.
use crate::{airlines::{self, Found}, archive, live, logos::Logos, places, track, planes::{Picture, Pictures}, words::{count, date, day, moment, say, short_moment, t}};
use anyhow::Result;
use jiff::civil::Date;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::PathBuf};
use tripview_core::{Files, Moment, Record, Store, airports::{self, distance}, kinds::{self, KINDS, ME, Shape, TRAVELLER, Type}};

pub type Spot = (f64, f64);

/// One way from here to there: a flight, or several with changes between them.
pub type Way = Vec<String>;

pub struct Trip {
    pub id: String, pub name: String, pub start: Option<Date>, pub end: Option<Date>, pub owner: String, pub people: Vec<String>,
    /// In order of time.
    pub items: Vec<String>,
    /// The same, with connecting flights and trains put together.
    pub ways: Vec<Way>,
    pub picture: Option<PathBuf>,
}
pub struct Data { records: BTreeMap<String, Record>, pub trips: Vec<Trip>, pub people: Vec<String>, files: Files, folder: PathBuf, pictures: Pictures, logos: Logos }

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
    #[cfg_attr(not(test), allow(dead_code))] pub sort: Option<&'static str>, pub picture: Option<PathBuf> }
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

/// Where the European rules on passengers' rights hold, Britain aside.
const EUROPE: &[&str] = &["AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV", "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "IS", "NO", "LI", "CH", "GP", "MQ", "GF", "RE", "YT", "MF"];

pub fn between_days(a: Date, b: Date) -> i32 { a.until(b).map_or(0, |s| s.get_days()) }
/// Minutes from one to the other.
fn between(a: &Moment, b: &Moment) -> i64 {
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
        let mut d = Self { records, trips: vec![], people: vec![], files, pictures: Pictures::nearby(), logos: Logos::nearby(), folder };

        let mut items: BTreeMap<&str, Vec<&Record>> = BTreeMap::new();
        for r in d.records.values().filter(|r| kinds::kind(r.kind()).is_some_and(|k| k.item)) { if let Some(t) = r.text("trip") { items.entry(t).or_default().push(r) } }
        let mut trips = Vec::new();
        for t in d.records.values().filter(|r| r.kind() == "trip") {
            let mut own = items.remove(t.id.as_str()).unwrap_or_default();
            own.sort_by_key(|i| (d.begins(i).map(|m| m.order()), i.id.clone()));
            let on = |f| t.text(f).and_then(|x| x.parse::<Date>().ok());
            let (first, last) = (own.iter().filter_map(|i| d.begins(i)).map(|m| m.local.date()).min(), own.iter().filter_map(|i| d.ends(i)).map(|m| m.local.date()).max());
            trips.push(Trip {
                name: t.text("name").unwrap_or("Trip").into(), start: on("start").or(first), end: on("end").or(last), owner: t.text("owner").unwrap_or(ME).into(),
                people: t.members("people").map(Into::into).collect(),
                picture: t.text("cover").and_then(|f| d.path(f)).or_else(|| own.iter().find_map(|i| d.path(i.text("picture")?))),
                items: own.iter().map(|i| i.id.clone()).collect(), ways: d.ways(&own), id: t.id.clone(),
            });
        }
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
        // The same place, or for flights another airport of the same area, such as Malpensa and Linate.
        let meet = |a: &Record, b: &Record| match (a.text("to"), b.text("from")) {
            (Some(x), Some(y)) => x == y || a.kind() == "flight" && self.spot(x).zip(self.spot(y)).is_some_and(|(x, y)| distance(x.into(), y.into()) < 120.),
            _ => false,
        };
        for r in items {
            let moves = self.shape(r) == Shape::Journey && r.kind() != "car";
            let before = if moves { out.iter_mut().rfind(|w| self.shape(w[0]) == Shape::Journey && w[0].kind() != "car") } else { None };
            let goes_on = |w: &Vec<&Record>| { let l = w[w.len() - 1]; l.kind() == r.kind() && meet(l, r) && w.iter().all(|x| x.text("from") != r.text("to")) && self.wait(l, r).is_some_and(|m| m < 24 * 60) };
            match before { Some(w) if goes_on(w) => w.push(r), _ => out.push(vec![r]) }
        }
        out.into_iter().map(|w| w.into_iter().map(|r| r.id.clone()).collect()).collect()
    }
    /// Minutes between arriving and leaving again.
    pub fn wait(&self, a: &Record, b: &Record) -> Option<u64> { let known = |m: &Moment| !m.day_only; u64::try_from(self.begins(b).filter(known)?.order().duration_since(self.ends(a).filter(known)?.order()).as_secs() / 60).ok() }
    pub fn way(&self, first: &str) -> Vec<&Record> { self.trips.iter().flat_map(|t| &t.ways).find(|w| w[0] == first).into_iter().flatten().filter_map(|i| self.get(i)).collect() }
    /// The whole of it, with the time spent changing.
    pub fn way_minutes(&self, way: &[&Record]) -> Option<u64> { let (a, b) = (self.begins(way.first()?)?.instant()?, self.ends(way.last()?)?.instant()?); u64::try_from(b.duration_since(a).as_secs() / 60).ok() }

    pub fn get(&self, id: &str) -> Option<&Record> { self.records.get(id) }
    pub fn trip(&self, id: &str) -> Option<&Trip> { self.trips.iter().find(|t| t.id == id) }
    pub fn spot(&self, place: &str) -> Option<Spot> { let at = self.get(place)?.get("at")?.as_array()?; Some((at.first()?.as_f64()?, at.get(1)?.as_f64()?)) }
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
    /// Who flew it, the airline that sold it too, as far as it is certain: as it is said, else by the tail number, else by the code it flew under.
    fn flew(&self, r: &Record) -> Option<Found> {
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
    pub fn plane(&self, r: &Record) -> Option<Plane> {
        if r.kind() != "flight" { return None }
        let (aircraft, registration) = (r.text("aircraft"), r.text("registration"));
        let flown = registration.map_or(0, |n| self.records.values().filter(|o| o.id != r.id && o.kind() == "flight" && o.text("registration") == Some(n) && o.members("people").any(|p| p == ME)).count());
        // In the livery of the one that flew it.
        let picture = self.pictures.find(self.flew(r).or_else(|| self.airline(r)).map(|f| f.brand.code), type_code(r), registration, self.begins(r).map(|m| m.local.date()));
        if aircraft.is_none() && registration.is_none() { return None }
        Some(Plane { age: self.age(r), model: aircraft.map(|a| a.split(" (").next().unwrap_or(a).into()), registration: registration.map(Into::into), flown, picture })
    }
    /// How many years the plane had flown on the day of this flight.
    pub fn age(&self, r: &Record) -> Option<f64> {
        let since: Date = self.get(&live::plane_id(r.text("registration")?))?.get("answer")?["since"].as_str()?.parse().ok()?;
        // A plane younger than its flight is another one that has the number today.
        Some(since.until(self.begins(r)?.local.date()).ok()?.get_days() as f64 / 365.25).filter(|a| *a >= 0.)
    }
    /// A tail number nobody has looked up yet.
    pub fn plane_unknown(&self) -> Option<&str> {
        self.records.values().filter(|r| r.kind() == "flight").filter_map(|r| r.text("registration")).find(|t| self.get(&live::plane_id(t)).is_none())
    }
    /// The flight to ask the service about now: of those that are due, the one that leaves first.
    pub fn to_ask(&self, now: jiff::Timestamp, shop: &live::Shop, pressed: bool) -> Option<&Record> {
        self.records.values().filter(|r| r.kind() == "flight" && r.text("trip").is_some_and(|t| self.trip(t).is_some()))
            .filter(|r| { let known = self.get(&live::answer_id(&r.id, shop.service)); if pressed { live::wanted_now(r, known, now, shop.today) } else { live::next_question(r, known, now, shop.today).is_some_and(|t| t <= now) } }).min_by_key(|r| (live::late(r, now), self.begins(r).map(|m| m.order())))
    }
    /// What the user needs to know of next: a journey that is under way or near, else where they are staying, else whatever comes first.
    pub fn ahead(&self, now: jiff::Timestamp) -> Option<&Record> {
        let mine = self.trips.iter().filter(|t| t.people.iter().any(|p| p == ME)).flat_map(|t| &t.items).filter_map(|i| self.get(i)).filter(|r| r.get("cancelled") != Some(&Value::Bool(true)));
        let mut all: Vec<_> = mine.filter_map(|r| { let b = self.begins(r)?; let e = self.ends(r).unwrap_or_else(|| b.clone()); Some((b.order(), e.order(), r)) }).collect();
        all.sort_by_key(|x| x.0);
        // Half an hour after landing one is still looking for the belt.
        let journey = all.iter().find(|x| self.shape(x.2) == Shape::Journey && x.2.kind() != "car" && now.duration_since(x.1).as_secs() < 1800);
        journey.filter(|x| x.0.duration_since(now).as_hours() < 36).or_else(|| all.iter().find(|x| self.shape(x.2) == Shape::Stay && x.0 <= now && now < x.1)).or_else(|| all.iter().find(|x| x.0 > now)).or(journey).map(|x| x.2)
    }
    /// The flight in the air now whose plane is known, the user's own first.
    pub fn in_the_air(&self, now: jiff::Timestamp) -> Option<&Record> {
        self.records.values().filter(|r| r.kind() == "flight" && r.text("registration").is_some() && self.state(&[r], now) == State::Moving)
            .min_by_key(|r| (!r.members("people").any(|p| p == ME), self.begins(r).map(|m| m.order())))
    }
    /// The flight that leaves within these hours and whose plane is known already, the user's own first.
    pub fn awaited(&self, now: jiff::Timestamp, hours: i64) -> Option<&Record> {
        self.records.values().filter(|r| r.kind() == "flight" && r.text("registration").is_some() && self.state(&[r], now) == State::Planned && leaves(r).is_some_and(|t| t.duration_since(now).as_secs() < hours * 3600))
            .min_by_key(|r| (!r.members("people").any(|p| p == ME), leaves(r)))
    }
    /// Flights that landed not long ago: their track is still at hand, and is fetched without being asked for.
    pub fn landed(&self, now: jiff::Timestamp) -> impl Iterator<Item = &Record> {
        self.records.values().filter(move |r| r.kind() == "flight" && self.state(&[r], now) == State::Done && self.ends(r).is_some_and(|m| now.duration_since(m.order()).as_secs() < track::AT_HAND))
    }
    /// What the track of a flight is found by. None: it is not known by which plane it was, or when, or where.
    pub fn way_of(&self, r: &Record) -> Option<track::Leg> {
        let at = |keys: [&str; 3]| keys.iter().find_map(|k| r.moment(k)?.instant()).map(|t| t.as_second() as f64);
        let leaves = at(["departed", "departs_expected", "departs"])?;
        let (from, to) = self.ends_at(r);
        Some(track::Leg { tail: r.text("registration")?.into(), from: from?, to: to?, leaves, lands: at(["arrived", "arrives_expected", "arrives"]).unwrap_or(leaves + 3. * 3600.).max(leaves) })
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
        let mut all: Vec<_> = self.records.values().filter(|r| r.kind() == "flight" && r.text("trip").is_some_and(|t| self.trip(t).is_some()) && self.state(&[r], now) == State::Done).filter_map(|r| Some((r, self.way_of(r)?)))
            .filter(|(r, l)| l.leaves > archive::SINCE && l.lands + archive::PUBLISHED < now_s && self.get(&track::id(&r.id)).and_then(|a| a.get("answer")).is_none_or(|a| !a["file"].is_string() && a["archive"].as_str() != Some(&l.sought()))).collect();
        all.sort_by(|a, b| (Some(b.0.id.as_str()) == page).cmp(&(Some(a.0.id.as_str()) == page)).then(b.1.leaves.total_cmp(&a.1.leaves)));
        all.into_iter()
    }
    /// The numbers to ask about it under.
    pub fn known_as(&self, r: &Record, shop: &live::Shop) -> Vec<String> {
        let known = self.get(&live::answer_id(&r.id, shop.service)).and_then(|a| a.get("answer")?["as"].as_str());
        live::numbers(r.text("number").unwrap_or_default(), self.airline(r).map(|f| f.brand.code), known)
    }
    /// Units used this month by all devices, and how many there are.
    pub fn spent(&self, shop: &live::Shop, month: &str) -> (u64, u64) {
        let Some(b) = self.get(&live::budget_id(shop, month)) else { return (0, shop.month) };
        (b.fields().filter(|f| f.starts_with("calls/")).filter_map(|f| b.get(f)?.as_u64()).sum(), b.get("limit").and_then(Value::as_u64).unwrap_or(shop.month))
    }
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
    pub fn begins(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "departs" } else { "arrives" }) }
    pub fn ends(&self, r: &Record) -> Option<Moment> { r.moment(if self.shape(r) == Shape::Journey { "arrives" } else { "departs" }) }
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
        for f in trips.iter().flat_map(|t| &t.items).filter_map(|i| self.get(i)).filter(|r| r.kind() == "flight" && r.get("cancelled").is_none() && r.members("people").any(|p| p == person)) {
            if self.begins(f).is_none_or(|m| m.local.date() > today) { continue }
            c.flights += 1;
            for e in ["from", "to"] { airports.extend(f.text(e)) } airlines.extend(self.airline(f).map(|a| a.brand.code).or(f.text("airline")));
            if let (Some(a), Some(b)) = self.ends_at(f) { c.km += distance(a.into(), b.into()) }
        }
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
        let value = self.write(v, is, fixed)?;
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
    /// How the time of a flight went, from gate to gate: a name, minutes, and whether in the air. Nothing if a time is missing, or if they do not follow one another.
    pub fn phases(&self, r: &Record) -> Option<[(&'static str, i64, bool); 3]> {
        let at = |k: &str| r.moment(k).filter(|m| !m.day_only);
        let [a, b, c, d] = [at("departed")?, at("took_off")?, at("landed")?, at("arrived")?];
        let all = [("To the runway", between(&a, &b), false), ("In the air", between(&b, &c), true), ("To the gate", between(&c, &d), false)];
        (all.iter().all(|p| p.1 > 0) && all[0].1 < 240 && all[2].1 < 240).then_some(all)
    }
    pub fn end(&self, r: &Record, leaving: bool) -> End {
        let k = if leaving { ["from", "departs", "departs_expected", "departed", "took_off", "boarding"] } else { ["to", "arrives", "arrives_expected", "arrived", "landed", ""] };
        let [plan, expected, actual, wheels, boarding] = [1, 2, 3, 4, 5].map(|i| r.moment(k[i]));
        let late = |m: &Option<Moment>| Some(between(plan.as_ref().filter(|p| !p.day_only)?, m.as_ref().filter(|m| !m.day_only)?));
        let known = if actual.is_some() { &actual } else { &expected };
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
            date: plan.as_ref().map(|p| [Some(date(p.local.date())), offset(p)].into_iter().flatten().collect::<Vec<_>>().join(" · ")).unwrap_or_default(),
            planned: plan.as_ref().filter(|p| !p.day_only).map(clock), real: known.as_ref().filter(|m| !m.day_only).map(clock), late: late(known), steps,
            signs: signs.iter().filter_map(|(k, n)| Some((*k, t(n).to_string(), r.text(k)?.to_string()))).collect(),
        }
    }
    pub fn riders(&self, r: &Record) -> Vec<Rider> {
        r.members("people").map(|p| {
            let under = format!("people/{p}/"); let own = |k: &str| r.text(&format!("{under}{k}")).map(String::from);
            let facts = r.fields().filter_map(|k| Some((k, k.strip_prefix(&under)?))).filter(|k| !["seat", "seat_type", "cabin"].contains(&k.1))
                .filter_map(|(k, short)| match TRAVELLER.iter().find(|t| t.key == short) { Some(t) => self.line(r, k, t.name, t.is), None => self.line(r, k, short, Type::Text) }).collect();
            Rider { id: p.into(), name: self.person(p), seat: own("seat"), seat_type: own("seat_type"), cabin: own("cabin"), facts }
        }).collect()
    }
    /// How far along the whole of a way is.
    pub fn state(&self, way: &[&Record], now: jiff::Timestamp) -> State {
        let (Some(a), Some(z)) = (way.first(), way.last()) else { return State::Planned };
        let at = |r: &Record, keys: [&str; 3]| keys.iter().find_map(|k| r.moment(k)).map(|m| m.order());
        if way.iter().any(|r| r.get("cancelled") == Some(&Value::Bool(true))) { State::Cancelled }
        else if z.moment("arrived").is_some() || at(z, ["arrived", "arrives_expected", "arrives"]).is_some_and(|t| t <= now) { State::Done }
        else if a.moment("departed").is_some() || at(a, ["departed", "departs_expected", "departs"]).is_some_and(|t| t <= now) { State::Moving }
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
            (if flight { "On board, lands in {}" } else { "On board, arrives in {}" }, left(&["arrives_expected", "arrives"]).filter(|_| !there)),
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
    /// Until when the bags are taken, and one must be at the gate: counted from the hour on the ticket, for a delay may be made up again. Only where the airline says it.
    pub fn deadlines(&self, r: &Record, now: jiff::Timestamp) -> Option<(Vec<(&'static str, String)>, &'static str)> {
        if r.kind() != "flight" || self.state(&[r], now) != State::Planned { return None }
        let (b, m) = (airlines::before(self.airline(r)?.brand.code)?, r.moment("departs").filter(|m| !m.day_only)?);
        let at = |min: i64| m.local.saturating_sub(jiff::Span::new().minutes(min)).strftime("%H:%M").to_string();
        Some((b.bags.map(|b| ("Bags handed in by", at(b))).into_iter().chain([("At the gate by", at(b.gate))]).collect(), b.page))
    }
    /// What may be owed for a flight that came three hours late or was cancelled, by the European rules (EC 261/2004) or the British ones, which were the same until 2021.
    /// The reason decides, and that is not known here.
    pub fn owed(&self, r: &Record) -> Option<(&'static str, u32)> {
        if r.kind() != "flight" { return None }
        self.owed_between(&[r], self.end(r, false).late.filter(|_| r.moment("arrived").is_some()))
    }
    /// The same for connecting flights of one booking: what counts is how late one came to the end of it, and how far that is from the beginning (Court of Justice, C-11/11 and C-559/16).
    /// After a missed connection, that is by the next flight there that is in the trip.
    pub fn owed_on_the_way(&self, legs: &[&Record]) -> Option<(&'static str, u32)> {
        let (first, last) = (legs.first()?, legs.last()?);
        let booking = first.text("booking")?;
        if legs.len() < 2 || !legs.iter().all(|r| r.kind() == "flight" && r.text("booking") == Some(booking)) { return None }
        let late = match self.missed(legs) {
            None => self.end(last, false).late.filter(|_| last.moment("arrived").is_some()),
            Some(came) => {
                let plan = last.moment("arrives").filter(|m| !m.day_only)?;
                // Someone of this journey was on it, and it got there.
                let same = |r: &Record| legs[0].members("people").any(|p| r.members("people").any(|q| p == q));
                self.records.values().filter(|r| r.kind() == "flight" && r.text("trip") == last.text("trip") && r.text("to") == last.text("to") && !legs.iter().any(|l| l.id == r.id) && same(r))
                    .filter(|r| self.begins(r).is_some_and(|m| !m.day_only && m.order() >= came.order())).filter_map(|r| r.moment("arrived")).min_by_key(|m| m.order()).map(|m| between(&plan, &m))
            }
        };
        self.owed_between(legs, late)
    }
    /// When one came to where the next flight had already left, if that is so.
    pub fn missed(&self, legs: &[&Record]) -> Option<Moment> {
        legs.windows(2).find_map(|w| { let (came, left) = (w[0].moment("arrived")?, w[1].moment("departed").or_else(|| w[1].moment("departs_expected")).or_else(|| w[1].moment("departs"))?); (!came.day_only && !left.day_only && between(&left, &came) > 0).then_some(came) })
    }
    fn owed_between(&self, legs: &[&Record], late: Option<i64>) -> Option<(&'static str, u32)> {
        let (first, last) = (legs.first()?, legs.last()?);
        let cancelled = legs.iter().any(|r| r.get("cancelled") == Some(&Value::Bool(true)));
        if !cancelled && late.is_none_or(|m| m < 180) { return None }
        let port = |r: &Record, k: &str| airports::airport(self.code(r.text(k)?)?);
        let (a, b) = (port(first, "from")?, port(last, "to")?);
        let apart = self.begins(first)?.local.date() >= jiff::civil::date(2021, 1, 1);
        let zone = |c: &str| if c == "GB" { Some(if apart { "GB" } else { "EU" }) } else { EUROPE.contains(&c).then_some("EU") };
        // From there with anyone; to there with an airline of theirs, on every flight. The British accept European ones too.
        let theirs = |z: &str| legs.iter().all(|r| self.flew(r).or_else(|| self.airline(r)).and_then(airlines::home).is_some_and(|h| !apart || h == z || z == "GB"));
        let rules = zone(a.country).or_else(|| zone(b.country).filter(|z| theirs(z)))?;
        let km = distance([a.lon, a.lat], [b.lon, b.lat]);
        let inside = zone(a.country) == Some("EU") && zone(b.country) == Some("EU") && rules == "EU";
        let step = if km <= 1500. { 0 } else if km <= 3500. || inside { 1 } else { 2 };
        // The longest ones, three hours late but not four, are owed half.
        let half = step == 2 && !cancelled && late.is_some_and(|m| m < 240);
        let sum = if rules == "GB" { [220, 350, 520][step] } else { [250, 400, 600][step] };
        Some((if rules == "GB" { "£" } else { "€" }, if half { sum / 2 } else { sum }))
    }
    /// That one leaves from another airport, station or terminal than one came to: which, from, to.
    pub fn moved(&self, a: &Record, b: &Record) -> Option<(&'static str, String, String)> {
        let (x, y) = (a.text("to")?, b.text("from")?);
        if x != y { let name = |p: &str| self.code(p).map_or_else(|| self.town(p), Into::into); return Some(("Another airport or station: {} → {}", name(x), name(y))) }
        let (x, y) = (a.text("to_terminal")?, b.text("from_terminal")?);
        (!x.trim().eq_ignore_ascii_case(y.trim())).then(|| ("Another terminal: {} → {}", x.into(), y.into()))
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
    /// All that the cards of a journey leave out.
    pub fn rest(&self, r: &Record) -> Vec<Section> {
        let mut out = self.about(r);
        for s in &mut out { s.lines.retain(|l| !l.of.iter().any(|(id, k)| *id == r.id && (ON_CARDS.contains(&k.as_str()) && !(k == "airline" && self.airline(r).is_some_and(|f| f.name != f.brand.name && self.operated_by(r).is_none_or(|o| o.0 != f.name))) || k.starts_with("people/")))) }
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
        let words = [sort.or(r.text("sort")).map(|s| SORTS.iter().find(|x| x.0 == s).map_or(s, |x| t(x.1)).to_string()), Some(what.to_string()).filter(|w| w != name), r.text("subject").filter(|s| *s != name).map(Into::into), r.text("from").map(Into::into), r.moment("received").map(|m| [Some(moment(&m)), offset(&m)].into_iter().flatten().collect::<Vec<_>>().join(" · ")), size, r.text("note").map(Into::into)];
        Some(Paper { id: file.into(), name: name.into(), about: words.into_iter().flatten().collect::<Vec<_>>().join(" · "), attached, sort, picture: if mime.starts_with("image/") { self.path(file) } else { None } })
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
pub mod tests {
    use super::*;
    use serde_json::json;
    /// Invented trips.
    pub fn sample() -> Data {
        let mut s = Store::in_memory().unwrap();
        let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
        s.edit(|e| {
            e.set("flight:1", "people/person:me/seat", "1A")?;
            for (p, code, city, x, y) in [("place:a", "OSL", "Oslo", 11.1, 60.2), ("place:b", "NRT", "Tokyo", 140.4, 35.8)] { e.set(p, "code", code)?; e.set(p, "city", city)?; e.set(p, "at", json!([x, y]))? }
            e.set("person:me", "name", "Ann Reed")?; e.set("person:bob", "name", "Bob Stone")?;
            e.set("trip:1", "name", "Tokyo")?; e.set("trip:1", "start", "2030-03-01")?; e.set("trip:1", "end", "2030-03-09")?; e.set("trip:1", "people/person:me", true)?; e.set("trip:1", "people/person:bob", true)?;
            for (k, v) in [("trip", json!("trip:1")), ("number", json!("XX 1")), ("from", json!("place:a")), ("to", json!("place:b")), ("departs", at("2030-03-01T12:00", "Europe/Oslo")), ("arrives", at("2030-03-02T08:00", "Asia/Tokyo")), ("people/person:me", json!(true)), ("later", json!("new"))] { e.set("flight:1", k, v)? }
            for (k, v) in [("trip", json!("trip:1")), ("name", json!("Inn")), ("arrives", at("2030-03-02T15:00", "Asia/Tokyo")), ("departs", at("2030-03-09T11:00", "Asia/Tokyo"))] { e.set("stay:1", k, v)? }
            Ok(())
        }).unwrap();
        let dir = std::env::temp_dir().join(format!("tripview-app-test-{}", std::process::id()));
        Data::from(&s, dir).unwrap()
    }
    #[test]
    fn stations_have_short_names() {
        for (long, short) in [("Central, Oslo, Norway", "Oslo Central"), ("Bodø, Bodø, Norway", "Bodø"), ("Bergen Centrale, Norway", "Bergen Centrale"), ("ESTACION DEL SUR, CALLE MAYOR 80, TOLEDO, Spain", "Toledo Estacion Del Sur"),
            ("Station North (Long Street 2, 1030 Town / Stad), Belgium", "Station North"), ("Utrecht - Bus (X), Some Lane 2, 5612 AB Utrecht, Netherlands", "Utrecht - Bus"), ("Oslo S", "Oslo S")] { assert_eq!(super::station(long), short) }
    }
    #[test]
    fn a_trip_is_put_together() {
        let d = sample();
        let t = d.trip("trip:1").unwrap();
        assert_eq!((t.items.join(" "), d.contents(t), span(t.start, t.end)), ("flight:1 stay:1".into(), "1 flight · 1 stay".into(), "1 – 9 Mar 2030".into()));
        let f = d.get("flight:1").unwrap();
        assert_eq!((d.title(f), d.minutes(f)), ("Oslo → Tokyo Narita".into(), Some(720))); // the clocks differ by eight hours
        assert_eq!(d.people, [ME, "person:bob"]);
    }
    #[test]
    fn a_change_of_planes_is_one_way_but_coming_back_is_not() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (i, f, to, a, b) in [("1", "x", "y", "2030-03-01T08:00", "2030-03-01T10:00"), ("2", "y", "z", "2030-03-01T12:30", "2030-03-01T18:00"), // changes in y
                ("3", "z", "y", "2030-03-02T08:00", "2030-03-02T10:00"), // turns back: another way, though it left within a day
                ("4", "y", "x", "2030-03-05T08:00", "2030-03-05T10:00")] { // three days in y
                let id = format!("flight:{i}");
                e.set(&id, "trip", "trip:1")?; e.set(&id, "from", format!("place:{f}"))?; e.set(&id, "to", format!("place:{to}"))?;
                e.set(&id, "departs", json!({ "local": a, "zone": "UTC" }))?; e.set(&id, "arrives", json!({ "local": b, "zone": "UTC" }))?;
            }
            e.set("trip:1", "name", "Round")
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-ways-{}", std::process::id()))).unwrap();
        assert_eq!(d.trips[0].ways.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1, 1]);
        let w = d.way("flight:1");
        assert_eq!((d.wait(w[0], w[1]), d.way_minutes(&w)), (Some(150), Some(600)));
    }
    /// Every value in the data that no page shows, as "record field: value".
    fn unseen(d: &Data) -> Vec<String> {
        let mut shown: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        let mut papers: BTreeMap<String, String> = BTreeMap::new();
        let items = d.trips.iter().flat_map(|t| std::iter::once(&t.id).chain(&t.items));
        for r in items.chain(&d.people).filter_map(|i| d.get(i)) {
            for l in d.about(r).into_iter().flat_map(|s| s.lines) { for of in l.of { let v = shown.entry(of).or_default(); v.push(l.value.clone()); if let Some(p) = &l.picture { v.push(p.display().to_string()) } } }
            for p in d.papers(r) { papers.insert(p.id, format!("{} {}", p.name, p.about)); }
        }
        let pictures: BTreeSet<&str> = d.records.values().flat_map(|r| ["picture", "logo", "cover"].iter().filter_map(|f| r.text(f)).chain(r.get("answer").and_then(|a| a.as_str().or(a["file"].as_str())))).collect(); // logos and tracks are drawn
        let mut out = vec![];
        for r in d.records.values().filter(|r| !["setting", "answer", "budget"].contains(&r.kind())) {
            let is = |k: &str| { let last = k.rsplit('/').next().unwrap(); kinds::kind(r.kind()).unwrap().fields.iter().find(|f| f.key == k).or(TRAVELLER.iter().find(|f| k.starts_with("people/") && f.key == last)).map_or(Type::Text, |f| f.is) };
            for k in r.fields().filter(|k| !DRAWN.contains(k)) {
                let v = r.get(k).unwrap();
                let ok = match k {
                    _ if *v == json!("") || *v == json!(false) && k.starts_with("people/") => true,
                    // The app names what it draws only for itself.
                    "name" if r.kind() == "file" && pictures.contains(r.id.as_str()) && ["Logo ", "Track "].iter().any(|n| v.as_str().unwrap().starts_with(n)) => true,
                    "trip" => d.trip(v.as_str().unwrap()).is_some_and(|t| t.items.contains(&r.id)),
                    "booking" => d.get(v.as_str().unwrap()).is_some(),
                    k if k.starts_with("files/") => papers.contains_key(&k[6..]),
                    // What a picture is made of is seen in the picture.
                    "bytes" | "type" if pictures.contains(r.id.as_str()) => true,
                    _ if r.kind() == "file" => papers.get(&r.id).is_some_and(|p| match k { "bytes" => p.contains(" B") || p.contains(" kB"), "type" => true, "received" => p.contains(&d.write(v, Type::Moment, false).unwrap()), _ => p.contains(v.as_str().unwrap()) }),
                    _ => shown.get(&(r.id.clone(), k.to_string())).is_some_and(|all| match is(k) {
                        Type::Of("file") => d.path(v.as_str().unwrap()).is_some_and(|p| all.contains(&p.display().to_string())),
                        _ if k.starts_with("people/") && k.matches('/').count() == 1 => true,
                        x => d.write(v, x, FIXED.contains(&k.rsplit('/').next().unwrap())).is_some_and(|w| all.iter().any(|a| *a == w || k.starts_with("people/") && a.contains(&w))),
                    }),
                };
                if !ok { out.push(format!("{} {k}: {v}", r.id)) }
            }
        }
        out
    }
    /// One of every kind, with every field it can have.
    #[test]
    fn a_flight_with_only_its_day_shows_no_hour() {
        let _turn = crate::words::TURN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("tripview-day-{}", std::process::id()));
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            e.set("trip:1", "name", "Lisbon")?;
            for (i, at) in [("flight:1", "2030-03-01"), ("flight:2", "2030-03-01T00:00:00")] {
                e.set(i, "trip", "trip:1")?; e.set(i, "from", "place:LIS")?; e.set(i, "to", "place:OPO")?;
                for k in ["departs", "arrives"] { e.set(i, k, serde_json::json!({ "local": at, "zone": "Europe/Lisbon" }))? }
            }
            e.set("flight:1", "took_off", serde_json::json!({ "local": "2030-03-01T09:10:00", "zone": "Europe/Lisbon" }))
        }).unwrap();
        let d = Data::from(&s, dir).unwrap();
        let (day, night) = (d.get("flight:1").unwrap(), d.get("flight:2").unwrap());
        let (a, b) = (d.end(day, true), d.end(night, true));
        assert_eq!((a.planned, a.date.as_str(), a.late), (None, "1 Mar 2030", None));
        assert_eq!((b.planned.as_deref(), d.minutes(day), d.wait(day, night)), (Some("00:00"), None, None));
    }
    #[test]
    fn the_card_on_the_desktop_shows_what_is_needed_next() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            let at = |t: &str| serde_json::json!({ "local": t, "zone": "Europe/Oslo" });
            for (id, a, b) in [("flight:1", "2030-03-01T10:00", "2030-03-01T12:00"), ("stay:1", "2030-03-01T15:00", "2030-03-08T10:00"), ("flight:2", "2030-03-08T14:00", "2030-03-08T16:00"), ("flight:3", "2030-03-02T10:00", "2030-03-02T12:00")] {
                let t = if id == "flight:3" { "trip:2" } else { "trip:1" };
                e.set(id, "trip", t)?; e.set(id, if id.starts_with("stay") { "arrives" } else { "departs" }, at(a))?; e.set(id, if id.starts_with("stay") { "departs" } else { "arrives" }, at(b))?;
            }
            e.set("trip:1", "people/person:me", true)?; e.set("trip:2", "people/person:x", true)
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-ahead-{}", std::process::id()))).unwrap();
        let of = |t: &str| d.ahead(t.parse().unwrap()).map(|r| r.id.as_str());
        // Weeks before, in the air, at the belt, in the hotel, the day before the way home, and after all. Never the flight of somebody else.
        assert_eq!(["2030-01-01T10:00:00Z", "2030-03-01T10:00:00Z", "2030-03-01T11:20:00Z", "2030-03-02T09:30:00Z", "2030-03-07T10:00:00Z", "2030-04-01T10:00:00Z"].map(of), [Some("flight:1"), Some("flight:1"), Some("flight:1"), Some("stay:1"), Some("flight:2"), None]);
    }
    #[test]
    fn one_is_told_when_to_be_at_the_gate() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { for (id, c) in [("flight:1", "FR"), ("flight:2", "SK")] { e.set(id, "airline", format!("company:{c}"))?; e.set(id, "departs", serde_json::json!({ "local": "2030-03-01T00:20:00", "zone": "Europe/Rome" }))? } Ok(()) }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-gate-{}", std::process::id()))).unwrap();
        let of = |id: &str, now: &str| d.deadlines(d.get(id).unwrap(), now.parse().unwrap()).map(|x| x.0);
        // Before midnight for a flight just after it. Nothing once it has left, nor for an airline that does not say it clearly.
        assert_eq!(of("flight:1", "2030-02-28T12:00:00Z").unwrap(), [("Bags handed in by", "23:20".to_string()), ("At the gate by", "23:50".into())]);
        assert_eq!((of("flight:1", "2030-03-02T12:00:00Z"), of("flight:2", "2030-02-28T12:00:00Z")), (None, None));
    }
    #[test]
    fn a_flight_has_three_parts_once_all_its_times_are_known() {
        let mut s = Store::in_memory().unwrap();
        let mut put = |k: &str, t: &str, z: &str| { s.edit(|e| e.set("flight:1", k, serde_json::json!({ "local": format!("2030-03-01T{t}:00"), "zone": z }))).unwrap(); Data::from(&s, std::env::temp_dir().join(format!("tripview-phases-{}", std::process::id()))).unwrap() };
        put("departed", "10:00", "Europe/Lisbon"); put("took_off", "10:14", "Europe/Lisbon");
        let d = put("landed", "13:20", "Europe/Rome"); assert!(d.phases(d.get("flight:1").unwrap()).is_none());
        let d = put("arrived", "13:26", "Europe/Rome"); assert_eq!(d.phases(d.get("flight:1").unwrap()).unwrap().map(|p| p.1), [14, 126, 6]);
        // At the gate before it landed: one of them is wrong, and nobody knows which.
        let d = put("arrived", "13:10", "Europe/Rome"); assert!(d.phases(d.get("flight:1").unwrap()).is_none());
    }
    #[test]
    fn a_flight_added_late_is_looked_for_once() {
        let dir = std::env::temp_dir().join(format!("tripview-dig-{}", std::process::id()));
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            e.set("trip:1", "name", "Lisbon")?;
            for (p, at) in [("place:LIS", [-9.13, 38.77]), ("place:OPO", [-8.68, 41.24])] { e.set(p, "at", serde_json::json!(at))? }
            // Too old, two that fit, one of today, and one without a plane.
            for (i, day, tail) in [("flight:1", "2022-03-01", "XX-AAA"), ("flight:2", "2028-03-01", "XX-BBB"), ("flight:3", "2029-03-01", "XX-CCC"), ("flight:4", "2030-03-01", "XX-DDD"), ("flight:5", "2029-04-01", "")] {
                e.set(i, "trip", "trip:1")?; e.set(i, "from", "place:LIS")?; e.set(i, "to", "place:OPO")?;
                if !tail.is_empty() { e.set(i, "registration", tail)? }
                for (k, h) in [("departs", "10"), ("arrives", "11")] { e.set(i, k, serde_json::json!({ "local": format!("{day}T{h}:00:00"), "zone": "Europe/Lisbon" }))? }
            }
            Ok(())
        }).unwrap();
        let now = "2030-03-01T18:00:00Z".parse().unwrap();
        let dig = |s: &Store, page: Option<&str>| Data::from(s, dir.clone()).unwrap().to_dig(page, now).map(|(r, _)| r.id.clone()).collect::<Vec<_>>();
        assert_eq!((dig(&s, None), dig(&s, Some("flight:2"))), (vec!["flight:3".into(), "flight:2".to_string()], vec!["flight:2".into(), "flight:3".to_string()]));
        // Nobody heard it: never again, until its plane is corrected.
        let sought = { let d = Data::from(&s, dir.clone()).unwrap(); d.way_of(d.get("flight:3").unwrap()).unwrap().sought() };
        s.edit(|e| e.set("answer:track-3", "answer", serde_json::json!({ "file": null, "archive": sought, "fields": {} }))).unwrap();
        assert_eq!(dig(&s, None), ["flight:2"]);
        s.edit(|e| e.set("flight:3", "registration", "XX-EEE")).unwrap();
        assert_eq!(dig(&s, None), ["flight:3", "flight:2"]);
    }
    #[test]
    fn no_field_of_any_kind_stays_hidden() {
        let _turn = crate::words::TURN.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("tripview-all-{}", std::process::id()));
        let picture = Files::open(dir.join("files")).unwrap().put(b"picture").unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for k in KINDS.iter().filter(|k| !["setting", "answer", "budget"].contains(&k.id)) {
                let id = if k.id == "file" { picture.clone() } else if k.id == "person" { ME.into() } else { format!("{}:1", k.id) };
                for f in k.fields {
                    let v = match f.is {
                        Type::Set("person") => { e.set(&id, &format!("people/{ME}"), true)?; for t in TRAVELLER.iter().filter(|t| t.is != Type::Of("file")) { e.set(&id, &format!("people/{ME}/{}", t.key), format!("my {}", t.key))? } continue }
                        Type::Set(_) => { if k.id != "file" { e.set(&id, &format!("files/{picture}"), true)? } continue }
                        Type::Of("file") => json!(picture), Type::Of("person") => json!(ME), Type::Of(o) => json!(format!("{o}:1")),
                        Type::Number => json!(61), Type::Yes => json!(true), Type::Money => json!({ "amount": 5, "currency": "EUR" }), Type::Date => json!("2030-03-01"),
                        Type::Moment => json!({ "local": "2030-03-01T10:00", "zone": "Asia/Kolkata" }), Type::Point => json!([1, 5]), Type::Link => json!("https://example.org"),
                        _ => json!(format!("a {}", f.key)),
                    };
                    e.set(&id, f.key, v)?;
                }
                if k.id != "file" { e.set(&id, "from_the_future", "new")? }
            }
            e.set(ME, "loyalty/company:1", "123")
        }).unwrap();
        let d = Data::from(&s, dir).unwrap();
        assert_eq!(unseen(&d), Vec::<String>::new());
        assert!(d.about(d.get("flight:1").unwrap()).iter().flat_map(|s| &s.lines).any(|l| l.value.ends_with("UTC+5:30")));
    }
    /// What the lists leave to the cards must be on the cards.
    #[test]
    // The purpose is on the ticket, put there by the page itself.
    fn the_cards_show_what_the_lists_leave_out() {
        let mut s = Store::in_memory().unwrap();
        let journeys: Vec<_> = KINDS.iter().filter(|k| k.shape == Shape::Journey).collect();
        s.edit(|e| {
            e.set("company:1", "name", "The company")?;
            for (p, n) in [("place:from", "Fromtown"), ("place:to", "Totown")] { e.set(p, "name", n)? }
            for k in &journeys { for (i, f) in k.fields.iter().filter(|f| ON_CARDS.contains(&f.key) && !["cancelled", "purpose"].contains(&f.key)).enumerate() {
                let v = match f.is { Type::Moment => json!({ "local": format!("2030-03-01T10:{i:02}"), "zone": "UTC" }), Type::Of("place") => json!(format!("place:{}", f.key)), Type::Of(_) => json!("company:1"), _ => json!(format!("<{}>", f.key)) };
                e.set(&format!("{}:1", k.id), f.key, v)?;
            } }
            Ok(())
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-cards-{}", std::process::id()))).unwrap();
        for k in journeys {
            let r = d.get(&format!("{}:1", k.id)).unwrap();
            let plane = d.plane(r).map(|p| [p.model, p.registration]);
            let cards = format!("{:?} {:?} {} {plane:?}", d.end(r, true), d.end(r, false), d.called_by(r)) + &d.operated_by(r).map(|o| o.0).unwrap_or_default();
            for f in k.fields.iter().filter(|f| ON_CARDS.contains(&f.key) && !["cancelled", "purpose"].contains(&f.key)) {
                let want = match f.is { Type::Moment => time(&r.moment(f.key).unwrap()), Type::Of("place") => d.town(r.text(f.key).unwrap()), Type::Of(_) => "The company".into(), _ => r.text(f.key).unwrap().to_string() };
                assert!(cards.contains(&want), "{} {}: {want}", k.id, f.key);
            }
        }
    }
    #[test]
    fn parts_of_a_brand_fly_as_one() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (i, code, number, day) in [(1, "U2", "U21", "2030-01-01"), (2, "EC", "EC2", "2030-01-02"), (3, "MW", "MW3", "2030-01-03"), (4, "AZ", "AZ4", "2019-01-04"), (5, "AZ", "AZ5", "2030-01-05"), (6, "ZZ", "ZZ6", "2030-01-06")] {
                let f = format!("flight:{i}"); e.set(&format!("company:{code}"), "code", code)?;
                for (k, v) in [("airline", json!(format!("company:{code}"))), ("number", json!(number)), ("departs", json!({ "local": format!("{day}T10:00"), "zone": "UTC" })), ("trip", json!("trip:1")), ("people/person:me", json!(true)), ("registration", json!("XX-ABC"))] { e.set(&f, k, v)? }
            }
            e.set("trip:1", "people/person:me", true)?; e.set("trip:1", "purpose", "leisure")
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-brands-{}", std::process::id()))).unwrap();
        let by = |i: usize| d.called_by(d.get(&format!("flight:{i}")).unwrap());
        assert_eq!([1, 2, 3, 4, 5, 6].map(by), ["U21 · easyJet", "U22 · easyJet", "FR3 · Ryanair", "AZ4 · Alitalia", "AZ5 · ITA Airways", "ZZ6 · ZZ"]);
        assert_eq!(d.count(ME, "2031-01-01".parse().unwrap()).airlines, 5);
        let logo = |i: usize| d.logo(d.get(&format!("flight:{i}")).unwrap()).map(|p| p.file_name().unwrap().to_str().unwrap().to_string());
        assert_eq!([1, 2, 3, 4, 5, 6].map(logo), ["U2.png", "U2.png", "FR.png", "AZA-2015-06.png", "AZ.png", ""].map(|n| Some(n.to_string()).filter(|n| !n.is_empty())));
        let f = d.get("flight:2").unwrap();
        assert_eq!((d.plane(f).unwrap().flown, d.purpose(f)), (5, Some("leisure")));
    }
    /// Who flew the flights of long ago, looked up by hand, where nothing is said yet: `OPERATORS=file` with `{"flight:…": "XX"}`.
    #[test]
    #[ignore = "writes into the folder of data it is given"]
    fn operators_found_by_hand() {
        let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let all: BTreeMap<String, String> = serde_json::from_slice(&std::fs::read(std::env::var("OPERATORS").unwrap()).unwrap()).unwrap();
        let mut s = Store::open(&folder.join("tripview.db")).unwrap(); let d = Data::from(&s, folder.clone()).unwrap();
        let new: Vec<_> = all.iter().filter(|(f, _)| d.get(f).is_some_and(|r| r.text("operator").is_none())).collect();
        s.edit(|e| { for (f, c) in &new { let id = format!("company:{c}"); if d.get(&id).is_none() { e.set(&id, "code", c.as_str())? } e.set(f, "operator", id)? } Ok(()) }).unwrap();
        let d = Data::from(&s, folder).unwrap();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for r in d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)) { if let Some((name, logo)) = d.operated_by(r) { *counts.entry(format!("{name}{}", if logo.is_some() { "" } else { " (no logo)" })).or_default() += 1 } }
        println!("{} written, {counts:?}", new.len());
    }
    #[test]
    fn who_flew_it_is_said_where_it_is_another() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (i, airline, number, tail, operator) in [(1, "FR", "FR1", "9H-ABC", ""), (2, "FR", "FR2", "EI-ABC", ""), (3, "MW", "MW3", "SP-ABC", ""), (4, "MW", "MW4", "", ""), (5, "U2", "EJU5", "", ""), (6, "BT", "BT6", "YR-XXX", "V3"), (7, "AZ", "AZ7", "", "AZ"), (8, "BT", "BT8", "", "?"), (9, "BT", "BT9", "", "")] {
                let f = format!("flight:{i}"); e.set(&format!("company:{airline}"), "code", airline)?;
                for (k, v) in [("airline", json!(format!("company:{airline}"))), ("number", json!(number)), ("departs", json!({ "local": format!("2030-01-0{i}T10:00"), "zone": "UTC" })), ("trip", json!("trip:1")), ("people/person:me", json!(true))] { e.set(&f, k, v)? }
                if !tail.is_empty() { e.set(&f, "registration", tail)? } if !operator.is_empty() { e.set(&f, "operator", format!("company:{operator}"))? }
            }
            e.set("company:?", "name", "Somebody")?; e.set("trip:1", "people/person:me", true)
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-flew-{}", std::process::id()))).unwrap();
        let by = |i: usize| d.operated_by(d.get(&format!("flight:{i}")).unwrap());
        assert_eq!([1, 2, 3, 4, 5, 6, 7, 8, 9].map(|i| by(i).map(|o| o.0)), [Some("Malta Air"), None, Some("Buzz"), Some("Malta Air"), Some("easyJet Europe"), Some("Carpatair"), None, Some("Somebody"), None].map(|n| n.map(String::from)));
        assert_eq!([1, 5, 6].map(|i| by(i).unwrap().1.unwrap().file_name().unwrap().to_str().unwrap().to_string()), ["MW.png", "U2.png", "V3.png"]);
        let s = d.stats(ME, "2031-01-01".parse().unwrap(), &Default::default());
        assert_eq!(s.airlines.iter().map(|g| g.flights.len()).sum::<usize>(), 9);
        assert_eq!(s.operators.iter().map(|g| (g.name.as_str(), g.flights.len())).collect::<Vec<_>>(), [("Malta Air", 2), ("Buzz", 1), ("Carpatair", 1), ("ITA Airways", 1), ("Ryanair", 1), ("Somebody", 1), ("airBaltic", 1), ("easyJet Europe", 1)]);
    }
    #[test]
    fn lateness_counts_across_midnight_and_zones() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (k, t, z) in [("departs", "2030-03-01T23:50", "Europe/Oslo"), ("departed", "2030-03-02T00:20", "Europe/Oslo"), ("arrives", "2030-03-02T10:00", "Asia/Tokyo"), ("arrived", "2030-03-02T09:48", "Asia/Tokyo")] { e.set("flight:1", k, json!({ "local": t, "zone": z }))? }
            Ok(())
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-late-{}", std::process::id()))).unwrap();
        let r = d.get("flight:1").unwrap();
        let (a, z) = (d.end(r, true), d.end(r, false));
        assert_eq!((a.late, a.real.as_deref(), z.late), (Some(30), Some("00:20 +1"), Some(-12)));
        assert_eq!(d.clock_change(r), Some(480));
        assert_eq!(d.state(&[r], "2030-03-01T12:00:00Z".parse().unwrap()), State::Done);
    }
    #[test]
    fn what_comes_next_and_what_may_be_owed() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for c in ["MXP", "LHR", "JFK", "FCO"] { e.set(&format!("place:{c}"), "code", c)? }
            let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
            for (id, who, from, to, day, arrived) in [("a", "FR", "MXP", "LHR", "2024-03-01", "15:10"), ("b", "DL", "JFK", "MXP", "2024-03-01", "18:00"), ("c", "AZ", "JFK", "FCO", "2024-03-01", "15:30"), ("d", "BA", "LHR", "JFK", "2024-03-01", "18:00"), ("e", "BA", "LHR", "JFK", "2019-03-01", "18:00"), ("f", "FR", "MXP", "FCO", "2024-03-01", "14:59")] {
                let id = format!("flight:{id}");
                for (k, v) in [("airline", json!(format!("company:{who}"))), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(&format!("{day}T10:00"), "UTC")), ("arrives", at(&format!("{day}T12:00"), "UTC")), ("arrived", at(&format!("{day}T{arrived}"), "UTC"))] { e.set(&id, k, v)? }
            }
            for (k, t) in [("boarding", "09:20"), ("departs", "10:00"), ("arrives", "12:00")] { e.set("flight:n", k, at(&format!("2030-01-01T{t}"), "UTC"))? }
            Ok(())
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-owed-{}", std::process::id()))).unwrap();
        let owed = |id: &str| d.owed(d.get(&format!("flight:{id}")).unwrap());
        assert_eq!(["a", "b", "c", "d", "e", "f"].map(owed), [Some(("€", 250)), None, Some(("€", 300)), Some(("£", 520)), Some(("€", 600)), None]);
        let (a, f) = (d.get("flight:a").unwrap(), d.get("flight:f").unwrap());
        assert_eq!(d.moved(a, f), Some(("Another airport or station: {} → {}", "LHR".into(), "MXP".into())));
        assert_eq!(d.moved(d.get("flight:b").unwrap(), f), None);
        let next = |t: &str| d.next(d.get("flight:n").unwrap(), format!("2030-01-01T{t}:00Z").parse().unwrap());
        assert_eq!(["09:00", "09:30", "11:15", "13:00"].map(next), [Some(("Boarding in {}", 20)), Some(("Boarding now, leaves in {}", 30)), Some(("On board, lands in {}", 45)), None]);
    }
    #[test]
    fn an_airport_knows_the_flights_one_had_there() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for c in ["LIN", "OSL"] { e.set(&format!("place:{c}"), "code", c)? }
            for (n, day, from, to, late, who) in [(1, 1, "LIN", "OSL", 5, "me"), (2, 2, "OSL", "LIN", 90, "me"), (3, 3, "LIN", "OSL", 40, "me"), (4, 4, "LIN", "OSL", 12, "me"), (5, 5, "LIN", "OSL", 50, "x")] {
                let id = format!("flight:{n}"); let at = |h: u32, m: u32| json!({ "local": format!("2024-03-{day:02}T{h:02}:{m:02}"), "zone": "UTC" });
                for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", at(10, 0)), ("departed", at(10 + late / 60, late % 60)), ("arrives", at(13, 0))] { e.set(&id, k, v)? }
                e.set(&id, &format!("people/person:{who}"), true)?;
            }
            e.set("trip:1", "name", "North")?; e.set("trip:1", "people/person:me", true)
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-airport-{}", std::process::id()))).unwrap();
        assert_eq!(d.at_airport("place:LIN").iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["flight:1", "flight:2", "flight:3", "flight:4"]);
        assert_eq!([d.usually_late("place:LIN", true), d.usually_late("place:OSL", true), d.usually_late("place:LIN", false)], [Some(12), None, None]);
        assert_eq!(d.end(d.get("flight:1").unwrap(), true).airport.as_deref(), Some("place:LIN"));
        // One nobody flew to has a page as well, and a star taken away is gone.
        assert_eq!((d.airport("place:MXP").unwrap().code, d.airport_town("place:MXP").contains("Malpensa"), d.airport("place:hotel").is_none()), ("MXP", true, true));
        s.edit(|e| { for (p, on) in [("place:OSL", true), ("place:MXP", true), ("place:LIN", false), ("place:hotel", true)] { e.set(FAVOURITES, p, on)? } Ok(()) }).unwrap();
        let mut stars = Data::from(&s, std::env::temp_dir()).unwrap().favourites(); stars.sort();
        assert_eq!(stars, ["place:MXP", "place:OSL"]);
    }
    #[test]
    fn a_missed_connection_counts_to_the_end_of_the_booking() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (c, x, y) in [("MXP", 8.73, 45.63), ("LHR", -0.45, 51.47), ("JFK", -73.78, 40.64), ("CDG", 2.55, 49.01)] { e.set(&format!("place:{c}"), "code", c)?; e.set(&format!("place:{c}"), "at", json!([x, y]))? }
            // By trip: a, both flown, the second late. b, missed, and there by another flight five hours late. c, missed, and nothing said of how one went on. d, as b, on two bookings. e, as b, with someone else on the other flight.
            for (trip, code, late, to_paris, new) in [("a", "1", "14:00", "22:30", None), ("b", "1", "16:30", "18:30", Some("me")), ("c", "1", "16:30", "18:30", None), ("d", "2", "16:30", "18:30", Some("me")), ("e", "1", "16:30", "18:30", Some("x"))] {
                let mut fly = |n: &str, booking: &str, from: &str, to: &str, leaves: &str, lands: &str, landed: &str, who: &str| {
                    let id = format!("flight:{trip}{n}");
                    for (k, v) in [("trip", json!(format!("trip:{trip}"))), ("booking", json!(format!("booking:{booking}"))), ("airline", json!("company:AF")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}")))] { e.set(&id, k, v)? }
                    for (k, t) in [("departs", leaves), ("arrives", lands), ("arrived", landed)] { if !t.is_empty() { e.set(&id, k, json!({ "local": format!("2024-03-01T{t}"), "zone": "UTC" }))? } }
                    e.set(&id, &format!("people/person:{who}"), true)
                };
                fly("1", "1", "MXP", "CDG", "12:00", "13:30", late, "me")?;
                fly("2", code, "CDG", "JFK", "15:00", "18:30", if new.is_none() && trip == "a" { to_paris } else { "" }, "me")?;
                if let Some(who) = new { fly("3", "1", "CDG", "JFK", "20:00", "23:30", "23:30", who)? }
                e.set(&format!("trip:{trip}"), "name", trip)?;
            }
            Ok(())
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-missed-{}", std::process::id()))).unwrap();
        let of = |t: &str| { let legs = d.way(&format!("flight:{t}1")); assert_eq!(legs.len(), 2, "{t}"); (d.missed(&legs).is_some(), d.owed_on_the_way(&legs)) };
        assert_eq!(["a", "b", "c", "d", "e"].map(of), [(false, Some(("€", 600))), (true, Some(("€", 600))), (true, None), (true, None), (true, None)]);
    }
    #[test]
    fn another_airport_of_the_same_city_is_a_change_too() {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (c, x, y) in [("MXP", 8.73, 45.63), ("LIN", 9.28, 45.45), ("BRI", 16.76, 41.14), ("OSL", 11.1, 60.2)] { e.set(&format!("place:{c}"), "code", c)?; e.set(&format!("place:{c}"), "at", json!([x, y]))? }
            for (id, from, to, a, b) in [("1", "OSL", "MXP", "08:00", "11:00"), ("2", "LIN", "BRI", "15:00", "16:30")] {
                let id = format!("flight:{id}");
                for (k, v) in [("trip", json!("trip:1")), ("from", json!(format!("place:{from}"))), ("to", json!(format!("place:{to}"))), ("departs", json!({ "local": format!("2030-03-01T{a}"), "zone": "Europe/Rome" })), ("arrives", json!({ "local": format!("2030-03-01T{b}"), "zone": "Europe/Rome" }))] { e.set(&id, k, v)? }
            }
            e.set("trip:1", "name", "South")
        }).unwrap();
        let d = Data::from(&s, std::env::temp_dir().join(format!("tripview-moved-{}", std::process::id()))).unwrap();
        assert_eq!(d.trips[0].ways, vec![vec!["flight:1".to_string(), "flight:2".into()]]);
        assert_eq!(d.moved(d.get("flight:1").unwrap(), d.get("flight:2").unwrap()).unwrap().1, "MXP");
    }
    #[test]
    fn a_type_is_known_by_code_or_by_name() {
        assert_eq!(["Airbus A320neo (A20N)", "Boeing 737-800", "Boeing 717 (B717)", "Airbus A330 (A330)", "Something else"].map(type_of), [Some("A20N"), Some("B738"), Some("B712"), Some("A332"), None]);
    }
    /// The same for real data: `TRIPVIEW_DATA=folder cargo test --lib -- --ignored --nocapture`
    #[test]
    #[ignore = "needs a folder with data"]
    fn every_flight_has_its_plane() {
        let folder = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let d = Data::from(&Store::open(&folder.join("tripview.db")).unwrap(), folder).unwrap();
        let (mut count, mut missing) = (BTreeMap::<String, usize>::new(), BTreeSet::new());
        for r in d.records.values().filter(|r| r.kind() == "flight") {
            let near = d.plane(r).map(|p| p.picture.map(|p| p.near));
            *count.entry(match near { None => "nothing known of it".into(), Some(None) => "no picture".into(), Some(Some(n)) => format!("{n:?}") }).or_default() += 1;
            if near == Some(None) { missing.insert(format!("{} {} {}", d.airline(r).map_or("?", |f| f.brand.code), r.text("aircraft").unwrap_or("?"), r.text("registration").unwrap_or(""))); }
        }
        println!("{count:#?}");
        assert!(missing.is_empty(), "{missing:#?}");
    }
    #[test]
    #[ignore = "needs a folder with data"]
    fn nothing_in_this_data_stays_hidden() {
        let _turn = crate::words::TURN.lock().unwrap_or_else(|e| e.into_inner());
        let f = PathBuf::from(std::env::var("TRIPVIEW_DATA").unwrap());
        let d = Data::from(&Store::open(&f.join("tripview.db")).unwrap(), f).unwrap();
        let u = unseen(&d); for x in u.iter().take(80) { println!("{x}") }
        println!("{} of {} are hidden", u.len(), d.records.values().map(|r| r.fields().count()).sum::<usize>());
        assert!(u.is_empty());
    }
    #[test]
    fn every_field_is_shown_even_one_from_a_newer_version() {
        let d = sample();
        let s = d.sections(d.get("flight:1").unwrap());
        let find = |n: &str| s.iter().flat_map(|s| &s.lines).find(|l| l.name == n).unwrap().value.as_str();
        assert_eq!((find("Flight"), find("Ann Reed"), find("later")), ("XX 1", "seat 1A", "new"));
        assert_eq!(d.subtitle(d.get("stay:1").unwrap()).split(" · ").next(), Some("7 nights"));
    }
    #[test]
    fn it_reminds_once_each_and_never_late() {
        let at = |t: &str, z: &str| json!({ "local": t, "zone": z });
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            e.set("trip:n", "owner", ME)?; e.set("trip:n", &format!("people/{ME}"), true)?; e.set("company:AZ", "code", "AZ")?;
            for (f, no) in [("flight:n", "AZ 1"), ("flight:c", "AZ 2")] { e.set(f, "trip", "trip:n")?; e.set(f, "number", no)?; e.set(f, "airline", "company:AZ")?; e.set(f, "departs", at("2030-01-05T10:00", "UTC"))?; e.set(f, "arrives", at("2030-01-05T12:00", "UTC"))?; }
            e.set("flight:n", "boarding", at("2030-01-05T09:20", "UTC"))?; e.set("flight:c", "cancelled", true)?;
            e.set("bus:n", "trip", "trip:n")?; e.set("bus:n", "departs", at("2030-01-06T10:00", "UTC"))?; e.set("bus:n", "arrives", at("2030-01-06T12:00", "UTC"))?;
            e.set("trip:f", "owner", "person:x")?; e.set("trip:f", "people/person:x", true)?; e.set("bus:f", "trip", "trip:f")?; e.set("bus:f", "departs", at("2030-01-06T10:00", "UTC"))?;
            Ok(())
        }).unwrap();
        let due = |s: &Store, t: &str| Data::from(s, std::env::temp_dir().join(format!("tripview-remind-{}", std::process::id()))).unwrap().reminders(format!("2030-01-{t}:00Z").parse().unwrap()).into_iter().map(|r| (r.key, r.minutes)).collect::<Vec<_>>();
        let one = |k: &str, m| vec![(k.to_string(), m)];
        assert_eq!(due(&s, "03T09:00"), vec![]);
        assert_eq!(due(&s, "03T10:00"), one("flight:n open", 2880));
        assert_eq!(due(&s, "05T06:30"), one("flight:n closes", 150));
        assert_eq!(due(&s, "05T08:55"), [one("flight:n closes", 5), one("flight:n boarding", 25)].concat());
        assert_eq!(due(&s, "05T10:01"), vec![]);
        assert_eq!((due(&s, "06T08:59"), due(&s, "06T09:15"), due(&s, "06T10:00")), (vec![], one("bus:n leaves", 45), vec![]));
        // With the boarding pass there is nothing left to check in for.
        s.edit(|e| { e.set("file:b", "sort", "boarding")?; e.set("flight:n", "files/file:b", true) }).unwrap();
        assert_eq!((due(&s, "03T10:00"), due(&s, "05T08:55")), (vec![], one("flight:n boarding", 25)));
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
