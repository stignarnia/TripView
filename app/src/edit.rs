//! What the user changes, as steps that can be undone.
use crate::{data::Data, same};
use anyhow::Result;
use serde_json::Value;
use tripview_core::{Store, new_id};

#[derive(Clone, Debug, PartialEq)]
pub enum Step { Set(String, String, Value), Create(String), Delete(String), Restore(String) }
use Step::*;
fn set(record: &str, field: &str, value: impl Into<Value>) -> Step { Set(record.into(), field.into(), value.into()) }

/// Does all of it or nothing. Returns the steps that undo it.
pub fn apply(store: &mut Store, steps: &[Step]) -> Result<Vec<Step>> {
    let mut undo = Vec::new();
    for s in steps {
        undo.push(match s {
            Set(r, f, _) => Set(r.clone(), f.clone(), store.record(r)?.and_then(|x| x.get(f).cloned()).unwrap_or(Value::Null)),
            Create(r) | Restore(r) => Delete(r.clone()),
            Delete(r) => Restore(r.clone()),
        });
    }
    undo.reverse();
    store.edit(|e| steps.iter().try_for_each(|s| match s { Set(r, f, v) => e.set(r, f, v.clone()), Create(_) => Ok(()), Delete(r) => e.delete(r), Restore(r) => e.restore(r) }))?;
    Ok(undo)
}

pub fn rename(record: &str, name: &str) -> Vec<Step> { vec![set(record, "name", name.trim())] }

/// Everything of `other` goes to `keep`, which grows to hold it.
pub fn merge(d: &Data, keep: &str, other: &str) -> Vec<Step> {
    let (Some(a), Some(b)) = (d.trip(keep), d.trip(other)) else { return vec![] };
    let mut out: Vec<Step> = b.items.iter().filter_map(|i| d.get(i)).flat_map(|r| match same::in_trip(d, r, keep) { Some(there) => same::one_of(d, there, r), None => vec![set(&r.id, "trip", keep)] }).collect();
    out.extend(b.people.iter().filter(|p| !a.people.contains(p)).map(|p| set(keep, &format!("people/{p}"), true)));
    if let Some(s) = [a.start, b.start].into_iter().flatten().min() { out.push(set(keep, "start", s.to_string())) }
    if let Some(e) = [a.end, b.end].into_iter().flatten().max() { out.push(set(keep, "end", e.to_string())) }
    out.push(Delete(other.into()));
    out
}

/// From its `at`-th way on, the trip becomes another one. Returns the new trip too.
pub fn split(d: &Data, trip: &str, at: usize) -> Result<(Vec<Step>, String)> {
    let new = new_id("trip")?;
    let Some(t) = d.trip(trip).filter(|t| at > 0 && at < t.ways.len()) else { return Ok((vec![], new)) };
    let day = |ways: &[Vec<String>], last: bool| { let days = ways.iter().flatten().filter_map(|i| d.get(i)).filter_map(|r| if last { d.ends(r).or(d.begins(r)) } else { d.begins(r) }).map(|m| m.local.date()); if last { days.max() } else { days.min() } };
    let (stay, go) = t.ways.split_at(at);
    let mut out = vec![Create(new.clone()), set(&new, "owner", t.owner.clone())];
    out.extend(t.people.iter().map(|p| set(&new, &format!("people/{p}"), true)));
    out.extend(go.iter().flatten().map(|i| set(i, "trip", new.clone())));
    // Named after where it goes first.
    let place = go.iter().find_map(|w| { let r = d.get(w.last()?)?; r.text("to").or(r.text("place")) });
    if let Some(p) = place { out.push(set(&new, "name", d.city(p))); out.push(set(&new, "destination", p)) }
    for (id, f, ways, last) in [(trip, "end", stay, true), (&new, "start", go, false), (&new, "end", go, true)] { if let Some(x) = day(ways, last) { out.push(set(id, f, x.to_string())) } }
    Ok((out, new))
}

/// Who is on it, from now on: a trip with all that is in it, or one thing alone, whose trip they join. `new`: what stands before the name of one not known yet.
/// A trip whose owner is no longer on it becomes that of the first one, but the user's own stay theirs.
pub fn aboard(d: &Data, id: &str, who: &[String], new: &str) -> Result<Vec<Step>> {
    let Some(r) = d.get(id).filter(|_| !who.is_empty()) else { return Ok(vec![]) };
    let mut out = vec![];
    let mut all: Vec<String> = vec![];
    for w in who { all.push(match w.strip_prefix(new) { Some(name) => { let p = new_id("person")?; out.extend([Create(p.clone()), set(&p, "name", name.trim())]); p } None => w.clone() }) }
    let has = |r: &tripview_core::Record, p: &str| r.members("people").any(|m| m == p);
    let change = |out: &mut Vec<Step>, r: &tripview_core::Record, gone: &[&String], come: &[&String]| {
        for (list, on) in [(gone, false), (come, true)] { for p in list.iter().filter(|p| has(r, p) != on) { out.push(set(&r.id, &format!("people/{p}"), on)) } }
    };
    // Who was on the same one by themselves is on this one now.
    let one = |out: &mut Vec<Step>, items: &[&tripview_core::Record]| {
        let mut left = std::collections::BTreeSet::new();
        for r in items { let come: Vec<&str> = all.iter().map(String::as_str).filter(|p| !has(r, p)).collect(); same::joined(d, r, &come, &mut left, out) }
        let empty = same::emptied(d, &left, out); out.extend(empty);
    };
    if let Some(t) = d.trip(id) {
        let gone: Vec<&String> = t.people.iter().chain(std::iter::once(&t.owner)).filter(|p| !all.contains(p)).collect();
        let come: Vec<&String> = all.iter().filter(|p| !t.people.contains(p)).collect();
        if t.owner != tripview_core::kinds::ME && !all.contains(&t.owner) { out.push(set(id, "owner", all[0].as_str())) }
        for r in std::iter::once(r).chain(t.items.iter().filter_map(|i| d.get(i))) { change(&mut out, r, &gone, &come) }
        one(&mut out, &t.items.iter().filter_map(|i| d.get(i)).collect::<Vec<_>>());
    } else {
        let gone: Vec<String> = r.members("people").filter(|p| !all.iter().any(|a| a == p)).map(String::from).collect();
        change(&mut out, r, &gone.iter().collect::<Vec<_>>(), &all.iter().collect::<Vec<_>>());
        if let Some(t) = r.text("trip").and_then(|t| d.get(t)) { change(&mut out, t, &[], &all.iter().collect::<Vec<_>>()) }
        one(&mut out, &[r]);
    }
    Ok(out)
}
/// A document that is in the files already, put with a record.
pub fn add_paper(d: &Data, to: &str, file: &str, name: &str, bytes: &[u8]) -> Vec<Step> {
    let mut out = vec![];
    // One that is known keeps its name.
    if d.get(file).is_none() {
        let kind = what_is(bytes, name);
        out.extend([Create(file.into()), set(file, "name", name), set(file, "type", kind), set(file, "bytes", bytes.len() as u64)]);
        if kind == crate::pkpass::KIND { out.push(set(file, "sort", "boarding")) }
    }
    out.push(set(to, &format!("files/{file}"), true));
    out
}
/// `what`: for one that is something else, what it is. It may be empty.
pub fn sort_paper(d: &Data, file: &str, sort: &str, what: &str) -> Vec<Step> {
    let (new, old) = (Some(what.trim()).filter(|w| sort == "other" && !w.is_empty()), d.get(file).and_then(|f| f.text("sort_other")));
    let mut out = vec![set(file, "sort", sort)];
    if new != old { out.push(set(file, "sort_other", new.map_or(Value::Null, |w| w.into()))) }
    out
}
/// Takes it away from the record, or from its booking. The document itself stays, for it may be elsewhere too.
pub fn drop_paper(d: &Data, from: &str, file: &str) -> Vec<Step> {
    let booking = d.get(from).and_then(|r| r.text("booking"));
    [Some(from), booking].into_iter().flatten().filter(|r| d.get(r).is_some_and(|r| r.members("files").any(|f| f == file))).map(|r| set(r, &format!("files/{file}"), false)).collect()
}
/// By what is in it, then by its name.
fn what_is(bytes: &[u8], name: &str) -> &'static str {
    let end = name.rsplit_once('.').map(|e| e.1.to_lowercase()).unwrap_or_default();
    match bytes {
        b if b.starts_with(b"%PDF-") => "application/pdf",
        b if b.starts_with(b"\x89PNG") => "image/png",
        b if b.starts_with(b"\xff\xd8\xff") => "image/jpeg",
        b if b.starts_with(b"GIF8") => "image/gif",
        b if crate::pkpass::is(b) => crate::pkpass::KIND,
        b if b.starts_with(b"BEGIN:VCALENDAR") => "text/calendar",
        _ if end == "eml" => "message/rfc822",
        _ if end == "html" || end == "htm" => "text/html",
        _ => "",
    }
}

/// Only a friend's trip may change hands: the user's own has the user's seats and bookings in it.

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tripview_core::kinds::{ME, UNNAMED};
    fn store() -> Store {
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            for (i, trip, day) in [(1, "a", "01"), (2, "a", "05"), (3, "b", "09")] {
                let f = format!("flight:{i}");
                e.set(&f, "trip", format!("trip:{trip}"))?; e.set(&f, "from", format!("place:{i}"))?; e.set(&f, "to", format!("place:{}", i + 1))?; e.set(&f, &format!("people/{UNNAMED}"), true)?;
                e.set(&f, "departs", json!({ "local": format!("2030-03-{day}T08:00"), "zone": "UTC" }))?; e.set(&f, "arrives", json!({ "local": format!("2030-03-{day}T10:00"), "zone": "UTC" }))?;
                e.set(&format!("place:{}", i + 1), "name", format!("Town {}", i + 1))?;
            }
            for (t, a, b) in [("trip:a", "2030-03-01", "2030-03-05"), ("trip:b", "2030-03-09", "2030-03-09")] { e.set(t, "name", t)?; e.set(t, "start", a)?; e.set(t, "end", b)?; e.set(t, "owner", UNNAMED)?; e.set(t, &format!("people/{UNNAMED}"), true)? }
            Ok(())
        }).unwrap();
        s
    }
    fn data(s: &Store) -> Data { Data::from(s, std::env::temp_dir().join(format!("tripview-edit-{}", std::process::id()))).unwrap() }
    fn shape(s: &Store) -> Vec<String> { data(s).trips.iter().map(|t| format!("{} {} {:?} {:?} {} {:?}", t.name, t.owner, t.start, t.end, t.items.join(","), t.people)).collect() }

    #[test]
    fn a_document_is_added_sorted_and_taken_away() {
        let mut s = store();
        s.edit(|e| { e.set("flight:1", "booking", "booking:1")?; e.set("booking:1", "files/file:mail", true)?; e.set("file:mail", "type", "text/html")?; e.set("file:mail", "from", "x")?; e.set("file:mail", "name", "Mail") }).unwrap();
        let papers = |s: &Store| { let d = data(s); d.papers(d.get("flight:1").unwrap()).into_iter().map(|p| (p.name, p.sort)).collect::<Vec<_>>() };
        let id = tripview_core::Files::id_of(b"%PDF-1");
        let undo = { let steps = add_paper(&data(&s), "flight:1", &id, "Pass.pdf", b"%PDF-1"); apply(&mut s, &steps).unwrap() };
        assert_eq!(data(&s).get(&id).unwrap().text("type"), Some("application/pdf"));
        assert_eq!(papers(&s), [("Mail".into(), Some("booking")), ("Pass.pdf".into(), None)]);
        // Something else, and what: said in its place, and gone with another sort.
        let sorted = |s: &mut Store, sort: &str, what: &str| { let steps = sort_paper(&data(s), &id, sort, what); apply(s, &steps).unwrap(); let d = data(s); d.papers(d.get("flight:1").unwrap()).into_iter().find(|p| p.id == id).unwrap().about };
        assert!(sorted(&mut s, "other", " Ski pass ").starts_with("Ski pass"));
        assert!(sorted(&mut s, "other", "").starts_with("Something else"));
        assert!(sorted(&mut s, "other", "Ski pass").starts_with("Ski pass") && sorted(&mut s, "boarding", "").starts_with("Boarding pass"));
        assert_eq!(data(&s).get(&id).unwrap().text("sort_other"), None);
        assert_eq!(papers(&s), [("Pass.pdf".into(), Some("boarding")), ("Mail".into(), Some("booking"))]);
        // One that hangs on the booking goes from there, and comes back.
        let back = { let steps = drop_paper(&data(&s), "flight:1", "file:mail"); apply(&mut s, &steps).unwrap() };
        assert_eq!(papers(&s).len(), 1); apply(&mut s, &back).unwrap(); assert_eq!(papers(&s).len(), 2);
        apply(&mut s, &undo).unwrap();
        assert_eq!(papers(&s), [("Mail".into(), Some("booking"))]);
        assert!(data(&s).get(&id).is_none());
    }

    /// Does it, looks, undoes it, and wants everything back as it was.
    fn there_and_back(steps: impl Fn(&Data) -> Vec<Step>, look: impl Fn(&Data)) {
        let mut s = store(); let before = shape(&s);
        let steps = steps(&data(&s));
        let undo = apply(&mut s, &steps).unwrap();
        look(&data(&s)); let after = shape(&s); assert_ne!(before, after);
        let redo = apply(&mut s, &undo).unwrap();
        assert_eq!(shape(&s), before);
        apply(&mut s, &redo).unwrap();
        assert_eq!(shape(&s), after);
    }
    #[test]
    fn trips_merge() {
        there_and_back(|d| merge(d, "trip:a", "trip:b"), |d| { assert_eq!(d.trips.len(), 1); assert_eq!((d.trips[0].items.len(), d.trips[0].end.unwrap().day()), (3, 9)) });
    }
    #[test]
    fn a_trip_splits() {
        there_and_back(|d| split(d, "trip:a", 1).unwrap().0, |d| {
            assert_eq!(d.trips.len(), 3);
            assert_eq!(d.trip("trip:a").unwrap().end.unwrap().day(), 1);
            let new = d.trips.iter().find(|t| t.items == ["flight:2"]).unwrap();
            assert_eq!((new.name.as_str(), new.start.unwrap().day(), new.owner.as_str()), ("Town 3", 5, UNNAMED));
        });
        assert!(split(&data(&store()), "trip:a", 0).unwrap().0.is_empty() && split(&data(&store()), "trip:a", 2).unwrap().0.is_empty());
    }
    #[test]
    fn an_unnamed_friends_trip_gets_a_name() {
        there_and_back(|d| aboard(d, "trip:b", &["new: Ann Reed ".into(), "new:Bob".into(), "new:Cleo".into()], "new:").unwrap(), |d| {
            let t = d.trip("trip:b").unwrap();
            let mut names: Vec<_> = d.get("flight:3").unwrap().members("people").map(|p| d.person(p)).collect(); names.sort();
            assert_eq!((d.person(&t.owner).as_str(), t.people.len(), names.join(", ").as_str()), ("Ann Reed", 3, "Ann Reed, Bob, Cleo"));
            assert_eq!(d.trips_of(UNNAMED).len(), 1);
        });
        there_and_back(|d| aboard(d, "trip:a", &[ME.into()], "new:").unwrap(), |d| assert_eq!(d.trips_of(ME).len(), 1));
        assert!(aboard(&data(&store()), "trip:a", &[], "new:").unwrap().is_empty());
    }
    #[test]
    fn people_come_and_go_on_one_flight_or_on_all() {
        let on = |d: &Data, id: &str| { let mut n: Vec<_> = d.get(id).unwrap().members("people").map(|p| d.person(p)).collect(); n.sort(); n.join(" ") };
        let mut s = store();
        let first = aboard(&data(&s), "trip:a", &[ME.into(), "new:Bob".into(), "new:Cleo".into()], "new:").unwrap(); apply(&mut s, &first).unwrap();
        let d = data(&s); let all = on(&d, "trip:a"); assert_eq!(d.trip("trip:a").unwrap().people.len(), 3);
        assert_eq!((on(&d, "flight:1"), on(&d, "flight:2")), (all.clone(), all.clone()));
        // One flight without Bob and with Dan: the trip has all four.
        let id = |d: &Data, n: &str| d.people.iter().find(|p| d.person(p) == n).unwrap().clone();
        apply(&mut s, &aboard(&d, "flight:1", &[ME.into(), id(&d, "Cleo"), "new:Dan".into()], "new:").unwrap()).unwrap();
        let d = data(&s); assert!(!on(&d, "flight:1").contains("Bob") && on(&d, "flight:1").contains("Dan") && on(&d, "flight:2") == all && d.trip("trip:a").unwrap().people.len() == 4);
        // A friend's trip that has a name already: another one joins, and it stays the friend's.
        let given = aboard(&d, "trip:b", &["new:Mia".into()], "new:").unwrap(); apply(&mut s, &given).unwrap(); let d = data(&s); let mia = d.trip("trip:b").unwrap().owner.clone();
        let more = aboard(&d, "trip:b", &[mia.clone(), "new:Leo".into(), "new:Noa".into()], "new:").unwrap(); apply(&mut s, &more).unwrap(); let d = data(&s);
        assert_eq!((on(&d, "trip:b"), on(&d, "flight:3"), &d.trip("trip:b").unwrap().owner), ("Leo Mia Noa".into(), "Leo Mia Noa".into(), &mia));
        // Nothing changed is nothing written.
        assert!(aboard(&d, "trip:a", &d.trip("trip:a").unwrap().people, "new:").unwrap().iter().all(|s| !matches!(s, Set(r, ..) if r == "trip:a")));
    }
    #[test]
    fn a_name_can_be_changed_twice_and_taken_back_twice() {
        let mut s = store();
        let one = apply(&mut s, &rename("trip:a", "One")).unwrap(); let two = apply(&mut s, &rename("trip:a", "Two")).unwrap();
        let name = |s: &Store| data(s).trip("trip:a").unwrap().name.clone();
        assert_eq!(name(&s), "Two"); apply(&mut s, &two).unwrap(); assert_eq!(name(&s), "One"); apply(&mut s, &one).unwrap(); assert_eq!(name(&s), "trip:a");
    }
}
