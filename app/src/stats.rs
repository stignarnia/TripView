//! Everything counted over the flights of one person: those flown, and not those only planned.
//! Every number is a list of flights, so that pressing it can show them.
use crate::{airlines, data::{Data, between_days}, words::{country, month_name, weekday_name}};
use jiff::civil::{Date, date};
use std::{collections::{BTreeMap, BTreeSet}, sync::LazyLock};
use tripview_core::{Record, airports::{self, distance}};

pub type Flights = Vec<String>;

/// Which flights are counted: all of them, or those of a year, between two days, for one purpose.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Sieve { pub year: Option<i16>, pub from: Option<Date>, pub to: Option<Date>, pub purpose: Option<&'static str> }
impl Sieve {
    pub fn open(&self) -> bool { *self == Self::default() }
    fn lets(&self, d: &Data, r: &Record, on: Date) -> bool {
        self.year.is_none_or(|y| y == on.year()) && self.from.is_none_or(|f| f <= on) && self.to.is_none_or(|t| on <= t) && self.purpose.is_none_or(|p| d.purpose(r) == Some(p))
    }
}

/// Things of one sort, such as airports, the most frequent first.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Group { pub key: String, pub name: String, pub below: String, pub flights: Flights }

/// One column of the chart: what stands under it, its name in full, and its flights.
#[derive(Clone, Debug)]
pub struct Column { pub foot: String, pub name: String, pub flights: Flights }

/// The two ends of something measured: which flight, and how much.
pub type Ends = Option<(Peak, Peak)>;
#[derive(Clone, Debug, PartialEq)]
pub struct Peak { pub flight: String, pub much: f64 }

#[derive(Default, Debug)]
pub struct Stats {
    pub flights: Flights, pub home: Flights, pub abroad: Flights,
    /// Of flights whose ends are known, and whose times are.
    pub km: f64, pub measured: usize, pub minutes: u64, pub timed: usize,
    pub by_time: Ends, pub by_distance: Ends,
    /// How old the planes were on the day, in years: all together, of how many flights, and the oldest and newest.
    pub age: f64, pub aged: Flights, pub by_age: Ends,
    pub columns: Vec<Column>,
    /// Years with flights, before anything is left out, newest first.
    pub all_years: Vec<i16>,
    pub years: Vec<Column>, pub months: Vec<Column>, pub weekdays: Vec<Column>, pub seasons: [Flights; 4],
    /// Morning, day, and evening with the night, by the clock at departure.
    pub hours: [Flights; 3],
    /// For the calendar: flights of each day.
    pub days: BTreeMap<Date, Flights>,
    pub early: Flights, pub on_time: Flights, pub late: Flights, pub cancelled: Flights,
    /// Minutes lost on the flights that were late, and the worst of them.
    pub lost: u64, pub worst: Option<Peak>,
    pub countries: Vec<Group>, pub airports: Vec<Group>, pub airlines: Vec<Group>, /// By who flew. Empty if that was always the one that sold it.
    pub operators: Vec<Group>, pub alliances: Vec<Group>, pub models: Vec<Group>, pub makers: Vec<Group>, pub tails: Vec<Group>, pub routes: Vec<Group>,
    pub seats: Vec<Group>, pub cabins: Vec<Group>, /** Seats with something special, such as more legroom. */ pub special: Vec<Group>, /** Flights of which it is known: by the map of the plane, or as the user said. */ pub mapped: Flights, pub purposes: Vec<Group>,
}

#[derive(Default)]
struct Count(BTreeMap<String, Group>);
impl Count {
    fn add(&mut self, flight: &str, key: impl Into<String>, name: impl Into<String>, below: impl Into<String>) {
        let key = key.into();
        self.0.entry(key.clone()).or_insert_with(|| Group { key, name: name.into(), below: below.into(), flights: vec![] }).flights.push(flight.into());
    }
    fn ranked(self) -> Vec<Group> { let mut v: Vec<_> = self.0.into_values().collect(); v.sort_by(|a, b| b.flights.len().cmp(&a.flights.len()).then_with(|| a.name.cmp(&b.name))); v }
}
fn peaks(ends: &mut Ends, flight: &str, much: f64) {
    let this = || Peak { flight: flight.into(), much };
    match ends { None => *ends = Some((this(), this())), Some((most, least)) => { if much > most.much { *most = this() } if much < least.much { *least = this() } } }
}

/// By continent: the 193 members of the United Nations with the Vatican and Palestine, then everywhere else that has a code.
pub const CONTINENTS: [(&str, &str, &str); 6] = [
    ("Europe", "AD AL AT BA BE BG BY CH CY CZ DE DK EE ES FI FR GB GR HR HU IE IS IT LI LT LU LV MC MD ME MK MT NL NO PL PT RO RS RU SE SI SK SM UA VA", "AX FO GG GI IM JE SJ XK"),
    ("Asia", "AE AF AM AZ BD BH BN BT CN GE ID IL IN IQ IR JO JP KG KH KP KR KW KZ LA LB LK MM MN MV MY NP OM PH PK PS QA SA SG SY TH TJ TL TM TR UZ VN YE", "CC CX HK IO MO TW"),
    ("Africa", "AO BF BI BJ BW CD CF CG CI CM CV DJ DZ EG ER ET GA GH GM GN GQ GW KE KM LR LS LY MA MG ML MR MU MW MZ NA NE NG RW SC SD SL SN SO SS ST SZ TD TG TN TZ UG ZA ZM ZW", "EH RE SH YT"),
    ("North America", "AG BB BS BZ CA CR CU DM DO GD GT HN HT JM KN LC MX NI PA SV TT US VC", "AI AW BL BM BQ CW GL GP KY MF MQ MS PM PR SX TC VG VI"),
    ("South America", "AR BO BR CL CO EC GY PE PY SR UY VE", "FK GF GS"),
    ("Oceania", "AU FJ FM KI MH NR NZ PG PW SB TO TV VU WS", "AS CK GU MP NC NF NU PF PN TK UM WF"),
];
pub const COUNTRIES: usize = 195;
pub fn continent(code: &str) -> Option<&'static str> { CONTINENTS.iter().find(|c| c.1.contains(code) || c.2.contains(code)).map(|c| c.0) }
/// One of the 195, and not a territory of theirs.
pub fn sovereign(code: &str) -> bool { static ALL: LazyLock<BTreeSet<&str>> = LazyLock::new(|| CONTINENTS.iter().flat_map(|c| c.1.split(' ')).collect()); ALL.contains(code) }

impl Data {
    pub fn stats(&self, person: &str, today: Date, sieve: &Sieve) -> Stats { self.stats_of(person, self.flown(person, today), sieve) }
    /// The same over some of this person's flights.
    pub fn stats_of<'a>(&self, person: &str, flights: impl Iterator<Item = &'a Record>, sieve: &Sieve) -> Stats {
        let mut s = Stats::default();
        let [mut lands, mut ports, mut lines, mut groups, mut models, mut makers, mut tails, mut routes, mut seats, mut cabins, mut why, mut flyers, mut special]: [Count; 13] = Default::default();
        let mut others = false;
        let mut years: BTreeMap<i16, Flights> = BTreeMap::new();
        let (mut months, mut weekdays): ([Flights; 12], [Flights; 7]) = Default::default();
        let mut all: Vec<_> = flights.map(|f| { let m = self.begins(f).unwrap(); (m.local, f, m.day_only) }).collect();
        all.sort_by_key(|x| x.0);
        s.all_years = all.iter().map(|x| x.0.year()).collect::<BTreeSet<_>>().into_iter().rev().collect();
        for (at, f, day_only) in all {
            let (id, on) = (f.id.as_str(), at.date());
            if !sieve.lets(self, f, on) { continue }
            // It was booked and not flown: said among the delays, and counted nowhere else.
            if f.get("cancelled") == Some(&serde_json::Value::Bool(true)) { s.cancelled.push(id.into()); continue }
            let own = || id.to_string();
            s.flights.push(own());
            years.entry(on.year()).or_default().push(own()); months[on.month() as usize - 1].push(own()); weekdays[on.weekday().to_monday_zero_offset() as usize].push(own());
            s.days.entry(on).or_default().push(own());
            s.seasons[(on.month() as usize % 12) / 3].push(own());
            if !day_only { s.hours[match at.hour() { 5..=11 => 0, 12..=17 => 1, _ => 2 }].push(own()) }
            if let Some(m) = self.minutes(f) { s.minutes += m; s.timed += 1; peaks(&mut s.by_time, id, m as f64) }

            let ends = ["from", "to"].map(|k| f.text(k));
            let port = |p: &str| self.code(p).and_then(airports::airport);
            let land = ends.map(|p| p.and_then(port).map(|a| a.country));
            if let [Some(a), Some(b)] = land { if a == b { s.home.push(own()) } else { s.abroad.push(own()) } }
            // Within one country it counts once.
            for c in land.into_iter().flatten().collect::<BTreeSet<_>>() { lands.add(id, c, country(c), "") }
            for p in ends.into_iter().flatten() { ports.add(id, p, self.town(p), self.code(p).unwrap_or_default()) }
            let short = |p: &str| self.code(p).map_or_else(|| self.town(p), Into::into);
            if let [Some(a), Some(b)] = ends {
                // There and back is one route.
                let ((x, p), (y, q)) = { let (x, y) = ((short(a), a), (short(b), b)); if x.0 < y.0 { (x, y) } else { (y, x) } };
                routes.add(id, format!("{x} {y}"), format!("{x} – {y}"), format!("{} – {}", self.town(p), self.town(q)));
                if let (Some(p), Some(q)) = self.ends_at(f) { let km = distance(p.into(), q.into()); s.km += km; s.measured += 1; peaks(&mut s.by_distance, id, km) }
            }
            match self.airline(f) {
                Some(a) => {
                    lines.add(id, a.brand.code, a.brand.name, "");
                    if let Some(g) = airlines::alliance(a.brand.code, on) { groups.add(id, g, g, "") }
                }
                None => if let Some(n) = self.called_by_airline(f) { lines.add(id, n.clone(), n, "") }
            }
            let flew = self.operated_by(f).map(|o| o.0);
            others |= flew.is_some();
            if let Some(n) = flew.or_else(|| self.airline(f).map(|a| a.brand.name.into())).or_else(|| self.called_by_airline(f)) { flyers.add(id, n.clone(), n, "") }
            let model = f.text("aircraft").map(|a| a.split(" (").next().unwrap_or(a));
            if let Some(m) = model { models.add(id, m, m, ""); if let Some(m) = crate::live::maker(m) { makers.add(id, m, m, "") } }
            if let Some(a) = self.age(f) { s.age += a; s.aged.push(own()); peaks(&mut s.by_age, id, a) }
            if let Some(t) = f.text("registration") { tails.add(id, t, t, model.unwrap_or_default()) }
            for (what, v) in [(&mut seats, self.seat_type(f, person)), (&mut cabins, f.text(&format!("people/{person}/cabin")).map(String::from))] { if let Some(v) = v { let v = v.to_lowercase(); what.add(id, v.clone(), v, "") } }
            if let Some(all) = self.seat_is(f, person) { s.mapped.push(own()); for w in all { special.add(id, w, w, "") } }
            if let Some(p) = self.purpose(f) { why.add(id, p, p, "") }

            if let Some(m) = self.end(f, false).late.filter(|_| f.moment("arrived").is_some()) {
                match m { ..=-5 => s.early.push(own()), -4..15 => s.on_time.push(own()), _ => { s.late.push(own()); s.lost += m as u64; if s.worst.as_ref().is_none_or(|w| w.much < m as f64) { s.worst = Some(Peak { flight: own(), much: m as f64 }) } } }
            }
        }
        // Every year from the first to the last, also those spent on the ground.
        if let (Some(a), Some(z)) = (years.keys().next().copied(), years.keys().next_back().copied()) { s.years = (a..=z).map(|y| Column { foot: format!("’{:02}", y % 100), name: y.to_string(), flights: years.remove(&y).unwrap_or_default() }).collect() }
        s.months = months.into_iter().enumerate().map(|(i, flights)| Column { foot: month_name(i).chars().take(1).flat_map(char::to_uppercase).collect(), name: crate::words::whole_month(i), flights }).collect();
        s.weekdays = weekdays.into_iter().enumerate().map(|(i, flights)| Column { foot: weekday_name(i), name: crate::words::whole_weekday(i), flights }).collect();
        s.columns = if s.years.len() > 1 { s.years.clone() } else { s.months.clone() };
        [s.countries, s.airports, s.airlines, s.alliances, s.models, s.makers, s.tails, s.routes, s.seats, s.cabins, s.special, s.purposes] = [lands, ports, lines, groups, models, makers, tails, routes, seats, cabins, special, why].map(Count::ranked);
        if others { s.operators = flyers.ranked() }
        s
    }
}

/// How many of the days of a month there are.
pub fn length_of(year: i16, month: i8) -> i8 { let a = date(year, month, 1); between_days(a, if month == 12 { date(year + 1, 1, 1) } else { date(year, month + 1, 1) }) as i8 }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::tests::sample;
    use tripview_core::kinds::ME;
    #[test]
    fn every_country_is_on_one_continent() {
        let mut seen = BTreeSet::new();
        for c in CONTINENTS { for x in c.1.split(' ').chain(c.2.split(' ')) { assert!(seen.insert(x), "{x} twice") } }
        assert_eq!(CONTINENTS.iter().map(|c| c.1.split(' ').count()).sum::<usize>(), COUNTRIES);
        for l in include_str!("countries.tsv").lines() { let c = &l[..2]; assert!(continent(c).is_some() || ["AQ", "BV", "HM", "TF"].contains(&c), "{c}") }
    }
    #[test]
    fn a_flight_is_counted_everywhere_once() {
        let d = sample();
        assert!(d.stats(ME, date(2030, 2, 28), &Sieve::default()).flights.is_empty());
        let s = d.stats(ME, date(2030, 12, 31), &Sieve::default());
        let one = vec!["flight:1".to_string()];
        assert_eq!((&s.flights, &s.abroad, s.home.len(), s.minutes, s.countries.len(), s.airports.len()), (&one, &one, 0, 720, 2, 2));
        assert_eq!((s.months[2].flights.len(), s.weekdays[4].flights.len(), s.seasons[1].len(), s.hours[1].len()), (1, 1, 1, 1));
        assert_eq!((s.by_time.as_ref().unwrap().0.much, s.routes[0].name.as_str(), s.days[&date(2030, 3, 1)].len()), (720., "NRT – OSL", 1));
        // One year alone is drawn by month.
        assert_eq!((s.columns.len(), s.all_years.clone()), (12, vec![2030]));
    }
    #[test]
    fn the_sieve_leaves_out_but_the_years_stay_to_choose_from() {
        let (d, end) = (sample(), date(2030, 12, 31));
        for v in [Sieve { year: Some(2029), ..Default::default() }, Sieve { from: Some(date(2030, 3, 2)), ..Default::default() }, Sieve { to: Some(date(2030, 2, 28)), ..Default::default() }, Sieve { purpose: Some("business"), ..Default::default() }] {
            let s = d.stats(ME, end, &v); assert!(s.flights.is_empty() && s.all_years == [2030], "{v:?}");
        }
        assert_eq!(d.stats(ME, end, &Sieve { year: Some(2030), from: Some(date(2030, 3, 1)), to: Some(date(2030, 3, 1)), purpose: None }).flights.len(), 1);
    }
    #[test]
    fn a_plane_is_as_old_as_it_was_that_day() {
        use tripview_core::Store;
        let mut s = Store::in_memory().unwrap();
        let put = |s: &mut Store, since: serde_json::Value| s.edit(|e| { e.set("trip:1", "name", "A")?; for (f, v) in [("trip", serde_json::json!("trip:1")), ("registration", "XX-ABC".into()), ("departs", serde_json::json!({"local": "2030-03-01T10:00:00", "zone": "Europe/Oslo"})), ("people/person:me", true.into())] { e.set("flight:1", f, v)? } e.set("answer:plane-XX-ABC", "answer", serde_json::json!({ "since": since })) }).unwrap();
        for (since, age) in [("2020-03-01".into(), Some(10)), ("2031-01-01".into(), None), (serde_json::Value::Null, None)] {
            put(&mut s, since);
            let d = Data::from(&s, std::env::temp_dir().join("tripview-age")).unwrap();
            assert_eq!(d.age(d.get("flight:1").unwrap()).map(|a| a.round() as i32), age);
            assert_eq!((d.plane_unknown(), d.stats(ME, date(2030, 12, 31), &Sieve::default()).aged.len()), (None, age.iter().len()));
        }
    }
    #[test]
    fn every_type_has_its_maker() {
        use crate::live::maker;
        for p in crate::live::planes() { let m = maker(&p).unwrap(); assert!(!["De", "Hawker", "McDonnell"].contains(&m), "{p}: {m}") }
        assert_eq!([maker("Boeing 737 MAX 200 (B38M)"), maker("McDonnell Douglas MD-82 (MD82)"), maker("De Havilland Dash 8-400"), maker("ATR 72-500"), maker("B738"), maker("Airbuses")], [Some("Boeing"), Some("McDonnell Douglas"), Some("De Havilland"), Some("ATR"), None, None]);
    }
    #[test]
    fn months_have_their_days() { assert_eq!((length_of(2028, 2), length_of(2030, 2), length_of(2030, 12)), (29, 28, 31)) }
}
