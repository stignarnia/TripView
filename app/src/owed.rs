//! What an airline may owe for a flight that was late or cancelled, by the law of each country whose own rule was read. A country whose rule could not be read is not here.
//! The reason decides, and that is not known here. Sums are for each passenger.
use crate::{airlines, data::Data, money};
use jiff::civil::{Date, date};
use serde_json::Value;
use tripview_core::{Moment, Record, airports::{self, Airport, distance}, kinds::ME};

/// Where the European rules on passengers' rights hold, Britain aside.
const EUROPE: &[&str] = &["AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV", "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "IS", "NO", "LI", "CH", "GP", "MQ", "GF", "RE", "YT", "MF"];
const TURKISH: &[&str] = &["TK", "PC", "VF", "XQ"];
/// Badan Usaha Angkutan Udara: the rule binds Indonesian airlines alone.
const INDONESIAN: &[&str] = &["GA", "QG", "JT", "ID", "IW", "SJ", "QZ", "IP", "IU"];
/// Those the Canadian Transportation Agency names as large, and as small (rppa-appr.ca, 14 January 2026). Of foreign ones it says only the rule: large is who carried two million passengers in each of the last two years.
const LARGE: &[&str] = &["AC", "RV", "QK", "WS", "WG", "TS", "PD", "F8"];
const SMALL: &[&str] = &["5T", "AU"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sum { Of(f64, &'static str), /** Percent of the price of the flight. */ Part(f64) }
#[derive(Clone, Debug, PartialEq)]
pub struct Owed {
    /// Two letters, or "EU".
    pub land: &'static str, pub law: &'static str, pub sum: Sum,
    /// What a small airline owes, where nobody says how large this one is.
    pub small: Option<f64>,
    /// The year whose sums these are, where they change every year and the flight was later.
    pub year: Option<i16>,
    /// The flight it is for.
    pub flight: String,
}

/// A journey as the laws look at it.
struct Case<'a> { from: &'static Airport, to: &'static Airport, day: Date, km: f64, cancelled: bool, /** Minutes. */ left: Option<i64>, came: Option<i64>, sold: Option<&'a str>, flew: Option<&'a str>, legs: &'a [&'a Record] }

impl Data {
    pub fn owed(&self, r: &Record) -> Vec<Owed> {
        if r.kind() != "flight" { return vec![] }
        self.owed_between(&[r], self.end(r, false).late.filter(|_| r.moment("arrived").is_some()))
    }
    /// The same for connecting flights of one booking: what counts is how late one came to the end of it, and how far that is from the beginning (Court of Justice, C-11/11 and C-559/16).
    /// After a missed connection, that is by the next flight there that is in the trip.
    pub fn owed_on_the_way(&self, legs: &[&Record]) -> Vec<Owed> {
        let (Some(first), Some(last)) = (legs.first(), legs.last()) else { return vec![] };
        let Some(booking) = first.text("booking") else { return vec![] };
        if legs.len() < 2 || !legs.iter().all(|r| r.kind() == "flight" && r.text("booking") == Some(booking)) { return vec![] }
        let late = match self.missed(legs) {
            None => self.end(last, false).late.filter(|_| last.moment("arrived").is_some()),
            Some(came) => (|| {
                let plan = last.moment("arrives").filter(|m| !m.day_only)?;
                // Someone of this journey was on it, and it got there.
                let same = |r: &Record| legs[0].members("people").any(|p| r.members("people").any(|q| p == q));
                self.records.values().filter(|r| r.kind() == "flight" && r.text("trip") == last.text("trip") && r.text("to") == last.text("to") && !legs.iter().any(|l| l.id == r.id) && same(r))
                    .filter(|r| self.begins(r).is_some_and(|m| !m.day_only && m.order() >= came.order())).filter_map(|r| r.moment("arrived")).min_by_key(|m| m.order()).map(|m| crate::data::between(&plan, &m))
            })()
        };
        let mut out = self.owed_between(legs, late);
        // Other laws look at each flight apart, and at how late it left.
        for r in legs { for o in self.owed(r) { if !["EU", "GB", "TR", "CA"].contains(&o.land) && !out.iter().any(|x| x.law == o.law) { out.push(o) } } }
        out
    }
    /// When one came to where the next flight had already left, if that is so.
    pub fn missed(&self, legs: &[&Record]) -> Option<Moment> {
        legs.windows(2).find_map(|w| { let (came, left) = (w[0].moment("arrived")?, w[1].moment("departed").or_else(|| w[1].moment("departs_expected")).or_else(|| w[1].moment("departs"))?); (!came.day_only && !left.day_only && crate::data::between(&left, &came) > 0).then_some(came) })
    }
    fn owed_between(&self, legs: &[&Record], came: Option<i64>) -> Vec<Owed> {
        let case = || {
            let (first, last) = (legs.first()?, legs.last()?);
            let port = |r: &Record, k: &str| airports::airport(self.code(r.text(k)?)?);
            let (from, to) = (port(first, "from")?, port(last, "to")?);
            let one = legs.len() == 1;
            let code = |k: &str| first.text(k)?.strip_prefix("company:");
            Some(Case { from, to, day: self.begins(first)?.local.date(), km: distance([from.lon, from.lat], [to.lon, to.lat]), cancelled: legs.iter().any(|r| r.get("cancelled") == Some(&Value::Bool(true))),
                left: self.end(first, true).late.filter(|_| one && first.moment("departed").is_some()), came, sold: code("airline"), flew: self.flew(first).map(|f| f.code).or(code("operator")), legs })
        };
        let Some(c) = case().filter(|c| c.cancelled || c.left.max(c.came).is_some_and(|m| m >= 120)) else { return vec![] };
        [self.european(&c), turkish(&c), canadian(&c), israeli(&c), thai(&c), vietnamese(&c), indonesian(&c), mexican(&c), colombian(&c), andean(&c), nigerian(&c)].into_iter().flatten().collect()
    }
    /// EC 261/2004 or the British rules, which were the same until 2021: from three hours late at the end.
    fn european(&self, c: &Case) -> Option<Owed> {
        if c.day < date(2005, 2, 17) || !c.cancelled && c.came.is_none_or(|m| m < 180) { return None }
        let apart = c.day >= date(2021, 1, 1);
        let zone = |l: &str| if l == "GB" { Some(if apart { "GB" } else { "EU" }) } else { EUROPE.contains(&l).then_some("EU") };
        // From there with anyone; to there with an airline of theirs, on every flight. The British accept European ones too.
        let theirs = |z: &str| c.legs.iter().all(|r| self.flew(r).or_else(|| self.airline(r)).and_then(airlines::home).is_some_and(|h| !apart || h == z || z == "GB"));
        let (a, b) = (zone(c.from.country), zone(c.to.country));
        let rules = a.or_else(|| b.filter(|z| theirs(z)))?;
        let step = if c.km <= 1500. { 0 } else if c.km <= 3500. || a == Some("EU") && b == Some("EU") && rules == "EU" { 1 } else { 2 };
        // The longest ones, three hours late but not four, are owed half.
        let half = if step == 2 && !c.cancelled && c.came.is_some_and(|m| m < 240) { 0.5 } else { 1. };
        Some(if rules == "GB" { c.is("GB", "UK 261", Sum::Of([220., 350., 520.][step] * half, "GBP")) } else { c.is("EU", "EC 261/2004", Sum::Of([250., 400., 600.][step] * half, "EUR")) })
    }
    /// What the booking says this flight cost each of those on it: of the price, as much as it is of the whole distance. None if it does not say, or if there is more than flights in it.
    pub fn share(&self, r: &Record) -> Option<(f64, String)> {
        let booking = r.text("booking")?;
        let price = self.get(booking)?.get("price")?;
        let (amount, currency) = (price["amount"].as_f64().filter(|a| *a > 0.)?, price["currency"].as_str()?);
        let km = |r: &Record| { let (Some(a), Some(b)) = self.ends_at(r) else { return None }; (r.kind() == "flight").then(|| distance(a.into(), b.into())) };
        let all: f64 = self.records.values().filter(|x| x.text("booking") == Some(booking)).map(km).sum::<Option<f64>>()?;
        Some((amount * km(r)? / all / r.members("people").count().max(1) as f64, currency.into())).filter(|s| s.0.is_finite())
    }
    /// All sums that are said in another money than the user's, and the day whose rates count.
    pub fn sums_abroad(&self) -> Vec<(Date, String)> {
        let home = money::home(self);
        let day = |r: &Record| self.begins(r).map(|m| m.local.date());
        let owed = self.records.values().filter(|r| r.kind() == "flight" && r.members("people").any(|p| p == ME)).flat_map(|r| self.owed(r).into_iter().filter_map(move |o| Some((day(r)?, match o.sum { Sum::Of(_, c) => c.to_string(), Sum::Part(_) => self.share(r)?.1 }))));
        let priced = self.records.values().filter_map(|r| Some((self.day_of_price(r)?, r.get("price")?["currency"].as_str()?.to_string())));
        owed.chain(priced).filter(|s| s.1 != home && money::rated(&s.1)).collect()
    }
    /// A price counts by the rates of the day that what was paid for begins.
    pub fn day_of_price(&self, r: &Record) -> Option<Date> {
        r.get("price")?;
        self.begins(r).map(|m| m.local.date()).or_else(|| self.records.values().filter(|x| x.text("booking") == Some(&r.id)).filter_map(|x| self.begins(x)).map(|m| m.local.date()).min())
    }
}
impl Case<'_> {
    fn is(&self, land: &'static str, law: &'static str, sum: Sum) -> Owed { Owed { land, law, sum, small: None, year: None, flight: self.legs[0].id.clone() } }
    fn from(&self, land: &str) -> bool { self.from.country == land }
    fn to(&self, land: &str) -> bool { self.to.country == land }
    fn by(&self, all: &[&str]) -> bool { self.flew.or(self.sold).is_some_and(|c| all.contains(&c)) }
    fn step(&self, ends: [f64; 2]) -> usize { ends.iter().filter(|e| self.km > **e).count() }
    /// It left more than so many minutes late, or not at all.
    fn left_after(&self, minutes: i64) -> bool { self.cancelled || self.left.is_some_and(|m| m > minutes) }
}
/// SHY-YOLCU, articles 2, 6, 7 and 8: cancelled since 2012, three hours late at the end since 10 December 2024.
fn turkish(c: &Case) -> Option<Owed> {
    let late = c.day >= date(2024, 12, 10) && c.came.is_some_and(|m| m >= 180);
    if !(late || c.cancelled && c.day >= date(2012, 1, 1)) || !(c.from("TR") || c.to("TR") && c.by(TURKISH)) { return None }
    Some(c.is("TR", "SHY-YOLCU", Sum::Of(if c.from("TR") && c.to("TR") { 100. } else { [250., 400., 600.][c.step([1500., 3500.])] }, "EUR")))
}
/// SOR/2019-150, section 19. Of a cancelled flight nobody says how one went on: the least it is for those who did, and what those get who took the money back.
fn canadian(c: &Case) -> Option<Owed> {
    let late = match c.came { Some(m) => m, None if c.cancelled => 180, None => return None };
    if c.day < date(2019, 12, 15) || late < 180 || !(c.from("CA") || c.to("CA")) { return None }
    let step = if c.cancelled && c.came.is_none() { 0 } else { ((late - 180) / 180).min(2) as usize };
    let (large, small) = ([400., 700., 1000.][step], [125., 250., 500.][step]);
    // Who flies for a large one owes what that one would.
    let one_of = |all: &[&str]| [c.sold, c.flew].into_iter().flatten().any(|a| all.contains(&a));
    let (is_large, is_small) = (one_of(LARGE), one_of(SMALL));
    Some(Owed { small: (!is_large && !is_small).then_some(small), ..c.is("CA", "APPR, SOR/2019-150", Sum::Of(if is_small && !is_large { small } else { large }, "CAD")) })
}
/// Eight hours late is as good as cancelled. The sums are those of 2026: they change every January, and earlier ones were not read.
fn israeli(c: &Case) -> Option<Owed> {
    if c.day < date(2026, 1, 1) || !c.left_after(479) || !(c.from("IL") || c.to("IL")) { return None }
    Some(Owed { year: (c.day.year() > 2026).then_some(2026), ..c.is("IL", "Aviation Services Law 5772-2012", Sum::Of([1530., 2450., 3670.][c.step([2000., 4500.])], "ILS")) })
}
fn thai(c: &Case) -> Option<Owed> {
    if c.day < date(2025, 5, 20) || !c.from("TH") || !c.left_after(300) { return None }
    let sum = if c.to("TH") { if c.cancelled { 1500. } else { 1200. } } else if c.left_after(600) { [2000., 3500., 4500.][c.step([1500., 3500.])] } else { 1500. };
    Some(c.is("TH", "CAB 101", Sum::Of(sum, "THB")))
}
/// Decree 208/2026 and Circular 48/2026, article 5. What was owed before July 2026 could not be read.
fn vietnamese(c: &Case) -> Option<Owed> {
    if c.day < date(2026, 7, 1) || !c.from("VN") || !c.left_after(239) { return None }
    let step = |ends: &[f64]| ends.iter().filter(|e| c.km >= **e).count();
    let sum = if c.to("VN") { Sum::Of([220_000., 330_000., 440_000.][step(&[500., 1000.])], "VND") } else { Sum::Of([28., 55., 88., 165.][step(&[1000., 2500., 5000.])], "USD") };
    Some(c.is("VN", "48/2026/TT-BXD", sum))
}
/// PM 89/2015, articles 3 and 9: late in leaving or in coming. For a cancelled one the ticket is paid back, and no more.
fn indonesian(c: &Case) -> Option<Owed> {
    (c.day >= date(2015, 5, 8) && !c.cancelled && c.left.max(c.came).is_some_and(|m| m > 240) && (c.from("ID") || c.to("ID")) && c.by(INDONESIAN)).then(|| c.is("ID", "PM 89/2015", Sum::Of(300_000., "IDR")))
}
fn mexican(c: &Case) -> Option<Owed> { (c.day >= date(2017, 6, 27) && c.from("MX") && c.left_after(240)).then(|| c.is("MX", "Ley de Aviación Civil, 47 Bis", Sum::Part(25.))) }
fn colombian(c: &Case) -> Option<Owed> { (c.day >= date(2015, 7, 1) && c.from("CO") && c.left_after(300)).then(|| c.is("CO", "RAC 3", Sum::Part(30.))) }
/// Decision 619 of the Andean Community, article 8: for a delay, not for a cancelled flight. Colombia has a rule of its own that gives more.
fn andean(c: &Case) -> Option<Owed> {
    let land = ["PE", "EC", "BO"].into_iter().find(|l| c.from(l))?;
    (c.day >= date(2006, 1, 1) && !c.cancelled && c.left_after(360)).then(|| c.is(land, "Decisión 619 CAN", Sum::Part(25.)))
}
/// Nig.CARs 2023, 19.6 to 19.8.
fn nigerian(c: &Case) -> Option<Owed> {
    let inside = c.from("NG") && c.to("NG");
    (c.day >= date(2024, 1, 1) && (c.from("NG") || c.to("NG")) && c.left_after(if inside { 360 } else { 119 })).then(|| c.is("NG", "Nig.CARs 19", Sum::Part(if inside { 25. } else { 30. })))
}

/// What is shown of one: the sum in the user's own money, or how much of the price. None while the rate is asked for.
pub fn shown(d: &Data, o: &Owed) -> Option<(String, Option<String>)> {
    let r = d.get(&o.flight)?;
    let day = d.begins(r)?.local.date();
    let own = |a: f64, c: &str| money::in_own(d, a, c, day);
    let sum = match o.sum { Sum::Of(a, c) => own(a, c)?, Sum::Part(p) => match d.share(r) { Some((a, c)) => own(a * p / 100., &c)?, None => format!("{p}%") } };
    let small = match (o.small, o.sum) { (Some(s), Sum::Of(_, c)) => Some(own(s, c)?), _ => None };
    Some((sum, small))
}

#[cfg(test)]
#[path = "owed_tests.rs"]
mod tests;
