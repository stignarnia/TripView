use crate::{Record, Said, Source, Stamp, record::{DELETED, kind_of}, stamp::Clock};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::Path};

/// One word, as it is stored and as it travels between devices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry { pub record: String, pub field: String, pub source: Source, pub value: Value, pub stamp: Stamp }

/// The database: for each record, field and source, the newest word. Nothing else.
pub struct Store { db: Connection, clock: Clock, device: String }

const VERSION: i64 = 1;

impl Store {
    pub fn open(path: &Path) -> Result<Self> { Self::with(Connection::open(path).with_context(|| format!("opening {}", path.display()))?) }
    pub fn in_memory() -> Result<Self> { Self::with(Connection::open_in_memory()?) }

    fn with(mut db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        let tx = db.transaction()?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        ensure!(version <= VERSION, "this data was written by a newer TripView");
        if version < 1 {
            tx.execute_batch("
                CREATE TABLE said (record TEXT NOT NULL, field TEXT NOT NULL, source TEXT NOT NULL, value TEXT NOT NULL, stamp TEXT NOT NULL,
                    PRIMARY KEY (record, field, source)) WITHOUT ROWID;
                CREATE INDEX said_stamp ON said (stamp);
                -- About this device only: never synced.
                CREATE TABLE here (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;")?;
            tx.execute("INSERT INTO here VALUES ('device', ?1)", [random()?])?;
        }
        tx.pragma_update(None, "user_version", VERSION)?;
        let device: String = tx.query_row("SELECT value FROM here WHERE name = 'device'", [], |r| r.get(0))?;
        let last: Option<String> = tx.query_row("SELECT max(stamp) FROM said", [], |r| r.get(0))?;
        tx.commit()?;
        let mut clock = Clock::new(device.clone());
        if let Some(last) = last { clock.see(&Stamp::from_text(last)) }
        Ok(Self { db, clock, device })
    }

    pub fn device(&self) -> &str { &self.device }

    /// Several changes as one: all happen or none does, and they share a stamp.
    pub fn edit<T>(&mut self, source: &Source, change: impl FnOnce(&mut Edit) -> Result<T>) -> Result<T> {
        let mut edit = Edit { tx: self.db.transaction()?, source: source.clone(), stamp: self.clock.tick() };
        let out = change(&mut edit)?;
        edit.tx.commit()?;
        Ok(out)
    }

    /// A record, deleted or not.
    pub fn record(&self, id: &str) -> Result<Option<Record>> { read_one(&self.db, id) }
    pub fn get(&self, id: &str) -> Result<Option<Record>> { Ok(self.record(id)?.filter(|r| !r.is_deleted())) }

    /// Every living record of one kind.
    pub fn all(&self, kind: &str) -> Result<Vec<Record>> {
        // ';' follows ':', so this range is exactly the ids that start with "kind:".
        let found = read(&self.db, "record >= ?1 AND record < ?2", params![format!("{kind}:"), format!("{kind};")])?;
        Ok(found.into_iter().filter(|r| !r.is_deleted()).collect())
    }

    /// The living records whose `field` shows `id`, such as the items of a trip.
    pub fn pointing(&self, field: &str, id: &str) -> Result<Vec<Record>> { pointing(&self.db, field, id) }

    /// Items whose trip is gone: one was edited on a device while another deleted the trip.
    pub fn stray_items(&self) -> Result<Vec<Record>> {
        let mut out = Vec::new();
        for kind in crate::kinds::KINDS.iter().filter(|k| k.item) {
            for item in self.all(kind.id)? {
                let trip = item.text("trip").map(|t| self.get(t)).transpose()?.flatten();
                if trip.is_none() { out.push(item) }
            }
        }
        Ok(out)
    }

    /// Everything, for this device's sync file.
    pub fn entries(&self) -> Result<Vec<Entry>> {
        let mut q = self.db.prepare("SELECT record, field, source, value, stamp FROM said ORDER BY record, field, source")?;
        let rows = q.query_map([], entry)?;
        rows.map(|r| { let (record, field, source, value, stamp) = r?; Ok(Entry { record, field, source: Source(source), value: serde_json::from_str(&value)?, stamp: Stamp::from_text(stamp) }) }).collect()
    }

    /// Takes in what another device knows. The order and number of times does not matter. Returns the records that changed.
    pub fn merge(&mut self, theirs: &[Entry]) -> Result<BTreeSet<String>> {
        let mut changed = BTreeSet::new();
        let tx = self.db.transaction()?;
        {
            let mut put = tx.prepare("INSERT INTO said VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO UPDATE SET value = excluded.value, stamp = excluded.stamp
                WHERE (excluded.stamp, excluded.value) > (said.stamp, said.value)")?;
            for e in theirs {
                ensure!(e.stamp.millis().is_some(), "a broken stamp on {}", e.record);
                self.clock.see(&e.stamp);
                if put.execute(params![e.record, e.field, e.source.0, e.value.to_string(), e.stamp.as_str()])? > 0 { changed.insert(e.record.clone()); }
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    /// Something about this device only, such as its login on the sync server.
    pub fn here(&self, name: &str) -> Result<Option<String>> {
        Ok(self.db.query_row("SELECT value FROM here WHERE name = ?1", [name], |r| r.get(0)).optional()?)
    }
    pub fn set_here(&self, name: &str, value: &str) -> Result<()> {
        ensure!(name != "device", "a device keeps its name");
        self.db.execute("INSERT INTO here VALUES (?1, ?2) ON CONFLICT DO UPDATE SET value = excluded.value", [name, value])?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn set_now(&mut self, now: impl Fn() -> u64 + Send + 'static) { self.clock.set_now(now) }
}

pub struct Edit<'a> { tx: Transaction<'a>, source: Source, stamp: Stamp }

impl Edit<'_> {
    /// A new id. The record exists once something is said about it.
    pub fn create(&self, kind: &str) -> Result<String> { new_id(kind) }

    /// Null withdraws what this source said, so that the next one shows. To show nothing, say "".
    pub fn set(&mut self, record: &str, field: &str, value: impl Into<Value>) -> Result<()> {
        ensure!(field != DELETED, "use delete and restore");
        self.write(record, field, value.into(), false)
    }

    /// Saying the same again is not news: it must not beat what another device said meanwhile.
    fn write(&mut self, record: &str, field: &str, value: Value, again: bool) -> Result<()> {
        ensure!(record.split_once(':').is_some_and(|(k, i)| !k.is_empty() && !i.is_empty()), "not a record id: {record}");
        self.tx.execute("INSERT INTO said VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT DO UPDATE SET value = excluded.value, stamp = excluded.stamp
            WHERE said.value <> excluded.value OR ?6", params![record, field, self.source.0, value.to_string(), self.stamp.as_str(), again])?;
        Ok(())
    }

    /// Deletes a record. A trip takes its items along.
    pub fn delete(&mut self, id: &str) -> Result<()> {
        let mut gone = vec![id.to_string()];
        if kind_of(id) == "trip" { gone.extend(pointing(&self.tx, "trip", id)?.into_iter().map(|r| r.id)) }
        for id in gone { self.write(&id, DELETED, Value::Bool(true), true)? }
        Ok(())
    }

    /// Undoes a deletion, with everything that went along in it.
    pub fn restore(&mut self, id: &str) -> Result<()> {
        let Some(at) = read_one(&self.tx, id)?.and_then(|r| r.deleted_at().cloned()) else { return Ok(()) };
        let together: Vec<String> = self.tx.prepare("SELECT record FROM said WHERE stamp = ?1 AND field = ?2")?.query_map([at.as_str(), DELETED], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let trip = kind_of(id) == "trip";
        for r in together { if r == id || trip { self.write(&r, DELETED, Value::Bool(false), true)? } }
        Ok(())
    }
}

/// An id nobody else will ever make.
pub fn new_id(kind: &str) -> Result<String> { Ok(format!("{kind}:{}", random()?)) }
fn random() -> Result<String> { Ok(format!("{:016x}{:016x}", getrandom::u64()?, getrandom::u64()?)) }

type Row = (String, String, String, String, String);
fn entry(r: &rusqlite::Row) -> rusqlite::Result<Row> { Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)) }

fn read(db: &Connection, which: &str, with: impl rusqlite::Params) -> Result<Vec<Record>> {
    let mut q = db.prepare_cached(&format!("SELECT record, field, source, value, stamp FROM said WHERE {which}"))?;
    let mut out: BTreeMap<String, Record> = BTreeMap::new();
    for row in q.query_map(with, entry)? {
        let (id, field, source, value, stamp) = row?;
        out.entry(id.clone()).or_insert_with(|| Record { id, fields: BTreeMap::new() })
            .fields.entry(field).or_default().push(Said { source: Source(source), value: serde_json::from_str(&value)?, stamp: Stamp::from_text(stamp) });
    }
    Ok(out.into_values().collect())
}
fn read_one(db: &Connection, id: &str) -> Result<Option<Record>> { Ok(read(db, "record = ?1", [id])?.pop()) }
fn pointing(db: &Connection, field: &str, id: &str) -> Result<Vec<Record>> {
    // A less trusted source may point here while the shown one points elsewhere, so the final word is checked on the record.
    let found = read(db, "record IN (SELECT record FROM said WHERE field = ?1 AND value = ?2)", params![field, Value::from(id).to_string()])?;
    Ok(found.into_iter().filter(|r| !r.is_deleted() && r.text(field) == Some(id)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

    /// Devices whose clocks the test sets.
    fn device(at: u64) -> (Store, Arc<AtomicU64>) {
        let (mut s, now) = (Store::in_memory().unwrap(), Arc::new(AtomicU64::new(at)));
        s.set_now({ let now = now.clone(); move || now.load(Ordering::Relaxed) });
        (s, now)
    }
    fn say(s: &mut Store, r: &str, f: &str, v: impl Into<Value>) { s.edit(&Source::me(), |e| e.set(r, f, v)).unwrap() }
    fn swap(a: &mut Store, b: &mut Store) { let (x, y) = (a.entries().unwrap(), b.entries().unwrap()); a.merge(&y).unwrap(); b.merge(&x).unwrap(); assert_eq!(a.entries().unwrap(), b.entries().unwrap()) }

    #[test]
    fn edits_to_different_fields_on_two_devices_both_survive() {
        let ((mut a, _), (mut b, _)) = (device(100), device(100));
        say(&mut a, "trip:1", "name", "Lisbon"); swap(&mut a, &mut b);
        say(&mut a, "trip:1", "name", "Lisbon with friends"); say(&mut b, "trip:1", "note", "Bring the charger");
        swap(&mut a, &mut b);
        let t = a.get("trip:1").unwrap().unwrap();
        assert_eq!((t.text("name"), t.text("note")), (Some("Lisbon with friends"), Some("Bring the charger")));
    }

    #[test]
    fn an_edit_wins_over_what_it_was_made_on_even_with_a_slow_clock() {
        let ((mut fast, _), (mut slow, _)) = (device(9_000_000), device(5));
        say(&mut fast, "trip:1", "name", "Old"); swap(&mut fast, &mut slow);
        say(&mut slow, "trip:1", "name", "New"); swap(&mut fast, &mut slow);
        assert_eq!(fast.get("trip:1").unwrap().unwrap().text("name"), Some("New"));
    }

    #[test]
    fn the_most_trusted_source_shows_and_the_others_are_kept() {
        let (mut s, _) = device(1);
        for (source, number) in [(Source::byair(), "XX 1"), (Source::kayak(), "YY 1"), (Source::live("test"), "XX 1")] { s.edit(&source, |e| e.set("flight:1", "number", number)).unwrap() }
        let f = s.get("flight:1").unwrap().unwrap();
        assert_eq!(f.text("number"), Some("XX 1"));
        assert_eq!(f.disputed("number").iter().map(|d| d.source.0.as_str()).collect::<Vec<_>>(), ["kayak"]);
        say(&mut s, "flight:1", "number", "ZZ 9");
        assert_eq!(s.get("flight:1").unwrap().unwrap().text("number"), Some("ZZ 9"));
        say(&mut s, "flight:1", "number", Value::Null); // taken back
        assert_eq!(s.get("flight:1").unwrap().unwrap().text("number"), Some("XX 1"));
        say(&mut s, "flight:1", "number", ""); // blank on purpose
        assert_eq!(s.get("flight:1").unwrap().unwrap().text("number"), None);
    }

    #[test]
    fn a_deletion_reaches_a_device_that_was_away_and_an_import_cannot_undo_it() {
        let ((mut a, _), (mut b, _)) = (device(1), device(1));
        a.edit(&Source::kayak(), |e| { e.set("trip:1", "name", "X")?; e.set("hotel:1", "trip", "trip:1") }).unwrap(); swap(&mut a, &mut b);
        a.edit(&Source::me(), |e| e.delete("trip:1")).unwrap();
        b.edit(&Source::kayak(), |e| e.set("trip:1", "name", "X again")).unwrap();
        swap(&mut a, &mut b);
        assert!(b.all("trip").unwrap().is_empty() && b.all("hotel").unwrap().is_empty());
        b.edit(&Source::me(), |e| e.restore("trip:1")).unwrap(); swap(&mut a, &mut b);
        assert_eq!(a.pointing("trip", "trip:1").unwrap().len(), 1);
        a.edit(&Source::me(), |e| e.delete("trip:1")).unwrap(); swap(&mut a, &mut b); // and a second time
        assert!(b.all("trip").unwrap().is_empty());
    }

    #[test]
    fn an_item_edited_while_its_trip_was_deleted_is_not_lost() {
        let ((mut a, _), (mut b, _)) = (device(1), device(50));
        a.edit(&Source::me(), |e| { e.set("trip:1", "name", "X")?; e.set("flight:1", "trip", "trip:1") }).unwrap(); swap(&mut a, &mut b);
        a.edit(&Source::me(), |e| e.delete("trip:1")).unwrap();
        say(&mut b, "flight:1", "seat", "12A");
        swap(&mut a, &mut b);
        assert_eq!(a.stray_items().unwrap().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["flight:1"]);
    }

    #[test]
    fn travellers_added_on_two_devices_are_all_there() {
        let ((mut a, _), (mut b, _)) = (device(1), device(1));
        say(&mut a, "trip:1", "people/person:ann", true); say(&mut a, "trip:1", "people/person:ann/role", "driver"); say(&mut b, "trip:1", "people/person:bob", true);
        swap(&mut a, &mut b);
        assert_eq!(a.get("trip:1").unwrap().unwrap().members("people").collect::<Vec<_>>(), ["person:ann", "person:bob"]);
        say(&mut b, "trip:1", "people/person:ann", false); swap(&mut a, &mut b);
        assert_eq!(a.get("trip:1").unwrap().unwrap().members("people").collect::<Vec<_>>(), ["person:bob"]);
    }

    #[test]
    fn what_this_version_does_not_know_is_kept_and_passed_on() {
        let ((mut a, _), (mut b, _)) = (device(1), device(1));
        a.edit(&Source("later:thing".into()), |e| e.set("submarine:1", "depth", json!({ "m": 40 }))).unwrap();
        b.merge(&serde_json::from_str::<Vec<Entry>>(&serde_json::to_string(&a.entries().unwrap()).unwrap()).unwrap()).unwrap();
        assert_eq!(a.entries().unwrap(), b.entries().unwrap());
    }

    #[test]
    fn a_failed_edit_changes_nothing_and_saying_the_same_is_not_news() {
        let (mut s, _) = device(1);
        assert!(s.edit(&Source::me(), |e| { e.set("trip:1", "name", "X")?; e.set("nonsense", "a", 1) }).is_err());
        assert!(s.entries().unwrap().is_empty());
        say(&mut s, "trip:1", "name", "X"); let before = s.entries().unwrap();
        say(&mut s, "trip:1", "name", "X"); assert_eq!(s.entries().unwrap(), before);
    }

    #[test]
    fn data_and_device_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("tripview-{}", random().unwrap())); std::fs::create_dir(&dir).unwrap();
        let path = dir.join("data.db");
        let (mut s, _) = (Store::open(&path).unwrap(), ());
        say(&mut s, "trip:1", "name", "X"); s.set_here("server", "somewhere").unwrap();
        let (device, all) = (s.device().to_string(), s.entries().unwrap()); drop(s);
        let mut s = Store::open(&path).unwrap();
        assert_eq!((s.device(), s.entries().unwrap(), s.here("server").unwrap().as_deref()), (device.as_str(), all.clone(), Some("somewhere")));
        assert!(!serde_json::to_string(&all).unwrap().contains("somewhere"));
        s.set_now(|| 0); say(&mut s, "trip:1", "name", "Y"); // a clock set back must not lose to the past
        assert!(s.entries().unwrap()[0].stamp > all[0].stamp);
        drop(s); std::fs::remove_dir_all(dir).unwrap();
    }

    /// Three devices do random things, go away, and meet in random order: they must end up the same.
    #[test]
    fn devices_agree_whatever_happens() {
        for seed in 1..=60u64 {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut roll = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 33) as usize % n };
            let mut d: Vec<_> = (0..3).map(|i| device(1000 * i)).collect();
            for _ in 0..80 {
                let (i, r) = (roll(3), format!("trip:{}", roll(3)));
                let (s, now) = &mut d[i];
                now.fetch_add(roll(400) as u64, Ordering::Relaxed);
                let source = [Source::me(), Source::kayak(), Source::live("t")][roll(3)].clone();
                match roll(8) {
                    0 => s.edit(&Source::me(), |e| e.delete(&r)).unwrap(),
                    1 => s.edit(&Source::me(), |e| e.restore(&r)).unwrap(),
                    2 => { let j = (i + 1 + roll(2)) % 3; let theirs = d[j].0.entries().unwrap(); d[i].0.merge(&theirs).unwrap(); }
                    _ => { let (f, v) = (["name", "note"][roll(2)], roll(9)); s.edit(&source, |e| e.set(&r, f, v)).unwrap() }
                }
            }
            let all: Vec<_> = d.iter().map(|x| x.0.entries().unwrap()).collect();
            // Each hears the others in another order, and one of them twice.
            for (i, (s, _)) in d.iter_mut().enumerate() { for k in 0..4 { s.merge(&all[(i * 2 + k) % 3]).unwrap(); } }
            assert!(d[0].0.entries().unwrap() == d[1].0.entries().unwrap() && d[1].0.entries().unwrap() == d[2].0.entries().unwrap(), "seed {seed}");
        }
    }
}
