//! One round of sync, in steps, because the store stays with the interface while the network is asked elsewhere:
//! `pull` what the others wrote, `take_in` that, `pack` what this device knows, `push` it, and note what was `sent`.
//! It knows nothing of kinds and fields, so new ones need no change here. What lies in which parcel is worked out in `parcels.rs`.
//!
//! On the server: `records/<parcel>.<device>.jsonl`, and `looked/` for flights that were only looked at. A device writes only its own files, and only of parcels it holds.
//! `now` is read by everybody. The others are read by who holds them: a device holds what was opened on it, or everything if the user wants so.
//! `sync/<device>.jsonl` is how it was before the parcels, all in one file: still read, no longer written.
//! Documents (`files/`) are sent by who has them, and fetched ahead only if they belong to what is at hand (`at_hand`). The others are fetched when they are looked at (`fetch`).
use crate::dav::{Listed, Problem, Server};
use anyhow::{Result, ensure};
use jiff::civil::Date;
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}};
use tripview_core::{Entry, Files, Store, parcels::{self, NOW}};

pub(crate) const RECORDS: &str = "records";
pub(crate) const LOOKED: &str = "looked";
pub(crate) const BEFORE: &str = "sync";
pub(crate) const FILES: &str = "files";
const TAKEN: &str = "taken";

/// What this device remembers of the server. All of it may be forgotten: then more is asked than needed, and nothing is lost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// The tag each file had when it was last taken in, by its path.
    tags: BTreeMap<String, String>,
    /// What our own files hold there, by their paths.
    mine: BTreeMap<String, String>,
    /// The parcels that lie there, held here or not.
    pub there: BTreeSet<String>,
    /// Those of them that were taken in whole.
    pub whole: BTreeSet<String>,
    /// The documents that are there, as far as this device knows.
    files: BTreeSet<String>,
}
impl Seen {
    pub fn load(store: &Store, url: &str) -> Result<Self> {
        let v: Value = store.here("dav_seen")?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if v["at"] != url { return Ok(Self::default()) } // another server knows other things
        let map = |k: &str| v[k].as_object().into_iter().flatten().filter_map(|(k, t)| Some((k.clone(), t.as_str()?.to_string()))).filter(|x| x.0.contains('/')).collect();
        let set = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        Ok(Self { tags: map("tags"), mine: map("mine"), there: set("there"), whole: set("whole"), files: set("files") })
    }
    fn save(&self, store: &Store, url: &str) -> Result<()> { store.set_here("dav_seen", &json!({ "at": url, "tags": self.tags, "mine": self.mine, "there": self.there, "whole": self.whole, "files": self.files }).to_string()) }
}

/// Something that went wrong with one file, and did not stop the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble { pub file: String, pub why: String }

fn print(bytes: &[u8]) -> String { let mut h = DefaultHasher::new(); bytes.hash(&mut h); format!("{:016x}", h.finish()) }
fn folder_of(parcel: &str) -> &'static str { if parcels::is_looked(parcel) { LOOKED } else { RECORDS } }
pub(crate) fn path_of(parcel: &str, device: &str) -> String { format!("{}/{parcel}.{device}.jsonl", folder_of(parcel)) }
/// The parcel, if it is of one, and the device.
pub(crate) fn read_path(path: &str) -> Option<(Option<&str>, &str)> {
    let (folder, name) = path.split_once('/')?;
    let name = name.strip_suffix(".jsonl")?;
    let (parcel, device) = if folder == BEFORE { (None, name) } else { let (p, d) = name.split_once('.')?; (Some(p).filter(|p| parcels::is_name(p) && folder_of(p) == folder)?.into(), d) };
    (!device.is_empty() && device.bytes().all(|b| b.is_ascii_alphanumeric())).then_some((parcel, device))
}

/// The parcels that are here whole. Without a server, all that is here.
pub fn here(store: &Store) -> Result<BTreeSet<String>> {
    let v: Option<Value> = store.here("dav_seen")?.and_then(|t| serde_json::from_str(&t).ok());
    let whole: Option<BTreeSet<String>> = v.and_then(|v| Some(v["whole"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect()));
    let held = store.held()?;
    Ok(match whole { Some(w) => held.into_iter().filter(|p| w.contains(p)).collect(), None => held })
}
/// What this device wants of the server.
#[derive(Clone, Debug)]
pub struct Want { seen: Seen, held: BTreeSet<String>, all: bool, /// The flights that were only looked at are listed as well: they are many, so not every time.
    looked: bool, own: String }
/// To begin a round with.
pub fn want(store: &mut Store, url: &str, looked: bool, today: Date) -> Result<Want> {
    if store.here("held")?.is_none() { store.settle(today, &BTreeSet::new())?; }
    Ok(Want { seen: Seen::load(store, url)?, held: store.held()?, all: store.keeps_all()?, looked: looked || store.keeps_all()?, own: store.device().into() })
}
impl Want { fn holds(&self, parcel: Option<&str>) -> bool { parcel.is_none_or(|p| p == NOW || self.all || self.held.contains(p)) } }

struct Theirs { path: String, tag: Option<String>, print: String, entries: Result<Vec<Entry>> }
pub struct Pulled { theirs: Vec<Theirs>, listed: BTreeSet<String>, looked: bool }
impl Pulled {
    /// How many meet there, this one too, though its files may be yet to come.
    pub fn devices(&self, own: &str) -> usize { self.listed.iter().filter_map(|p| Some(read_path(p)?.1)).chain([own]).collect::<BTreeSet<_>>().len() }
    /// Nothing changed on the server, and our own files are there.
    pub fn quiet(&self, seen: &Seen, device: &str) -> bool { self.theirs.is_empty() && self.listed.contains(&path_of(NOW, device)) && seen.mine.keys().all(|p| self.unseen(p) || self.listed.contains(p)) }
    fn unseen(&self, path: &str) -> bool { !self.looked && path.starts_with(LOOKED) }
}

#[derive(Debug, Default)]
pub struct Taken { /// The records that changed.
    pub changed: BTreeSet<String>, pub troubles: Vec<Trouble>, /// Trips deleted on one device while something in them was edited on another.
    pub back: BTreeSet<String>, /// Something here moved into a parcel that was not read yet: another round, at once.
    pub more: bool, /// A parcel is here that was not before.
    pub opened: bool }

pub(crate) fn open(path: &str, bytes: &[u8]) -> Result<Vec<Entry>> {
    let (device, all) = tripview_core::sync::read(std::str::from_utf8(bytes)?)?;
    ensure!(read_path(path).is_some_and(|p| p.1 == device), "it says it is from {device}");
    Ok(all)
}

/// Every device's file that changed since it was last taken in, of the parcels this one holds.
/// Our own are among them: after a backup was put back, or when the folder was copied to a second computer, they know more than we do.
pub async fn pull(server: &Server, want: Want) -> Result<Pulled, Problem> {
    let mut out = Pulled { theirs: vec![], listed: BTreeSet::new(), looked: want.looked };
    for folder in [RECORDS, LOOKED, BEFORE] {
        if folder == LOOKED && !want.looked { continue }
        for f in server.list(folder).await?.unwrap_or_default() {
            let path = format!("{folder}/{}", f.name);
            let Some((parcel, device)) = read_path(&path) else { continue };
            // What we wrote before the parcels is in them now.
            if parcel.is_none() && device == want.own && want.seen.mine.contains_key(&path_of(NOW, device)) { continue }
            out.listed.insert(path.clone());
            if !want.holds(parcel) || f.tag.is_some() && f.tag.as_ref() == want.seen.tags.get(&path) { continue }
            // Gone since it was listed: as if it had not been there.
            let Some(bytes) = server.read(&path).await? else { out.listed.remove(&path); continue };
            out.theirs.push(Theirs { entries: open(&path, &bytes), print: print(&bytes), path, tag: f.tag });
        }
    }
    Ok(out)
}

/// A file that cannot be understood costs what is new in it, and is tried again next time.
pub fn take_in(store: &mut Store, url: &str, pulled: Pulled, today: Date) -> Result<Taken> {
    let before = Seen::load(store, url)?;
    if store.here("held")?.is_none() { store.settle(today, &BTreeSet::new())?; }
    let (own, held, all) = (store.device().to_string(), store.held()?, store.keeps_all()?);
    let (mut seen, mut changed, mut troubles, mut bad) = (before.clone(), BTreeSet::new(), vec![], BTreeSet::new());
    seen.tags.retain(|p, _| pulled.unseen(p) || pulled.listed.contains(p));
    seen.mine.retain(|p, _| pulled.unseen(p) || pulled.listed.contains(p));
    seen.there.retain(|p| !pulled.looked && parcels::is_looked(p));
    seen.there.extend(pulled.listed.iter().filter_map(|p| read_path(p)?.0.map(String::from)));
    let known: BTreeSet<String> = if pulled.theirs.is_empty() { BTreeSet::new() } else { store.records()?.into_iter().map(|r| r.id).collect() };
    for t in pulled.theirs {
        let (parcel, device) = read_path(&t.path).map(|(p, d)| (p.map(String::from), d.to_string())).unwrap_or_default();
        let ours = device == own && parcel.is_some();
        if ours { seen.mine.insert(t.path.clone(), t.print); }
        match t.entries.and_then(|e| store.merge(&e)) {
            Ok(c) => { changed.extend(c); match t.tag { Some(tag) => { seen.tags.insert(t.path, tag); } None => { seen.tags.remove(&t.path); } } }
            // Our own is about to be written anew.
            Err(_) if ours => { seen.tags.remove(&t.path); }
            Err(e) => { bad.extend(parcel); troubles.push(Trouble { file: t.path, why: format!("{e:#}") }) }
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

pub struct Pack { files: Vec<(String, String)>, documents: BTreeSet<String>, ahead: BTreeSet<String>, there: BTreeSet<String>, look: bool }

/// What this device knows of the parcels it holds, and which documents belong to it. `look`: the documents there are counted again, else only if one may be missing.
pub fn pack(store: &mut Store, url: &str, look: bool, today: Date) -> Result<Pack> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let (seen, texts, records) = (Seen::load(store, url)?, written(store, &homes)?, store.records()?);
    let files = texts.into_iter().filter(|(p, t)| seen.mine.get(p) != Some(&print(t.as_bytes()))).collect();
    let documents: BTreeSet<String> = records.iter().filter(|r| r.kind() == "file" && !r.is_deleted()).map(|r| r.id.clone()).collect();
    let ahead = if store.keeps_all()? { documents.clone() } else { parcels::at_hand(&records, &homes).intersection(&documents).cloned().collect() };
    Ok(Pack { files, documents, ahead, there: seen.files, look })
}
/// Every file this device should have there, by its path.
fn written(store: &Store, homes: &parcels::Homes) -> Result<BTreeMap<String, String>> {
    let (all, mut by) = (store.entries()?, BTreeMap::<&str, Vec<&Entry>>::new());
    by.insert(NOW, vec![]);
    for e in &all { for p in homes.get(&e.record).into_iter().flatten() { by.entry(p).or_default().push(e) } }
    let held = store.held()?;
    by.into_iter().filter(|(p, _)| *p == NOW || held.contains(*p)).map(|(p, e)| Ok((path_of(p, store.device()), tripview_core::sync::write_some(store.device(), &e)?))).collect()
}

#[derive(Debug, Default)]
pub struct Sent { mine: Vec<(String, String, Option<String>)>, there: Option<BTreeSet<String>>, pub files_up: usize, pub files_down: usize, /// Documents that no one has sent yet.
    pub awaited: usize, pub troubles: Vec<Trouble> }

/// The records first, for they matter most. Then the documents that are not there yet, and those that belong here: one that fails does not hold up the others.
pub async fn push(server: &Server, pack: Pack, here: &Files) -> Result<Sent, Problem> {
    let mut out = Sent::default();
    for folder in [RECORDS, LOOKED] { if pack.files.iter().any(|f| f.0.starts_with(folder)) { server.make_folder(folder).await? } }
    for (path, text) in pack.files {
        let print = print(text.as_bytes());
        let tag = server.write(&path, text.into_bytes()).await?;
        out.mine.push((path, print, tag));
    }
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
pub struct Leaving { parcels: Vec<(String, String, String)>, documents: Vec<(String, u64)> }
pub fn leaving(store: &mut Store, here: &Files, today: Date) -> Result<Leaving> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let (texts, records, own) = (written(store, &homes)?, store.records()?, store.device().to_string());
    let at_hand = parcels::at_hand(&records, &homes);
    Ok(Leaving {
        parcels: store.held()?.into_iter().map(|p| { let path = path_of(&p, &own); (p, texts.get(&path).cloned().unwrap_or_default(), path) }).collect(),
        documents: records.iter().filter(|r| r.kind() == "file" && !at_hand.contains(&r.id)).filter_map(|r| Some((r.id.clone(), here.size(&r.id)?))).collect(),
    })
}
/// Those that truly lie on the server, word for word and in full.
pub async fn verify(server: &Server, l: Leaving) -> Result<Leaving, Problem> {
    let mut out = Leaving { parcels: vec![], documents: vec![] };
    for (p, text, path) in l.parcels { if text.is_empty() || server.read(&path).await?.is_some_and(|b| b == text.as_bytes()) { out.parcels.push((p, text, path)) } }
    let there = sizes(server.list(FILES).await?.unwrap_or_default());
    out.documents = l.documents.into_iter().filter(|(id, size)| there.get(id) == Some(&Some(*size))).collect();
    Ok(out)
}
/// Takes them off this device, but not what changed meanwhile. How many bytes of documents that frees.
pub fn free(store: &mut Store, here: &Files, url: &str, l: Leaving, today: Date) -> Result<u64> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let texts = written(store, &homes)?;
    let gone: BTreeSet<String> = l.parcels.into_iter().filter(|(_, text, path)| texts.get(path).is_none_or(|t| t == text)).map(|p| p.0).collect();
    let mut bytes = 0;
    for (id, size) in l.documents { here.remove(&id)?; bytes += size }
    store.forget(&gone)?;
    let mut seen = Seen::load(store, url)?;
    let stays = |path: &String| read_path(path).and_then(|p| p.0).is_none_or(|p| !gone.contains(p));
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
    // Those of devices that write parcels by now.
    let new: BTreeSet<String> = server.list(RECORDS).await?.unwrap_or_default().into_iter().filter_map(|f| { let p = format!("{RECORDS}/{}", f.name); Some(read_path(&p).filter(|x| x.0 == Some(NOW))?.1.to_string()) }).collect();
    for f in server.list(BEFORE).await?.unwrap_or_default() { let path = format!("{BEFORE}/{}", f.name); let why = match read_path(&path) { Some((_, d)) if new.contains(d) => "written before the parcels", Some(_) => "KEPT: of a device that has not been updated", None => "not of this app" }; out.push((path, f.size.unwrap_or(0), why)) }
    for (folder, list) in [(RECORDS, server.list(RECORDS).await?), (LOOKED, server.list(LOOKED).await?)] { for f in list.unwrap_or_default() { let p = format!("{folder}/{}", f.name); if read_path(&p).is_none() { out.push((p, f.size.unwrap_or(0), "not of this app")) } } }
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
    let old: Vec<String> = all.into_values().filter(|x| !x.1).flat_map(|x| x.0).collect();
    for p in &old { server.remove(p).await? }
    Ok(old.len())
}

/// Only what has truly arrived is noted.
pub fn sent(store: &Store, url: &str, s: &Sent) -> Result<()> {
    if s.mine.is_empty() && s.there.is_none() { return Ok(()) }
    let mut seen = Seen::load(store, url)?;
    for (path, print, tag) in &s.mine {
        seen.mine.insert(path.clone(), print.clone());
        if let Some((Some(p), _)) = read_path(path) { seen.there.insert(p.into()); }
        // Without a tag we read our own file once more next time.
        match tag { Some(t) => { seen.tags.insert(path.clone(), t.clone()); } None => { seen.tags.remove(path); } }
    }
    if let Some(t) = &s.there { seen.files = t.clone() }
    seen.save(store, url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dav::{address, pretend::Pretend};
    use std::path::PathBuf;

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
            let server = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap(); let url = server.url().to_string();
            let pulled = rt.block_on(pull(&server, want(&mut self.store, &url, true, TODAY).unwrap()))?;
            let Taken { changed, troubles, .. } = take_in(&mut self.store, &url, pulled, TODAY).unwrap();
            let s = rt.block_on(push(&server, pack(&mut self.store, &url, true, TODAY).unwrap(), &self.files))?;
            sent(&self.store, &url, &s).unwrap();
            Ok((changed, troubles, s))
        }
        fn well(&mut self, p: &Pretend) -> BTreeSet<String> { let (c, t, s) = self.round(p).unwrap(); assert!(t.is_empty() && s.troubles.is_empty(), "{t:?} {:?}", s.troubles); c }
    }
    fn file(d: &Device) -> String { format!("/dav/records/now.{}.jsonl", d.store.device()) }

    #[test]
    fn two_devices_meet_on_an_empty_server_and_then_keep_quiet() {
        let (p, mut a, mut b) = (Pretend::new(true, true), device(), device());
        a.say("trip:1", "name", "Lisbon"); let id = a.add_file(&[0, 255, 13, 10, 0]);
        a.well(&p); b.say("trip:1", "note", "Charger");
        assert!(b.well(&p).contains("trip:1")); a.well(&p); b.well(&p);
        assert_eq!(a.all(), b.all());
        assert_eq!(b.files.get(&id).unwrap().unwrap(), [0, 255, 13, 10, 0]);
        // Nothing new: nothing is read or written, only looked at.
        p.state().asked.clear(); a.well(&p); b.well(&p);
        let asked = p.state().asked.clone(); assert!(asked.iter().all(|q| q.starts_with("PROPFIND")), "{asked:?}");
    }

    /// What a later version adds goes through an older one, comes back whole, and its documents travel too.
    #[test]
    fn data_added_later_keeps_syncing() {
        let (p, mut new, mut old) = (Pretend::new(true, true), device(), device());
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
        let mut third = device(); third.well(&p); assert_eq!(third.all(), new.all());
    }

    #[test]
    fn a_server_that_fails_is_not_an_empty_one() {
        let (p, mut a, mut b) = (Pretend::new(true, true), device(), device());
        a.say("trip:1", "name", "X"); a.well(&p); b.say("trip:2", "name", "Y");
        for fails in ["PROPFIND", "GET", "PUT"] {
            p.state().fails = Some(fails.into()); assert!(b.round(&p).is_err(), "{fails}");
        }
        assert_eq!(p.state().files.len(), 1); p.state().fails = None;
        b.well(&p); a.well(&p); assert_eq!((a.all().len(), a.all()), (2, b.all()));
    }

    #[test]
    fn a_broken_file_costs_only_itself_and_is_tried_again() {
        let (p, mut a, mut b, mut c) = (Pretend::new(true, true), device(), device(), device());
        a.say("trip:1", "name", "X"); a.well(&p); b.say("trip:2", "name", "Y"); b.well(&p);
        a.say("trip:3", "name", "Z"); a.well(&p);
        let whole = p.state().files[&file(&a)].clone();
        let of_b = p.state().files[&file(&b)].0.clone(); // not in the loop's head: the lock would be held all along
        for bad in [whole.0[..whole.0.len() - 20].to_vec(), String::from_utf8(whole.0.clone()).unwrap().replacen("\"tripview\":1", "\"tripview\":99", 1).into_bytes(), b"<html>".to_vec(), vec![255, 0], of_b] {
            p.state().files.insert(file(&a), (bad, 50));
            let (_, t, _) = c.round(&p).unwrap();
            assert_eq!(t.iter().map(|t| format!("/dav/{}", t.file)).collect::<Vec<_>>(), [file(&a)]);
            assert!(c.store.get("trip:2").unwrap().is_some() && c.store.get("trip:3").unwrap().is_none());
        }
        // Its owner sees that it is not as it left it, and writes it again.
        a.well(&p); c.well(&p); assert!(c.store.get("trip:3").unwrap().is_some());
        // What is not ours in that folder is left alone.
        for n in ["notes.txt", "now.a (copy).jsonl", ".jsonl", "now..jsonl"] { p.state().files.insert(format!("/dav/records/{}", n.replace(' ', "%20")), (b"?".to_vec(), 1)); }
        c.well(&p);
    }

    #[test]
    fn documents_cut_short_or_damaged_are_never_taken_and_get_repaired() {
        let (p, mut a, mut b) = (Pretend::new(true, true), device(), device());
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
        assert_eq!(a.round(&p).unwrap().2.troubles[0].why, "damaged on this device"); assert!(!p.state().files.contains_key(&format!("/dav/files/{}", &big[5..])));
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
        let (p, mut a) = (Pretend::new(true, true), device());
        a.say("trip:1", "name", "X"); a.well(&p);
        let copy = |d: &Device| { let to = folder(); std::fs::create_dir_all(&to).unwrap(); copy_files(&d.folder, &to); Device { store: Store::open(&to.join("tripview.db")).unwrap(), files: Files::open(to.join("files")).unwrap(), folder: to } };
        let mut twin = copy(&a); let backup = copy(&a);
        assert_eq!(twin.store.device(), a.store.device());
        a.say("trip:2", "name", "From a"); twin.say("trip:3", "name", "From its twin");
        a.well(&p); twin.well(&p); a.well(&p); twin.well(&p);
        assert_eq!((a.all().len(), a.all()), (3, twin.all()));
        drop(a); let mut a = backup; a.well(&p); assert_eq!(a.all(), twin.all());
    }
    fn copy_files(from: &std::path::Path, to: &std::path::Path) { for f in std::fs::read_dir(from).unwrap().flatten().filter(|f| f.path().is_file()) { std::fs::copy(f.path(), to.join(f.file_name())).unwrap(); } }

    #[test]
    fn another_or_an_emptied_server_gets_everything() {
        let (p, q, mut a) = (Pretend::new(true, true), Pretend::new(true, true), device());
        a.say("trip:1", "name", "X"); a.add_file(b"paper"); a.well(&p); a.well(&q);
        assert_eq!(q.state().files.len(), 2);
        q.state().files.clear(); q.state().folders.retain(|f| f == "/dav/"); a.well(&q); assert_eq!(q.state().files.len(), 2);
    }

    /// Devices edit, delete, go away, lose the server half way, and come back in any order.
    #[test]
    fn devices_agree_whatever_happens() {
        for seed in 1..=12u64 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut roll = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 33) as usize % n };
            let p = Pretend::new(true, true); p.state().no_tags = seed % 3 == 0;
            let mut d = [device(), device(), device()];
            for step in 0..70 {
                let (i, r) = (roll(3), format!("trip:{}", roll(4)));
                match roll(12) {
                    0 => d[i].store.edit(|e| e.delete(&r)).unwrap(),
                    1 => d[i].store.edit(|e| e.restore(&r)).unwrap(),
                    2 => { d[i].add_file(format!("{seed} {step}").as_bytes()); }
                    3 | 4 => { d[i].well(&p); }
                    5 => { p.state().fails = Some(["PUT /dav/records", "GET", "PROPFIND", "PUT /dav/files"][roll(4)].into()); let _ = d[i].round(&p); p.state().fails = None }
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

    fn server(p: &Pretend) -> Server { Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap() }
    impl Device {
        /// A trip with a flight and its ticket.
        fn travel(&mut self, n: &str, start: &str, end: &str) -> String {
            let ticket = self.add_file(format!("ticket {n}").as_bytes()); let (t, f) = (format!("trip:{n}"), format!("flight:{n}"));
            for (k, v) in [("name", n), ("start", start), ("end", end)] { self.say(&t, k, v) }
            self.say(&f, "trip", t.as_str()); self.say(&f, &format!("files/{ticket}"), true); ticket
        }
        fn has(&self, r: &str) -> bool { self.store.get(r).unwrap().is_some() }
        fn held(&self) -> Vec<String> { self.store.held().unwrap().into_iter().collect() }
        fn free(&mut self, p: &Pretend) -> u64 { let s = server(p); let l = leaving(&mut self.store, &self.files, TODAY).unwrap(); let l = wait(verify(&s, l)).unwrap(); free(&mut self.store, &self.files, s.url(), l, TODAY).unwrap() }
    }

    #[test]
    fn a_new_device_gets_what_is_to_come_and_the_rest_when_it_is_opened() {
        let (p, mut a, mut b) = (Pretend::new(true, true), device(), device());
        let (old, new) = (a.travel("old", "2024-05-01", "2024-05-03"), a.travel("new", "2030-03-01", "2030-03-08")); a.travel("older", "2019-05-01", "2019-05-03");
        a.say("flight:board-SN1-2029-12-28-LIN", "number", "SN1"); a.say("place:LIN", "code", "LIN");
        a.well(&p); b.well(&p);
        assert!(b.has("trip:new") && b.has("flight:new") && b.has("place:LIN") && b.files.size(&new).is_some());
        assert!(!b.has("trip:old") && !b.has("flight:old") && !b.has(&old) && b.files.size(&old).is_none() && !b.has("flight:board-SN1-2029-12-28-LIN"));
        assert_eq!(Seen::load(&b.store, server(&p).url()).unwrap().there, ["2019", "2024", "LIN-2029-12", "now"].map(String::from).into());
        // One year is opened: only that comes, and its document once it is looked at.
        b.store.hold("2024").unwrap(); p.state().asked.clear(); b.well(&p);
        assert!(b.has("trip:old") && b.has("flight:old") && !b.has("trip:older") && b.files.size(&old).is_none());
        assert!(!p.state().asked.iter().any(|q| q.starts_with("GET") && (q.contains("2019") || q.contains("now"))), "{:?}", p.state().asked);
        assert_eq!(wait(fetch(&server(&p), &b.files, std::slice::from_ref(&old))), (1, vec![])); assert!(b.files.size(&old).is_some());
        // Changed there, it reaches the first one, and only that year is written.
        b.say("flight:old", "seat", "12A"); p.state().asked.clear(); b.well(&p);
        assert_eq!(p.state().asked.iter().filter(|q| q.starts_with("PUT")).map(|q| q.split('.').next().unwrap().to_string()).collect::<Vec<_>>(), ["PUT /dav/records/2024"]);
        a.well(&p); assert_eq!(a.store.get("flight:old").unwrap().unwrap().text("seat"), Some("12A"));
        // And one that keeps everything.
        let mut c = device(); c.store.keep_all(true).unwrap(); c.well(&p); c.well(&p);
        assert_eq!((c.all(), c.files.size(&old).is_some()), (a.all(), true));
    }

    #[test]
    fn what_moves_to_another_year_is_heard_of_by_who_held_the_old_one() {
        let (p, mut a, mut b, mut c) = (Pretend::new(true, true), device(), device(), device());
        a.travel("x", "2024-05-01", "2024-05-03"); a.travel("y", "2030-03-01", "2030-03-08"); a.well(&p);
        b.well(&p); b.store.hold("2024").unwrap(); b.well(&p); c.well(&p);
        a.say("trip:x", "start", "2025-05-01"); a.say("trip:x", "end", "2025-05-03"); a.say("flight:x", "seat", "1A");
        a.say("trip:y", "start", "2023-03-01"); a.say("trip:y", "end", "2023-03-08"); a.say("flight:y", "seat", "2B");
        a.well(&p); for _ in 0..2 { b.well(&p); c.well(&p); }
        assert_eq!((b.held(), b.store.get("flight:x").unwrap().unwrap().text("seat")), (vec!["2023".into(), "2024".into(), "2025".into()], Some("1A")));
        // This one knew the trip that was still to come, but never the other.
        assert_eq!((c.held(), c.store.get("flight:y").unwrap().unwrap().text("seat"), c.has("trip:x")), (vec!["2023".into()], Some("2B"), false));
        // One that comes only now knows neither, and holds nothing.
        let mut d = device(); d.well(&p); d.well(&p); assert!(d.held().is_empty() && !d.has("trip:x") && !d.has("trip:y") && !d.has("flight:y"));
    }

    #[test]
    fn a_trip_that_is_over_goes_into_its_year_by_itself() {
        let (p, mut a) = (Pretend::new(true, true), device());
        a.travel("x", "2029-12-25", "2029-12-30"); a.well(&p); assert!(a.held().is_empty());
        let homes = a.store.settle(TODAY.saturating_add(jiff::Span::new().days(30)), &BTreeSet::new()).unwrap();
        assert_eq!((homes["flight:x"].iter().map(String::as_str).collect::<Vec<_>>(), a.held()), (vec!["2029"], vec!["2029".to_string()]));
    }

    #[test]
    fn room_is_made_only_for_what_the_server_has() {
        let (p, mut a) = (Pretend::new(true, true), device());
        let (old, new) = (a.travel("old", "2024-05-01", "2024-05-03"), a.travel("new", "2030-03-01", "2030-03-08")); let (lost, spoiled) = (a.travel("lost", "2023-05-01", "2023-05-03"), a.travel("spoiled", "2022-05-01", "2022-05-03"));
        // Nothing was sent yet: nothing goes.
        assert_eq!((a.free(&p), a.all().len() > 10, a.files.size(&old).is_some()), (0, true, true));
        a.well(&p); let before = a.all();
        p.state().files.remove(&format!("/dav/files/{}", &lost[5..])); let path = format!("/dav/{}", path_of("2022", a.store.device())); p.state().files.insert(path.clone(), (b"half".to_vec(), 77));
        assert!(a.free(&p) > 0);
        assert!(!a.has("trip:old") && !a.has("flight:old") && a.files.size(&old).is_none() && a.has("trip:new") && a.files.size(&new).is_some() && a.has("trip:spoiled") && a.files.size(&lost).is_some());
        // What went is not deleted for the others, and does not come back by itself.
        a.say("trip:new", "note", "x"); a.well(&p); a.well(&p); assert!(!a.has("trip:old") && a.held() == ["2022"]);
        let mut b = device(); b.store.keep_all(true).unwrap(); b.well(&p); b.well(&p); assert!(b.has("trip:old") && b.has("trip:lost") && b.has("trip:spoiled"));
        // Opened again, it is as it was.
        for y in ["2023", "2024"] { a.store.hold(y).unwrap() } a.well(&p); a.store.edit(|e| e.set("trip:new", "note", Value::Null)).unwrap();
        assert_eq!(a.all().iter().filter(|e| e.field != "note").cloned().collect::<Vec<_>>(), before); let _ = spoiled;
    }

    /// The file of a version before the parcels, in which everything is.
    #[test]
    fn what_an_older_version_left_is_taken_in_once() {
        let (p, mut old, mut new, mut mine) = (Pretend::new(true, true), device(), device(), device());
        old.travel("x", "2024-05-01", "2024-05-03"); old.travel("y", "2030-03-01", "2030-03-08");
        let text = tripview_core::sync::write(&old.store).unwrap();
        p.state().folders.insert("/dav/sync/".into()); p.state().files.insert(format!("/dav/sync/{}.jsonl", old.store.device()), (text.into_bytes(), 5));
        new.well(&p); assert!(new.has("trip:y") && !new.has("trip:x"));
        // One that knew all of it goes on holding it.
        mine.store.merge(&old.all()).unwrap(); mine.say("trip:x", "note", "here"); mine.well(&p); assert_eq!(mine.held(), ["2024"]);
        // Updated, the old one writes parcels, and what it does later is heard.
        old.well(&p); old.say("flight:x", "seat", "3C"); old.well(&p); mine.well(&p);
        assert_eq!((mine.store.get("flight:x").unwrap().unwrap().text("seat"), mine.all()), (Some("3C"), { old.well(&p); old.all() }));
    }

    /// Devices that hold different years, edit, move, delete and make room: whoever opens everything at the end sees the same, and nothing is lost.
    #[test]
    fn devices_that_hold_different_things_agree_in_the_end() {
        for seed in 1..=10u64 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut roll = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 33) as usize % n };
            let p = Pretend::new(true, true); p.state().no_tags = seed % 3 == 0;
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
        p.state().folders.insert("/dav/sync/".into());
        for f in ["files/abc".to_string(), format!("sync/{}.jsonl", a.store.device()), "sync/ffff.jsonl".into(), "tripview-test-1".into(), "notes.txt".into()] { p.state().files.insert(format!("/dav/{f}"), (b"{}".to_vec(), 1)); }
        let all = wait(litter(&s, &[id].into(), now)).unwrap();
        let mut gone: Vec<_> = all.iter().filter(|x| !x.2.starts_with("KEPT")).map(|x| x.0.split('/').next().unwrap()).collect(); gone.sort();
        assert_eq!((gone, all.len()), (vec!["files", "sync", "taken", "tripview-test-1"], 6), "{all:?}");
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
    /// `TRIP_COPY=folder`, with a copy of real data that may be changed: it is split, a new device gets what is to come, and with every year opened all is there again.
    #[test]
    #[ignore = "needs a copy of real data"]
    fn a_copy_of_real_data_is_split_and_comes_back_whole() {
        let folder = PathBuf::from(std::env::var("TRIP_COPY").unwrap()); let today = jiff::ZonedDateTime::now().date();
        let p = Pretend::new(true, true); let s = server(&p); let url = s.url().to_string();
        let round = |d: &mut Device| for _ in 0..3 {
            let pulled = wait(pull(&s, want(&mut d.store, &url, true, today).unwrap())).unwrap();
            let t = take_in(&mut d.store, &url, pulled, today).unwrap(); assert!(t.troubles.is_empty(), "{:?}", t.troubles);
            let data = crate::data::Data::from(&d.store, d.folder.clone()).unwrap();
            let whole = here(&d.store).unwrap(); crate::years::keep(&mut d.store, &data, &whole, today).unwrap();
            let sent_ = wait(push(&s, pack(&mut d.store, &url, true, today).unwrap(), &d.files)).unwrap(); assert!(sent_.troubles.is_empty(), "{:?}", sent_.troubles); sent(&d.store, &url, &sent_).unwrap();
        };
        let open = |f: PathBuf| Device { store: Store::open(&f.join("tripview.db")).unwrap(), files: Files::open(f.join("files")).unwrap(), folder: f };
        let mut a = open(folder); let before = a.all(); round(&mut a);
        let all = a.all(); let has: std::collections::HashMap<_, _> = all.iter().map(|e| ((&e.record, &e.field), e)).collect(); assert!(before.iter().all(|e| has.get(&(&e.record, &e.field)) == Some(&e)), "nothing was lost");
        for (path, (b, _)) in p.state().files.iter().filter(|f| !f.0.contains("/files/")) { println!("{:>7} KB  {}", b.len() / 1024 + 1, path.split('/').next_back().unwrap().split('.').next().unwrap()) }
        let mut b = device(); round(&mut b);
        let count = |d: &Device| { let x = crate::data::Data::from(&d.store, d.folder.clone()).unwrap(); let c = x.count(tripview_core::kinds::ME, today); (x.trips.len(), c.trips, c.flights, c.airports, c.airlines, c.km.round() as i64 / 100) };
        println!("whole: {} fields, {} documents; new device: {} fields, {} documents, holds {:?}", all.len(), a.store.all("file").unwrap().iter().filter(|f| a.files.size(&f.id).is_some()).count(), b.all().len(), b.store.all("file").unwrap().iter().filter(|f| b.files.size(&f.id).is_some()).count(), b.held());
        println!("counts {:?} and {:?}", count(&a), count(&b)); assert_eq!(count(&a), count(&b));
        for y in Seen::load(&b.store, &url).unwrap().there { b.store.hold(&y).unwrap() } round(&mut b);
        assert!(b.all() == all, "with every year opened it is the same"); b.store.keep_all(true).unwrap(); round(&mut b);
        assert!(a.store.all("file").unwrap().iter().all(|f| a.files.size(&f.id) == b.files.size(&f.id)));
        // And the first one makes room, and gets it back.
        let l = leaving(&mut a.store, &a.files, today).unwrap(); let l = wait(verify(&s, l)).unwrap(); let bytes = free(&mut a.store, &a.files, &url, l, today).unwrap();
        println!("room made: {} KB, {} fields left", bytes / 1024, a.all().len()); assert_eq!(count(&a), count(&b));
        a.store.keep_all(true).unwrap(); round(&mut a); assert!(a.all() == b.all());
        std::mem::forget(a);
    }
}
