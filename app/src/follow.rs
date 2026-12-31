//! A trip that somebody else shares by link (`links.rs`), kept among the user's own as long as it is shared: what its copy says is written into the data like any other trip, again whenever it changes.
//! The two sides never fight: a copy holds only fields that `kinds.rs` calls `shared`. Who is on it, seats, bookings and notes are never in it, so they are the user's own. Of the shared ones only what changed over there since the last time is written.
//! A copy comes from a stranger's server: nothing gets in but the trip, what is in it, and the places and companies these name.
use crate::{data::Data, format, links};
use anyhow::{Context, Result, ensure};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tripview_core::{Moment, Record, kinds::{self, ME, Type, UNNAMED}};
use crate::edit::Step;

/// A field for each trip: `{"link", "from"}`, where it is shared and what the copy said last, by record and field. `{"over", "from"}` once the link was cut, so that the same trip can be taken up again.
pub const FOLLOWED: &str = "setting:followed";
/// What a page or a message has to say for TripView to open.
pub const SCHEME: &str = "tripview://share/";
/// No trip is that large.
const MOST: usize = 4 << 20;
/// How long the server must have said that there is nothing, in seconds, before the link is cut for good: once may be a mistake.
pub const SURE: i64 = 60;

type Said = BTreeMap<String, Map<String, Value>>;
/// A shared trip as it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy { pub trip: String, pub updated: Option<Timestamp>, all: Said }

/// Where the shared trip lies, out of what opened the app, or the address of its page, alone or within a message. The same rules as for the page (`web.rs`).
pub fn address(text: &str) -> Option<String> {
    let after = |mark: &str| text.find(mark).map(|i| text[i + mark.len()..].split_whitespace().next().unwrap_or_default());
    let rest = after(SCHEME).or_else(|| after(&format!("{}#", links::PAGE)))?;
    // To try things on one's own computer: never by a link alone.
    let own = rest.starts_with("http://127.0.0.1:") && std::env::var_os("TRIP_FOLLOW").is_some();
    if !own && rest.contains("//") { return None }
    let u = reqwest::Url::parse(&if own { rest.into() } else { format!("https://{rest}") }).ok()?;
    let parts: Vec<&str> = u.path_segments()?.collect(); let n = parts.len();
    (n >= 3 && parts[n - 3] == "f" && !parts[n - 1].is_empty() && u.query().is_none() && u.fragment().is_none() && u.username().is_empty() && u.password().is_none()).then(|| u.to_string())
}

/// What lies there. None: it is not shared any more. An error: nobody knows, such as without internet.
#[cfg(not(target_family = "wasm"))]
pub async fn fetch(url: String) -> Result<Option<Vec<u8>>> {
    // Cloudreve may send us on to where it keeps its files. Never from https to something open.
    let open = url.starts_with("http://");
    let safe = reqwest::redirect::Policy::custom(move |a| if a.previous().len() > 5 { a.error("too many redirects") } else if open || a.url().scheme() == "https" { a.follow() } else { a.stop() });
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(30)).user_agent("TripView").redirect(safe).build()?;
    let mut r = client.get(url).header("Cache-Control", "no-cache").send().await?;
    if [404, 410].contains(&r.status().as_u16()) { return Ok(None) }
    ensure!(r.status().is_success(), "{}", r.status());
    let mut out = vec![];
    while let Some(c) = r.chunk().await? { out.extend_from_slice(&c); ensure!(out.len() <= MOST, "too large"); }
    // Cloudreve says so in JSON, with a status that says all is well. From 50000 on it is its own trouble, and may pass.
    match serde_json::from_slice::<Value>(&out).ok().filter(|v| v["tripview"].is_null()).and_then(|v| v["code"].as_i64()) {
        Some(c) if c == 404 || (40000..50000).contains(&c) => Ok(None),
        Some(c) => anyhow::bail!("{c}"),
        None => Ok(Some(out)),
    }
}
/// A browser follows nothing: there this is only the page for guests.
#[cfg(target_family = "wasm")]
pub async fn fetch(_: String) -> Result<Option<Vec<u8>>> { anyhow::bail!("not in a browser") }

fn is_id(id: &str, kind: &str) -> bool { id.strip_prefix(kind).and_then(|r| r.strip_prefix(':')).is_some_and(|r| !r.is_empty() && r.len() <= 100 && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) }
/// Whether a value is what such a field holds.
fn fits(is: Type, v: &Value) -> bool {
    match is {
        Type::Moment => serde_json::from_value::<Moment>(v.clone()).is_ok(),
        Type::Date => v.as_str().is_some_and(|t| t.parse::<jiff::civil::Date>().is_ok()),
        Type::Point => v.as_array().is_some_and(|a| a.len() == 2 && a.iter().zip([180., 90.]).all(|(x, most)| x.as_f64().is_some_and(|x| x.abs() <= most))),
        Type::Yes => v.is_boolean(), Type::Number => v.is_number(), Type::Of(k) => v.as_str().is_some_and(|id| is_id(id, k)),
        Type::Set(_) | Type::Money => false,
        _ => v.as_str().is_some_and(|t| t.len() <= 10_000),
    }
}
/// What services said of a flight that is worth having too. The weather each device asks for itself.
fn is_told(id: &str) -> Option<String> { ["answer:delay-", "answer:legs-"].iter().find_map(|p| id.strip_prefix(p)).map(|f| format!("flight:{f}")) }

/// Takes from a file what belongs into it, and nothing else.
pub fn read(file: &[u8]) -> Result<Copy> {
    ensure!(file.len() <= MOST, "too large");
    let v: Value = serde_json::from_slice(file)?;
    let trip = v["trip"]["id"].as_str().filter(|t| is_id(t, "trip") && v["updated"].is_string()).context("not a shared trip")?.to_string();
    let mut all = Said::new();
    for e in format::read(file)?.entries {
        let Some(kind) = kinds::kind(e.record.split(':').next().unwrap_or_default()).filter(|k| is_id(&e.record, k.id)) else {
            if is_told(&e.record).is_some() && e.field == "answer" && e.value.is_object() { all.entry(e.record).or_default().insert(e.field, e.value); }
            continue
        };
        let told = kind.id == "answer" && is_told(&e.record).is_some() && e.field == "answer" && e.value.is_object();
        if told || kind.fields.iter().any(|f| f.key == e.field && f.shared && fits(f.is, &e.value)) { all.entry(e.record).or_default().insert(e.field, e.value); }
    }
    let item = |id: &str| kinds::kind(id.split(':').next().unwrap_or_default()).is_some_and(|k| k.item);
    all.retain(|id, f| if id.starts_with("trip:") { *id == trip } else { !item(id) || f.get("trip").and_then(Value::as_str) == Some(&trip) });
    ensure!(all.contains_key(&trip), "not a shared trip");
    let named: BTreeSet<String> = all.iter().filter(|(id, _)| item(id) || **id == trip).flat_map(|(_, f)| f.values()).filter_map(|v| v.as_str().map(Into::into)).collect();
    let there: BTreeSet<String> = all.keys().cloned().collect();
    all.retain(|id, _| *id == trip || item(id) || named.contains(id) || is_told(id).is_some_and(|f| there.contains(&f)));
    Ok(Copy { trip, updated: v["updated"].as_str().and_then(|t| t.parse().ok()), all })
}

impl Copy {
    pub fn text(&self, field: &str) -> Option<&str> { self.all.get(&self.trip)?.get(field)?.as_str() }
    /// Its first and last day: as the trip says, else by what is in it.
    pub fn days(&self) -> [Option<jiff::civil::Date>; 2] {
        let all = || self.all.values().flat_map(|f| ["departs", "arrives"].into_iter().filter_map(|k| serde_json::from_value::<Moment>(f.get(k)?.clone()).ok())).map(|m| m.local.date());
        [self.text("start").and_then(|t| t.parse().ok()).or_else(|| all().min()), self.text("end").and_then(|t| t.parse().ok()).or_else(|| all().max())]
    }
    /// How many things of each kind are in it.
    pub fn contents(&self) -> Vec<(&str, usize)> { kinds::KINDS.iter().filter(|k| k.item).map(|k| (k.id, self.all.keys().filter(|id| id.split(':').next() == Some(k.id)).count())).filter(|k| k.1 > 0).collect() }
    /// What is remembered of it, to see the next time what is new.
    fn kept(&self) -> Value { json!(self.all.iter().filter(|a| !a.0.starts_with("answer:")).collect::<BTreeMap<_, _>>()) }
}

/// What is said of a trip: its link and what the copy said last. None: it is not followed, or not any more.
fn of<'a>(r: Option<&'a Record>, trip: &str) -> Option<(&'a str, &'a Value)> { let v = r?.get(trip)?; Some((v["link"].as_str().filter(|_| v["over"] != true)?, &v["from"])) }
/// All that are followed, with their links.
pub fn all(r: Option<&Record>) -> Vec<(String, String)> { r.into_iter().flat_map(|r| r.fields().filter_map(move |t| Some((t.to_string(), of(Some(r), t)?.0.to_string())))).collect() }

/// What is to be written so that the data say what the copy says. `here`: a record as it is stored, deleted ones too. `begin`: the user has just asked for it, so what was deleted comes back.
pub fn steps(here: impl Fn(&str) -> Option<Record>, copy: &Copy, link: &str, begin: bool) -> Vec<Step> {
    let set = |r: &str, f: &str, v: Value| Step::Set(r.into(), f.into(), v);
    let followed = here(FOLLOWED);
    let old: Said = followed.as_ref().and_then(|r| r.get(&copy.trip)).and_then(|v| serde_json::from_value(v["from"].clone()).ok()).unwrap_or_default();
    let is_item = |id: &str| kinds::kind(id.split(':').next().unwrap_or_default()).is_some_and(|k| k.item);
    let alive = |id: &str| here(id).filter(|r| !r.is_deleted());
    // The user may have put it all into another trip of theirs: what is new goes there too.
    let home = if begin || alive(&copy.trip).is_some() { copy.trip.clone() } else { match old.keys().filter(|i| is_item(i)).find_map(|i| alive(i)?.text("trip").map(String::from)) { Some(t) => t, None => return vec![] } };
    let mut out = vec![];
    let people: Vec<String> = alive(&home).map(|t| t.members("people").map(Into::into).collect()).filter(|p: &Vec<String>| !p.is_empty()).unwrap_or(vec![UNNAMED.into()]);
    if here(UNNAMED).is_none() && people.iter().any(|p| p == UNNAMED) { out.push(set(UNNAMED, "name", "".into())) }
    for (id, new) in &copy.all {
        let (now, before) = (here(id), old.get(id));
        let (item, gone) = (is_item(id), now.as_ref().is_some_and(Record::is_deleted));
        let own = item || *id == copy.trip;
        if own {
            match &now {
                // Deleted here: it stays so, until the user asks for all of it again.
                Some(_) if gone => { if !begin { continue } out.push(Step::Restore(id.clone())) }
                // Something of the user's own that happens to be called the same, or is made to.
                Some(_) if before.is_none() => continue,
                // It lies in a year that is not on this device.
                None if before.is_some() && !begin => continue,
                None => out.push(Step::Create(id.clone())),
                Some(_) => {}
            }
        }
        let fresh = own && (now.is_none() || gone);
        for (k, v) in new {
            if id.starts_with("answer:") { if now.as_ref().and_then(|r| r.get(k)) != Some(v) { out.push(set(id, k, v.clone())) } continue }
            if item && k == "trip" { if fresh { out.push(set(id, k, home.as_str().into())) } continue }
            let (said, is) = (before.and_then(|b| b.get(k)), now.as_ref().and_then(|r| r.get(k)));
            // Only news from over there, and never over what the user has typed, or has had there before. (One that was taken back by undo is begun anew.)
            let anew = gone && before.is_none();
            if said == Some(v) && !fresh || is == Some(v) || is.is_some() && is != said && !anew { continue }
            out.push(set(id, k, v.clone()));
        }
        // Emptied over there. What was changed here stays.
        for (k, v) in before.into_iter().flatten().filter(|(k, _)| !new.contains_key(*k) && *k != "trip") { if now.as_ref().and_then(|r| r.get(k)) == Some(v) { out.push(set(id, k, Value::Null)) } }
        if fresh && item { out.extend(people.iter().filter(|p| !now.as_ref().is_some_and(|r| r.members("people").any(|m| m == *p))).map(|p| set(id, &format!("people/{p}"), true.into()))) }
        if fresh && !item && now.is_none() { out.push(set(id, "owner", UNNAMED.into())); out.push(set(id, &format!("people/{UNNAMED}"), true.into())) }
    }
    // Taken out over there: gone here too, unless the user is on it or has put something of their own with it.
    for id in old.keys().filter(|id| is_item(id) && !copy.all.contains_key(*id)) {
        let Some(r) = alive(id) else { continue };
        let open: BTreeSet<&str> = kinds::kind(r.kind()).into_iter().flat_map(|k| k.fields).filter(|f| f.shared).map(|f| f.key).collect();
        let mine = format!("people/{ME}");
        if !r.fields().any(|f| !open.contains(f) && (!f.starts_with("people/") || f.matches('/').count() > 1 || f == mine && r.get(f) == Some(&Value::Bool(true)))) { out.push(Step::Delete(id.clone())) }
    }
    let told = json!({ "link": link, "from": copy.kept() });
    if followed.as_ref().and_then(|r| r.get(&copy.trip)) != Some(&told) { out.push(set(FOLLOWED, &copy.trip, told)) }
    out
}
/// The link is cut, by the user or because it is not shared any more. All that is here stays, as a trip like any other.
pub fn cut(followed: Option<&Record>, trip: &str) -> Vec<Step> {
    let Some((_, from)) = of(followed, trip) else { return vec![] };
    vec![Step::Set(FOLLOWED.into(), trip.into(), json!({ "over": true, "from": from }))]
}

/// What only somebody who follows a flight knows, or its plane.
const LIVE: [&str; 9] = ["from_gate", "departs_expected", "departed", "took_off", "to_gate", "belt", "arrives_expected", "landed", "arrived"];
impl Data {
    /// The followed trip that a trip or a thing comes from.
    pub fn followed(&self, id: &str) -> Option<String> { let r = self.get(FOLLOWED); r?.fields().find(|t| of(r, t).is_some_and(|(_, from)| *t == id && self.get(t).is_some() || id != *t && !id.starts_with("place:") && !id.starts_with("company:") && from.get(id).is_some())).map(Into::into) }
    /// Whoever shares a flight follows it already: then no question of the user's own is spent on it.
    pub fn is_told_by_others(&self, flight: &str) -> bool { let r = self.get(FOLLOWED); r.is_some_and(|r| r.fields().any(|t| of(Some(r), t).is_some_and(|(_, from)| LIVE.iter().any(|k| !from[flight][*k].is_null())))) }
    /// Whether anything of it is still here to be kept fresh, and whether it is a trip of about now.
    pub fn follows(&self, trip: &str, today: jiff::civil::Date) -> Option<bool> {
        let (_, from) = of(self.get(FOLLOWED), trip)?;
        if !from.as_object()?.keys().any(|id| !id.starts_with("place:") && !id.starts_with("company:") && self.get(id).is_some()) { return None }
        let day = |f: &str| from[trip][f].as_str().and_then(|t| t.parse::<jiff::civil::Date>().ok());
        let (a, z) = (day("start"), day("end").or(day("start")));
        Some(a.is_none_or(|a| crate::data::between_days(today, a) <= 1) && z.is_none_or(|z| crate::data::between_days(z, today) <= 1))
    }
}

#[cfg(test)]
#[path = "follow_tests.rs"]
mod tests;
