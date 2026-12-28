use crate::{Fact, Record, Stamp, parcels::{self, Homes, NOW}, record::{DELETED, kind_of}, stamp::Clock};
use anyhow::{Context, Result, ensure};
use jiff::civil::Date;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::Path};

/// One field of one record, as it is stored and as it travels between devices.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry { #[serde(rename = "id")] pub record: String, pub field: String, pub value: Value, #[serde(rename = "changed")] pub stamp: Stamp }

/// The database: the newest value of each field of each record. Nothing else.
pub struct Store { db: Connection, clock: Clock, device: String }

const VERSION: i64 = 2;

impl Store {
    pub fn open(path: &Path) -> Result<Self> { Self::with(Connection::open(path).with_context(|| format!("opening {}", path.display()))?) }
    /// Only to read, beside an app that may be writing. Any change fails.
    pub fn look(path: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).with_context(|| format!("opening {}", path.display()))?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        ensure!(version == VERSION, "this data is of another version of TripView");
        let device: String = db.query_row("SELECT value FROM here WHERE name = 'device'", [], |r| r.get(0))?;
        Ok(Self { db, clock: Clock::new(device.clone()), device })
    }
    pub fn in_memory() -> Result<Self> { Self::with(Connection::open_in_memory()?) }

    fn with(mut db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        let tx = db.transaction()?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
        ensure!(version <= VERSION, "this data was written by a newer TripView");
        // Version 1 was a trial, and was converted by hand.
        ensure!(version == 0 || version == VERSION, "this data is of an older kind");
        if version == 0 {
            tx.execute_batch("
                CREATE TABLE facts (record TEXT NOT NULL, field TEXT NOT NULL, value TEXT NOT NULL, stamp TEXT NOT NULL,
                    PRIMARY KEY (record, field)) WITHOUT ROWID;
                CREATE INDEX facts_stamp ON facts (stamp);
                -- About this device only: never synced.
                CREATE TABLE here (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;")?;
            tx.execute("INSERT INTO here VALUES ('device', ?1)", [&random()?[..8]])?;
        }
        // Where each record was last, of this device only.
        tx.execute_batch("CREATE TABLE IF NOT EXISTS homes (record TEXT NOT NULL, parcel TEXT NOT NULL, PRIMARY KEY (record, parcel)) WITHOUT ROWID;")?;
        tx.pragma_update(None, "user_version", VERSION)?;
        let device: String = tx.query_row("SELECT value FROM here WHERE name = 'device'", [], |r| r.get(0))?;
        let last: Option<String> = tx.query_row("SELECT max(stamp) FROM facts", [], |r| r.get(0))?;
        // What was taken off this device may have been newer than all that is left.
        let gone: Option<String> = tx.query_row("SELECT value FROM here WHERE name = 'last'", [], |r| r.get(0)).optional()?;
        let last = last.max(gone);
        tx.commit()?;
        let mut clock = Clock::new(device.clone());
        if let Some(last) = last { clock.see(&Stamp::from_text(last)) }
        Ok(Self { db, clock, device })
    }

    pub fn device(&self) -> &str { &self.device }

    /// Several changes as one: all happen or none does, and they share a stamp.
    pub fn edit<T>(&mut self, change: impl FnOnce(&mut Edit) -> Result<T>) -> Result<T> {
        let mut edit = Edit { tx: self.db.transaction()?, stamp: self.clock.tick() };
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

    /// Such items bring their trip back, for an edit made after a deletion brings back what it was made on. What else was in the trip stays deleted.
    /// Every device that notices does the same, so it does not matter who is first. Returns the trips.
    pub fn bring_back(&mut self) -> Result<BTreeSet<String>> {
        let mut trips = BTreeSet::new();
        for t in self.stray_items()?.iter().filter_map(|i| i.text("trip")) { if self.record(t)?.is_some_and(|r| r.is_deleted()) { trips.insert(t.to_string()); } }
        if !trips.is_empty() { self.edit(|e| trips.iter().try_for_each(|t| e.write(t, DELETED, Value::Bool(false), true)))? }
        Ok(trips)
    }

    /// Everything, for this device's sync file.
    pub fn entries(&self) -> Result<Vec<Entry>> {
        let mut q = self.db.prepare("SELECT record, field, value, stamp FROM facts ORDER BY record, field")?;
        let rows = q.query_map([], entry)?;
        rows.map(|r| { let (record, field, value, stamp) = r?; Ok(Entry { record, field, value: serde_json::from_str(&value)?, stamp: Stamp::from_text(stamp) }) }).collect()
    }

    /// Every record, the deleted ones too.
    pub fn records(&self) -> Result<Vec<Record>> { read(&self.db, "1", []) }

    /// The parcels this device holds, beside `now`. None: nobody has asked yet, and all that is here is held.
    fn held_before(&self) -> Result<Option<BTreeSet<String>>> { Ok(self.here("held")?.and_then(|t| serde_json::from_str(&t).ok())) }
    pub fn held(&self) -> Result<BTreeSet<String>> { Ok(self.held_before()?.unwrap_or_default()) }
    pub fn hold(&self, parcel: &str) -> Result<()> { let mut h = self.held()?; if parcel != NOW && h.insert(parcel.into()) { self.set_here("held", &serde_json::to_string(&h)?)? } Ok(()) }
    /// Whether this device keeps everything there is.
    pub fn keeps_all(&self) -> Result<bool> { Ok(self.here("keeps_all")?.as_deref() == Some("yes")) }
    pub fn keep_all(&self, all: bool) -> Result<()> { self.set_here("keeps_all", if all { "yes" } else { "no" }) }

    /// Works out where every record belongs today, and remembers it. A parcel that something known here moved into is held from then on.
    /// What was moved by an edit stays in the old parcel as well, or a device that holds only that one would never hear of it. What merely grew old does not.
    /// `strangers`: records that came in just now. Those of parcels that are not held are let go again.
    pub fn settle(&mut self, today: Date, strangers: &BTreeSet<String>) -> Result<Homes> {
        let all = self.records()?;
        let mut homes = parcels::homes(&all, today);
        let mut before: Homes = BTreeMap::new();
        for row in self.db.prepare("SELECT record, parcel FROM homes")?.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? { let (r, p) = row?; before.entry(r).or_default().insert(p); }
        let last = self.here("settled")?.and_then(|t| t.parse::<Date>().ok()).unwrap_or(today);
        let then = if last == today { None } else { Some(parcels::homes(&all, last)) };
        let (first, everything) = (self.held_before()?.is_none(), self.keeps_all()?);
        let mut held = self.held()?;
        let at_hand = |held: &BTreeSet<String>, h: &BTreeSet<String>| everything || h.iter().any(|p| p == NOW || held.contains(p));
        let gone: Vec<String> = if first { vec![] } else { strangers.iter().filter(|r| homes.get(*r).is_some_and(|h| !at_hand(&held, h))).cloned().collect() };
        for r in &gone { homes.remove(r); }
        let mut rows = vec![];
        for (r, h) in &mut homes {
            let old = before.get(r);
            for p in h.iter().filter(|p| *p != NOW) { if (first || everything || !strangers.contains(r)) && old.is_none_or(|o| !o.contains(p)) { held.insert(p.clone()); } }
            for p in old.into_iter().flatten().filter(|p| !h.contains(*p)).cloned().collect::<Vec<_>>() {
                let aged = p == NOW && then.as_ref().is_some_and(|t| t.get(r).is_some_and(|t| t.contains(NOW)));
                if !aged { h.insert(p); }
            }
            if old != Some(h) { rows.push((r.clone(), h.clone())) }
        }
        let tx = self.db.transaction()?;
        for (r, h) in rows { tx.execute("DELETE FROM homes WHERE record = ?1", [&r])?; for p in h { tx.execute("INSERT INTO homes VALUES (?1, ?2)", [&r, &p])?; } }
        for r in &gone { tx.execute("DELETE FROM facts WHERE record = ?1", [r])?; }
        for (k, v) in [("held", serde_json::to_string(&held)?), ("settled", today.to_string())] { tx.execute("INSERT INTO here VALUES (?1, ?2) ON CONFLICT DO UPDATE SET value = excluded.value", [k, &v])?; }
        tx.commit()?;
        Ok(homes)
    }

    /// Takes parcels off this device. They must be whole on the server: nothing is deleted there, and nobody hears of it.
    pub fn forget(&mut self, parcels: &BTreeSet<String>) -> Result<usize> {
        let mut held = self.held()?; held.retain(|p| !parcels.contains(p));
        let tx = self.db.transaction()?;
        let last: Option<String> = tx.query_row("SELECT max(stamp) FROM facts", [], |r| r.get(0))?;
        if let Some(l) = last { tx.execute("INSERT INTO here VALUES ('last', ?1) ON CONFLICT DO UPDATE SET value = max(value, excluded.value)", [l])?; }
        let mut homes: Homes = BTreeMap::new();
        for row in tx.prepare("SELECT record, parcel FROM homes")?.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? { let (r, p) = row?; homes.entry(r).or_default().insert(p); }
        let gone: Vec<_> = homes.into_iter().filter(|(_, h)| h.iter().any(|p| parcels.contains(p)) && !h.iter().any(|p| p == NOW || held.contains(p))).map(|h| h.0).collect();
        for r in &gone { for t in ["facts", "homes"] { tx.execute(&format!("DELETE FROM {t} WHERE record = ?1"), [r])?; } }
        tx.execute("INSERT INTO here VALUES ('held', ?1) ON CONFLICT DO UPDATE SET value = excluded.value", [serde_json::to_string(&held)?])?;
        tx.commit()?;
        Ok(gone.len())
    }

    /// Takes in what another device knows. The order and number of times does not matter. Returns the records that changed.
    pub fn merge(&mut self, theirs: &[Entry]) -> Result<BTreeSet<String>> {
        let mut changed = BTreeSet::new();
        let tx = self.db.transaction()?;
        {
            let mut put = tx.prepare("INSERT INTO facts VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO UPDATE SET value = excluded.value, stamp = excluded.stamp
                WHERE (excluded.stamp, excluded.value) > (facts.stamp, facts.value)")?;
            for e in theirs {
                ensure!(e.stamp.millis().is_some(), "a broken stamp on {}", e.record);
                self.clock.see(&e.stamp);
                if put.execute(params![e.record, e.field, e.value.to_string(), e.stamp.as_str()])? > 0 { changed.insert(e.record.clone()); }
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

pub struct Edit<'a> { tx: Transaction<'a>, stamp: Stamp }

impl Edit<'_> {
    /// A new id. The record exists once something is said about it.
    pub fn create(&self, kind: &str) -> Result<String> { new_id(kind) }

    /// Null empties a field.
    pub fn set(&mut self, record: &str, field: &str, value: impl Into<Value>) -> Result<()> {
        ensure!(field != DELETED, "use delete and restore");
        self.write(record, field, value.into(), false)
    }

    /// Saying the same again is not news: it must not beat what another device said meanwhile.
    fn write(&mut self, record: &str, field: &str, value: Value, again: bool) -> Result<()> {
        ensure!(record.split_once(':').is_some_and(|(k, i)| !k.is_empty() && !i.is_empty()), "not a record id: {record}");
        self.tx.execute("INSERT INTO facts VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO UPDATE SET value = excluded.value, stamp = excluded.stamp
            WHERE facts.value <> excluded.value OR ?5", params![record, field, value.to_string(), self.stamp.as_str(), again])?;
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
        let together: Vec<String> = self.tx.prepare("SELECT record FROM facts WHERE stamp = ?1 AND field = ?2")?.query_map([at.as_str(), DELETED], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let trip = kind_of(id) == "trip";
        for r in together { if r == id || trip { self.write(&r, DELETED, Value::Bool(false), true)? } }
        Ok(())
    }
}

/// An id nobody else will ever make.
pub fn new_id(kind: &str) -> Result<String> { Ok(format!("{kind}:{}", random()?)) }
fn random() -> Result<String> { Ok(format!("{:016x}", getrandom::u64()?)) }

type Row = (String, String, String, String);
fn entry(r: &rusqlite::Row) -> rusqlite::Result<Row> { Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)) }

fn read(db: &Connection, which: &str, with: impl rusqlite::Params) -> Result<Vec<Record>> {
    let mut q = db.prepare_cached(&format!("SELECT record, field, value, stamp FROM facts WHERE {which}"))?;
    let mut out: BTreeMap<String, Record> = BTreeMap::new();
    for row in q.query_map(with, entry)? {
        let (id, field, value, stamp) = row?;
        out.entry(id.clone()).or_insert_with(|| Record { id, fields: BTreeMap::new() })
            .fields.insert(field, Fact { value: serde_json::from_str(&value)?, stamp: Stamp::from_text(stamp) });
    }
    Ok(out.into_values().collect())
}
fn read_one(db: &Connection, id: &str) -> Result<Option<Record>> { Ok(read(db, "record = ?1", [id])?.pop()) }
fn pointing(db: &Connection, field: &str, id: &str) -> Result<Vec<Record>> {
    let found = read(db, "record IN (SELECT record FROM facts WHERE field = ?1 AND value = ?2)", params![field, Value::from(id).to_string()])?;
    Ok(found.into_iter().filter(|r| !r.is_deleted()).collect())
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
    fn say(s: &mut Store, r: &str, f: &str, v: impl Into<Value>) { s.edit(|e| e.set(r, f, v)).unwrap() }
    fn swap(a: &mut Store, b: &mut Store) { let (x, y) = (a.entries().unwrap(), b.entries().unwrap()); a.merge(&y).unwrap(); b.merge(&x).unwrap(); assert_eq!(a.entries().unwrap(), b.entries().unwrap()) }

    #[test]
    fn looking_changes_nothing() {
        let to = std::env::temp_dir().join(format!("tripview-look-{}.db", std::process::id()));
        let mut own = Store::open(&to).unwrap(); own.edit(|e| e.set("trip:1", "name", "Oslo")).unwrap();
        let mut look = Store::look(&to).unwrap();
        assert_eq!(look.get("trip:1").unwrap().unwrap().text("name"), Some("Oslo"));
        assert!(look.edit(|e| e.set("trip:1", "name", "Bergen")).is_err());
        // What is written meanwhile is seen.
        own.edit(|e| e.set("trip:1", "name", "Bodø")).unwrap();
        assert_eq!(look.get("trip:1").unwrap().unwrap().text("name"), Some("Bodø"));
        assert!(Store::look(&to.with_extension("none")).is_err());
        drop((own, look)); for e in ["db", "db-wal", "db-shm"] { let _ = std::fs::remove_file(to.with_extension(e)); }
    }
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
    fn a_field_has_one_value_and_can_be_emptied() {
        let (mut s, _) = device(1);
        for n in ["XX 1", "YY 1"] { say(&mut s, "flight:1", "number", n) }
        assert_eq!(s.get("flight:1").unwrap().unwrap().text("number"), Some("YY 1"));
        assert_eq!(s.entries().unwrap().len(), 1);
        say(&mut s, "flight:1", "number", Value::Null);
        assert_eq!(s.get("flight:1").unwrap().unwrap().fields().count(), 0);
    }

    #[test]
    fn a_deletion_reaches_a_device_that_was_away() {
        let ((mut a, _), (mut b, _)) = (device(1), device(1));
        a.edit(|e| { e.set("trip:1", "name", "X")?; e.set("hotel:1", "trip", "trip:1") }).unwrap(); swap(&mut a, &mut b);
        a.edit(|e| e.delete("trip:1")).unwrap();
        swap(&mut a, &mut b);
        assert!(b.all("trip").unwrap().is_empty() && b.all("hotel").unwrap().is_empty());
        b.edit(|e| e.restore("trip:1")).unwrap(); swap(&mut a, &mut b);
        assert_eq!(a.pointing("trip", "trip:1").unwrap().len(), 1);
        a.edit(|e| e.delete("trip:1")).unwrap(); swap(&mut a, &mut b); // and a second time
        assert!(b.all("trip").unwrap().is_empty());
    }

    #[test]
    fn an_item_edited_while_its_trip_was_deleted_is_not_lost() {
        let ((mut a, _), (mut b, _)) = (device(1), device(50));
        a.edit(|e| { e.set("trip:1", "name", "X")?; e.set("flight:1", "trip", "trip:1")?; e.set("flight:2", "trip", "trip:1") }).unwrap(); swap(&mut a, &mut b);
        a.edit(|e| e.delete("trip:1")).unwrap();
        say(&mut b, "flight:1", "seat", "12A");
        swap(&mut a, &mut b);
        assert_eq!(a.stray_items().unwrap().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["flight:1"]);
        // Both devices bring the trip back, with this flight and nothing else, and agree.
        assert!(a.bring_back().unwrap().contains("trip:1") && b.bring_back().unwrap().contains("trip:1")); swap(&mut a, &mut b);
        for s in [&mut a, &mut b] { assert_eq!((s.pointing("trip", "trip:1").unwrap().len(), s.stray_items().unwrap().len(), s.bring_back().unwrap().len()), (1, 0, 0)); }
        assert_eq!(a.get("trip:1").unwrap().unwrap().text("name"), Some("X")); assert!(a.get("flight:2").unwrap().is_none());
        // Deleted again, it stays so.
        b.edit(|e| e.delete("trip:1")).unwrap(); swap(&mut a, &mut b); assert!(a.bring_back().unwrap().is_empty() && a.all("trip").unwrap().is_empty());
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
        a.edit(|e| e.set("submarine:1", "depth", json!({ "m": 40 }))).unwrap();
        b.merge(&serde_json::from_str::<Vec<Entry>>(&serde_json::to_string(&a.entries().unwrap()).unwrap()).unwrap()).unwrap();
        assert_eq!(a.entries().unwrap(), b.entries().unwrap());
    }

    #[test]
    fn a_failed_edit_changes_nothing_and_saying_the_same_is_not_news() {
        let (mut s, _) = device(1);
        assert!(s.edit(|e| { e.set("trip:1", "name", "X")?; e.set("nonsense", "a", 1) }).is_err());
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
                match roll(8) {
                    0 => s.edit(|e| e.delete(&r)).unwrap(),
                    1 => s.edit(|e| e.restore(&r)).unwrap(),
                    2 => { let j = (i + 1 + roll(2)) % 3; let theirs = d[j].0.entries().unwrap(); d[i].0.merge(&theirs).unwrap(); }
                    _ => { let (f, v) = (["name", "note"][roll(2)], roll(9)); s.edit(|e| e.set(&r, f, v)).unwrap() }
                }
            }
            let all: Vec<_> = d.iter().map(|x| x.0.entries().unwrap()).collect();
            // Each hears the others in another order, and one of them twice.
            for (i, (s, _)) in d.iter_mut().enumerate() { for k in 0..4 { s.merge(&all[(i * 2 + k) % 3]).unwrap(); } }
            assert!(d[0].0.entries().unwrap() == d[1].0.entries().unwrap() && d[1].0.entries().unwrap() == d[2].0.entries().unwrap(), "seed {seed}");
        }
    }
}
