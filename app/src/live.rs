//! What online services say of a flight that is still to come or in the air: when to ask, and what their answer means.
//! The answer stays in a record of its own, `answer:live-<flight>`, and is shown only where the user has said nothing.
use crate::words::{say, t};
use jiff::{Timestamp, civil::DateTime};
use serde_json::{Map, Value, json};
use tripview_core::{Moment, Record};

/// The services, the first believed most: where both say something, it is live and the other is often only the timetable.
pub const SERVICES: [&str; 3] = ["skylink", "aviationstack", "aerodatabox"];
/// Where the key of a service is, in the data: every device of the user has it.
pub fn key_id(shop: &Shop) -> String { format!("setting:key-{}", shop.slot()) }
/// The name it used to have in the keyring.
pub fn key_name(service: &str) -> String { format!("https://{service}.tripview") }

/// Who sells answers. `cost` and `month` are in its own units. `month` is only where the app stops until the service says what is left: for API.Market and AeroDataBox itself nobody has said it, so it is never shown. `today`: it knows only the flights of today, and little is free.
pub struct Shop { pub name: &'static str, pub service: &'static str, at: &'static str, header: &'static str, pub cost: u64, pub month: u64, pub today: bool }
pub const SHOPS: [Shop; 5] = [
    Shop { name: "aviationstack", service: "aviationstack", at: "https://api.aviationstack.com/v1/flights", header: "", cost: 1, month: 100, today: true },
    Shop { name: "RapidAPI", service: "aerodatabox", at: "https://aerodatabox.p.rapidapi.com", header: "X-RapidAPI-Key", cost: 2, month: 400, today: false },
    Shop { name: "API.Market", service: "aerodatabox", at: "https://prod.api.market/api/v1/aedbx/aerodatabox", header: "x-api-market-key", cost: 2, month: 400, today: false },
    Shop { name: "AeroDataBox", service: "aerodatabox", at: "https://api.aerodatabox.com", header: "X-Api-Key", cost: 2, month: 400, today: false },
    // Its headers tell a limit for each day, not what is left of the 1000 for 30 days.
    Shop { name: "SkyLink", service: "skylink", at: "https://data.skylinkapi.com/v3.1", header: "x-api-key", cost: 1, month: 1000, today: true },
];
/// How often a service is asked. With SkyLink they share the work, so that no two are asked for the same: AeroDataBox before the day of the flight, SkyLink on it, aviationstack only for the plane, which SkyLink does not name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace { /// Days ahead and on the day, alone.
    Days, /// Only until the day begins.
    Before, /// On the day, with few questions.
    Today, /// On the day, with many.
    Often, /// Only for the plane.
    Plane }
/// `on`: the services that can be asked now. One that is refused or spent leaves its share to the others.
pub fn pace(shop: &Shop, on: &[&Shop]) -> Pace {
    let shared = on.iter().any(|s| s.service == "skylink");
    match shop.service { "skylink" => Pace::Often, "aviationstack" => if shared { Pace::Plane } else { Pace::Today }, _ => if shared { Pace::Before } else { Pace::Days } }
}
#[derive(Clone, PartialEq)]
pub struct Key { pub shop: usize, pub key: String }
impl Key {
    /// From "RapidAPI 12ab…".
    pub fn read(text: &str) -> Option<Self> { let (name, key) = text.split_once(' ')?; Some(Self { shop: SHOPS.iter().position(|s| s.name == name)?, key: key.to_string() }) }
    pub fn shop(&self) -> &'static Shop { &SHOPS[self.shop.min(SHOPS.len() - 1)] }
}
impl Shop {
    /// The service itself: it may be sold in several shops.
    pub fn service_name(&self) -> &'static str { match self.service { "aerodatabox" => "AeroDataBox", _ => self.name } }
    /// What is its own in the data: its key and what is left there. The first shop has the name from when there was only one.
    fn slot(&self) -> &'static str { match self.name { "API.Market" => "aerodatabox-market", "AeroDataBox" => "aerodatabox-own", _ => self.service } }
}
/// Where it is written down what a service itself said of what is left.
pub fn said_id(shop: &Shop) -> String { format!("budget:{}", shop.slot()) }
/// `month`: "2030-03". What the app counted: only to be careful until the service says it, and never shown.
pub fn budget_id(shop: &Shop, month: &str) -> String { format!("budget:{}-{month}", shop.slot()) }

#[derive(Debug, PartialEq)]
pub enum Trouble { /// The key is refused.
    Key, /// Too much was asked.
    Enough, Other(String) }

/// What a service says with its answer of the units left: `{"left": 169, "of": 400, "until": "…", "asked": "…"}`. Theirs, never counted here.
pub fn told<'a>(heads: impl Iterator<Item = (&'a str, &'a str)>, now: Timestamp) -> Option<Value> {
    let heads: std::collections::BTreeMap<String, u64> = heads.filter_map(|(k, v)| Some((k.to_lowercase(), v.trim().parse().ok()?))).collect();
    // Others are how fast one may ask, or a limit of the shop as a whole.
    let (name, left) = heads.iter().find(|(k, _)| k.contains("remaining") && ["api-units", "month", "quota"].iter().any(|w| k.contains(w)))?;
    let other = |to: &str| heads.get(&name.replace("remaining", to)).copied();
    let until = other("reset").filter(|s| *s < 400 * 24 * 3600).map(|s| (now + jiff::SignedDuration::from_secs(s as i64)).to_string());
    Some(json!({ "left": left, "of": other("limit"), "until": until, "asked": now.to_string() }))
}
/// One question to SkyLink.
pub async fn sky(key: &Key, path: &str) -> Result<Option<Value>, Trouble> { let shop = key.shop(); get(format!("{}/{path}", shop.at), Some((shop.header, key.key.clone()))).await }
async fn get(url: String, head: Option<(&'static str, String)>) -> Result<Option<Value>, Trouble> { hear(url, head, &mut None).await }
/// SkyLink takes one question a second, from all parts of the app together: each waits here for its turn. When the last was answered, and until when nobody asks, for it refused twice.
static TURN: tokio::sync::Mutex<(Option<tokio::time::Instant>, Option<tokio::time::Instant>)> = tokio::sync::Mutex::const_new((None, None));
const APART: std::time::Duration = std::time::Duration::from_millis(1100);
/// Seconds without a question after that.
pub const REFUSED: u64 = 600;
/// The same, and what the service says of the units left, with an answer that refuses too.
async fn hear(url: String, head: Option<(&'static str, String)>, left: &mut Option<Value>) -> Result<Option<Value>, Trouble> {
    if !url.starts_with(SHOPS[4].at) { return hear_at_once(url, head, left).await }
    let (said, told) = in_turn(&TURN, || { let (url, head) = (url.clone(), head.clone()); async move { let mut left = None; let said = hear_at_once(url, head, &mut left).await; (said, left) } }).await;
    if told.is_some() { *left = told }
    said
}
type Said = (Result<Option<Value>, Trouble>, Option<Value>);
async fn in_turn<F: Future<Output = Said>>(turn: &tokio::sync::Mutex<(Option<tokio::time::Instant>, Option<tokio::time::Instant>)>, mut ask: impl FnMut() -> F) -> Said {
    let mut turn = turn.lock().await;
    if turn.1.is_some_and(|t| t > tokio::time::Instant::now()) { return (Err(Trouble::Enough), None) }
    // Another device may have asked in the same second: once more, a little later.
    for wait in [APART, 3 * APART] {
        if let Some(last) = turn.0 { tokio::time::sleep_until(last + wait).await }
        let said = ask().await;
        turn.0 = Some(tokio::time::Instant::now());
        if !matches!(said.0, Err(Trouble::Enough)) { return said }
    }
    turn.1 = Some(tokio::time::Instant::now() + std::time::Duration::from_secs(REFUSED));
    (Err(Trouble::Enough), None)
}
async fn hear_at_once(url: String, head: Option<(&'static str, String)>, left: &mut Option<Value>) -> Result<Option<Value>, Trouble> {
    // Without the address: it may hold the key.
    let lost = |e: reqwest::Error| Trouble::Other(e.without_url().to_string());
    // The key must not follow a redirect to somewhere else.
    let client = crate::system::client(std::time::Duration::from_secs(25), false).map_err(lost)?;
    let mut ask = client.get(url);
    if let Some((k, v)) = head {
        if k == SHOPS[1].header { ask = ask.header("X-RapidAPI-Host", SHOPS[1].at.trim_start_matches("https://")) }
        ask = ask.header(k, v)
    }
    let r = ask.send().await.map_err(lost)?;
    if let Some(t) = told(r.headers().iter().filter_map(|(k, v)| Some((k.as_str(), v.to_str().ok()?))), Timestamp::now()) { *left = Some(t) }
    match r.status().as_u16() {
        200 => serde_json::from_slice(&r.bytes().await.map_err(lost)?).map(Some).map_err(|e| Trouble::Other(e.to_string())),
        204 | 404 => Ok(None), 401 | 403 => Err(Trouble::Key), 429 => Err(Trouble::Enough), s => Err(Trouble::Other(s.to_string())),
    }
}
fn plain(s: &str) -> String { s.chars().filter(char::is_ascii_alphanumeric).collect() }
/// All the legs flown under this number on this day.
pub async fn legs(key: &Key, number: &str, flight: &Record, now: Timestamp, left: &mut Option<Value>) -> Result<Value, Trouble> {
    let (shop, number) = (key.shop(), plain(number));
    if shop.service == "skylink" { return Ok(hear(format!("{}/flight_status/{number}", shop.at), Some((shop.header, key.key.clone())), left).await?.map_or(json!([]), |r| sky_words(&r, flight, now))) }
    let day = flight.moment("departs").map(|m| m.local.date().to_string()).unwrap_or_default();
    if shop.today { return Ok(hear(format!("{}?access_key={}&flight_iata={number}", shop.at, plain(&key.key)), None, left).await?.map_or(json!([]), |r| same_words(&r))) }
    Ok(hear(format!("{}/flights/number/{number}/{day}", shop.at), Some((shop.header, key.key.clone())), left).await?.unwrap_or(json!([])))
}
/// All flights under this number from one day to another, seven days at most: it costs three times the question about one.
pub async fn days(key: &Key, number: &str, from: jiff::civil::Date, to: jiff::civil::Date, left: &mut Option<Value>) -> Result<Value, Trouble> {
    let shop = key.shop();
    Ok(hear(format!("{}/flights/number/{}/{from}/{to}", shop.at, plain(number)), Some((shop.header, key.key.clone())), left).await?.unwrap_or(json!([])))
}
/// Asks under each number in turn until one of them is this flight. Returns what to write down, how often it asked, and what the service says is left.
pub async fn ask(key: Key, flight: Record, numbers: Vec<String>, now: Timestamp) -> (Result<Option<Value>, Trouble>, u64, Option<Value>) {
    let (mut asked, mut left) = (0, None);
    for n in numbers {
        // SkyLink wants a second between two questions.
        if asked > 0 { tokio::time::sleep(std::time::Duration::from_millis(1100)).await }
        asked += 1;
        match legs(&key, &n, &flight, now, &mut left).await {
            Ok(reply) => if let Some(mut a) = read(&reply, &flight, now) {
                // A plane that is known only by its transponder is looked up by it.
                if a["fields"]["registration"].is_null() && let Some(hex) = a["hex"].as_str() && let Ok(Some(p)) = plane(hex).await {
                    a["fields"]["registration"] = p.0.into();
                    if a["fields"]["aircraft"].is_null() { a["fields"]["aircraft"] = named(&p.1) }
                }
                a["as"] = n.into();
                return (Ok(Some(a)), asked, left)
            },
            Err(e) => return (Err(e), asked, left),
        }
    }
    (Ok(None), asked, left)
}
/// Whether the key works. Costs at most one question.
pub async fn check(key: Key) -> (Result<(), Trouble>, Option<Value>) {
    let mut left = None;
    let shop = key.shop();
    let (url, head) = if shop.service == "skylink" { (format!("{}/flight_status/BA117", shop.at), Some((shop.header, key.key.clone()))) } else if shop.today { (format!("{}?access_key={}&limit=1", shop.at, plain(&key.key)), None) } else { (format!("{}/subscriptions/webhook", shop.at), Some((shop.header, key.key.clone()))) };
    let r = hear(url, head, &mut left).await.map(|_| ());
    (r, left)
}
/// Where the plane with this tail number is now. Free, and without a key.
pub async fn seek(tail: String) -> Result<Option<Aloft>, Trouble> {
    let tail: String = tail.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    Ok(get(format!("https://api.adsb.lol/v2/reg/{tail}"), None).await?.as_ref().and_then(aloft))
}
/// Where it is written down since when a plane flies.
pub fn plane_id(tail: &str) -> String { format!("answer:plane-{tail}") }
/// Since when it flies: its first flight, else the day it was finished or handed over. Never the day of its present tail number: that may be its second life.
pub async fn since(key: Key, tail: String, now: Timestamp) -> (Result<Value, Trouble>, Option<Value>) {
    let mut left = None;
    let shop = key.shop();
    let tail: String = tail.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let r = match hear(format!("{}/aircrafts/reg/{tail}", shop.at), Some((shop.header, key.key.clone())), &mut left).await { Ok(r) => r.unwrap_or_default(), Err(e) => return (Err(e), left) };
    let known = [("firstFlightDate", "flew"), ("rolloutDate", "made"), ("deliveryDate", "delivered")].into_iter().find_map(|(k, by)| Some((r[k].as_str()?.get(..10)?.to_string(), by)));
    (Ok(json!({ "asked": now.to_string(), "since": known.as_ref().map(|k| &k.0), "by": known.as_ref().map(|k| k.1) })), left)
}
/// The tail number and type behind a transponder. adsb.lol knows it only while the plane is on the air: one that stands at the gate is in the list of hexdb.io.
async fn plane(hex: &str) -> Result<Option<(String, String)>, Trouble> {
    let r = get(format!("https://api.adsb.lol/v2/hex/{}", plain(hex).to_lowercase()), None).await?;
    if let Some(p) = r.and_then(|r| { let a = r["ac"].get(0)?; Some((a["r"].as_str()?.to_string(), a["t"].as_str().unwrap_or_default().to_string())) }) { return Ok(Some(p)) }
    let r = get(format!("https://hexdb.io/api/v1/aircraft/{}", plain(hex).to_uppercase()), None).await?;
    Ok(r.and_then(|a| Some((a["Registration"].as_str().filter(|t| !t.is_empty())?.to_string(), a["ICAOTypeCode"].as_str().unwrap_or_default().to_string()))))
}
/// The service knows no such flight. Written down too, so that nobody asks again at once.
pub fn nothing(now: Timestamp) -> Value { json!({ "asked": now.to_string(), "status": "none", "final": false, "fields": {} }) }

/// The numbers a flight may be known under. Malta Air and Buzz are sold as Ryanair; for others, the number on the ticket comes first.
pub fn numbers(number: &str, brand: Option<&str>, known: Option<&str>) -> Vec<String> {
    let number = plain(number);
    if let Some(k) = known { return vec![k.into()] }
    let Some((own, rest)) = number.split_at_checked(2) else { return vec![number] };
    match brand { Some("FR") if own != "FR" => vec![format!("FR{rest}")], Some(b) if b.len() == 2 && b != own => vec![number.clone(), format!("{b}{rest}")], _ => vec![number] }
}

/// The type as the app writes it, from its code or its name as somebody typed it. What is not known stays as it is.
pub fn plane_typed(t: &str) -> String { let t = t.trim(); TYPES.iter().find(|x| x.0.eq_ignore_ascii_case(t) || x.1.eq_ignore_ascii_case(t)).map_or_else(|| t.into(), |x| format!("{} ({})", x.1, x.0)) }
const TYPES: &[(&str, &str)] = &[("AT43", "ATR 42-300"), ("AT45", "ATR 42-500"), ("AT46", "ATR 42-600"), ("AT72", "ATR 72"), ("AT75", "ATR 72-500"), ("AT76", "ATR 72-600"), ("A139", "AgustaWestland AW139"), ("BCS1", "Airbus A220-100"),
        ("BCS3", "Airbus A220-300"), ("A306", "Airbus A300-600"), ("A310", "Airbus A310"), ("A318", "Airbus A318"), ("A319", "Airbus A319"), ("A19N", "Airbus A319neo"), ("A320", "Airbus A320"),
        ("A20N", "Airbus A320neo"), ("A321", "Airbus A321"), ("A21N", "Airbus A321neo"), ("A332", "Airbus A330-200"), ("A333", "Airbus A330-300"), ("A338", "Airbus A330-800neo"), ("A339", "Airbus A330-900neo"),
        ("A342", "Airbus A340-200"), ("A343", "Airbus A340-300"), ("A345", "Airbus A340-500"), ("A346", "Airbus A340-600"), ("A35K", "Airbus A350-1000"), ("A359", "Airbus A350-900"), ("A388", "Airbus A380-800"),
        ("RJ1H", "Avro RJ100"), ("RJ85", "Avro RJ85"), ("B190", "Beechcraft 1900"), ("B712", "Boeing 717-200"), ("B38M", "Boeing 737 MAX 8"), ("B39M", "Boeing 737 MAX 9"), ("B733", "Boeing 737-300"),
        ("B734", "Boeing 737-400"), ("B735", "Boeing 737-500"), ("B736", "Boeing 737-600"), ("B737", "Boeing 737-700"), ("B738", "Boeing 737-800"), ("B739", "Boeing 737-900"), ("B744", "Boeing 747-400"),
        ("B748", "Boeing 747-8"), ("B752", "Boeing 757-200"), ("B753", "Boeing 757-300"), ("B762", "Boeing 767-200"), ("B763", "Boeing 767-300"), ("B764", "Boeing 767-400ER"), ("B772", "Boeing 777-200"),
        ("B77L", "Boeing 777-200LR"), ("B773", "Boeing 777-300"), ("B77W", "Boeing 777-300ER"), ("B78X", "Boeing 787-10"), ("B788", "Boeing 787-8"), ("B789", "Boeing 787-9"), ("CRJX", "Bombardier CRJ1000"),
        ("CRJ2", "Bombardier CRJ200"), ("CRJ7", "Bombardier CRJ700"), ("CRJ9", "Bombardier CRJ900"), ("DH8A", "De Havilland Dash 8-100"), ("DH8B", "De Havilland Dash 8-200"), ("DH8C", "De Havilland Dash 8-300"),
        ("DH8D", "De Havilland Dash 8-400"), ("DHC6", "De Havilland Twin Otter"), ("E170", "Embraer E170"), ("E75L", "Embraer E175"), ("E75S", "Embraer E175"), ("E190", "Embraer E190"), ("E290", "Embraer E190-E2"),
        ("E195", "Embraer E195"), ("E295", "Embraer E195-E2"), ("E120", "Embraer EMB 120"), ("E135", "Embraer ERJ-135"), ("E145", "Embraer ERJ-145"), ("F100", "Fokker 100"), ("F50", "Fokker 50"), ("F70", "Fokker 70"),
        ("A748", "Hawker Siddeley HS 748"), ("IL96", "Ilyushin Il-96"), ("DC95", "McDonnell Douglas DC-9-50"), ("MD11", "McDonnell Douglas MD-11"), ("MD82", "McDonnell Douglas MD-82"),
        ("MD83", "McDonnell Douglas MD-83"), ("MD88", "McDonnell Douglas MD-88"), ("MD90", "McDonnell Douglas MD-90"), ("SF34", "Saab 340"), ("SU95", "Sukhoi Superjet 100")];
/// All the types there are, as the app writes them.
pub fn planes() -> impl Iterator<Item = String> { TYPES.iter().map(|x| plane_typed(x.0)) }
/// Who made a plane, out of its name as the app writes it. None where that does not begin with a maker, such as a bare code.
pub fn maker(model: &str) -> Option<&'static str> {
    fn of(name: &'static str) -> &'static str { let n = if ["De ", "Hawker ", "McDonnell "].iter().any(|t| name.starts_with(t)) { 2 } else { 1 }; name.match_indices(' ').nth(n - 1).map_or(name, |(i, _)| &name[..i]) }
    TYPES.iter().map(|t| of(t.1)).find(|m| model.strip_prefix(m).is_some_and(|r| r.is_empty() || r.starts_with(' ')))
}
/// The code of a type called by its full name.
pub fn type_named(name: &str) -> Option<&'static str> { TYPES.iter().find(|t| t.1 == name.trim()).map(|t| t.0) }
/// The type as the app writes it, "Airbus A320neo (A20N)", from its code. One that is not here is only its code.
pub(crate) fn named(code: &str) -> Value {
    if code.is_empty() { return Value::Null }
    TYPES.iter().find(|t| t.0 == code).map_or_else(|| code.into(), |t| format!("{} ({code})", t.1).into())
}
/// What aviationstack says, in the words of AeroDataBox. Its times are those of the clock there, though it writes +00:00.
fn same_words(reply: &Value) -> Value {
    let end = |e: &Value, belt: bool| {
        let at = |k: &str| e[k].as_str().map_or(Value::Null, |t| json!({ "local": t }));
        // It repeats the timetable where nothing is known.
        let revised = if e["actual"].is_string() { at("actual") } else if e["estimated"] == e["scheduled"] { Value::Null } else { at("estimated") };
        json!({ "airport": { "iata": e["iata"], "timeZone": e["timezone"] }, "scheduledTime": at("scheduled"), "revisedTime": revised, "runwayTime": at("actual_runway"),
            "terminal": e["terminal"], "gate": e["gate"], "baggageBelt": if belt { e["baggage"].clone() } else { Value::Null } })
    };
    reply["data"].as_array().into_iter().flatten().map(|f| json!({
        "status": match f["flight_status"].as_str().unwrap_or_default() { "scheduled" => "Expected", "active" => "EnRoute", "landed" => "Arrived", "cancelled" => "Canceled", "diverted" => "Diverted", _ => "Unknown" },
        "operator": f["flight"]["codeshared"]["airline_iata"].as_str().map(str::to_uppercase), "callSign": Value::Null, "departure": end(&f["departure"], false), "arrival": end(&f["arrival"], true),
        "aircraft": { "reg": f["aircraft"]["registration"], "modeS": f["aircraft"]["icao24"], "model": f["aircraft"]["icao"].as_str().map_or(Value::Null, named) },
    })).collect()
}

/// What SkyLink says, in the same words. It has no year and no zone: they are those of the flight that is asked about.
pub fn sky_words(r: &Value, flight: &Record, now: Timestamp) -> Value {
    let said = |v: &Value| v.as_str().map(|s| s.trim().trim_matches('-').trim()).filter(|s| !s.is_empty()).map(String::from);
    let state = r["status"].as_str().unwrap_or_default();
    let is = |w: &str| state.to_lowercase().starts_with(w);
    let when = |day: &Value, time: &str, field: &str| -> Option<(String, Timestamp)> {
        let plan = flight.moment(field)?;
        let (n, month) = day.as_str()?.split_once(' ')?;
        let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].iter().position(|m| *m == month)? as i8 + 1;
        // Around New Year the day may be of the year before or after.
        let date = (-1..=1).filter_map(|y| jiff::civil::Date::new(plan.local.year() + y, month, n.parse().ok()?).ok()).min_by_key(|d| (*d - plan.local.date()).get_days().abs())?;
        let at = date.to_datetime(time.parse().ok()?);
        Some((at.strftime("%Y-%m-%d %H:%M").to_string(), jiff::tz::TimeZone::get(plan.zone.as_deref()?).ok()?.to_timestamp(at).ok()?))
    };
    let (d, a) = (&r["departure"], &r["arrival"]);
    let local = |t: Option<(String, Timestamp)>| t.map_or(Value::Null, |t| json!({ "local": t.0 }));
    let revised = |e: &Value, k: &str, field: &str| when(&e[format!("{k}_date")], e[format!("{k}_time")].as_str()?, field);
    // It says "Landed 11:00" while the plane is still in the air: that is when it is expected. Its other estimate is of no use any more once it is there.
    let landing = is("landed").then(|| when(&a["estimated_date"], state.split_once(' ')?.1.trim(), "arrives")).flatten();
    let there = landing.as_ref().is_some_and(|t| t.1 <= now);
    let expected = landing.clone().or_else(|| revised(a, "estimated", "arrives"));
    let gone = is("departed") || is("en route") || is("landed") || is("arrived");
    let end = |e: &Value, field: &str, code: &str, revised: Value, runway: Value, belt: bool| {
        // Linate has one terminal, and there it says T0.
        let terminal = said(&e["terminal"]).filter(|t| t != "T0").map(|t| t.strip_prefix('T').filter(|n| n.starts_with(|c: char| c.is_ascii_digit())).map(String::from).unwrap_or(t));
        json!({ "airport": { "iata": e["airport"].as_str().and_then(|s| s.split_whitespace().next()), "timeZone": flight.moment(field).and_then(|m| m.zone) }, "scheduledTime": local(when(&e["scheduled_date"], e["scheduled_time"].as_str().unwrap_or_default(), field)),
            "revisedTime": revised, "runwayTime": runway, "terminal": terminal, "gate": said(&e["gate"]), code: said(&e[if belt { "baggage" } else { "checkin" }]) })
    };
    json!([{
        "status": if is("cancel") { "Canceled" } else if is("divert") { "Diverted" } else if there { "Arrived" } else if gone { "EnRoute" } else if is("scheduled") || is("estimated") || is("delayed") { "Expected" } else { "Unknown" },
        "departure": end(d, "departs", "checkInDesk", local(revised(d, "actual", "departs")), Value::Null, false),
        "arrival": end(a, "arrives", "baggageBelt", local(expected), if there { local(landing) } else { Value::Null }, true),
        "aircraft": {},
    }])
}

const HOUR: i64 = 3600;

/// The record that holds what a service answered about a flight.
pub fn answer_id(flight: &str, service: &str) -> String { format!("answer:live-{}-{service}", flight.trim_start_matches("flight:")) }

/// How long an answer stays good, in seconds, so many seconds before leaving and after landing. None: nothing more to ask.
fn good_for(to_go: i64, since_landing: i64, pace: Pace) -> Option<i64> {
    // Before leaving and in the air.
    if pace == Pace::Plane { return (since_landing < 0).then_some(4 * HOUR) }
    if pace == Pace::Often { return Some(match to_go {
        t if t > 5 * HOUR => 3 * HOUR,
        t if t > 5 * HOUR / 2 => HOUR,
        t if t > 0 => HOUR / 4,
        _ if since_landing < -HOUR => 2 * HOUR,
        _ if since_landing < 6 * HOUR => HOUR / 3,
        _ => return None,
    }) }
    if pace == Pace::Today { return Some(match to_go {
        t if t > 5 * HOUR => 6 * HOUR,
        t if t > 5 * HOUR / 2 => 3 * HOUR / 2,
        t if t > 0 => HOUR / 2,
        // The plane itself says where it is.
        _ if since_landing < 0 => 4 * HOUR,
        _ if since_landing < 6 * HOUR => HOUR,
        _ => return None,
    }) }
    Some(match to_go {
        t if t > 3 * 24 * HOUR => 7 * 24 * HOUR,
        t if t > 24 * HOUR => 24 * HOUR,
        _ if pace == Pace::Before => 12 * HOUR,
        t if t > 3 * HOUR => 5 * HOUR,
        t if t > 0 => HOUR / 4,
        // In the air the plane itself says where it is. The service is asked for the belt and the gate.
        _ if since_landing < -HOUR => HOUR,
        _ if since_landing < 0 => HOUR / 3,
        _ if since_landing < 24 * HOUR => HOUR,
        _ => return None,
    })
}

/// Over for more than a day, and not for more than the year a service remembers.
pub fn late(flight: &Record, now: Timestamp) -> bool {
    ["arrives_expected", "arrives"].iter().find_map(|k| flight.moment(k)?.instant()).is_some_and(|t| (24 * HOUR..360 * 24 * HOUR).contains(&now.duration_since(t).as_secs()))
}

/// When this flight should be asked about next. A time that is past means now. None: never again.
pub fn next_question(flight: &Record, answer: Option<&Record>, now: Timestamp, pace: Pace) -> Option<Timestamp> {
    if flight.text("number").is_none() || flight.get("cancelled") == Some(&Value::Bool(true)) { return None }
    let known = answer.and_then(|a| a.get("answer"));
    if known.is_some_and(|k| k["final"] == true) { return None }
    let at = |keys: [&str; 2]| keys.iter().find_map(|k| flight.moment(k)?.instant());
    let leaves = at(["departs_expected", "departs"])?;
    let lands = at(["arrives_expected", "arrives"]).unwrap_or(leaves + jiff::SignedDuration::from_hours(3));
    let today = !matches!(pace, Pace::Days | Pace::Before);
    if pace != Pace::Days {
        let m = flight.moment("departs")?;
        let begins = jiff::tz::TimeZone::get(m.zone.as_deref()?).ok()?.to_timestamp(m.local.date().at(0, 5, 0, 0)).ok()?;
        // Where only today is known, asking before that day begins there is for nothing.
        if today && now < begins { return Some(begins) }
        if !today && now >= begins && !late(flight, now) { return None }
    }
    if pace == Pace::Plane {
        if flight.text("registration").is_some() { return None }
        // One that was opened after it landed: the service still speaks of it until the day is over.
        let m = flight.moment("departs")?;
        if known.is_none() && now.to_zoned_datetime(jiff::tz::TimeZone::get(m.zone.as_deref()?).ok()?).date() == m.local.date() { return Some(now) }
    }
    // Added long after it was flown: one question, for what the service still knows of the last year.
    if !today && late(flight, now) { return known.and_then(|k| k["asked"].as_str()?.parse::<Timestamp>().ok()).is_none_or(|a| a < lands).then_some(now) }
    let wait = good_for(leaves.duration_since(now).as_secs(), now.duration_since(lands).as_secs(), pace)?;
    let asked = known.and_then(|k| k["asked"].as_str()?.parse::<Timestamp>().ok());
    Some(asked.map_or(now, |a| a + jiff::SignedDuration::from_secs(wait)))
}

/// The user wants to know now: a flight of these days that may still change is asked about before its turn. Not again within minutes, for each question is one of a few.
pub fn wanted_now(flight: &Record, answer: Option<&Record>, now: Timestamp, pace: Pace) -> bool {
    let Some(next) = next_question(flight, answer, now, pace) else { return false };
    let asked = answer.and_then(|a| a.get("answer")?["asked"].as_str()?.parse::<Timestamp>().ok());
    let near = ["departs_expected", "departs"].iter().find_map(|k| flight.moment(k)?.instant()).is_some_and(|t| t.duration_since(now).as_secs() < 3 * 24 * HOUR);
    next <= now || near && asked.is_some_and(|a| now.duration_since(a).as_secs() > 300)
}

/// "2030-03-01 10:05+01:00" with the zone of the airport.
fn moment(v: &Value, zone: Option<&str>) -> Option<Value> {
    let text = v["local"].as_str()?;
    let local: DateTime = text.get(..16)?.replace(' ', "T").parse().ok()?;
    serde_json::to_value(Moment::new(local, zone)).ok()
}

/// The fields of the flight, as the service has them. `None` if none of its flights is this one.
/// A flight number can fly several legs in a day: only the one between these airports counts.
pub fn read(reply: &Value, flight: &Record, now: Timestamp) -> Option<Value> {
    let code = |k: &str| flight.text(k)?.strip_prefix("place:");
    let day = flight.moment("departs")?.local.date().to_string();
    let leg = reply.as_array()?.iter().find(|f| {
        let is = |end: &str, k: &str| code(k).is_some_and(|c| f[end]["airport"]["iata"].as_str() == Some(c));
        is("departure", "from") && is("arrival", "to") && f["departure"]["scheduledTime"]["local"].as_str().is_some_and(|t| t.starts_with(&day))
    })?;
    let status = leg["status"].as_str().unwrap_or("Unknown");
    let mut out = Map::new();
    let mut put = |k: &str, v: Option<Value>| if let Some(v) = v.filter(|v| !v.is_null() && v.as_str() != Some("")) { out.insert(k.into(), v); };
    let gone = ["Departed", "EnRoute", "Approaching", "Arrived", "Diverted"].contains(&status);
    let there = status == "Arrived";
    for (end, happened, [terminal, gate, expected, actual, wheels]) in [
        ("departure", gone, ["from_terminal", "from_gate", "departs_expected", "departed", "took_off"]),
        ("arrival", there, ["to_terminal", "to_gate", "arrives_expected", "arrived", "landed"]),
    ] {
        let (e, zone) = (&leg[end], leg[end]["airport"]["timeZone"].as_str());
        put(terminal, Some(e["terminal"].clone())); put(gate, Some(e["gate"].clone()));
        let (revised, runway) = (moment(&e["revisedTime"], zone), moment(&e["runwayTime"], zone));
        // Theirs is the time at the gate only if that on the runway is known and another one. Otherwise nobody knows which it is.
        let at_gate = happened && runway.is_some() && runway != revised;
        put(if at_gate { actual } else { expected }, revised);
        if happened { put(wheels, runway) }
    }
    put("check_in", Some(leg["departure"]["checkInDesk"].clone()));
    put("belt", Some(leg["arrival"]["baggageBelt"].clone()));
    put("aircraft", Some(leg["aircraft"]["model"].clone()));
    put("registration", Some(leg["aircraft"]["reg"].clone()));
    // Who flies it for the one that sold it: they say so, or the callsign does.
    let flew = leg["operator"].as_str().filter(|c| crate::airlines::airline(c, None).is_some()).or_else(|| crate::airlines::by_callsign(leg["callSign"].as_str()?));
    put("operator", flew.map(|c| json!(format!("company:{c}"))));
    // "Perhaps cancelled" is not cancelled.
    if status == "Canceled" { put("cancelled", Some(json!(true))) }
    let landed = flight.moment("arrives").and_then(|m| m.instant()).is_some_and(|t| now.duration_since(t).as_secs() > HOUR);
    Some(json!({ "asked": now.to_string(), "status": status, "callsign": leg["callSign"], "hex": leg["aircraft"]["modeS"], "final": status == "Canceled" || there && landed, "fields": out }))
}

/// A new answer with what was known before and is missing now: a service that stops saying a gate has not taken it back.
pub fn kept(before: &Value, mut after: Value) -> Value {
    let (Some(old), Some(new)) = (before["fields"].as_object(), after["fields"].as_object()) else { return after };
    let other = |k: &str| new.get(k).is_some_and(|v| old.get(k).is_some_and(|o| o != v));
    let gone = |k: &str| match k {
        // Not cancelled any more, if the flight is spoken of again.
        "cancelled" => after["status"] != "Unknown" && after["status"] != "none",
        // Of another terminal, or of another plane.
        "from_gate" | "check_in" => other("from_terminal"), "to_gate" | "belt" => other("to_terminal"), "aircraft" | "operator" => other("registration"),
        _ => false,
    };
    let mut all = new.clone();
    for (k, v) in old { if !new.contains_key(k) && !gone(k) { all.insert(k.clone(), v.clone()); } }
    let plane = other("registration");
    after["fields"] = all.into();
    for k in ["callsign", "hex", "as"] { if after[k].is_null() && !(k == "hex" && plane) { after[k] = before[k].clone() } }
    after
}

/// What is worth telling, from how the flight looked before and how it looks now: which field, before and after.
pub fn news(before: &Record, after: &Record) -> Vec<(&'static str, Option<Value>, Value)> {
    ["cancelled", "from_terminal", "from_gate", "departs_expected", "arrives_expected", "belt", "registration"].into_iter().filter_map(|k| {
        let (a, b) = (before.get(k), after.get(k)?);
        // Under five minutes nobody needs to know. The first time that is expected is measured against the plan.
        let plan = match k { "departs_expected" => before.get("departs"), "arrives_expected" => before.get("arrives"), _ => None };
        let near = |a: &Value| { let at = |v: &Value| serde_json::from_value::<Moment>(v.clone()).ok()?.instant(); Some(at(b)?.duration_since(at(a)?).as_secs().abs() < 300) };
        (a != Some(b) && !a.or(plan).and_then(near).unwrap_or(false)).then(|| (k, a.cloned(), b.clone()))
    }).collect()
}

/// A flight as the title of its news.
pub fn titled(d: &crate::data::Data, f: &Record) -> String { format!("{} · {} → {}", d.called_by(f), f.text("from").map(|p| d.town(p)).unwrap_or_default(), f.text("to").map(|p| d.town(p)).unwrap_or_default()) }
/// What is asked, for the mark that it is taken: the same words on every device that knows the same.
pub fn question(d: &crate::data::Data, f: &Record, shop: &Shop) -> String { format!("{} {} {}", shop.service, f.id, d.get(&answer_id(&f.id, shop.service)).and_then(|a| a.get("answer")?["asked"].as_str()).unwrap_or("never")) }
/// Writes down an answer, how often was asked and what the service says is left. True: there was an answer before, so what differs is news.
/// `answer`: None if it failed, which counts all the same, for they count it too.
pub fn keep(s: &mut tripview_core::Store, flight: &str, shop: &Shop, asked: u64, answer: Option<Option<Value>>, left: Option<Value>, now: Timestamp) -> anyhow::Result<bool> {
    if let Some(left) = left { s.edit(|e| e.set(&said_id(shop), "said", left))?; }
    let (id, mine) = (budget_id(shop, &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string()), format!("calls/{}", s.device()));
    let before = s.get(&id)?.and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
    s.edit(|e| e.set(&id, &mine, before + shop.cost * asked))?;
    let Some(reply) = answer else { return Ok(false) };
    let id = answer_id(flight, shop.service);
    let before = s.get(&id)?.and_then(|r| r.get("answer").cloned());
    // One that was known and is missing now is kept as it was, and only asked again later.
    let after = match (reply, &before) { (Some(r), Some(b)) => kept(b, r), (Some(r), None) => r, (None, Some(b)) => { let mut b = b.clone(); b["asked"] = now.to_string().into(); b } (None, None) => nothing(now) };
    s.edit(|e| e.set(&id, "answer", after))?;
    Ok(before.is_some())
}

/// One piece of news in words.
pub fn sentence((k, before, after): &(&'static str, Option<Value>, Value)) -> String {
    let text = |v: &Value| match serde_json::from_value::<Moment>(v.clone()) { Ok(m) => m.local.strftime("%H:%M").to_string(), Err(_) => v.as_str().unwrap_or_default().to_string() };
    let now = text(after);
    match (*k, before) {
        ("cancelled", _) => t("The flight is cancelled").into(),
        ("from_terminal", _) => say("Terminal {}", &[&now]),
        ("from_gate", Some(b)) => say("Gate {}, it was {}", &[&now, &text(b)]),
        ("from_gate", None) => say("Gate {}", &[&now]),
        ("departs_expected", _) => say("Leaves at {}", &[&now]),
        ("arrives_expected", _) => say("Lands at {}", &[&now]),
        ("belt", _) => say("Baggage belt {}", &[&now]),
        _ => say("Your plane is {}", &[&now]),
    }
}

type InTheAir = Option<(String, Aloft)>;
/// Where the plane in the air was heard last, on this device: worth showing for five minutes.
pub fn aloft_kept(file: &std::path::Path, now: Timestamp) -> InTheAir {
    let v: Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    let (v, n) = (&v["aloft"], |k: &str| v["aloft"][k].as_f64());
    (0..300).contains(&now.duration_since(Timestamp::from_second(v["at"].as_i64()?).ok()?).as_secs()).then_some(())?;
    Some((v["flight"].as_str()?.to_string(), Aloft { lon: n("lon")?, lat: n("lat")?, track: n("track"), height: n("height"), km_h: n("km_h"), old: n("old")?, callsign: v["callsign"].as_str()?.into() }))
}
pub fn keep_aloft(file: &std::path::Path, aloft: Option<&(String, Aloft)>, now: Timestamp) -> std::io::Result<()> {
    if let Some(d) = file.parent() { std::fs::create_dir_all(d)? }
    std::fs::write(file, json!({ "aloft": aloft.map(|(f, p)| json!({ "flight": f, "at": now.as_second(), "lon": p.lon, "lat": p.lat, "track": p.track, "height": p.height, "km_h": p.km_h, "old": p.old, "callsign": p.callsign })) }).to_string())
}

#[derive(Debug, PartialEq, Clone)]
pub struct Aloft { pub lon: f64, pub lat: f64, pub track: Option<f64>, /// Metres. On the ground: none.
    pub height: Option<f64>, pub km_h: Option<f64>, /// Seconds since it was heard.
    pub old: f64, pub callsign: String }

/// Reads what adsb.lol says of one plane.
pub fn aloft(reply: &Value) -> Option<Aloft> {
    let a = reply["ac"].as_array()?.iter().find(|a| a["lat"].is_number() && a["lon"].is_number())?;
    Some(Aloft {
        lon: a["lon"].as_f64()?, lat: a["lat"].as_f64()?, track: a["track"].as_f64(), height: a["alt_baro"].as_f64().map(|f| f * 0.3048), km_h: a["gs"].as_f64().map(|k| k * 1.852),
        old: a["seen_pos"].as_f64().unwrap_or(0.), callsign: a["flight"].as_str().unwrap_or_default().trim().into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;

    fn flight() -> Record {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (k, v) in [("number", json!("XX12")), ("from", json!("place:OSL")), ("to", json!("place:LIS")), ("departs", json!({"local":"2030-03-01T10:00:00","zone":"Europe/Oslo"})), ("arrives", json!({"local":"2030-03-01T13:00:00","zone":"Europe/Lisbon"}))] { e.set("flight:1", k, v)? }
            Ok(())
        }).unwrap();
        s.get("flight:1").unwrap().unwrap()
    }
    fn reply(status: &str) -> Value {
        json!([
            { "status": status, "departure": { "airport": { "iata": "LIS" }, "scheduledTime": { "local": "2030-03-01 14:00+00:00" } }, "arrival": { "airport": { "iata": "OSL" } } },
            { "status": status, "callSign": "XXX12", "aircraft": { "reg": "XX-ABC", "model": "Airbus A320" },
              "departure": { "airport": { "iata": "OSL", "timeZone": "Europe/Oslo" }, "scheduledTime": { "local": "2030-03-01 10:00+01:00" }, "revisedTime": { "local": "2030-03-01 10:20+01:00" }, "runwayTime": { "local": "2030-03-01 10:31+01:00" }, "gate": "B4", "terminal": "" },
              "arrival": { "airport": { "iata": "LIS", "timeZone": "Europe/Lisbon" }, "scheduledTime": { "local": "2030-03-01 13:00+00:00" }, "revisedTime": { "local": "2030-03-01 13:12+00:00" }, "baggageBelt": "7" } },
        ])
    }
    fn at(t: &str) -> Timestamp { t.parse().unwrap() }

    #[test]
    fn skylink_is_asked_once_a_second_by_all_together() {
        use std::sync::{Arc, Mutex};
        let rt = tokio::runtime::Builder::new_multi_thread().enable_time().build().unwrap();
        // Three at the same moment, and one that is refused at first.
        let (turn, times) = (Arc::new(tokio::sync::Mutex::new((None, None))), Arc::new(Mutex::new(vec![])));
        let all: Vec<_> = (0..3).map(|_| { let (turn, times) = (turn.clone(), times.clone()); rt.spawn(async move { in_turn(&turn, || { times.lock().unwrap().push(std::time::Instant::now()); async { (Ok(None), None) } }).await.0 }) }).collect();
        for a in all { assert_eq!(rt.block_on(a).unwrap(), Ok(None)) }
        assert!(times.lock().unwrap().windows(2).all(|w| w[1] - w[0] >= std::time::Duration::from_secs(1)));
        let mut n = 0;
        assert_eq!(rt.block_on(in_turn(&turn, || { n += 1; let said = if n == 1 { Err(Trouble::Enough) } else { Ok(None) }; async { (said, None) } })).0, Ok(None));
        // Refused twice: then nobody asks for a while.
        let mut n = 0;
        for _ in 0..2 { assert_eq!(rt.block_on(in_turn(&turn, || { n += 1; async { (Err(Trouble::Enough), None) } })).0, Err(Trouble::Enough)) }
        assert_eq!(n, 2);
    }
    #[test]
    fn the_right_leg_is_read_and_times_mean_what_they_say() {
        let a = read(&reply("EnRoute"), &flight(), at("2030-03-01T10:00:00Z")).unwrap();
        let f = &a["fields"];
        assert_eq!((&f["from_gate"], &f["belt"], &f["registration"], &f["from_terminal"]), (&json!("B4"), &json!("7"), &json!("XX-ABC"), &Value::Null));
        assert_eq!((&f["departed"]["local"], &f["took_off"]["local"], &f["departs_expected"]), (&json!("2030-03-01T10:20:00"), &json!("2030-03-01T10:31:00"), &Value::Null));
        // Still in the air: when it lands is expected, not known.
        assert_eq!((&f["arrives_expected"]["zone"], &f["arrived"], &a["final"]), (&json!("Europe/Lisbon"), &Value::Null, &json!(false)));
        let before = read(&reply("Expected"), &flight(), at("2030-03-01T07:00:00Z")).unwrap();
        assert_eq!((&before["fields"]["departed"], &before["fields"]["took_off"], &before["fields"]["departs_expected"]["local"]), (&Value::Null, &Value::Null, &json!("2030-03-01T10:20:00")));
        assert!(read(&json!([]), &flight(), at("2030-03-01T10:00:00Z")).is_none());
        assert_eq!(read(&reply("CanceledUncertain"), &flight(), at("2030-03-01T07:00:00Z")).unwrap()["fields"].get("cancelled"), None);
    }
    #[test]
    fn it_asks_more_often_as_the_flight_comes_near_and_then_stops() {
        let f = flight(); // leaves at 09:00 UTC, lands at 13:00
        let mut s = Store::in_memory().unwrap();
        let mut after = |asked: &str, last: bool| {
            s.edit(|e| e.set("answer:live-1", "answer", json!({ "asked": asked, "final": last }))).unwrap();
            next_question(&f, s.get("answer:live-1").unwrap().as_ref(), at(asked), Pace::Days).map(|t| t.duration_since(at(asked)).as_secs() / 60)
        };
        let waits: Vec<_> = ["2030-02-01T09:00:00Z", "2030-02-27T09:00:00Z", "2030-02-28T20:00:00Z", "2030-03-01T08:00:00Z", "2030-03-01T13:30:00Z"].iter().map(|t| after(t, false).unwrap()).collect();
        assert_eq!(waits, [7 * 24 * 60, 24 * 60, 300, 15, 60]);
        assert_eq!((after("2030-03-01T14:30:00Z", true), after("2030-03-03T14:30:00Z", false)), (None, None));
        let now = at("2030-02-01T09:00:00Z");
        assert_eq!(next_question(&f, None, now, Pace::Days), Some(now));
        // Added late: once, within the year, and only where the past is known.
        let (week, years) = (at("2030-03-08T09:00:00Z"), at("2031-03-08T09:00:00Z"));
        assert_eq!((next_question(&f, None, week, Pace::Days), next_question(&f, None, week, Pace::Today), next_question(&f, None, years, Pace::Days)), (Some(week), None, None));
        for (asked, again) in [("2030-02-20T09:00:00Z", Some(week)), ("2030-03-07T09:00:00Z", None)] {
            s.edit(|e| e.set("answer:live-1", "answer", json!({ "asked": asked, "final": false }))).unwrap();
            assert_eq!(next_question(&f, s.get("answer:live-1").unwrap().as_ref(), week, Pace::Days), again);
        }
    }
    #[test]
    fn a_whole_flight_costs_little() { for (pace, most) in [(Pace::Days, 20..=32), (Pace::Today, 6..=11), (Pace::Before, 4..=8), (Pace::Often, 15..=26), (Pace::Plane, 1..=4)] {
        let f = flight();
        let (mut now, end, mut s, mut asked) = (at("2030-02-15T09:00:00Z"), at("2030-03-05T00:00:00Z"), Store::in_memory().unwrap(), 0);
        while now < end {
            let Some(t) = next_question(&f, s.get("answer:live-1").unwrap().as_ref(), now, pace) else { break };
            if t <= now {
                asked += 1;
                let done = now > at("2030-03-01T14:00:00Z");
                s.edit(|e| e.set("answer:live-1", "answer", json!({ "asked": now.to_string(), "final": done }))).unwrap();
            }
            now += jiff::SignedDuration::from_mins(5);
        }
        assert!(most.contains(&asked), "{pace:?} {asked}");
    } }
    #[test]
    fn a_service_of_today_is_read_the_same_way() {
        let data = json!({ "data": [{ "flight_status": "active", "aircraft": { "registration": null, "icao": "A20N", "icao24": "ABCDEF" },
            "departure": { "iata": "OSL", "timezone": "Europe/Oslo", "scheduled": "2030-03-01T10:00:00+00:00", "estimated": "2030-03-01T10:00:00+00:00", "actual": "2030-03-01T10:20:00+00:00", "actual_runway": "2030-03-01T10:20:00+00:00", "gate": "B4", "terminal": null },
            "arrival": { "iata": "LIS", "timezone": "Europe/Lisbon", "scheduled": "2030-03-01T13:00:00+00:00", "estimated": "2030-03-01T13:00:00+00:00", "actual": null, "baggage": "04" } }] });
        let a = read(&same_words(&data), &flight(), at("2030-03-01T10:00:00Z")).unwrap();
        let f = &a["fields"];
        assert_eq!((&f["from_gate"], &f["belt"], &f["aircraft"], &a["hex"]), (&json!("B4"), &json!("04"), &json!("Airbus A320neo (A20N)"), &json!("ABCDEF")));
        // On the runway or at the gate? It does not say, so it is no time at the gate. And the timetable again is no news.
        assert_eq!((&f["departed"], &f["took_off"]["local"], &f["arrives_expected"]), (&Value::Null, &json!("2030-03-01T10:20:00"), &Value::Null));
        // Not before the day itself begins, in Oslo.
        // Pressed: before its turn, but not twice in a row, nor on a day the service does not know yet, nor for what is final or far away.
        let known = |asked: &str, last: bool| { let mut s = Store::in_memory().unwrap(); s.edit(|e| e.set("answer:p", "answer", json!({ "asked": asked, "final": last }))).unwrap(); s.get("answer:p").unwrap().unwrap() };
        let press = |asked: &str, now: &str, today| wanted_now(&flight(), Some(&known(asked, false)), at(now), today);
        assert_eq!((press("2030-02-28T12:00:00Z", "2030-02-28T12:20:00Z", Pace::Days), press("2030-02-28T12:00:00Z", "2030-02-28T12:03:00Z", Pace::Days)), (true, false));
        assert!(next_question(&flight(), Some(&known("2030-02-28T12:00:00Z", false)), at("2030-02-28T12:20:00Z"), Pace::Days).unwrap() > at("2030-02-28T12:20:00Z"));
        assert!(!wanted_now(&flight(), None, at("2030-02-28T12:00:00Z"), Pace::Today) && !wanted_now(&flight(), Some(&known("2030-02-28T12:00:00Z", true)), at("2030-02-28T12:20:00Z"), Pace::Days) && !press("2030-02-20T12:00:00Z", "2030-02-20T13:00:00Z", Pace::Days));
        assert_eq!(next_question(&flight(), None, at("2030-02-28T12:00:00Z"), Pace::Today), Some(at("2030-02-28T23:05:00Z")));
    }
    #[test]
    fn skylink_is_read_the_same_way() {
        let data = |status: &str, day: &str| json!({ "flight_number": "XX12", "status": status,
            "departure": { "airport": "OSL \u{2022} Oslo", "scheduled_time": "10:00", "scheduled_date": day, "actual_time": "10:20", "actual_date": day, "terminal": "T0", "gate": "B4", "checkin": "B44-" },
            "arrival": { "airport": "LIS \u{2022} Lisbon", "scheduled_time": "13:00", "scheduled_date": day, "estimated_time": "13:19", "estimated_date": day, "terminal": "T1", "gate": "--", "baggage": "03" } });
        let ask = |status: &str, day: &str, now: &str| read(&sky_words(&data(status, day), &flight(), at(now)), &flight(), at(now));
        let a = ask("Departed 10:20", "1 Mar", "2030-03-01T10:00:00Z").unwrap();
        let f = &a["fields"];
        assert_eq!((&f["from_gate"], &f["check_in"], &f["belt"], &f["to_terminal"], &f["from_terminal"], &f["to_gate"]), (&json!("B4"), &json!("B44"), &json!("03"), &json!("1"), &Value::Null, &Value::Null));
        assert_eq!((&f["departs_expected"], &f["arrives_expected"]["local"]), (&json!({ "local": "2030-03-01T10:20:00", "zone": "Europe/Oslo" }), &json!("2030-03-01T13:19:00")));
        // Landed at 13:13 there, or so it says while the plane is still in the air.
        let early = ask("Landed 13:13", "1 Mar", "2030-03-01T11:00:00Z").unwrap();
        assert_eq!((&early["status"], &early["fields"]["landed"], &early["fields"]["arrives_expected"]["local"], &early["final"]), (&json!("EnRoute"), &Value::Null, &json!("2030-03-01T13:13:00"), &json!(false)));
        let there = ask("Landed 13:13", "1 Mar", "2030-03-01T14:30:00Z").unwrap();
        assert_eq!((&there["status"], &there["fields"]["landed"]["local"], &there["fields"]["arrived"], &there["final"]), (&json!("Arrived"), &json!("2030-03-01T13:13:00"), &Value::Null, &json!(true)));
        // The flight of the day before, under the same number, is another one.
        assert!(ask("Departed 10:20", "28 Feb", "2030-03-01T08:00:00Z").is_none());
        assert_eq!(ask("Cancelled", "1 Mar", "2030-03-01T08:00:00Z").unwrap()["fields"]["cancelled"], json!(true));
    }
    #[test]
    fn of_several_shops_the_one_renewed_soonest_is_asked_first() {
        let shop = |n: &str| SHOPS.iter().find(|s| s.name == n).unwrap();
        let (rapid, market, own) = (shop("RapidAPI"), shop("API.Market"), shop("AeroDataBox"));
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { for x in [rapid, market, own, shop("SkyLink")] { e.set(&key_id(x), "value", format!("{} k", x.name))? } Ok(()) }).unwrap();
        let now = at("2030-03-10T12:00:00Z");
        let say = |s: &mut Store, x: &Shop, left: u64, until: &str| s.edit(|e| e.set(&said_id(x), "said", json!({ "left": left, "of": 400, "until": until, "asked": "2030-03-09T00:00:00Z" }))).unwrap();
        let open = |s: &Store| crate::data::Data::from(s, std::env::temp_dir()).unwrap();
        let order = |s: &Store| open(s).in_turn(now).iter().map(|k| k.shop().name).collect::<Vec<_>>();
        say(&mut s, rapid, 132, "2030-03-26T00:00:00Z"); say(&mut s, market, 400, "2030-03-14T00:00:00Z"); say(&mut s, own, 0, "2030-03-12T00:00:00Z");
        assert_eq!(order(&s), ["SkyLink", "AeroDataBox", "API.Market", "RapidAPI"]);
        // One that has nothing left is passed over, and the last third is of all together: 532 of 1200.
        let d = open(&s);
        assert_eq!([own, market, rapid].map(|x| d.spare(x, "2030-03", now)), [false, true, true]);
        say(&mut s, market, 200, "2030-03-14T00:00:00Z");
        let d = open(&s);
        assert!(!d.spare(market, "2030-03", now) && d.why_not(rapid, "2030-03", now).contains("332 of 1200"), "{}", d.why_not(rapid, "2030-03", now));
        // A key from when there was one place for all still counts, for its own shop.
        s.edit(|e| { e.delete(&key_id(market))?; e.delete(&key_id(own))?; e.set(&key_id(rapid), "value", "API.Market k") }).unwrap();
        assert_eq!(order(&s), ["SkyLink", "API.Market"]);
    }
    #[test]
    fn no_two_are_asked_for_the_same() {
        let shop = |n: &str| SHOPS.iter().find(|s| s.name == n).unwrap();
        let (sky, stack, box_) = (shop("SkyLink"), shop("aviationstack"), shop("RapidAPI"));
        let all = [sky, stack, box_];
        assert_eq!(all.map(|s| pace(s, &all)), [Pace::Often, Pace::Plane, Pace::Before]);
        assert_eq!([stack, box_].map(|s| pace(s, &all[1..])), [Pace::Today, Pace::Days]);
        // The day begins at 23:05 UTC. Then it is SkyLink's.
        let f = flight();
        for (now, asked) in [("2030-02-28T22:00:00Z", [false, false, true]), ("2030-03-01T05:00:00Z", [true, true, false]), ("2030-03-01T07:00:00Z", [true, true, false])] {
            assert_eq!([Pace::Often, Pace::Plane, Pace::Before].map(|p| next_question(&f, None, at(now), p).is_some_and(|t| t <= at(now))), asked, "{now}");
        }
        // Opened after it landed: once more on that day, for the plane, and not on the next.
        assert!(next_question(&f, None, at("2030-03-01T20:00:00Z"), Pace::Plane).is_some_and(|t| t <= at("2030-03-01T20:00:00Z")));
        assert_eq!(next_question(&f, None, at("2030-03-02T08:00:00Z"), Pace::Plane), None);
        let mut said = Store::in_memory().unwrap();
        said.edit(|e| e.set("answer:x", "answer", nothing(at("2030-03-01T07:00:00Z")))).unwrap();
        assert_eq!(next_question(&f, said.get("answer:x").unwrap().as_ref(), at("2030-03-01T20:00:00Z"), Pace::Plane), None);
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { e.set("flight:2", "number", "XX12")?; e.set("flight:2", "registration", "XX-ABC")?; e.set("flight:2", "departs", json!({"local":"2030-03-01T10:00:00","zone":"Europe/Oslo"})) }).unwrap();
        assert_eq!(next_question(&s.get("flight:2").unwrap().unwrap(), None, at("2030-03-01T08:00:00Z"), Pace::Plane), None, "the plane is known");
    }
    #[test]
    fn a_flight_is_asked_for_under_the_number_it_is_known_by() {
        assert_eq!(numbers("MW 12", Some("FR"), None), ["FR12"]);
        assert_eq!(numbers("EC12", Some("U2"), None), ["EC12", "U212"]);
        assert_eq!((numbers("BA12", Some("BA"), None), numbers("EC12", Some("U2"), Some("U212"))), (vec!["BA12".to_string()], vec!["U212".to_string()]));
    }
    #[test]
    fn only_what_changed_is_news() {
        let with = |gate: &str, leaves: &str| {
            let mut s = Store::in_memory().unwrap();
            s.edit(|e| { e.set("answer:1", "answer", "x")?; e.set("flight:1", "departs", json!({"local":"2030-03-01T10:00:00","zone":"Europe/Oslo"})) }).unwrap();
            let (mut f, a) = (s.get("flight:1").unwrap().unwrap(), s.get("answer:1").unwrap().unwrap());
            let mut said = Map::new(); said.insert("from_gate".into(), gate.into());
            if !leaves.is_empty() { said.insert("departs_expected".into(), json!({"local": format!("2030-03-01T{leaves}:00"), "zone":"Europe/Oslo"})); }
            f.fill(&a, &said); f
        };
        assert!(news(&with("B4", ""), &with("B4", "10:03")).is_empty() && news(&with("B4", "10:20"), &with("B4", "10:22")).is_empty());
        assert_eq!(news(&with("B4", ""), &with("C1", "10:20")).iter().map(|n| n.0).collect::<Vec<_>>(), ["from_gate", "departs_expected"]);
    }
    #[test]
    fn what_was_known_stays_known() {
        let a = json!({ "status": "Expected", "hex": "abcdef", "callsign": "XXX12", "fields": { "from_gate": "A1", "from_terminal": "1", "belt": "4", "registration": "XX-ABC", "aircraft": "Airbus A320", "cancelled": true } });
        let b = kept(&a, json!({ "asked": "now", "status": "EnRoute", "hex": null, "callsign": null, "fields": { "from_terminal": "1", "departs_expected": "x" } }));
        assert_eq!(b, json!({ "asked": "now", "status": "EnRoute", "hex": "abcdef", "callsign": "XXX12", "as": null, "fields": { "from_gate": "A1", "from_terminal": "1", "belt": "4", "registration": "XX-ABC", "aircraft": "Airbus A320", "departs_expected": "x" } }));
        // Another terminal has other gates, another plane is another type.
        let c = kept(&a, json!({ "status": "Expected", "hex": null, "fields": { "from_terminal": "2", "registration": "XX-ABD" } }));
        assert_eq!((&c["fields"], &c["hex"]), (&json!({ "from_terminal": "2", "belt": "4", "registration": "XX-ABD" }), &Value::Null));
        assert_eq!(kept(&nothing(Timestamp::UNIX_EPOCH), a.clone())["fields"], a["fields"]);
    }
    #[test]
    fn what_is_left_is_what_the_service_says() {
        let now = at("2030-03-01T00:00:00Z");
        // As AeroDataBox sends them: requests for each hour and the limit of the shop are something else.
        let heads = [("X-RateLimit-Requests-Remaining", "1414"), ("X-RateLimit-rapid-free-plans-hard-limit-Remaining", "499814"), ("X-RateLimit-API-Units-Limit", "400"), ("X-RateLimit-API-Units-Remaining", "169"), ("X-RateLimit-API-Units-Reset", "86400")];
        assert_eq!(told(heads.into_iter(), now), Some(json!({ "left": 169, "of": 400, "until": "2030-03-02T00:00:00Z", "asked": "2030-03-01T00:00:00Z" })));
        // As aviationstack does, which does not say when they are renewed.
        assert_eq!(told([("x-quota-limit", "100"), ("x-quota-remaining", "95"), ("x-increment-usage", "1")].into_iter(), now), Some(json!({ "left": 95, "of": 100, "until": null, "asked": "2030-03-01T00:00:00Z" })));
        assert_eq!((told(heads.into_iter().take(2), now), told([("content-type", "json")].into_iter(), now)), (None, None));
    }
    #[test]
    fn a_key_is_read_back_as_it_was_written() {
        let k = Key::read("RapidAPI ab 12").unwrap();
        assert_eq!((k.shop().service, k.key.as_str()), ("aerodatabox", "ab 12"));
        assert!(Key::read("Nobody ab12").is_none() && Key::read("RapidAPI").is_none());
    }
    #[test]
    fn a_plane_in_the_air_is_read() {
        let p = aloft(&json!({ "ac": [{ "flight": "XXX12  ", "alt_baro": 10000, "gs": 100.0, "track": 90.5, "lat": 45.0, "lon": 9.0, "seen_pos": 1.5 }] })).unwrap();
        assert_eq!((p.callsign.as_str(), p.height.unwrap().round(), p.km_h.unwrap().round()), ("XXX12", 3048., 185.));
        // On the ground the height is a word.
        assert_eq!(aloft(&json!({ "ac": [{ "alt_baro": "ground", "lat": 45.0, "lon": 9.0 }] })).unwrap().height, None);
        assert_eq!(aloft(&json!({ "ac": [] })), None);
    }
}
