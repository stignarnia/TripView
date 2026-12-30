//! All the data in one zip, and back. In it everything lies as on the server: `records/`, `looked/`, `sync/` and `files/`, so it could be unpacked onto one.
//! What this device holds is taken from here, and the rest from the server, without keeping it here. Without a server it is what is here.
//! What should be in it and could not be had is named in `about.json`, and said.
use crate::{dav::{Problem, Server}, sync::{BEFORE, FILES, LOOKED, RECORDS, open, path_of, read_path}, words::t};
use anyhow::{Context, Result, ensure};
use jiff::civil::Date;
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs::File, io::{Read, Write}, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicUsize, Ordering::Relaxed}}};
use tripview_core::{Entry, Files, Store, parcels::NOW};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const ABOUT: &str = "about.json";
/// Nothing in it is larger. One that says so is not ours.
const MOST: u64 = 1 << 30;

/// How far it is: of how many files, how many are in.
#[derive(Clone, Default)]
pub struct Far(Arc<(AtomicUsize, AtomicUsize)>);
impl Far { pub fn now(&self) -> (usize, usize) { (self.0.0.load(Relaxed), self.0.1.load(Relaxed)) } }

/// What this device puts into it.
pub struct Local { device: String, /** By the path each has on a server. */ texts: BTreeMap<String, Vec<Entry>>, /** What is known of documents, here and then there. */ papers: Vec<Entry>, /** The years that are over, held here or not. */ years: Vec<String>, files: PathBuf }
pub fn local(store: &mut Store, folder: &Path, today: Date) -> Result<Local> {
    let homes = store.settle(today, &BTreeSet::new())?;
    let (held, device) = (store.held()?, store.device().to_string());
    let mut texts: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    for e in store.entries()? {
        let mut at: Vec<&str> = homes.get(&e.record).into_iter().flatten().map(String::as_str).filter(|p| *p == NOW || held.contains(*p)).collect();
        if at.is_empty() { at.push(NOW) }
        for p in at { texts.entry(path_of(p, &device)).or_default().push(e.clone()) }
    }
    let papers = texts.values().flatten().filter(|e| e.record.starts_with("file:")).cloned().collect();
    let years = store.all("year")?.into_iter().map(|r| r.id.trim_start_matches("year:").to_string()).collect();
    Ok(Local { device, texts, papers, years, files: folder.join("files") })
}

/// What came of it: how large it is, and what is not in it.
#[derive(Debug, Default, PartialEq)]
pub struct Made { pub size: u64, /** Documents that are nowhere, neither here nor there. */ pub documents: usize, /** Years whose trips are nowhere. */ pub years: Vec<String>, /** Files of the server that did not come, and why. */ pub troubles: Vec<String>, /** The server could not be asked. */ pub unreached: Option<String> }

fn said(p: &Problem) -> String { format!("{} {}", t(p.0), p.1).trim().into() }
fn by_field(all: Vec<Entry>) -> BTreeMap<(String, String), Entry> {
    let mut out: BTreeMap<(String, String), Entry> = BTreeMap::new();
    for e in all {
        let k = (e.record.clone(), e.field.clone());
        // As in `Store::merge`.
        if out.get(&k).is_none_or(|o| (&e.stamp, e.value.to_string()) > (&o.stamp, o.value.to_string())) { out.insert(k, e); }
    }
    out
}

/// Writes it. The server's files go in as they are, each device's own, but for ours: there, what is here and what is there are laid together.
pub async fn write(server: Option<&Server>, mut mine: Local, to: &Path, far: &Far, now: jiff::ZonedDateTime) -> Result<Made> {
    let files = Files::open(mine.files.clone())?;
    let mut made = Made::default();
    let mut there: Vec<(String, String)> = vec![];
    if let Some(s) = server {
        for folder in [RECORDS, LOOKED, BEFORE, FILES] {
            match s.list(folder).await { Ok(l) => there.extend(l.into_iter().flatten().map(|f| (folder.to_string(), f.name))), Err(p) => { made.unreached = Some(if p.1.is_empty() || p.0 != "The server cannot be reached." { said(&p) } else { p.1 }); there.clear(); break } }
        }
    }
    let here: BTreeSet<String> = std::fs::read_dir(&mine.files)?.flatten().map(|f| format!("file:{}", f.file_name().to_string_lossy())).filter(|i| files.size(i).is_some()).collect();
    let away: Vec<String> = there.iter().filter(|f| f.0 != FILES || !here.contains(&format!("file:{}", f.1))).map(|f| format!("{}/{}", f.0, f.1)).collect();
    far.0.1.store(here.len() + away.len() + mine.texts.len(), Relaxed);
    let step = || { far.0.0.fetch_add(1, Relaxed); };

    let mut zip = ZipWriter::new(File::create(to).with_context(|| format!("creating {}", to.display()))?);
    let time = zip::DateTime::try_from(now.datetime()).unwrap_or_default();
    let how = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).last_modified_time(time);
    let mut have = here.clone();
    let mut parcels: BTreeSet<String> = mine.texts.keys().filter_map(|p| Some(read_path(p)?.0?.to_string())).collect();
    for path in &away {
        step();
        let bytes = match server.context("no server")?.read(path).await {
            Ok(Some(b)) => b,
            Ok(None) => continue, // gone since it was listed
            Err(p) => { made.troubles.push(format!("{path}: {}", said(&p))); continue }
        };
        if let Some(name) = path.strip_prefix(FILES).and_then(|p| p.strip_prefix('/')) {
            // A name that is no hash is not a document of ours. One that does not hold what its name says is damaged.
            let id = format!("file:{name}");
            if name.len() != 64 { continue }
            if Files::id_of(&bytes) != id { made.troubles.push(format!("{path}: damaged on the server")); continue }
            have.insert(id);
        } else {
            let Some((parcel, device)) = read_path(path) else { continue };
            match open(path, &bytes) {
                Ok(all) => {
                    parcels.extend(parcel.map(String::from));
                    mine.papers.extend(all.iter().filter(|e| e.record.starts_with("file:")).cloned());
                    if device == mine.device { mine.texts.entry(path.clone()).or_default().extend(all); continue }
                }
                Err(e) => made.troubles.push(format!("{path}: {e:#}")),
            }
        }
        zip.start_file(path.as_str(), how)?; zip.write_all(&bytes)?;
    }
    for (path, all) in std::mem::take(&mut mine.texts) {
        step();
        let all = by_field(all);
        zip.start_file(path, how)?; zip.write_all(tripview_core::sync::write_some(&mine.device, &all.values().collect::<Vec<_>>())?.as_bytes())?;
    }
    for id in &here {
        step();
        let Some(bytes) = files.get(id)? else { continue };
        zip.start_file(format!("{FILES}/{}", id.trim_start_matches("file:")), how)?; zip.write_all(&bytes)?;
    }
    // Those that another device deleted since are not missing.
    let mut known = Store::in_memory()?; known.merge(&mine.papers)?;
    made.documents = known.all("file")?.iter().filter(|d| !have.contains(&d.id)).count();
    made.years = mine.years.iter().filter(|y| !parcels.contains(*y)).cloned().collect();
    zip.start_file(ABOUT, how)?;
    zip.write_all(serde_json::to_string_pretty(&json!({ "tripview_export": 1, "made": now.strftime("%Y-%m-%d %H:%M").to_string(), "documents_missing": made.documents, "years_missing": made.years, "not_read": made.troubles, "server_not_reached": made.unreached }))?.as_bytes())?;
    zip.finish()?.sync_all()?;
    made.size = std::fs::metadata(to)?.len();
    Ok(made)
}

/// What such a file holds, before anything of it is taken in.
#[derive(Debug, Default)]
pub struct Found { pub path: PathBuf, pub entries: Vec<Entry>, /** Trips, flights and documents. */ pub counts: [usize; 3], pub made: Option<String>, /** What of it cannot be read. */ pub troubles: Vec<String> }
/// "records/2024.abc.jsonl", whatever folder it was packed in.
fn end_of(name: &str) -> Option<String> { let mut p = name.rsplit('/'); let (file, folder) = (p.next()?, p.next()?); (!file.is_empty()).then(|| format!("{folder}/{file}")) }
fn bytes_of(zip: &mut ZipArchive<File>, n: usize) -> Result<Vec<u8>> {
    let f = zip.by_index(n)?; ensure!(f.size() <= MOST, "too large");
    let mut out = vec![]; f.take(MOST).read_to_end(&mut out)?; Ok(out)
}
pub fn look(path: &Path) -> Result<Found> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    let mut out = Found { path: path.into(), ..Default::default() };
    let mut all = vec![];
    for n in 0..zip.len() {
        let name = zip.by_index_raw(n)?.name()?.to_string();
        if name.rsplit('/').next() == Some(ABOUT) { out.made = serde_json::from_slice::<Value>(&bytes_of(&mut zip, n)?).ok().and_then(|v| Some(v["made"].as_str()?.to_string())); continue }
        let Some(at) = end_of(&name) else { continue };
        if at.strip_prefix("files/").is_some_and(|h| h.len() == 64) { out.counts[2] += 1 }
        if read_path(&at).is_none() { continue }
        match bytes_of(&mut zip, n).and_then(|b| open(&at, &b)) { Ok(e) => all.extend(e), Err(e) => out.troubles.push(format!("{at}: {e:#}")) }
    }
    ensure!(!all.is_empty(), "{}", out.troubles.first().map_or("nothing of TripView is in it", |t| t));
    out.entries = by_field(all).into_values().collect();
    let mut store = Store::in_memory()?; store.merge(&out.entries)?;
    out.counts = [store.all("trip")?.len(), store.all("flight")?.len(), out.counts[2]];
    Ok(out)
}
/// How many of its records say something that is newer than what is here, or not here at all.
pub fn news(store: &Store, found: &Found) -> Result<usize> {
    let here = store.entries()?;
    let here: HashMap<(&str, &str), &Entry> = here.iter().map(|e| ((e.record.as_str(), e.field.as_str()), e)).collect();
    Ok(found.entries.iter().filter(|e| here.get(&(e.record.as_str(), e.field.as_str())).is_none_or(|h| (&e.stamp, e.value.to_string()) > (&h.stamp, h.value.to_string()))).map(|e| &e.record).collect::<BTreeSet<_>>().len())
}
/// Puts its documents among those here. How many are new, and what is damaged.
pub fn documents(found: &Path, files: &Files) -> Result<(usize, Vec<String>)> {
    let mut zip = ZipArchive::new(File::open(found)?)?;
    let (mut came, mut bad) = (0, vec![]);
    for n in 0..zip.len() {
        let name = zip.by_index_raw(n)?.name()?.to_string();
        let Some(id) = end_of(&name).and_then(|e| Some(format!("file:{}", e.strip_prefix("files/").filter(|h| h.len() == 64)?))) else { continue };
        if files.size(&id).is_some() { continue }
        match bytes_of(&mut zip, n) { Ok(b) if Files::id_of(&b) == id => { files.put(&b)?; came += 1 } _ => bad.push(name) }
    }
    Ok((came, bad))
}
/// Field by field the newest counts, as when devices meet. All of it stays on this device, and goes to the others with the next round.
pub fn take_in(store: &mut Store, entries: &[Entry], today: Date) -> Result<usize> {
    let mut changed = store.merge(entries)?;
    changed.extend(store.bring_back()?);
    store.settle(today, &BTreeSet::new())?;
    Ok(changed.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dav::{address, pretend::Pretend}, sync};
    const TODAY: Date = jiff::civil::date(2030, 6, 1);
    struct Device { store: Store, folder: PathBuf }
    impl Drop for Device { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.folder); } }
    fn device() -> Device { let folder = std::env::temp_dir().join(tripview_core::new_id("tripview-export").unwrap().replace(':', "-")); std::fs::create_dir_all(&folder).unwrap(); Device { store: Store::open(&folder.join("tripview.db")).unwrap(), folder } }
    fn wait<T>(f: impl Future<Output = T>) -> T { tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(f) }
    impl Device {
        fn files(&self) -> Files { Files::open(self.folder.join("files")).unwrap() }
        fn trip(&mut self, id: &str, day: &str) -> String {
            let paper = self.files().put(id.as_bytes()).unwrap();
            self.store.edit(|e| { e.set(&format!("trip:{id}"), "start", day)?; e.set(&format!("trip:{id}"), "end", day)?; e.set(&format!("flight:{id}"), "trip", format!("trip:{id}"))?; e.set(&format!("flight:{id}"), &format!("files/{paper}"), true)?; e.set(&paper, "name", "A paper") }).unwrap();
            paper
        }
        fn round(&mut self, s: &Server) {
            for _ in 0..3 {
                let pulled = wait(sync::pull(s, sync::want(&mut self.store, s.url(), true, TODAY).unwrap())).unwrap();
                sync::take_in(&mut self.store, s.url(), pulled, TODAY).unwrap();
                let sent = wait(sync::push(s, sync::pack(&mut self.store, s.url(), true, TODAY).unwrap(), &self.files())).unwrap();
                sync::sent(&self.store, s.url(), &sent).unwrap();
            }
        }
        fn export(&mut self, s: Option<&Server>) -> (PathBuf, Made) {
            let to = self.folder.join("all.zip"); let l = local(&mut self.store, &self.folder, TODAY).unwrap();
            let made = wait(write(s, l, &to, &Far::default(), jiff::ZonedDateTime::now())).unwrap(); (to, made)
        }
        fn import(&mut self, zip: &Path) -> Found { let f = look(zip).unwrap(); documents(zip, &self.files()).unwrap(); take_in(&mut self.store, &f.entries, TODAY).unwrap(); f }
    }
    #[test]
    fn without_a_server_all_that_is_here_goes_out_and_comes_back() {
        let (mut a, mut b) = (device(), device());
        let papers = [a.trip("old", "2024-05-01"), a.trip("new", "2030-07-01"), a.trip("gone", "2029-07-01")];
        a.store.edit(|e| { e.set("setting:x", "value", "1")?; e.delete("trip:gone") }).unwrap();
        let (zip, made) = a.export(None);
        assert_eq!((made.documents, made.troubles.len(), &made.unreached), (0, 0, &None));
        let f = b.import(&zip);
        assert_eq!((f.counts[2], f.troubles.len()), (3, 0)); assert!(f.made.is_some());
        assert_eq!(b.store.entries().unwrap(), a.store.entries().unwrap());
        assert!(papers.iter().all(|p| b.files().size(p).is_some()));
        assert_eq!(news(&b.store, &f).unwrap(), 0);
    }
    #[test]
    fn what_only_the_server_has_is_in_it_and_does_not_stay_here() {
        let p = Pretend::new(true, true); let s = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap();
        let (mut a, mut b, mut c) = (device(), device(), device());
        let paper = a.trip("old", "2024-05-01"); a.trip("new", "2030-07-01"); a.round(&s); b.round(&s);
        assert!(b.store.get("trip:old").unwrap().is_none());
        let (zip, made) = b.export(Some(&s));
        assert_eq!((made.documents, made.troubles.len()), (0, 0), "{made:?}");
        assert!(b.store.get("trip:old").unwrap().is_none() && b.files().size(&paper).is_none());
        c.import(&zip);
        assert_eq!(c.store.entries().unwrap(), a.store.entries().unwrap()); assert!(c.files().size(&paper).is_some());
        // One that was deleted meanwhile is not missing.
        a.files().remove(&paper).unwrap(); a.store.edit(|e| e.delete(&paper)).unwrap(); a.round(&s); p.state().files.retain(|f, _| !f.contains("/files/") || !f.ends_with(paper.trim_start_matches("file:")));
        assert_eq!(b.export(Some(&s)).1.documents, 0);
        // Without it, or where it cannot be reached, what is missing is told.
        b.store.edit(|e| e.set("year:2024", "trips", 1)).unwrap();
        let (_, made) = b.export(None); assert_eq!((made.years, made.unreached), (vec!["2024".to_string()], None));
        let nobody = Server::new(address("http://127.0.0.1:1/dav").unwrap(), "ann", "secret").unwrap();
        let (_, made) = b.export(Some(&nobody)); assert!(made.unreached.is_some() && made.years == ["2024"]);
    }
    #[test]
    fn what_was_changed_since_stays() {
        let mut a = device(); a.trip("x", "2030-07-01"); a.store.edit(|e| e.set("trip:x", "name", "Before")).unwrap();
        let (zip, _) = a.export(None);
        a.store.edit(|e| { e.set("trip:x", "name", "After")?; e.delete("flight:x") }).unwrap();
        let now = a.store.entries().unwrap(); a.import(&zip); assert_eq!(a.store.entries().unwrap(), now);
    }
    #[test]
    fn another_zip_is_refused() {
        let a = device(); let to = a.folder.join("x.zip");
        let mut z = ZipWriter::new(File::create(&to).unwrap()); z.start_file("records/readme.txt", SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)).unwrap(); z.write_all(b"hello").unwrap(); z.finish().unwrap();
        assert!(look(&to).is_err()); std::fs::write(&to, "no zip").unwrap(); assert!(look(&to).is_err());
    }
}
