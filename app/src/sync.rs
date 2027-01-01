//! One round of sync, in steps, because the store stays with the interface while the network is asked elsewhere:
//! `pull` what the others wrote, `take_in` that, `pack` what this device knows, `push` it, and note what was `sent`.
//! It knows nothing of kinds and fields, so new ones need no change here. Which file holds what, and how it is written, is in `format.rs`; what a device holds of it, in `parcels.rs`.
//!
//! On a server that can refuse a write if another device was first (Cloudreve), all devices share each file: `trips/2024-<trip>.json`. A write says which version it was made from.
//! On any other, each device writes its own, `trips/2024-<trip>.<device>.json`, and they are laid together here.
//! What is at hand is read by everybody. The files of a year that is over are read by who holds it: a device holds what was opened on it, or everything if the user wants so.
//! Documents (`files/`) are sent by who has them, and fetched ahead only if they belong to what is at hand (`at_hand`). The others are fetched when they are looked at (`fetch`).
use crate::{changes::{self, GUIDE, Left, WORDS}, dav::{Listed, Problem, Server}, format::{self, COMMON, LIST, LOOKED, SETTINGS, TRIPS, read_path}};
use crate::system::Goes;
use anyhow::{Result, ensure};
use jiff::civil::Date;
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}};
use tripview_core::{Files, Store, parcels::{self, NOW}};

pub(crate) const FILES: &str = "files";
const TAKEN: &str = "taken";
/// So many files are asked for at once. A Cloudreve is written to one after the other: with SQLite below it, it refuses two at the same moment.
const AT_ONCE: usize = 6;

/// What this device remembers of the server. All of it may be forgotten: then more is asked than needed, and nothing is lost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// The tag each file had when it was last taken in, by its path.
    tags: BTreeMap<String, String>,
    /// What the files hold there that this device writes, by their paths: its own, or on a shared server all it holds.
    mine: BTreeMap<String, String>,
    /// Files all devices share that could not be read, with their tags: whoever knows what is in them writes them anew. One that was just made is empty for a moment.
    broken: BTreeMap<String, String>,
    /// Files of a newer version of the app, which are not touched.
    closed: BTreeSet<String>,
    /// The parcels that lie there, held here or not.
    pub there: BTreeSet<String>,
    /// Those of them that were taken in whole.
    pub whole: BTreeSet<String>,
    /// The documents that are there, as far as this device knows.
    files: BTreeSet<String>,
    /// The list of trips that lies there.
    list: String,
    /// The description of the files (`FORMAT.md`), as this device put it there last. What another version of the app wrote over it stays, or two would never come to rest.
    guide: String,
}
impl Seen {
    pub fn load(store: &Store, url: &str) -> Result<Self> {
        let v: Value = store.here(SEEN)?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if v["at"] != url { return Ok(Self::default()) } // another server knows other things
        let map = |k: &str| v[k].as_object().into_iter().flatten().filter_map(|(k, t)| Some((k.clone(), t.as_str()?.to_string()))).collect();
        let set = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        Ok(Self { tags: map("tags"), mine: map("mine"), broken: map("broken"), closed: set("closed"), there: set("there"), whole: set("whole"), files: set("files"), list: v["list"].as_str().unwrap_or_default().into(), guide: v["guide"].as_str().unwrap_or_default().into() })
    }
    fn save(&self, store: &Store, url: &str) -> Result<()> { store.set_here(SEEN, &json!({ "at": url, "tags": self.tags, "mine": self.mine, "broken": self.broken, "closed": self.closed, "there": self.there, "whole": self.whole, "files": self.files, "list": self.list, "guide": self.guide }).to_string()) }
}
const SEEN: &str = "seen";

/// Something that went wrong with one file, and did not stop the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble { pub file: String, pub why: String }

fn print(bytes: &[u8]) -> String { let mut h = DefaultHasher::new(); bytes.hash(&mut h); format!("{:016x}", h.finish()) }
/// The day by which trips grow old: the same for all devices, wherever each is. Else two would move the files of a trip to and fro.
pub fn today() -> Date { jiff::tz::TimeZone::UTC.to_datetime(jiff::Timestamp::now()).date() }
fn parcel_of(path: &str) -> Option<String> { Some(read_path(path)?.parcel) }

/// The parcels that are here whole. Without a server, all that is here.
pub fn here(store: &Store) -> Result<BTreeSet<String>> {
    let v: Option<Value> = store.here(SEEN)?.and_then(|t| serde_json::from_str(&t).ok());
    let whole: Option<BTreeSet<String>> = v.and_then(|v| Some(v["whole"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect()));
    let held = store.held()?;
    Ok(match whole { Some(w) => held.into_iter().filter(|p| w.contains(p)).collect(), None => held })
}
/// What this device wants of the server.
#[derive(Clone, Debug)]
pub struct Want { seen: Seen, held: BTreeSet<String>, all: bool, /// The flights that were only looked at are listed as well: they are many, so not every time.
    looked: bool }
/// To begin a round with.
pub fn want(store: &mut Store, url: &str, looked: bool, today: Date) -> Result<Want> {
    if store.here("held")?.is_none() { store.settle(today, &BTreeSet::new())?; }
    Ok(Want { seen: Seen::load(store, url)?, held: store.held()?, all: store.keeps_all()?, looked: looked || store.keeps_all()? })
}
impl Want { fn holds(&self, parcel: &str) -> bool { parcel == NOW || self.all || self.held.contains(parcel) } }

struct Theirs { path: String, tag: Option<String>, sheet: Result<format::Sheet> }
pub struct Pulled { theirs: Vec<Theirs>, listed: BTreeSet<String>, looked: bool, shared: bool, /** The list of trips, if it changed, and whether it is there. */ list: (Option<(String, Option<String>)>, bool), /** The description of the files is there. */ guide: bool, /** What others want changed. */ pub changes: Vec<Left> }
impl Pulled {
    /// How many meet there, this one too, though its files may be yet to come. None: they share their files, which do not tell.
    pub fn devices(&self, own: &str) -> Option<usize> { (!self.shared).then(|| self.listed.iter().filter_map(|p| read_path(p)?.device).chain([own.to_string()]).collect::<BTreeSet<_>>().len()) }
    /// Nothing changed on the server, and what we wrote is there.
    pub fn quiet(&self, seen: &Seen) -> bool { self.theirs.is_empty() && !seen.mine.is_empty() && self.list.1 && self.list.0.is_none() && self.guide && seen.guide == print(WORDS.as_bytes()) && seen.mine.keys().all(|p| self.unseen(p) || self.listed.contains(p)) }
    fn unseen(&self, path: &str) -> bool { !self.looked && path.starts_with(LOOKED) }
}

#[derive(Debug, Default)]
pub struct Taken { /// The records that changed.
    pub changed: BTreeSet<String>, pub troubles: Vec<Trouble>, /// Trips deleted on one device while something in them was edited on another.
    pub back: BTreeSet<String>, /// Something here moved into a parcel that was not read yet: another round, at once.
    pub more: bool, /// A parcel is here that was not before.
    pub opened: bool }

/// Whose file it is said in its name and in itself.
pub(crate) fn open(path: &str, bytes: &[u8]) -> Result<format::Sheet> {
    let s = format::read(bytes)?;
    ensure!(read_path(path).is_some_and(|p| p.device == s.device), "it says it is from {}", s.device.as_deref().unwrap_or("all"));
    Ok(s)
}
/// Several things at once, in no order. The first problem ends it.
async fn all<T: Goes + 'static, F: Future<Output = Result<T, Problem>> + Goes + 'static>(at_once: usize, todo: Vec<F>) -> Result<Vec<T>, Problem> {
    let (mut out, mut on, mut todo) = (vec![], crate::system::JoinSet::new(), todo.into_iter());
    for f in todo.by_ref().take(at_once) { on.spawn(f); }
    while let Some(done) = on.join_next().await {
        out.push(done.map_err(|e| Problem("Could not reach the server.", e.to_string()))??);
        if let Some(f) = todo.next() { on.spawn(f); }
    }
    Ok(out)
}

/// Every file that changed since it was last taken in, of the parcels this device holds.
/// Our own are among them: after a backup was put back, or when the folder was copied to a second computer, they know more than we do.
pub async fn pull(server: &Server, want: Want) -> Result<Pulled, Problem> {
    let mut out = Pulled { theirs: vec![], listed: BTreeSet::new(), looked: want.looked, shared: server.is_shared(), list: (None, false), guide: false, changes: vec![] };
    let mut todo = vec![];
    for folder in [TRIPS, COMMON, SETTINGS, LOOKED] {
        if folder == LOOKED && !want.looked { continue }
        for f in server.list(folder).await?.unwrap_or_default() {
            let path = format!("{folder}/{}", f.name);
            let known = f.tag.is_some() && f.tag.as_ref() == want.seen.tags.get(&path);
            if path == LIST { out.list.1 = true; if !known { out.list.0 = server.read(LIST).await?.map(|b| (print(&b), f.tag)); } continue }
            if path == GUIDE { out.guide = true }
            // Such as one of another device, on a server that all of them share.
            let Some(spot) = read_path(&path).filter(|s| s.device.is_none() == out.shared) else { continue };
            out.listed.insert(path.clone());
            if !want.holds(&spot.parcel) || known { continue }
            let s = server.clone(); todo.push(async move { Ok((s.read(&path).await?, path, f.tag)) });
        }
    }
    for (bytes, path, tag) in all(AT_ONCE, todo).await? {
        // Gone since it was listed: as if it had not been there.
        // So is one all devices share that is still empty (see `write_over` in `cloud.rs`).
        let Some(bytes) = bytes.filter(|b| !out.shared || !b.is_empty()) else { out.listed.remove(&path); continue };
        out.theirs.push(Theirs { sheet: open(&path, &bytes), path, tag });
    }
    out.theirs.sort_by(|a, b| a.path.cmp(&b.path));
    let mut left = server.list(changes::FOLDER).await?.unwrap_or_default(); left.retain(|f| !f.name.ends_with(changes::WHY)); left.sort_by(|a, b| a.name.cmp(&b.name));
    for f in left.into_iter().take(changes::FILES) {
        // One that is being written is empty for a moment. One that is too long is not even fetched.
        let path = format!("{}/{}", changes::FOLDER, f.name);
        let bytes = if f.size.is_some_and(|s| s > changes::MOST) { b"too long".to_vec() } else { server.read(&path).await?.unwrap_or_default() };
        if !bytes.is_empty() { out.changes.push(Left { path, bytes }) }
    }
    Ok(out)
}

/// What was done of `changes/` is taken away, and of what could not be done it is said why.
pub async fn clear(server: &Server, done: &[(String, Option<String>)], now: jiff::Timestamp) -> Result<(), Problem> {
    for (path, why) in done {
        if let Some(w) = why { server.write(&format!("{}{}", path.trim_end_matches(".json"), changes::WHY), json!({ "at": now.to_string(), "file": path, "why": w }).to_string().into_bytes()).await?; }
        server.remove(path).await?;
    }
    Ok(())
}

/// A file that cannot be understood costs what is new in it, and is tried again next time.
pub fn take_in(store: &mut Store, url: &str, pulled: Pulled, today: Date) -> Result<Taken> {
    let before = Seen::load(store, url)?;
    if store.here("held")?.is_none() { store.settle(today, &BTreeSet::new())?; }
    let (own, held, all) = (store.device().to_string(), store.held()?, store.keeps_all()?);
    let (mut seen, mut changed, mut troubles, mut bad) = (before.clone(), BTreeSet::new(), vec![], BTreeSet::new());
    seen.tags.retain(|p, _| pulled.unseen(p) || p == LIST || pulled.listed.contains(p));
    seen.mine.retain(|p, _| pulled.unseen(p) || pulled.listed.contains(p));
    seen.closed.retain(|p| pulled.unseen(p) || pulled.listed.contains(p));
    seen.broken.retain(|p, _| pulled.unseen(p) && pulled.listed.contains(p));
    if !pulled.list.1 { seen.list.clear(); seen.tags.remove(LIST); }
    if let Some((print, tag)) = pulled.list.0 { seen.list = print; match tag { Some(t) => { seen.tags.insert(LIST.into(), t); } None => { seen.tags.remove(LIST); } } }
    if !pulled.guide { seen.guide.clear() }
    seen.there.retain(|p| !pulled.looked && parcels::is_looked(p));
    seen.there.extend(pulled.listed.iter().filter_map(|p| parcel_of(p)));
    let known: BTreeSet<String> = if pulled.theirs.is_empty() { BTreeSet::new() } else { store.records()?.into_iter().map(|r| r.id).collect() };
    for t in pulled.theirs {
        let Some(spot) = read_path(&t.path) else { continue };
        let ours = pulled.shared || spot.device.as_deref() == Some(&own);
        seen.closed.remove(&t.path);
        let newer = t.sheet.as_ref().is_err_and(|e| e.is::<format::Newer>());
        match t.sheet.and_then(|s| { if ours { seen.mine.insert(t.path.clone(), format::print(&s)); } 
            // Whoever may write trips, such as an assistant, gets no setting in by them.
            if t.path.starts_with(SETTINGS) { store.merge(&s.entries) } else { store.merge(&s.entries.into_iter().filter(|e| !format::is_setting(&e.record)).collect::<Vec<_>>()) }
        }) {
            Ok(c) => { changed.extend(c); match t.tag { Some(tag) => { seen.tags.insert(t.path, tag); } None => { seen.tags.remove(&t.path); } } }
            // One of ours that is damaged is written anew, over the very version that was read. What another device had put there, that device still has.
            Err(_) if ours && !newer => { seen.tags.remove(&t.path); if pulled.shared { seen.mine.remove(&t.path); bad.insert(spot.parcel); if let Some(tag) = t.tag { seen.broken.insert(t.path, tag); } } else { seen.mine.insert(t.path, String::new()); } }
            Err(e) => { if newer { seen.closed.insert(t.path.clone()); } seen.tags.remove(&t.path); bad.insert(spot.parcel); troubles.push(Trouble { file: t.path, why: format!("{e:#}") }) }
        }
    }
    // All of it was there to be read: what is held now, was held when it was asked for.
    seen.whole.retain(|p| held.contains(p));
    let read: Vec<String> = seen.there.iter().filter(|p| (all || held.contains(*p)) && (pulled.looked || !parcels::is_looked(p)) && !bad.contains(*p)).cloned().collect();
    for p in &read { store.hold(p)? }
    seen.whole.extend(read);
    let back = store.bring_back()?;
    changed.extend(back.iter().cloned());
    let strangers: BTreeSet<String> = changed.difference(&known).cloned().collect();
    let homes = store.settle(today, &strangers)?;
    changed.retain(|r| homes.contains_key(r));
    let more = store.held()?.iter().any(|p| seen.there.contains(p) && !seen.whole.contains(p) && !bad.contains(p));
    let opened = seen.whole.difference(&before.whole).next().is_some();
    if seen != before { seen.save(store, url)? }
    Ok(Taken { changed, troubles, back, more, opened })
}

/// A file to write: its text, what it holds, the version it is made from, and whether more is in it than before.
struct Sheaf { path: String, text: String, print: String, from: Option<String>, more: bool }
pub struct Pack { files: Vec<Sheaf>, gone: Vec<String>, list: Option<String>, guide: bool, documents: BTreeSet<String>, ahead: BTreeSet<String>, there: BTreeSet<String>, look: bool }

/// What this device knows of the parcels it holds, and which documents belong to it. `look`: the documents there are counted again, else only if one may be missing.
pub fn pack(store: &mut Store, url: &str, shared: bool, look: bool, today: Date) -> Result<Pack> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let (seen, texts, records) = (Seen::load(store, url)?, written(store, &homes, shared, today)?, store.records()?);
    let held = store.held()?;
    // A trip that is over leaves the file it had while it was at hand, and one that moved to another year the old one.
    let gone = seen.mine.keys().filter(|p| !texts.contains_key(*p) && !seen.closed.contains(*p) && parcel_of(p).is_some_and(|p| p == NOW || held.contains(&p))).cloned().collect();
    let files = texts.into_iter().filter(|(p, t)| !seen.closed.contains(p) && !seen.mine.get(p).is_some_and(|m| format::does(m, &t.1))).map(|(path, (text, print))| {
        let count = |p: &str| p.split(' ').nth(3).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
        Sheaf { more: count(&print) > seen.mine.get(&path).map_or(0, |m| count(m)), from: seen.tags.get(&path).or(seen.broken.get(&path)).cloned(), path, text, print }
    }).collect();
    let list = Some(format::list(&records, &format::names(&records), shared, false, today)?).filter(|l| print(l.as_bytes()) != seen.list);
    let documents: BTreeSet<String> = records.iter().filter(|r| r.kind() == "file" && !r.is_deleted()).map(|r| r.id.clone()).collect();
    let ahead = if store.keeps_all()? { documents.clone() } else { parcels::at_hand(&records, &homes).intersection(&documents).cloned().collect() };
    Ok(Pack { files, gone, list, guide: seen.guide != print(WORDS.as_bytes()), documents, ahead, there: seen.files, look })
}
/// Every file this device should have there, by its path: its text, and what it holds.
fn written(store: &Store, homes: &parcels::Homes, shared: bool, today: Date) -> Result<BTreeMap<String, (String, String)>> {
    let (entries, records, held) = (store.entries()?, store.records()?, store.held()?);
    let (names, device) = (format::names(&records), (!shared).then(|| store.device()));
    format::split(&entries, &records, homes, |p| p == NOW || held.contains(p), today).into_iter().map(|(base, all)| {
        let text = format::write(&base, device, &all, &names)?;
        let print = format::print(&format::read(text.as_bytes())?);
        Ok((format::path(&base, device), (text, print)))
    }).collect()
}

#[derive(Debug, Default)]
pub struct Sent { mine: Vec<(String, String, Option<String>)>, gone: Vec<String>, list: Option<(String, Option<String>)>, guide: bool, /// Another device was first with a file: another round, at once.
    pub again: bool, there: Option<BTreeSet<String>>, pub files_up: usize, pub files_down: usize, /// Documents that no one has sent yet.
    pub awaited: usize, pub troubles: Vec<Trouble> }

/// The records first, for they matter most. Then the documents that are not there yet, and those that belong here: one that fails does not hold up the others.
pub async fn push(server: &Server, pack: Pack, here: &Files) -> Result<Sent, Problem> {
    let mut out = Sent::default();
    let folders: BTreeSet<&str> = pack.files.iter().filter_map(|f| Some(f.path.split_once('/')?.0)).chain((pack.list.is_some() || pack.guide).then_some(COMMON)).collect();
    for folder in folders { server.make_folder(folder).await? }
    // What grew goes first: a flight that was moved is in both files for a moment, and never in none.
    let (more, less): (Vec<_>, Vec<_>) = pack.files.into_iter().partition(|f| f.more);
    for files in [more, less] {
        let todo = files.into_iter().map(|f| { let s = server.clone(); async move { Ok((s.write_over(&f.path, f.text.into_bytes(), f.from.as_deref()).await?, f.path, f.print)) } }).collect();
        for (done, path, print) in all(if server.is_shared() { 1 } else { AT_ONCE }, todo).await? { match done { Some(tag) => out.mine.push((path, print, tag)), None => out.again = true } }
        if out.again { return Ok(out) }
    }
    for path in pack.gone { server.remove(&path).await?; out.gone.push(path) }
    if let Some(l) = pack.list { let print = print(l.as_bytes()); out.list = Some((print, server.write(LIST, l.into_bytes()).await?)) }
    if pack.guide { server.write(GUIDE, WORDS.as_bytes().to_vec()).await?; out.guide = true }
    if pack.documents.is_empty() || !pack.look && pack.documents.iter().all(|f| if here.size(f).is_some() { pack.there.contains(f) } else { !pack.ahead.contains(f) }) { return Ok(out) }
    let listed = match server.list(FILES).await {
        Ok(Some(l)) => l,
        Ok(None) => match server.make_folder(FILES).await { Ok(()) => vec![], Err(p) => { out.troubles.push(Trouble { file: FILES.into(), why: why(p) }); return Ok(out) } },
        Err(p) => { out.troubles.push(Trouble { file: FILES.into(), why: why(p) }); return Ok(out) }
    };
    let there = sizes(listed);
    let mut whole: BTreeSet<String> = there.keys().cloned().collect();
    for id in &pack.documents {
        let path = document(id);
        let done = match (here.size(id), there.get(id)) {
            // Another size: it was cut short on its way.
            (Some(size), at) if at.is_none_or(|a| a.is_some_and(|a| a != size)) => up(server, here, id, &path).await.map(|_| { whole.insert(id.clone()); out.files_up += 1 }).inspect_err(|_| { whole.remove(id); }),
            (None, Some(_)) if pack.ahead.contains(id) => down(server, here, id, &path).await.map(|_| out.files_down += 1),
            (None, None) if pack.ahead.contains(id) => { out.awaited += 1; Ok(()) }
            _ => Ok(()),
        };
        if let Err(why) = done { out.troubles.push(Trouble { file: id.clone(), why }) }
    }
    whole.retain(|f| pack.documents.contains(f));
    out.there = Some(whole);
    Ok(out)
}
fn sizes(listed: Vec<Listed>) -> BTreeMap<String, Option<u64>> { listed.into_iter().map(|f| (format!("file:{}", f.name), f.size)).collect() }
fn document(id: &str) -> String { format!("{FILES}/{}", id.trim_start_matches("file:")) }
fn why(p: Problem) -> String { format!("{} {}", p.0, p.1).trim().into() }
async fn up(server: &Server, here: &Files, id: &str, path: &str) -> Result<(), String> {
    let bytes = here.get(id).map_err(|e| e.to_string())?.unwrap_or_default();
    if Files::id_of(&bytes) != id { return Err("damaged on this device".into()) }
    server.write(path, bytes).await.map(|_| ()).map_err(why)
}
async fn down(server: &Server, here: &Files, id: &str, path: &str) -> Result<(), String> {
    let bytes = server.read(path).await.map_err(why)?.ok_or("gone")?;
    if Files::id_of(&bytes) != id { return Err("damaged on the server".into()) }
    here.put(&bytes).map(|_| ()).map_err(|e| e.to_string())
}
/// Documents that are looked at now. How many came, and what did not.
pub async fn fetch(server: &Server, here: &Files, ids: &[String]) -> (usize, Vec<Trouble>) {
    let (mut came, mut troubles) = (0, vec![]);
    for id in ids.iter().filter(|i| here.size(i).is_none()) { match down(server, here, id, &document(id)).await { Ok(()) => came += 1, Err(why) => troubles.push(Trouble { file: id.clone(), why }) } }
    (came, troubles)
}

/// What could be taken off this device: the parcels, with the text of their files, and the documents, with their sizes.
pub struct Leaving { parcels: Vec<(String, BTreeMap<String, String>)>, documents: Vec<(String, u64)> }
pub fn leaving(store: &mut Store, here: &Files, shared: bool, today: Date) -> Result<Leaving> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let (texts, records) = (written(store, &homes, shared, today)?, store.records()?);
    let at_hand = parcels::at_hand(&records, &homes);
    Ok(Leaving {
        parcels: store.held()?.into_iter().map(|p| { let own = texts.iter().filter(|t| parcel_of(t.0).as_ref() == Some(&p)).map(|(path, t)| (path.clone(), t.1.clone())).collect(); (p, own) }).collect(),
        documents: records.iter().filter(|r| r.kind() == "file" && !at_hand.contains(&r.id)).filter_map(|r| Some((r.id.clone(), here.size(&r.id)?))).collect(),
    })
}
fn holds_the_same(a: &str, b: &str) -> bool { a.split(' ').next() == b.split(' ').next() }
/// Those that truly lie on the server, field for field and in full.
pub async fn verify(server: &Server, l: Leaving) -> Result<Leaving, Problem> {
    let mut out = Leaving { parcels: vec![], documents: vec![] };
    for (p, files) in l.parcels {
        let todo = files.iter().map(|(path, print)| { let (s, path, print) = (server.clone(), path.clone(), print.clone()); async move { Ok(s.read(&path).await?.is_some_and(|b| open(&path, &b).is_ok_and(|s| holds_the_same(&format::print(&s), &print)))) } }).collect();
        if all(AT_ONCE, todo).await?.into_iter().all(|good| good) { out.parcels.push((p, files)) }
    }
    let there = sizes(server.list(FILES).await?.unwrap_or_default());
    out.documents = l.documents.into_iter().filter(|(id, size)| there.get(id) == Some(&Some(*size))).collect();
    Ok(out)
}
/// Takes them off this device, but not what changed meanwhile. How many bytes of documents that frees.
pub fn free(store: &mut Store, here: &Files, url: &str, shared: bool, l: Leaving, today: Date) -> Result<u64> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let texts = written(store, &homes, shared, today)?;
    let same = |p: &str, own: &BTreeMap<String, String>| texts.iter().filter(|t| parcel_of(t.0).as_deref() == Some(p)).all(|(path, t)| own.get(path).is_some_and(|o| holds_the_same(o, &t.1)));
    let gone: BTreeSet<String> = l.parcels.into_iter().filter(|(p, own)| same(p, own)).map(|p| p.0).collect();
    let mut bytes = 0;
    for (id, size) in l.documents { here.remove(&id)?; bytes += size }
    store.forget(&gone)?;
    let mut seen = Seen::load(store, url)?;
    let stays = |path: &String| parcel_of(path).is_none_or(|p| !gone.contains(&p));
    seen.tags.retain(|p, _| stays(p)); seen.mine.retain(|p, _| stays(p)); seen.whole.retain(|p| !gone.contains(p));
    seen.save(store, url)?;
    Ok(bytes)
}

/// What lies on the server and serves nobody: its path, its size, and why. `documents`: all that the trips know of, on a device that holds everything.
pub async fn litter(server: &Server, documents: &BTreeSet<String>, now: jiff::Timestamp) -> Result<Vec<(String, u64, &'static str)>, Problem> {
    let mut out = vec![];
    for f in server.list(FILES).await?.unwrap_or_default() { if !documents.contains(&format!("file:{}", f.name)) { out.push((format!("{FILES}/{}", f.name), f.size.unwrap_or(0), "a document nothing refers to")) } }
    for f in server.list(TAKEN).await?.unwrap_or_default() {
        let path = format!("{TAKEN}/{}", f.name);
        let at = server.read(&path).await?.and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["at"].as_str()?.parse::<jiff::Timestamp>().ok());
        if at.is_none_or(|t| now.duration_since(t).as_secs().abs() > PATIENCE) { out.push((path, f.size.unwrap_or(0), "a question that was answered long ago")) }
    }
    for folder in [TRIPS, COMMON, SETTINGS, LOOKED] { for f in server.list(folder).await?.unwrap_or_default() { let p = format!("{folder}/{}", f.name); if p != LIST && p != GUIDE && read_path(&p).is_none_or(|s| s.device.is_none() != server.is_shared()) { out.push((p, f.size.unwrap_or(0), "not of this app")) } } }
    for f in server.list(".").await?.unwrap_or_default() { out.push((f.name.clone(), f.size.unwrap_or(0), if f.name.starts_with("tripview-test") { "left by a check of the server" } else { "KEPT: not of this app" })) }
    Ok(out)
}

/// After so long, whoever took a question and did not answer it is taken to be gone.
pub const PATIENCE: i64 = 600;

/// Takes a question, so that no other device asks it too: the first to write its file has it. Returns that file, to be removed later, or None if another has it.
/// `question` is the same on every device that knows the same, so sync first. A server that does not mind the condition is asked before, which leaves only an instant for two to meet.
pub async fn take(server: &Server, question: &str, device: &str, now: jiff::Timestamp) -> Result<Option<String>, Problem> {
    server.make_folder(TAKEN).await?;
    let name = &Files::id_of(question.as_bytes())[5..];
    for turn in 0..50 {
        let path = format!("{TAKEN}/{name}-{turn}");
        let Some(b) = server.read(&path).await? else {
            return Ok(server.claim(&path, json!({ "device": device, "at": now.to_string() }).to_string().into_bytes()).await?.then_some(path))
        };
        let by: Value = serde_json::from_slice(&b).unwrap_or_default();
        if by["device"] == device { return Ok(Some(path)) }
        if by["at"].as_str().and_then(|t| t.parse::<jiff::Timestamp>().ok()).is_some_and(|t| now.duration_since(t).as_secs().abs() < PATIENCE) { return Ok(None) }
    }
    Ok(None)
}

/// Takes away the questions of long ago, whoever took them: an app that is closed soon after asking leaves its own behind.
/// One that was asked again since stays as long as the newer one, or a third device would find its place free.
pub async fn tidy(server: &Server, now: jiff::Timestamp) -> Result<usize, Problem> {
    let mut all: BTreeMap<String, (Vec<String>, bool)> = BTreeMap::new();
    for f in server.list(TAKEN).await?.unwrap_or_default() {
        let path = format!("{TAKEN}/{}", f.name);
        let Some(b) = server.read(&path).await? else { continue };
        let at = serde_json::from_slice::<Value>(&b).ok().and_then(|v| v["at"].as_str()?.parse::<jiff::Timestamp>().ok());
        let one = all.entry(f.name.rsplit_once('-').map_or(f.name.as_str(), |x| x.0).to_string()).or_default();
        one.0.push(path); one.1 |= at.is_some_and(|t| now.duration_since(t).as_secs().abs() <= PATIENCE);
    }
    let mut old: Vec<String> = all.into_values().filter(|x| !x.1).flat_map(|x| x.0).collect();
    // Why something could not be done is there for a day.
    for f in server.list(changes::FOLDER).await?.unwrap_or_default().into_iter().filter(|f| f.name.ends_with(changes::WHY)) {
        let path = format!("{}/{}", changes::FOLDER, f.name);
        let at = server.read(&path).await?.and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["at"].as_str()?.parse::<jiff::Timestamp>().ok());
        if at.is_none_or(|t| now.duration_since(t).as_secs() > 86400) { old.push(path) }
    }
    for p in &old { server.remove(p).await? }
    Ok(old.len())
}

/// Only what has truly arrived is noted.
pub fn sent(store: &Store, url: &str, s: &Sent) -> Result<()> {
    if s.mine.is_empty() && s.gone.is_empty() && s.list.is_none() && !s.guide && s.there.is_none() { return Ok(()) }
    let mut seen = Seen::load(store, url)?;
    for (path, print, tag) in &s.mine {
        seen.mine.insert(path.clone(), print.clone()); seen.broken.remove(path);
        seen.there.extend(parcel_of(path));
        // Without a tag we read our own file once more next time.
        match tag { Some(t) => { seen.tags.insert(path.clone(), t.clone()); } None => { seen.tags.remove(path); } }
    }
    for path in &s.gone { seen.mine.remove(path); seen.tags.remove(path); }
    if let Some((print, tag)) = &s.list { seen.list = print.clone(); match tag { Some(t) => { seen.tags.insert(LIST.into(), t.clone()); } None => { seen.tags.remove(LIST); } } }
    if s.guide { seen.guide = print(WORDS.as_bytes()) }
    if let Some(t) = &s.there { seen.files = t.clone() }
    seen.save(store, url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dav::{address, pretend::Pretend};
    use std::path::PathBuf;
    use tripview_core::Entry;

    struct Device { store: Store, files: Files, folder: PathBuf }
    impl Drop for Device { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.folder); } }
    fn folder() -> PathBuf { std::env::temp_dir().join(tripview_core::new_id("tripview-sync").unwrap().replace(':', "-")) }
    fn device() -> Device { let folder = folder(); let files = Files::open(folder.join("files")).unwrap(); Device { store: Store::open(&folder.join("tripview.db")).unwrap(), files, folder } }
    const TODAY: Date = jiff::civil::date(2030, 1, 1);
    type Round = Result<(BTreeSet<String>, Vec<Trouble>, Sent), Problem>;
    fn wait<T>(f: impl Future<Output = T>) -> T { tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(f) }
    impl Device {
        fn say(&mut self, r: &str, f: &str, v: impl Into<Value>) { self.store.edit(|e| e.set(r, f, v)).unwrap() }
        fn add_file(&mut self, bytes: &[u8]) -> String { let id = self.files.put(bytes).unwrap(); self.say(&id, "name", "A paper"); id }
        fn all(&self) -> Vec<Entry> { self.store.entries().unwrap() }
        /// As the interface will do it.
        fn round(&mut self, p: &Pretend) -> Round {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
            let server = server(p); let url = server.url().to_string();
            let pulled = rt.block_on(pull(&server, want(&mut self.store, &url, true, TODAY).unwrap()))?;
            let Taken { changed, troubles, .. } = take_in(&mut self.store, &url, pulled, TODAY).unwrap();
            let s = rt.block_on(push(&server, pack(&mut self.store, &url, server.is_shared(), true, TODAY).unwrap(), &self.files))?;
            sent(&self.store, &url, &s).unwrap();
            if s.again { return self.round(p) }
            Ok((changed, troubles, s))
        }
        fn well(&mut self, p: &Pretend) -> BTreeSet<String> { let (c, t, s) = self.round(p).unwrap(); assert!(t.is_empty() && s.troubles.is_empty(), "{t:?} {:?}", s.troubles); c }
    }
    /// A server, one for the devices of each kind: where each writes its own files, and where all share them.
    fn both() -> [Pretend; 2] { [false, true].map(|shared| { let mut p = Pretend::new(true, true); p.shared = shared; p }) }
    fn file(p: &Pretend, d: &Device, base: &str) -> String { format!("/dav/{}", format::path(base, (!p.shared).then(|| d.store.device()))) }

    #[test]
    fn two_devices_meet_on_an_empty_server_and_then_keep_quiet() {
        for p in both() { let (mut a, mut b) = (device(), device());
        a.say("trip:1", "name", "Lisbon"); let id = a.add_file(&[0, 255, 13, 10, 0]);
        a.well(&p); b.say("trip:1", "note", "Charger");
        assert!(b.well(&p).contains("trip:1")); a.well(&p); b.well(&p);
        assert_eq!(a.all(), b.all());
        assert_eq!(b.files.get(&id).unwrap().unwrap(), [0, 255, 13, 10, 0]);
        // Nothing new: nothing is read or written, only looked at.
        p.state().asked.clear(); a.well(&p); b.well(&p);
        let asked = p.state().asked.clone(); assert!(asked.iter().all(|q| q.starts_with("PROPFIND")), "{asked:?}"); }
    }

    /// What a later version adds goes through an older one, comes back whole, and its documents travel too.
    #[test]
    fn data_added_later_keeps_syncing() {
        for p in both() { let (mut new, mut old) = (device(), device());
        new.say("trip:1", "name", "Lisbon"); new.well(&p); old.well(&p);
        new.say("submarine:1", "depth", json!({ "m": 40, "deep": [1, null, "è\n"] })); new.say("trip:1", "colour/of/mood", 7.25); new.say("answer:x", "body", "y".repeat(3_000_000));
        let id = new.add_file(b"scan"); new.say("submarine:1", "blueprint", id.as_str());
        new.well(&p); assert_eq!(old.well(&p), ["answer:x", id.as_str(), "submarine:1", "trip:1"].map(String::from).into());
        old.say("submarine:1", "note", "seen by the old one"); old.well(&p); new.well(&p);
        assert_eq!(new.all(), old.all()); assert!(old.files.size(&id).is_some());
        // Every kind and every field that exists today, so that a new one is tried here by itself.
        for k in tripview_core::kinds::KINDS { let r = if k.id == "file" { id.clone() } else { format!("{}:all", k.id) }; for f in k.fields { new.say(&r, f.key, json!({ "of": f.key })) } }
        new.well(&p); old.well(&p); assert_eq!(new.all(), old.all());
        // And a device that comes last gets it all.
        let mut third = device(); third.well(&p); assert_eq!(third.all(), new.all()); }
    }

    #[test]
    fn a_server_that_fails_is_not_an_empty_one() {
        for p in both() { let (mut a, mut b) = (device(), device());
        a.say("trip:1", "name", "X"); a.well(&p); b.say("trip:2", "name", "Y");
        for fails in ["PROPFIND", "GET", "PUT"] {
            p.state().fails = Some(fails.into()); assert!(b.round(&p).is_err(), "{fails}");
        }
        assert_eq!(p.state().files.len(), 3); p.state().fails = None;
        b.well(&p); a.well(&p); assert_eq!((a.all().len(), a.all()), (2, b.all())); }
    }

    #[test]
    fn a_broken_file_costs_only_itself_and_is_tried_again() {
        let p = Pretend::new(true, true); let (mut a, mut b, mut c) = (device(), device(), device());
        a.say("trip:1", "name", "X"); a.well(&p); b.say("trip:2", "name", "Y"); b.well(&p);
        a.say("trip:3", "name", "Z"); a.well(&p);
        let (path, of_b) = (file(&p, &a, "trips/now-3"), file(&p, &b, "trips/now-2"));
        let whole = p.state().files[&path].clone(); let of_b = p.state().files[&of_b].0.clone();
        for bad in [whole.0[..whole.0.len() - 20].to_vec(), String::from_utf8(whole.0.clone()).unwrap().replacen("\"tripview\": 2", "\"tripview\": 99", 1).into_bytes(), b"<html>".to_vec(), vec![255, 0], of_b] {
            p.state().files.insert(path.clone(), (bad, 50));
            let (_, t, _) = c.round(&p).unwrap();
            assert_eq!(t.iter().map(|t| format!("/dav/{}", t.file)).collect::<Vec<_>>(), [path.clone()]);
            assert!(c.store.get("trip:2").unwrap().is_some() && c.store.get("trip:3").unwrap().is_none());
        }
        // Its owner sees that it is not as it left it, and writes it again.
        a.well(&p); c.well(&p); assert!(c.store.get("trip:3").unwrap().is_some());
        // What is not ours in that folder is left alone.
        for n in ["notes.txt", "now-a (copy).json", ".json", "now-a..json", "now-a.json"] { p.state().files.insert(format!("/dav/trips/{}", n.replace(' ', "%20")), (b"?".to_vec(), 1)); }
        c.well(&p); assert_eq!(p.state().files.iter().filter(|f| f.1.0 == b"?").count(), 5);
    }
    /// Shared by all: whoever has it whole writes it again, but nobody writes over what a newer version wrote.
    #[test]
    fn a_shared_file_that_is_broken_is_written_again_by_who_has_it() {
        let [_, p] = both(); let (mut a, mut b) = (device(), device());
        a.say("trip:1", "name", "X"); a.well(&p); b.well(&p);
        let path = file(&p, &a, "trips/now-1"); let whole = p.state().files[&path].0.clone();
        p.state().files.insert(path.clone(), (b"half".to_vec(), 50)); b.well(&p); assert_eq!(p.state().files[&path].0, whole);
        // Just made by another device, and not written yet: it is not taken away, and nobody complains.
        p.state().files.insert("/dav/trips/now-new.json".into(), (vec![], 1)); for _ in 0..2 { a.well(&p); assert!(p.state().files.contains_key("/dav/trips/now-new.json")); } p.state().files.remove("/dav/trips/now-new.json");
        let newer = String::from_utf8(whole).unwrap().replacen("\"tripview\": 2", "\"tripview\": 99", 1).into_bytes();
        p.state().files.insert(path.clone(), (newer.clone(), 60)); b.say("trip:1", "note", "mine");
        for _ in 0..2 { assert_eq!(b.round(&p).unwrap().1.len(), 1); assert_eq!(p.state().files[&path].0, newer); }
    }
    /// Both changed the same trip since they last met: whoever is second is refused, looks again, and nothing is lost.
    #[test]
    fn two_that_write_one_file_at_once_lose_nothing() {
        let [_, p] = both(); let (mut a, mut b) = (device(), device()); let s = server(&p); let url = s.url().to_string();
        a.say("trip:1", "name", "X"); a.well(&p); b.well(&p);
        a.say("trip:1", "note", "from a"); b.say("trip:1", "purpose", "from b");
        let pulled = wait(pull(&s, want(&mut b.store, &url, true, TODAY).unwrap())).unwrap(); take_in(&mut b.store, &url, pulled, TODAY).unwrap();
        let late = pack(&mut b.store, &url, true, true, TODAY).unwrap(); a.well(&p);
        let done = wait(push(&s, late, &b.files)).unwrap(); assert!(done.again && done.mine.is_empty()); sent(&b.store, &url, &done).unwrap();
        b.well(&p); a.well(&p); assert_eq!((a.all(), a.store.get("trip:1").unwrap().unwrap().text("purpose").is_some(), b.store.get("trip:1").unwrap().unwrap().text("note").is_some()), (b.all(), true, true));
    }
    /// A flight goes from one trip to another, and the connection is lost between the two files.
    #[test]
    fn what_is_moved_is_never_nowhere() {
        for p in both() { for fails in ["now-1", "now-2"] {
            let (mut a, mut b) = (device(), device());
            for t in ["trip:1", "trip:2"] { a.say(t, "name", "X"); } a.say("flight:1", "trip", "trip:1"); a.say("flight:1", "seat", "1A"); a.well(&p);
            a.say("flight:1", "trip", "trip:2"); p.state().fails = Some(format!("PUT /dav/trips/{fails}")); assert!(a.round(&p).is_err()); p.state().fails = None;
            b.well(&p); assert!(b.has("flight:1"), "{fails}"); a.well(&p); b.well(&p);
            assert_eq!((a.all(), b.store.get("flight:1").unwrap().unwrap().text("trip")), (b.all(), Some("trip:2")));
            let old = p.state().files[&file(&p, &a, "trips/now-1")].0.clone(); assert!(!String::from_utf8(old).unwrap().contains("flight:1"));
            let mut k = p.state(); k.files.clear();
        } }
    }

    #[test]
    fn documents_cut_short_or_damaged_are_never_taken_and_get_repaired() {
        for p in both() { let (mut a, mut b) = (device(), device());
        let id = a.add_file(b"boarding pass"); let other = a.add_file(b"insurance"); a.well(&p);
        let path = format!("/dav/files/{}", &id[5..]);
        p.state().files.insert(path.clone(), (b"board".to_vec(), 9));
        let (_, _, s) = b.round(&p).unwrap();
        assert_eq!((s.files_down, s.troubles[0].file.as_str(), b.files.size(&id)), (1, id.as_str(), None));
        assert!(b.files.size(&other).is_some());
        a.well(&p); b.well(&p); assert!(b.files.size(&id).is_some());
        // One the server will not take does not stop the records.
        let big = a.add_file(b"too large"); p.state().fails = Some(format!("PUT /dav/files/{}", &big[5..]));
        assert_eq!(a.round(&p).unwrap().2.troubles.len(), 1); assert!(b.well(&p).contains(&big));
        // Nor is one that rotted here sent on.
        p.state().fails = None; std::fs::write(a.folder.join("files").join(&big[5..]), b"rotten").unwrap();
        assert_eq!(a.round(&p).unwrap().2.troubles[0].why, "damaged on this device"); assert!(!p.state().files.contains_key(&format!("/dav/files/{}", &big[5..]))); }
    }

    #[test]
    fn a_question_is_asked_by_one_device_only() {
        for careful in [true, false] {
            let p = Pretend::new(careful, true); let s = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap();
            let at = |m: i64| jiff::Timestamp::from_second(1_900_000_000 + m * 60).unwrap();
            let took = |q: &str, d: &str, m: i64| wait(take(&s, q, d, at(m))).unwrap();
            let path = took("flight 1, never asked", "a", 0).unwrap();
            assert_eq!(took("flight 1, never asked", "b", 1), None);
            assert_eq!(took("flight 1, never asked", "a", 2).as_ref(), Some(&path)); // after a failure it may try again
            assert!(took("flight 2, never asked", "b", 1).is_some() && took("flight 1, asked at ten", "b", 1).is_some());
            // It never answered: another takes over, and only one.
            assert!(took("flight 1, never asked", "b", 11).is_some_and(|x| x != path)); assert_eq!(took("flight 1, never asked", "c", 12), None);
            wait(s.remove(&path)).unwrap(); wait(s.remove(&path)).unwrap();
            // Unreachable is not free.
            p.state().fails = Some("taken".into()); assert!(wait(take(&s, "flight 3", "a", at(0))).is_err());
        }
        // Many at the same instant.
        let p = Pretend::new(true, true); let s = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap(); let now = jiff::Timestamp::now();
        let won = std::thread::scope(|t| (0..8).map(|i| { let s = s.clone(); t.spawn(move || wait(take(&s, "one", &format!("d{i}"), now)).unwrap().is_some()) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).filter(|w| *w).count());
        assert_eq!(won, 1);
    }

    /// The app is a folder: copied to a second computer, both write under one name.
    #[test]
    fn a_copied_device_and_a_restored_backup_lose_nothing() {
        for p in both() { let (mut a,) = (device(),);
        a.say("trip:1", "name", "X"); a.well(&p);
        let copy = |d: &Device| { let to = folder(); std::fs::create_dir_all(&to).unwrap(); copy_files(&d.folder, &to); Device { store: Store::open(&to.join("tripview.db")).unwrap(), files: Files::open(to.join("files")).unwrap(), folder: to } };
        let mut twin = copy(&a); let backup = copy(&a);
        assert_eq!(twin.store.device(), a.store.device());
        a.say("trip:2", "name", "From a"); twin.say("trip:3", "name", "From its twin");
        a.well(&p); twin.well(&p); a.well(&p); twin.well(&p);
        assert_eq!((a.all().len(), a.all()), (3, twin.all()));
        drop(a); let mut a = backup; a.well(&p); assert_eq!(a.all(), twin.all()); }
    }
    fn copy_files(from: &std::path::Path, to: &std::path::Path) { for f in std::fs::read_dir(from).unwrap().flatten().filter(|f| f.path().is_file()) { std::fs::copy(f.path(), to.join(f.file_name())).unwrap(); } }

    #[test]
    fn another_or_an_emptied_server_gets_everything() {
        for (p, q) in both().into_iter().zip(both()) { let mut a = device();
            a.say("trip:1", "name", "X"); a.add_file(b"paper"); a.well(&p); a.well(&q);
            // The trip, the paper and what is known of it, the list, and what describes them all.
            assert_eq!(q.state().files.len(), 5);
            q.state().files.clear(); q.state().folders.retain(|f| f == "/dav/"); a.well(&q); assert_eq!(q.state().files.len(), 5); }
    }

    /// Devices edit, delete, go away, lose the server half way, and come back in any order.
    #[test]
    fn devices_agree_whatever_happens() {
        for seed in 1..=12u64 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut roll = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 33) as usize % n };
            let mut p = Pretend::new(true, true); p.shared = seed % 2 == 0; p.state().no_tags = !p.shared && seed % 3 == 0;
            let mut d = [device(), device(), device()];
            for step in 0..70 {
                let (i, r) = (roll(3), format!("trip:{}", roll(4)));
                match roll(12) {
                    0 => d[i].store.edit(|e| e.delete(&r)).unwrap(),
                    1 => d[i].store.edit(|e| e.restore(&r)).unwrap(),
                    2 => { d[i].add_file(format!("{seed} {step}").as_bytes()); }
                    3 | 4 => { d[i].well(&p); }
                    5 => { p.state().fails = Some(["PUT /dav/trips", "GET", "PROPFIND", "PUT /dav/files"][roll(4)].into()); let _ = d[i].round(&p); p.state().fails = None }
                    6 | 7 => { let f = format!("flight:{}", roll(6)); d[i].say(&f, "trip", r.as_str()); d[i].say(&f, "seat", roll(9)) }
                    _ => { let f = format!("field{}", roll(3)); d[i].say(&r, &f, roll(9)) }
                }
            }
            for _ in 0..4 { for d in &mut d { d.well(&p); } }
            assert!(d[0].all() == d[1].all() && d[1].all() == d[2].all(), "seed {seed}");
            for i in d[0].store.stray_items().unwrap() { assert!(d[0].store.record(i.text("trip").unwrap()).unwrap().is_none(), "seed {seed}: {} is nowhere to be seen", i.id) }
            for f in d[0].store.all("file").unwrap() { assert!(d.iter().all(|d| d.files.size(&f.id).is_some()), "seed {seed}") }
        }
    }

    fn server(p: &Pretend) -> Server { let s = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap(); if p.shared { s.shared_by_all() } else { s } }
    impl Device {
        /// A trip with a flight and its ticket.
        fn travel(&mut self, n: &str, start: &str, end: &str) -> String {
            let ticket = self.add_file(format!("ticket {n}").as_bytes()); let (t, f) = (format!("trip:{n}"), format!("flight:{n}"));
            for (k, v) in [("name", n), ("start", start), ("end", end)] { self.say(&t, k, v) }
            self.say(&f, "trip", t.as_str()); self.say(&f, &format!("files/{ticket}"), true); ticket
        }
        fn has(&self, r: &str) -> bool { self.store.get(r).unwrap().is_some() }
        fn held(&self) -> Vec<String> { self.store.held().unwrap().into_iter().collect() }
        fn free(&mut self, p: &Pretend) -> u64 { let s = server(p); let l = leaving(&mut self.store, &self.files, s.is_shared(), TODAY).unwrap(); let l = wait(verify(&s, l)).unwrap(); free(&mut self.store, &self.files, s.url(), s.is_shared(), l, TODAY).unwrap() }
    }

    #[test]
    fn a_new_device_gets_what_is_to_come_and_the_rest_when_it_is_opened() {
        for p in both() { let (mut a, mut b) = (device(), device());
        let (old, new) = (a.travel("old", "2024-05-01", "2024-05-03"), a.travel("new", "2030-03-01", "2030-03-08")); a.travel("older", "2019-05-01", "2019-05-03");
        a.say("flight:board-SN1-2029-12-28-LIN", "number", "SN1"); a.say("place:LIN", "code", "LIN");
        a.well(&p); b.well(&p);
        assert!(b.has("trip:new") && b.has("flight:new") && b.has("place:LIN") && b.files.size(&new).is_some());
        assert!(!b.has("trip:old") && !b.has("flight:old") && !b.has(&old) && b.files.size(&old).is_none() && !b.has("flight:board-SN1-2029-12-28-LIN"));
        assert_eq!(Seen::load(&b.store, server(&p).url()).unwrap().there, ["2019", "2024", "LIN-2029-12", "now"].map(String::from).into());
        // One year is opened: only that comes, and its document once it is looked at.
        b.store.hold("2024").unwrap(); p.state().asked.clear(); b.well(&p);
        assert!(b.has("trip:old") && b.has("flight:old") && !b.has("trip:older") && b.files.size(&old).is_none());
        assert!(!p.state().asked.iter().any(|q| q.starts_with("GET") && (q.contains("2019") || q.contains("/trips/now"))), "{:?}", p.state().asked);
        assert_eq!(wait(fetch(&server(&p), &b.files, std::slice::from_ref(&old))), (1, vec![])); assert!(b.files.size(&old).is_some());
        // Changed there, it reaches the first one, and only that year is written.
        b.say("flight:old", "seat", "12A"); p.state().asked.clear(); b.well(&p);
        assert_eq!(p.state().asked.iter().filter(|q| q.starts_with("PUT")).map(|q| q.split('.').next().unwrap().to_string()).collect::<Vec<_>>(), ["PUT /dav/trips/2024-old"]);
        a.well(&p); assert_eq!(a.store.get("flight:old").unwrap().unwrap().text("seat"), Some("12A"));
        // And one that keeps everything.
        let mut c = device(); c.store.keep_all(true).unwrap(); c.well(&p); c.well(&p);
        assert_eq!((c.all(), c.files.size(&old).is_some()), (a.all(), true)); }
    }

    #[test]
    fn what_moves_to_another_year_is_heard_of_by_who_held_the_old_one() {
        for p in both() { let (mut a, mut b, mut c) = (device(), device(), device());
        a.travel("x", "2024-05-01", "2024-05-03"); a.travel("y", "2030-03-01", "2030-03-08"); a.well(&p);
        b.well(&p); b.store.hold("2024").unwrap(); b.well(&p); c.well(&p);
        a.say("trip:x", "start", "2025-05-01"); a.say("trip:x", "end", "2025-05-03"); a.say("flight:x", "seat", "1A");
        a.say("trip:y", "start", "2023-03-01"); a.say("trip:y", "end", "2023-03-08"); a.say("flight:y", "seat", "2B");
        a.well(&p); for _ in 0..2 { b.well(&p); c.well(&p); }
        assert_eq!((b.held(), b.store.get("flight:x").unwrap().unwrap().text("seat")), (vec!["2023".into(), "2024".into(), "2025".into()], Some("1A")));
        // This one knew the trip that was still to come, but never the other.
        assert_eq!((c.held(), c.store.get("flight:y").unwrap().unwrap().text("seat"), c.has("trip:x")), (vec!["2023".into()], Some("2B"), false));
        // One that comes only now knows neither, and holds nothing.
        let mut d = device(); d.well(&p); d.well(&p); assert!(d.held().is_empty() && !d.has("trip:x") && !d.has("trip:y") && !d.has("flight:y")); }
    }

    #[test]
    fn a_trip_that_is_over_goes_into_its_year_by_itself() {
        for p in both() { let (mut a,) = (device(),);
        a.travel("x", "2029-12-25", "2029-12-30"); a.well(&p); assert!(a.held().is_empty());
        let homes = a.store.settle(TODAY.saturating_add(jiff::Span::new().days(30)), &BTreeSet::new()).unwrap();
        assert_eq!((homes["flight:x"].iter().map(String::as_str).collect::<Vec<_>>(), a.held()), (vec!["2029"], vec!["2029".to_string()])); }
    }

    #[test]
    fn room_is_made_only_for_what_the_server_has() {
        for p in both() { let (mut a,) = (device(),);
        let (old, new) = (a.travel("old", "2024-05-01", "2024-05-03"), a.travel("new", "2030-03-01", "2030-03-08")); let (lost, spoiled) = (a.travel("lost", "2023-05-01", "2023-05-03"), a.travel("spoiled", "2022-05-01", "2022-05-03"));
        // Nothing was sent yet: nothing goes.
        assert_eq!((a.free(&p), a.all().len() > 10, a.files.size(&old).is_some()), (0, true, true));
        a.well(&p); let before = a.all();
        p.state().files.remove(&format!("/dav/files/{}", &lost[5..])); let path = file(&p, &a, "trips/2022-spoiled"); p.state().files.insert(path.clone(), (b"half".to_vec(), 77));
        assert!(a.free(&p) > 0);
        assert!(!a.has("trip:old") && !a.has("flight:old") && a.files.size(&old).is_none() && a.has("trip:new") && a.files.size(&new).is_some() && a.has("trip:spoiled") && a.files.size(&lost).is_some());
        // What went is not deleted for the others, and does not come back by itself.
        a.say("trip:new", "note", "x"); a.well(&p); a.well(&p); assert!(!a.has("trip:old") && a.held() == ["2022"]);
        let mut b = device(); b.store.keep_all(true).unwrap(); b.well(&p); b.well(&p); assert!(b.has("trip:old") && b.has("trip:lost") && b.has("trip:spoiled"));
        // Opened again, it is as it was.
        for y in ["2023", "2024"] { a.store.hold(y).unwrap() } a.well(&p); a.store.edit(|e| e.set("trip:new", "note", Value::Null)).unwrap();
        assert_eq!(a.all().iter().filter(|e| e.field != "note").cloned().collect::<Vec<_>>(), before); let _ = spoiled; }
    }

    /// Devices that hold different years, edit, move, delete and make room: whoever opens everything at the end sees the same, and nothing is lost.
    #[test]
    fn devices_that_hold_different_things_agree_in_the_end() {
        for seed in 1..=10u64 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut roll = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 33) as usize % n };
            let mut p = Pretend::new(true, true); p.shared = seed % 2 == 0; p.state().no_tags = !p.shared && seed % 3 == 0;
            let (mut d, mut last) = ([device(), device(), device()], BTreeMap::<String, i64>::new());
            const YEARS: [&str; 4] = ["2022", "2023", "2024", "2031"];
            for step in 0..60i64 {
                let i = roll(3);
                match roll(9) {
                    0 | 1 => { let y = YEARS[roll(4)]; d[i].travel(&format!("{seed}s{step}"), &format!("{y}-05-01"), &format!("{y}-05-04")); }
                    2 => { let y = YEARS[roll(3)]; d[i].store.hold(y).unwrap() }
                    3 => { d[i].free(&p); }
                    4 | 5 => { d[i].well(&p); }
                    6 => { let all = d[i].store.all("trip").unwrap(); if !all.is_empty() { let (t, y) = (all[roll(all.len())].id.clone(), YEARS[roll(4)]); d[i].say(&t, "start", format!("{y}-06-01")); d[i].say(&t, "end", format!("{y}-06-02")) } }
                    _ => { let all = d[i].store.all("flight").unwrap(); if !all.is_empty() { let f = all[roll(all.len())].id.clone(); let k = format!("n{step}"); d[i].say(&f, &k, step); last.insert(format!("{f} {k}"), step); } }
                }
            }
            for d in &mut d { d.store.keep_all(true).unwrap() }
            for _ in 0..5 { for d in &mut d { d.well(&p); } }
            assert!(d[0].all() == d[1].all() && d[1].all() == d[2].all(), "seed {seed}");
            for (k, v) in &last { let (f, k) = k.split_once(' ').unwrap(); assert_eq!(d[0].store.get(f).unwrap().unwrap().get(k), Some(&json!(v)), "seed {seed}") }
            for f in d[0].store.all("file").unwrap() { assert!(d.iter().all(|d| d.files.size(&f.id).is_some()), "seed {seed}") }
        }
    }

    #[test]
    fn litter_is_known_from_what_is_needed() {
        let (p, mut a) = (Pretend::new(true, true), device()); let s = server(&p);
        let id = a.travel("x", "2024-05-01", "2024-05-03"); a.well(&p); assert!(wait(take(&s, "old", "a", "2029-01-01T00:00:00Z".parse().unwrap())).unwrap().is_some()); let now = "2029-01-01T01:00:00Z".parse().unwrap(); assert!(wait(take(&s, "new", "a", now)).unwrap().is_some());
        for f in ["files/abc", "trips/odd.txt", "tripview-test-1", "notes.txt"] { p.state().files.insert(format!("/dav/{f}"), (b"{}".to_vec(), 1)); }
        let all = wait(litter(&s, &[id].into(), now)).unwrap();
        let mut gone: Vec<_> = all.iter().filter(|x| !x.2.starts_with("KEPT")).map(|x| x.0.split('/').next().unwrap()).collect(); gone.sort();
        assert_eq!((gone, all.len()), (vec!["files", "taken", "trips", "tripview-test-1"], 5), "{all:?}");
    }
    #[test]
    fn questions_of_long_ago_are_tidied_up() {
        let p = Pretend::new(true, true); let s = server(&p); let at = |t: &str| t.parse().unwrap();
        assert_eq!(wait(tidy(&s, at("2029-01-01T00:00:00Z"))).unwrap(), 0);
        for (q, t) in [("old", "2029-01-01T00:00:00Z"), ("again", "2029-01-01T00:00:00Z"), ("again", "2029-01-01T00:55:00Z")] { assert!(wait(take(&s, q, if t.contains("55") { "b" } else { "a" }, at(t))).unwrap().is_some()) }
        assert_eq!(wait(tidy(&s, at("2029-01-01T01:00:00Z"))).unwrap(), 1);
        assert_eq!(wait(take(&s, "again", "c", at("2029-01-01T01:00:00Z"))).unwrap(), None);
        assert_eq!(wait(tidy(&s, at("2029-01-01T02:00:00Z"))).unwrap(), 2);
    }
    #[test]
    fn what_others_want_changed_is_found_once_and_why_not_is_said() {
        for shared in [true, false] {
            let (mut p, mut a) = (Pretend::new(true, true), device()); p.shared = shared; let s = server(&p); a.well(&p);
            assert_eq!(wait(s.read(GUIDE)).unwrap().unwrap(), WORDS.as_bytes());
            // Another version of the app wrote another one: it stays, or the two would never come to rest. One that is gone comes back.
            wait(s.write(GUIDE, b"other".to_vec())).unwrap(); a.well(&p); assert_eq!(wait(s.read(GUIDE)).unwrap().unwrap(), b"other"); wait(s.remove(GUIDE)).unwrap(); a.well(&p); assert!(wait(s.read(GUIDE)).unwrap().is_some());
            assert!(!wait(litter(&s, &BTreeSet::new(), jiff::Timestamp::now())).unwrap().iter().any(|f| f.0 == GUIDE));
            wait(s.make_folder("changes")).unwrap(); wait(s.write("changes/b.json", b"{}".to_vec())).unwrap(); wait(s.write("changes/a.json", b"1".to_vec())).unwrap(); wait(s.write("changes/empty.json", vec![])).unwrap(); wait(s.write("changes/long.json", vec![b'x'; 300_000])).unwrap();
            let look = |a: &mut Device| { let w = want(&mut a.store, s.url(), false, today()).unwrap(); wait(pull(&s, w)).unwrap().changes.into_iter().map(|l| (l.path, l.bytes.len())).collect::<Vec<_>>() };
            assert_eq!(look(&mut a), [("changes/a.json".to_string(), 1), ("changes/b.json".into(), 2), ("changes/long.json".into(), 8)]);
            let now: jiff::Timestamp = "2029-01-01T00:00:00Z".parse().unwrap(); wait(clear(&s, &[("changes/a.json".into(), None), ("changes/b.json".into(), Some("no".into())), ("changes/long.json".into(), None)], now)).unwrap();
            assert!(look(&mut a).is_empty()); let why: Value = serde_json::from_slice(&wait(s.read("changes/b.refused.json")).unwrap().unwrap()).unwrap(); assert_eq!(why["why"], "no");
            wait(tidy(&s, "2029-01-01T12:00:00Z".parse().unwrap())).unwrap(); assert!(wait(s.read("changes/b.refused.json")).unwrap().is_some()); wait(tidy(&s, "2029-01-03T00:00:00Z".parse().unwrap())).unwrap(); assert!(wait(s.read("changes/b.refused.json")).unwrap().is_none());
        }
    }
    #[test]
    fn no_setting_gets_in_by_a_trip() {
        let (mut p, mut a) = (Pretend::new(true, true), device()); p.shared = true; a.say("trip:1", "name", "X"); a.say("setting:key-x", "value", "mine"); a.well(&p); let s = server(&p);
        let path = wait(s.list("trips")).unwrap().unwrap().remove(0).name; let path = format!("trips/{path}"); let was = wait(s.read(&path)).unwrap().unwrap();
        let of = |id: &str, field: &str, v: &str| Entry { record: id.into(), field: field.into(), value: json!(v), stamp: serde_json::from_value(json!("2099-01-01T00:00:00.000Z-000000-0000beef")).unwrap() };
        let mut all = open(&path, &was).unwrap().entries; all.retain(|e| e.field != "name"); all.extend([of("trip:1", "name", "Y"), of("setting:key-x", "value", "theirs"), of("setting:new", "value", "theirs")]);
        wait(s.write(&path, format::write("trips/now-1", None, &all.iter().collect::<Vec<_>>(), &BTreeMap::new()).unwrap().into_bytes())).unwrap();
        a.well(&p); let has = |x: &str| a.all().iter().any(|e| e.value == x); assert!(has("Y") && has("mine") && !has("theirs")); a.well(&p); assert!(!String::from_utf8(wait(s.read(&path)).unwrap().unwrap()).unwrap().contains("theirs"));
    }
    /// The same with a real Cloudreve on this computer, one of one's own to try things on: `TRIP_CLOUD=file` as in `cloud.rs`, with a `refresh` too. Everything in its folder TripView is taken away first.
    #[test]
    #[ignore = "needs a copy of real data, and a Cloudreve to try things on"]
    fn a_copy_of_real_data_lives_on_a_real_cloudreve() {
        let v: Value = serde_json::from_slice(&std::fs::read(std::env::var("TRIP_CLOUD").unwrap()).unwrap()).unwrap(); let k = |k: &str| v[k].as_str().unwrap();
        assert!(k("address").contains("127.0.0.1"), "never a server in use"); let today = today();
        let s = { let c = crate::cloud::Cloud::new(address(k("address")).unwrap(), crate::cloud::App { id: k("id").into(), secret: k("secret").into() }, k("refresh")).unwrap(); Server::of_cloud(std::sync::Arc::new(c)).unwrap() }; let url = s.url().to_string();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().unwrap();
        rt.block_on(async { for f in [TRIPS, COMMON, SETTINGS, LOOKED, FILES] { let all = s.list(f).await.unwrap().unwrap_or_default().into_iter().map(|x| { let (s, p) = (s.clone(), format!("{f}/{}", x.name)); async move { s.remove(&p).await } }).collect(); super::all(1, all).await.unwrap(); } });
        let round = |d: &mut Device| for _ in 0..3 {
            let t0 = std::time::Instant::now(); let pulled = rt.block_on(pull(&s, want(&mut d.store, &url, true, today).unwrap())).unwrap(); let n = pulled.theirs.len();
            let t = take_in(&mut d.store, &url, pulled, today).unwrap(); assert!(t.troubles.is_empty(), "{:?}", t.troubles);
            let sent_ = rt.block_on(push(&s, pack(&mut d.store, &url, true, true, today).unwrap(), &d.files)).unwrap(); assert!(sent_.troubles.is_empty() && !sent_.again, "{:?}", sent_.troubles); sent(&d.store, &url, &sent_).unwrap();
            println!("a round: {n} files read, {} written, {:?}", sent_.mine.len(), t0.elapsed());
        };
        let f = PathBuf::from(std::env::var("TRIP_COPY").unwrap()); let mut a = Device { store: Store::open(&f.join("tripview.db")).unwrap(), files: Files::open(f.join("files")).unwrap(), folder: f };
        round(&mut a); let mut b = device(); b.store.keep_all(true).unwrap(); round(&mut b); round(&mut b);
        assert!(a.all() == b.all(), "the same"); assert!(a.store.all("file").unwrap().iter().all(|f| a.files.size(&f.id) == b.files.size(&f.id)));
        std::mem::forget(a);
    }
    /// `TRIP_COPY=folder`, with a copy of real data that may be changed: it is split, a new device gets what is to come, and with every year opened all is there again.
    #[test]
    #[ignore = "needs a copy of real data"]
    fn a_copy_of_real_data_is_split_and_comes_back_whole() {
        let folder = PathBuf::from(std::env::var("TRIP_COPY").unwrap()); let today = jiff::ZonedDateTime::now().date();
        let mut p = Pretend::new(true, true); p.shared = std::env::var_os("TRIP_SHARED").is_some(); let s = server(&p); let url = s.url().to_string();
        let round = |d: &mut Device| for _ in 0..3 {
            let pulled = wait(pull(&s, want(&mut d.store, &url, true, today).unwrap())).unwrap();
            let t = take_in(&mut d.store, &url, pulled, today).unwrap(); assert!(t.troubles.is_empty(), "{:?}", t.troubles);
            let data = crate::data::Data::from(&d.store, d.folder.clone()).unwrap();
            let whole = here(&d.store).unwrap(); crate::years::keep(&mut d.store, &data, &whole, today).unwrap();
            let sent_ = wait(push(&s, pack(&mut d.store, &url, s.is_shared(), true, today).unwrap(), &d.files)).unwrap(); assert!(sent_.troubles.is_empty(), "{:?}", sent_.troubles); sent(&d.store, &url, &sent_).unwrap();
        };
        let open = |f: PathBuf| Device { store: Store::open(&f.join("tripview.db")).unwrap(), files: Files::open(f.join("files")).unwrap(), folder: f };
        let mut a = open(folder); let before = a.all(); round(&mut a);
        let all = a.all(); let has: std::collections::HashMap<_, _> = all.iter().map(|e| ((&e.record, &e.field), e)).collect(); assert!(before.iter().all(|e| has.get(&(&e.record, &e.field)) == Some(&e)), "nothing was lost");
        for (path, (b, _)) in p.state().files.iter().filter(|f| !f.0.contains("/files/")) { println!("{:>7} KB  {}", b.len() / 1024 + 1, path) }
        let plain: Vec<String> = p.state().files.iter().filter(|f| !f.0.contains("/files/") && String::from_utf8_lossy(&f.1.0).contains("\"plain\":")).map(|f| f.0.clone()).collect(); assert!(plain.is_empty(), "easy to read: {plain:?}");
        if let Some(to) = std::env::var_os("TRIP_OUT") { for (path, (b, _)) in p.state().files.iter().filter(|f| !f.0.contains("/files/")) { let at = PathBuf::from(&to).join(path.trim_start_matches("/dav/")); std::fs::create_dir_all(at.parent().unwrap()).unwrap(); std::fs::write(at, b).unwrap(); } }
        let mut b = device(); round(&mut b);
        let count = |d: &Device| { let x = crate::data::Data::from(&d.store, d.folder.clone()).unwrap(); let c = x.count(tripview_core::kinds::ME, today); (x.trips.len(), c.trips, c.flights, c.airports, c.airlines, c.km.round() as i64 / 100) };
        println!("whole: {} fields, {} documents; new device: {} fields, {} documents, holds {:?}", all.len(), a.store.all("file").unwrap().iter().filter(|f| a.files.size(&f.id).is_some()).count(), b.all().len(), b.store.all("file").unwrap().iter().filter(|f| b.files.size(&f.id).is_some()).count(), b.held());
        println!("counts {:?} and {:?}", count(&a), count(&b)); assert_eq!(count(&a), count(&b));
        for y in Seen::load(&b.store, &url).unwrap().there { b.store.hold(&y).unwrap() } round(&mut b);
        assert!(b.all() == all, "with every year opened it is the same"); b.store.keep_all(true).unwrap(); round(&mut b);
        assert!(a.store.all("file").unwrap().iter().all(|f| a.files.size(&f.id) == b.files.size(&f.id)));
        // And the first one makes room, and gets it back.
        let l = leaving(&mut a.store, &a.files, s.is_shared(), today).unwrap(); let l = wait(verify(&s, l)).unwrap(); let bytes = free(&mut a.store, &a.files, &url, s.is_shared(), l, today).unwrap();
        println!("room made: {} KB, {} fields left", bytes / 1024, a.all().len()); assert_eq!(count(&a), count(&b));
        a.store.keep_all(true).unwrap(); round(&mut a); assert!(a.all() == b.all());
        std::mem::forget(a);
    }
}
