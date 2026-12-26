//! One round of sync, in steps, because the store stays with the interface while the network is asked elsewhere:
//! `pull` what the others wrote, `take_in` that, `pack` what this device knows, `push` it, and note what was `sent`.
//! It knows nothing of kinds and fields, so new ones need no change here.
use crate::dav::{Problem, Server};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}};
use tripview_core::{Entry, Files, Store};

const RECORDS: &str = "sync";
const FILES: &str = "files";
const TAKEN: &str = "taken";

/// What this device remembers of the server. All of it may be forgotten: then more is asked than needed, and nothing is lost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    /// The tag each device's file had when it was last taken in.
    tags: BTreeMap<String, String>,
    /// What our own file holds there.
    mine: Option<String>,
}
impl Seen {
    pub fn load(store: &Store, url: &str) -> Result<Self> {
        let v: Value = store.here("dav_seen")?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if v["at"] != url { return Ok(Self::default()) } // another server knows other things
        let tags = v["tags"].as_object().into_iter().flatten().filter_map(|(k, t)| Some((k.clone(), t.as_str()?.to_string()))).collect();
        Ok(Self { tags, mine: v["mine"].as_str().map(Into::into) })
    }
    fn save(&self, store: &Store, url: &str) -> Result<()> { store.set_here("dav_seen", &json!({ "at": url, "tags": self.tags, "mine": self.mine }).to_string()) }
}

/// Something that went wrong with one file, and did not stop the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble { pub file: String, pub why: String }

fn print(bytes: &[u8]) -> String { let mut h = DefaultHasher::new(); bytes.hash(&mut h); format!("{:016x}", h.finish()) }
fn name_of(device: &str) -> String { format!("{device}.jsonl") }
fn device_of(name: &str) -> Option<&str> { name.strip_suffix(".jsonl").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_alphanumeric())) }

struct Theirs { name: String, tag: Option<String>, print: String, entries: Result<Vec<Entry>> }
pub struct Pulled { theirs: Vec<Theirs>, listed: BTreeSet<String> }
impl Pulled {
    /// How many meet there, this one too, though its file may be yet to come.
    pub fn devices(&self, own: &str) -> usize { self.listed.len() + !self.listed.contains(&name_of(own)) as usize }
    /// Nothing changed on the server, and our own file is there.
    pub fn quiet(&self, device: &str) -> bool { self.theirs.is_empty() && self.listed.contains(&name_of(device)) }
}

#[derive(Debug, Default)]
pub struct Taken { /// The records that changed.
    pub changed: BTreeSet<String>, pub troubles: Vec<Trouble>, /// Trips deleted on one device while something in them was edited on another.
    pub back: BTreeSet<String> }

fn open(name: &str, bytes: &[u8]) -> Result<Vec<Entry>> {
    let (device, all) = tripview_core::sync::read(std::str::from_utf8(bytes)?)?;
    ensure!(device_of(name) == Some(&device), "it says it is from {device}");
    Ok(all)
}

/// Every device's file that changed since it was last taken in.
/// Our own is one of them: after a backup was put back, or when the folder was copied to a second computer, it knows more than we do.
pub async fn pull(server: &Server, seen: Seen) -> Result<Pulled, Problem> {
    let mut out = Pulled { theirs: vec![], listed: BTreeSet::new() };
    for f in server.list(RECORDS).await?.unwrap_or_default().into_iter().filter(|f| device_of(&f.name).is_some()) {
        out.listed.insert(f.name.clone());
        if f.tag.is_some() && f.tag.as_ref() == seen.tags.get(&f.name) { continue }
        // Gone since it was listed: as if it had not been there.
        let Some(bytes) = server.read(&format!("{RECORDS}/{}", f.name)).await? else { out.listed.remove(&f.name); continue };
        out.theirs.push(Theirs { entries: open(&f.name, &bytes), print: print(&bytes), name: f.name, tag: f.tag });
    }
    Ok(out)
}

/// A file that cannot be understood costs what is new in it, and is tried again next time.
pub fn take_in(store: &mut Store, url: &str, pulled: Pulled) -> Result<Taken> {
    let (before, own) = (Seen::load(store, url)?, name_of(store.device()));
    let (mut seen, mut changed, mut troubles) = (before.clone(), BTreeSet::new(), vec![]);
    seen.tags.retain(|name, _| pulled.listed.contains(name));
    if !pulled.listed.contains(&own) { seen.mine = None }
    for t in pulled.theirs {
        if t.name == own { seen.mine = Some(t.print) }
        match t.entries.and_then(|e| store.merge(&e)) {
            Ok(c) => { changed.extend(c); match t.tag { Some(tag) => { seen.tags.insert(t.name, tag); } None => { seen.tags.remove(&t.name); } } }
            // Our own is about to be written anew.
            Err(_) if t.name == own => { seen.tags.remove(&t.name); }
            Err(e) => troubles.push(Trouble { file: t.name, why: format!("{e:#}") }),
        }
    }
    if seen != before { seen.save(store, url)? }
    let back = store.bring_back()?;
    changed.extend(back.iter().cloned());
    Ok(Taken { changed, troubles, back })
}

pub struct Pack { name: String, text: String, needed: bool, files: BTreeSet<String> }

/// Everything this device knows, and which documents belong to it.
pub fn pack(store: &Store, url: &str) -> Result<Pack> {
    let text = tripview_core::sync::write(store)?;
    let needed = Seen::load(store, url)?.mine != Some(print(text.as_bytes()));
    Ok(Pack { name: name_of(store.device()), text, needed, files: store.all("file")?.into_iter().map(|r| r.id).collect() })
}

#[derive(Debug, Default)]
pub struct Sent { mine: Option<(String, String, Option<String>)>, pub files_up: usize, pub files_down: usize, /// Documents that no one has sent yet.
    pub awaited: usize, pub troubles: Vec<Trouble> }

/// Our file first, for it matters most. Then the documents either side lacks: one that fails does not hold up the others.
pub async fn push(server: &Server, pack: Pack, here: &Files) -> Result<Sent, Problem> {
    let mut out = Sent::default();
    if pack.needed {
        server.make_folder(RECORDS).await?;
        let print = print(pack.text.as_bytes());
        let tag = server.write(&format!("{RECORDS}/{}", pack.name), pack.text.into_bytes()).await?;
        out.mine = Some((pack.name, print, tag));
    }
    if pack.files.is_empty() { return Ok(out) }
    let there = match server.list(FILES).await {
        Ok(Some(l)) => l,
        Ok(None) => match server.make_folder(FILES).await { Ok(()) => vec![], Err(p) => { out.troubles.push(Trouble { file: FILES.into(), why: why(p) }); return Ok(out) } },
        Err(p) => { out.troubles.push(Trouble { file: FILES.into(), why: why(p) }); return Ok(out) }
    };
    let there: BTreeMap<String, Option<u64>> = there.into_iter().map(|f| (format!("file:{}", f.name), f.size)).collect();
    for id in &pack.files {
        let path = format!("{FILES}/{}", id.trim_start_matches("file:"));
        let done = match (here.size(id), there.get(id)) {
            // Another size: it was cut short on its way.
            (Some(size), at) if at.is_none_or(|a| a.is_some_and(|a| a != size)) => up(server, here, id, &path).await.map(|_| out.files_up += 1),
            (None, Some(_)) => down(server, here, id, &path).await.map(|_| out.files_down += 1),
            (None, None) => { out.awaited += 1; Ok(()) }
            _ => Ok(()),
        };
        if let Err(why) = done { out.troubles.push(Trouble { file: id.clone(), why }) }
    }
    Ok(out)
}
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

/// Only what has truly arrived is noted.
pub fn sent(store: &Store, url: &str, s: &Sent) -> Result<()> {
    let Some((name, print, tag)) = &s.mine else { return Ok(()) };
    let mut seen = Seen::load(store, url)?;
    seen.mine = Some(print.clone());
    // Without a tag we read our own file once more next time.
    match tag { Some(t) => { seen.tags.insert(name.clone(), t.clone()); } None => { seen.tags.remove(name); } }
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
            let pulled = rt.block_on(pull(&server, Seen::load(&self.store, &url).unwrap()))?;
            let Taken { changed, troubles, .. } = take_in(&mut self.store, &url, pulled).unwrap();
            let s = rt.block_on(push(&server, pack(&self.store, &url).unwrap(), &self.files))?;
            sent(&self.store, &url, &s).unwrap();
            Ok((changed, troubles, s))
        }
        fn well(&mut self, p: &Pretend) -> BTreeSet<String> { let (c, t, s) = self.round(p).unwrap(); assert!(t.is_empty() && s.troubles.is_empty(), "{t:?} {:?}", s.troubles); c }
    }
    fn file(d: &Device) -> String { format!("/dav/sync/{}.jsonl", d.store.device()) }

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
            assert_eq!(t.iter().map(|t| format!("/dav/sync/{}", t.file)).collect::<Vec<_>>(), [file(&a)]);
            assert!(c.store.get("trip:2").unwrap().is_some() && c.store.get("trip:3").unwrap().is_none());
        }
        // Its owner sees that it is not as it left it, and writes it again.
        a.well(&p); c.well(&p); assert!(c.store.get("trip:3").unwrap().is_some());
        // What is not ours in that folder is left alone.
        for n in ["notes.txt", "a (copy).jsonl", ".jsonl"] { p.state().files.insert(format!("/dav/sync/{}", n.replace(' ', "%20")), (b"?".to_vec(), 1)); }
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
                    5 => { p.state().fails = Some(["PUT /dav/sync", "GET", "PROPFIND", "PUT /dav/files"][roll(4)].into()); let _ = d[i].round(&p); p.state().fails = None }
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
}
