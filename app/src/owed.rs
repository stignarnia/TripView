//! What an airline may owe for a flight that was late or cancelled, by the law of each country whose own rule was read. A country whose rule could not be read is not here.
//! The reason decides, and that is not known here. Sums are for each passenger.
use crate::{airlines, data::Data, money};
use jiff::civil::{Date, date};
use serde_json::{Value, json};
use tripview_core::{Moment, Record, airports::{self, Airport, distance}, kinds::ME};

/// Where the European rules on passengers' rights hold, Britain aside.
const EUROPE: &[&str] = &["AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV", "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "IS", "NO", "LI", "CH", "GP", "MQ", "GF", "RE", "YT", "MF"];
const TURKISH: &[&str] = &["TK", "PC", "VF", "XQ"];
/// Badan Usaha Angkutan Udara: the rule binds Indonesian airlines alone.
const INDONESIAN: &[&str] = &["GA", "QG", "JT", "ID", "IW", "SJ", "QZ", "IP", "IU"];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sum { Of(f64, &'static str), /** Percent of the price of the flight. */ Part(f64) }
/// Which delay counts.
#[derive(Clone, Copy, PartialEq)]
pub enum On { Coming, Leaving, Either }
/// One rule of a law. What `after` how many minutes: 181 is "more than three hours". The last that fits counts.
pub struct Row { /** Within the country, to or from abroad, or both. */ pub inside: Option<bool>, pub after: i64, /** For a cancelled flight too. */ pub off: bool, /** "%", or the money of the sums. */ pub money: &'static str, /** Up to how many km, and how much. */ pub sums: &'static [(f64, f64)], /** What a small airline owes. */ pub small: Option<f64> }
/// Late has no hour: only for a cancelled flight.
pub const NEVER: i64 = i64::MAX;
const FAR: f64 = f64::INFINITY;
/// The calculation and what is told of it both read this table, so they cannot differ.
pub struct Law {
    /// Two letters, or "EU".
    pub lands: &'static [&'static str], pub name: &'static str,
    /// The day it was read, and where.
    pub read: Date, pub site: &'static str,
    /// For which flights, in words.
    pub who: &'static str, pub on: On,
    /// From which flights on it is counted here, cancelled and late ones. The day it came into force where the text says it (EU, Britain, Turkey, Canada, Israel, Thailand, Vietnam, Indonesia, Mexico), else a day by which it surely was.
    pub since: Date, pub late_since: Date,
    /// Its sums rise with prices, every January.
    pub indexed: bool, pub rows: &'static [Row],
}
const fn row(inside: Option<bool>, after: i64, off: bool, money: &'static str, sums: &'static [(f64, f64)]) -> Row { Row { inside, after, off, money, sums, small: None } }
const fn part(inside: Option<bool>, after: i64, off: bool, sums: &'static [(f64, f64)]) -> Row { row(inside, after, off, "%", sums) }
const READ: Date = date(2026, 12, 29);
pub static LAWS: &[Law] = &[
    // The article on delays gives no money: the Court of Justice does (C-402/07), and the Commission's page says so.
    Law { lands: &["EU"], name: "EC 261/2004", read: READ, site: "https://europa.eu/youreurope/citizens/travel/passenger-rights/air/index_en.htm", who: "Flights from the EU, Iceland, Norway and Switzerland with any airline, and to these countries with a European airline", on: On::Coming, since: date(2005, 2, 17), late_since: date(2005, 2, 17), indexed: false, rows: &[
        row(Some(true), 180, true, "EUR", &[(1500., 250.), (FAR, 400.)]), row(Some(false), 180, false, "EUR", &[(1500., 250.), (3500., 400.), (FAR, 300.)]), row(Some(false), 240, true, "EUR", &[(1500., 250.), (3500., 400.), (FAR, 600.)])] },
    Law { lands: &["GB"], name: "UK 261", read: READ, site: "https://www.legislation.gov.uk/eur/2004/261/contents", who: "Flights from the UK with any airline, to the UK with a British or European airline, and to the EU with a British airline", on: On::Coming, since: date(2021, 1, 1), late_since: date(2021, 1, 1), indexed: false, rows: &[
        row(None, 180, false, "GBP", &[(1500., 220.), (3500., 350.), (FAR, 260.)]), row(None, 240, true, "GBP", &[(1500., 220.), (3500., 350.), (FAR, 520.)])] },
    Law { lands: &["TR"], name: "SHY-YOLCU", read: READ, site: "https://web.shgm.gov.tr/documents/sivilhavacilik/files/mevzuat/SHY-YY.pdf", who: "Flights from Turkey with any airline, and to Turkey with a Turkish airline", on: On::Coming, since: date(2012, 1, 1), late_since: date(2024, 12, 10), indexed: false, rows: &[
        row(Some(true), 180, true, "EUR", &[(FAR, 100.)]), row(Some(false), 180, true, "EUR", &[(1500., 250.), (3500., 400.), (FAR, 600.)])] },
    // Of a cancelled flight nobody says how one went on: the first row is also what those get who took the money back.
    // Large is who carried two million passengers in each of the last two years. No open source says it of every airline, so both sums are told.
    Law { lands: &["CA"], name: "APPR, SOR/2019-150", read: READ, site: "https://otc-cta.gc.ca/eng/publication/flight-delays-and-cancellations-a-guide", who: "Flights to, from and within Canada with any airline", on: On::Coming, since: date(2019, 12, 15), late_since: date(2019, 12, 15), indexed: false, rows: &[
        Row { small: Some(125.), ..row(None, 180, true, "CAD", &[(FAR, 400.)]) }, Row { small: Some(250.), ..row(None, 360, false, "CAD", &[(FAR, 700.)]) }, Row { small: Some(500.), ..row(None, 540, false, "CAD", &[(FAR, 1000.)]) }] },
    // The sums of 2012: section 13 says how they rise (`factor`).
    Law { lands: &["IL"], name: "Aviation Services Law 5772-2012", read: READ, site: "https://he.wikisource.org/wiki/חוק_שירותי_תעופה_(פיצוי_וסיוע_בשל_ביטול_טיסה_או_שינוי_בתנאיה)", who: "Flights to, from and within Israel with any airline", on: On::Leaving, since: date(2012, 8, 16), late_since: date(2012, 8, 16), indexed: true, rows: &[
        row(None, 480, true, "ILS", &[(2000., 1250.), (4500., 2000.), (FAR, 3000.)])] },
    Law { lands: &["TH"], name: "CAB 101", read: READ, site: "https://www.thaiairways.com/en-th/content/passenger-rights/", who: "Flights from and within Thailand with any airline", on: On::Leaving, since: date(2025, 5, 20), late_since: date(2025, 5, 20), indexed: false, rows: &[
        row(Some(true), 301, false, "THB", &[(FAR, 1200.)]), row(Some(true), NEVER, true, "THB", &[(FAR, 1500.)]), row(Some(false), 301, false, "THB", &[(FAR, 1500.)]), row(Some(false), 601, true, "THB", &[(1500., 2000.), (3500., 3500.), (FAR, 4500.)])] },
    // What was owed before July 2026 could not be read.
    Law { lands: &["VN"], name: "48/2026/TT-BXD", read: READ, site: "https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/7/48-bxd.signed.pdf", who: "Flights from and within Vietnam with any airline", on: On::Leaving, since: date(2026, 7, 1), late_since: date(2026, 7, 1), indexed: false, rows: &[
        row(Some(true), 240, true, "VND", &[(500., 220_000.), (1000., 330_000.), (FAR, 440_000.)]), row(Some(false), 240, true, "USD", &[(1000., 28.), (2500., 55.), (5000., 88.), (FAR, 165.)])] },
    // For a cancelled one the ticket is paid back, and no more.
    Law { lands: &["ID"], name: "PM 89/2015", read: READ, site: "https://peraturan.bpk.go.id/Download/94165/PM_89_TAHUN_2015.pdf", who: "Flights to, from and within Indonesia with Indonesian airlines only", on: On::Either, since: date(2015, 5, 12), late_since: date(2015, 5, 12), indexed: false, rows: &[row(None, 241, false, "IDR", &[(FAR, 300_000.)])] },
    Law { lands: &["MX"], name: "Ley de Aviación Civil, 47 Bis", read: READ, site: "https://www.gob.mx/cms/uploads/attachment/file/834913/ley-aviacion-civil-ur-vigente.pdf", who: "Flights from and within Mexico with any airline", on: On::Leaving, since: date(2017, 6, 27), late_since: date(2017, 6, 27), indexed: false, rows: &[part(None, 241, true, &[(FAR, 25.)])] },
    Law { lands: &["CO"], name: "RAC 3", read: READ, site: "https://www.aireuropa.com/co/es/aea/informacion-para-volar/condiciones/derechos-de-los-pasajeros", who: "Flights from and within Colombia with any airline", on: On::Leaving, since: date(2015, 7, 1), late_since: date(2015, 7, 1), indexed: false, rows: &[part(None, 301, true, &[(FAR, 30.)])] },
    // Of the whole Andean Community. Colombia has a rule of its own that gives more. Nothing for a cancelled flight.
    Law { lands: &["PE", "EC", "BO"], name: "Decisión 619 CAN", read: READ, site: "https://www.comunidadandina.org/StaticFiles/DocOf/DEC619.pdf", who: "Flights from and within Peru, Ecuador and Bolivia with any airline", on: On::Leaving, since: date(2006, 1, 1), late_since: date(2006, 1, 1), indexed: false, rows: &[part(None, 361, false, &[(FAR, 25.)])] },
    Law { lands: &["NG"], name: "Nig.CARs 19", read: READ, site: "https://www.ncaa.gov.ng/media/rwgp0f2z/soc-nig-cars-part-19.pdf", who: "Flights to, from and within Nigeria with any airline", on: On::Leaving, since: date(2024, 1, 1), late_since: date(2024, 1, 1), indexed: false, rows: &[part(Some(true), 361, true, &[(FAR, 25.)]), part(Some(false), 120, true, &[(FAR, 30.)])] },
];
#[derive(Clone)]
pub struct Owed { /** Whose law, of those it is of. */ pub land: &'static str, pub law: &'static Law, /** Which of its rows, and of its distances. */ pub at: (usize, usize), pub sum: Sum, pub small: Option<f64>, /** The flight it is for. */ pub flight: String }

/// A journey as the laws look at it.
struct Case<'a> { from: &'static Airport, to: &'static Airport, day: Date, km: f64, cancelled: bool, /** Minutes. */ left: Option<i64>, came: Option<i64>, /** Who flew it, else who sold it. */ by: Option<&'a str>, /** Whose airlines flew: "EU", "GB" or neither. */ homes: Vec<Option<&'static str>>, flight: &'a str }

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
        for r in legs { for o in self.owed(r) { if o.law.on != On::Coming && !out.iter().any(|x| x.law.name == o.law.name) { out.push(o) } } }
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
                left: self.end(first, true).late.filter(|_| one && first.moment("departed").is_some()), came, by: self.flew(first).map(|f| f.code).or(code("operator")).or(code("airline")), homes: legs.iter().map(|r| self.flew(r).or_else(|| self.airline(r)).and_then(airlines::home)).collect(), flight: &first.id })
        };
        let Some(c) = case().filter(|c| c.cancelled || c.left.max(c.came).is_some_and(|m| m >= 120)) else { return vec![] };
        LAWS.iter().filter_map(|l| l.owes(&c)).collect()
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
    fn from(&self, land: &str) -> bool { self.from.country == land }
    fn to(&self, land: &str) -> bool { self.to.country == land }
    fn by(&self, all: &[&str]) -> bool { self.by.is_some_and(|c| all.contains(&c)) }
    /// Britain went its own way in 2021.
    fn apart(&self) -> bool { self.day >= date(2021, 1, 1) }
    fn europe(&self, a: &Airport) -> bool { EUROPE.contains(&a.country) || a.country == "GB" && !self.apart() }
    fn with(&self, homes: &[&str]) -> bool { self.homes.iter().all(|h| h.is_some_and(|h| homes.contains(&h))) }
}
impl Law {
    /// Whether it is of the country a flight leaves from or lands in, whoever flies it.
    pub fn is_of(&self, a: &Airport, day: Date) -> bool { self.lands.contains(&a.country) && !(a.country == "GB" && day < self.since) || self.lands[0] == "EU" && (EUROPE.contains(&a.country) || a.country == "GB" && day < date(2021, 1, 1)) }
    /// Whose it is for this flight, if it holds for it.
    fn holds(&self, c: &Case) -> Option<&'static str> {
        let land = self.lands[0];
        let ok = match land {
            "EU" => c.europe(c.from) || c.europe(c.to) && c.with(if c.apart() { &["EU"] } else { &["EU", "GB"] }),
            "GB" => c.from("GB") || c.to("GB") && c.with(&["EU", "GB"]) || c.europe(c.to) && c.with(&["GB"]),
            "TR" => c.from("TR") || c.to("TR") && c.by(TURKISH),
            "ID" => (c.from("ID") || c.to("ID")) && c.by(INDONESIAN),
            "CA" | "IL" | "NG" => c.from(land) || c.to(land),
            _ => return self.lands.iter().copied().find(|l| c.from(l)),
        };
        ok.then_some(land)
    }
    fn owes(&'static self, c: &Case) -> Option<Owed> {
        let land = self.holds(c)?;
        let inside = if land == "EU" { c.europe(c.from) && c.europe(c.to) } else { c.from(land) && c.to(land) };
        let late = match self.on { On::Coming => c.came, On::Leaving => c.left, On::Either => c.left.max(c.came) }.filter(|_| c.day >= self.late_since);
        let off = c.cancelled && c.day >= self.since;
        let n = self.rows.iter().rposition(|r| r.inside.is_none_or(|i| i == inside) && (off && r.off || late.is_some_and(|m| m >= r.after)))?;
        let r = &self.rows[n];
        let km = r.sums.iter().position(|s| c.km <= s.0)?;
        let sum = r.sums[km].1;
        Some(Owed { land, law: self, at: (n, km), sum: if r.money == "%" { Sum::Part(sum) } else { Sum::Of(sum, r.money) }, small: r.small, flight: c.flight.into() })
    }
}

/// How much more than in 2012 Israel's sums are in that year, by section 13 of its law: the price index that is published in November before, by that of January 2012, and the sum rounded to ten.
pub fn prices_id(year: i16) -> String { format!("answer:prices-{year}") }
fn factor(d: &Data, year: i16) -> Option<f64> { if year == 2012 { return Some(1.) } d.get(&prices_id(year))?.get("answer")?["factor"].as_f64() }
pub const PRICES: &str = "Israel Central Bureau of Statistics";
/// Its calculator joins the index over all the times its base was changed. Checked on 29 December 2026: it gives the sums published for 2019, 2023 and 2026, and those of two notices that do not say their year (2018 and 2024 by this).
pub async fn ask_prices(year: i16, now: jiff::Timestamp) -> Result<(String, Value), String> {
    let said = money::fetch(&money::client()?, &format!("https://api.cbs.gov.il/index/data/calculator/120010?value=1000000&date=01-20-2012&toDate=11-20-{}&format=json&download=false&lang=en", year - 1)).await?;
    Ok((prices_id(year), prices_of(&said, year, now).ok_or("not the prices of that year")?))
}
fn prices_of(said: &Value, year: i16, now: jiff::Timestamp) -> Option<Value> {
    let a = &said["answer"];
    // The index of December 2011 and of October are those published in the months the law names.
    (a["from_index_date"] == "2011-12" && a["to_index_date"] == format!("{}-10", year - 1)).then_some(())?;
    Some(json!({ "by": PRICES, "asked": now.to_string(), "factor": a["to_value"].as_f64().filter(|v| *v > 500_000.)? / 1e6 }))
}
/// What is still to be asked for: the days whose rates are missing, and the years of Israel's prices. `open`: the flight whose rules are looked at, for they tell the sums of every law.
pub fn missing(d: &Data, open: Option<&str>, today: Date) -> (Vec<Date>, Vec<i16>) {
    let day = |r: &Record| d.begins(r).map(|m| m.local.date()).filter(|x| *x < today);
    let mine = d.records.values().filter(|r| r.kind() == "flight" && r.members("people").any(|p| p == ME) && d.owed(r).iter().any(|o| o.law.indexed));
    let open = open.and_then(|f| d.get(f));
    let mut years: Vec<i16> = mine.chain(open).filter_map(day).map(|x| x.year()).filter(|y| *y >= 2013 && d.get(&prices_id(*y)).is_none()).collect();
    years.sort(); years.dedup();
    let codes = || LAWS.iter().flat_map(|l| l.rows).map(|r| r.money).filter(|m| *m != "%");
    (open.and_then(day).filter(|x| codes().any(|c| money::lacks(d, *x, c))).into_iter().collect(), years)
}
/// One sum of a law in the user's own money, on the day of a flight. None while what is needed for it is asked for.
pub fn worth(d: &Data, law: &Law, sum: f64, code: &str, day: Date) -> Option<String> { money::in_own(d, of_year(d, law, sum, day)?, code, day) }
fn of_year(d: &Data, law: &Law, sum: f64, day: Date) -> Option<f64> { if law.indexed { Some((sum * factor(d, day.year())? / 10.).round() * 10.) } else { Some(sum) } }
/// The least and the most it may be, in the user's own money. None where the price or a rate is missing.
fn between(d: &Data, o: &Owed) -> Option<(f64, f64)> {
    let r = d.get(&o.flight)?;
    let day = d.begins(r)?.local.date();
    let own = |a: f64, c: &str| money::changed(d, of_year(d, o.law, a, day)?, c, day);
    match o.sum {
        Sum::Of(a, c) => { let most = own(a, c)?; Some((match o.small { Some(s) => own(s, c)?, None => most }, most)) }
        Sum::Part(p) => { let (a, c) = d.share(r)?; let own = money::changed(d, a * p / 100., &c, day)?; Some((own, own)) }
    }
}
/// One is paid once for a delay, so of several laws only the one that gives most is for the user. More than one is left only where nobody can say which that is: a percentage of a price that is not known, or a sum that depends on how large the airline is.
pub fn best(d: &Data, all: &[Owed]) -> Vec<Owed> {
    let worth: Vec<_> = all.iter().map(|o| between(d, o)).collect();
    let beaten = |n: usize| worth[n].is_some_and(|(_, most)| worth.iter().enumerate().any(|(k, w)| k != n && w.is_some_and(|(least, _)| least > most || least == most && k < n)));
    all.iter().enumerate().filter(|(n, _)| !beaten(*n)).map(|(_, o)| o.clone()).collect()
}

/// What is shown of one: the sum in the user's own money, or how much of the price. None while the rate is asked for.
pub fn shown(d: &Data, o: &Owed) -> Option<(String, Option<String>)> {
    let r = d.get(&o.flight)?;
    let day = d.begins(r)?.local.date();
    let own = |a: f64, c: &str| worth(d, o.law, a, c, day);
    let sum = match o.sum { Sum::Of(a, c) => own(a, c)?, Sum::Part(p) => match d.share(r) { Some((a, c)) => money::in_own(d, a * p / 100., &c, day)?, None => format!("{p}%") } };
    let small = match (o.small, o.sum) { (Some(s), Sum::Of(_, c)) => Some(own(s, c)?), _ => None };
    Some((sum, small))
}

#[cfg(test)]
#[path = "owed_tests.rs"]
mod tests;
