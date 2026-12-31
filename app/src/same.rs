//! The same journey added again. Three rules, for whatever way it comes in:
//! 1. **Nobody is twice on one journey.** Who adds one they are on already only fills in what is empty there: nothing that is there is changed.
//! 2. **A trip has a journey once.** What is put into a trip that has it already becomes one with it.
//! 3. **Different people may each have their own**, in trips of their own. Once one joins the other, theirs become one, in the trip they join, and it stays live if either was.
//! Two with different booking codes are never made one, for a journey names one booking: then both stay.
use crate::{data::Data, edit::Step};
use serde_json::Value;
use std::collections::BTreeSet;
use tripview_core::{Moment, Record, kinds::{Shape, UNNAMED}};

fn tidy(t: &str) -> String { t.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase() }
fn empty(v: Option<&Value>) -> bool { v.is_none_or(|v| v.is_null() || *v == Value::Bool(false) || v.as_str() == Some("")) }
fn set(r: &str, f: &str, v: Value) -> Step { Step::Set(r.into(), f.into(), v) }

/// The same journey: of one kind and day, from the same place, with the same number, or without one to the same place at the same hour.
pub fn is(d: &Data, a: &Record, b: &Record) -> bool {
    if a.kind() != b.kind() || d.shape(a) != Shape::Journey || a.text("from").is_none() || a.text("from") != b.text("from") { return false }
    let (Some(x), Some(y)) = (d.begins(a), d.begins(b)) else { return false };
    if x.local.date() != y.local.date() { return false }
    let hour = x.day_only || y.day_only || x.local == y.local;
    match [a, b].map(|r| r.text("number").map(tidy).filter(|n| !n.is_empty())) {
        // Buses and trains run several times a day under one number.
        [Some(m), Some(n)] => m == n && (a.kind() == "flight" || hour),
        _ => hour && a.text("to").is_some() && a.text("to") == b.text("to"),
    }
}
fn is_on(d: &Data, r: &Record, who: &str) -> bool { r.members("people").any(|p| p == who) || r.members("people").next().is_none() && r.text("trip").and_then(|t| d.trip(t)).is_some_and(|t| t.owner == who) }
fn alike<'a>(d: &'a Data, r: &'a Record) -> impl Iterator<Item = &'a Record> { d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(move |o| o.id != r.id && is(d, r, o) && fit(d, r, o)) }
/// The one in this trip.
pub fn in_trip<'a>(d: &'a Data, r: &'a Record, trip: &str) -> Option<&'a Record> { alike(d, r).find(|o| o.text("trip") == Some(trip)) }
/// Another one this person is on. Of those without a name nobody knows whether they are the same.
pub fn elsewhere<'a>(d: &'a Data, r: &'a Record, who: &str) -> Option<&'a Record> { alike(d, r).find(|o| who != UNNAMED && is_on(d, o, who)) }

/// Whether both can be one: not with two bookings.
fn fit(d: &Data, a: &Record, b: &Record) -> bool {
    let code = |r: &Record| d.get(r.text("booking")?)?.text("code").map(tidy).filter(|c| !c.is_empty());
    match (code(a), code(b)) { (Some(x), Some(y)) => x == y, _ => true }
}

/// Makes the two one, in the trip of `here`. The live one stays, for it is kept fresh, else `here`: what it lacks it gets from the other, with who is on it and what services said.
pub fn one_of(d: &Data, here: &Record, other: &Record) -> Vec<Step> {
    let (keep, go) = if d.followed(&here.id).is_none() && d.followed(&other.id).is_some() { (other, here) } else { (here, other) };
    let mut out: Vec<Step> = go.fields().filter(|f| *f != "trip" && empty(keep.get(f))).filter_map(|f| Some(set(&keep.id, f, go.get(f).filter(|v| !empty(Some(v)))?.clone()))).collect();
    // No note is lost.
    if let (Some(a), Some(b)) = (keep.text("note"), go.text("note")) && !a.is_empty() && !b.is_empty() && !a.contains(b) { out.push(set(&keep.id, "note", format!("{a}\n\n{b}").into())) }
    if let Some(t) = here.text("trip") && keep.text("trip") != Some(t) { out.push(set(&keep.id, "trip", t.into())) }
    let end = |r: &Record| r.id.split_once(':').map(|x| x.1.to_string()).unwrap_or_default();
    let (to, from) = (end(keep), end(go));
    for a in d.records.values().filter(|r| r.kind() == "answer") {
        let Some((what, rest)) = a.id.strip_prefix("answer:").and_then(|x| x.split_once('-')).and_then(|(w, x)| Some((w, x.strip_prefix(&from)?))).filter(|x| x.1.is_empty() || x.1.starts_with('-')) else { continue };
        let id = format!("answer:{what}-{to}{rest}");
        if d.get(&id).is_none() { out.extend(a.fields().filter_map(|f| Some(set(&id, f, a.get(f)?.clone())))) }
    }
    out.push(Step::Delete(go.id.clone()));
    out
}

/// `come` are now on `here` too: their own ones of the same journey become one with it. One that others are on as well stays theirs.
pub fn joined(d: &Data, here: &Record, come: &[&str], left: &mut BTreeSet<String>, out: &mut Vec<Step>) {
    let on: BTreeSet<&str> = here.members("people").chain(come.iter().copied()).collect();
    // One at most: a second would need the first to be written before.
    let Some((who, other)) = come.iter().find_map(|p| Some((*p, elsewhere(d, here, p)?))) else { return };
    if other.members("people").all(|p| on.contains(p)) {
        left.extend(other.text("trip").filter(|t| here.text("trip") != Some(*t)).map(String::from));
        let one = one_of(d, here, other);
        // What was just written of the one that goes is said of the one that stays.
        if one.contains(&Step::Delete(here.id.clone())) { for s in out.iter_mut() { if let Step::Set(r, f, _) = s && *r == here.id && f != "trip" { *r = other.id.clone() } } }
        return out.extend(one)
    }
    let me = format!("people/{who}");
    out.extend(other.fields().filter(|f| f.starts_with(&format!("{me}/")) && empty(here.get(f))).filter_map(|f| Some(set(&here.id, f, other.get(f)?.clone()))));
    out.push(set(&other.id, &me, false.into()));
}
/// The trips among these that have nothing in them any more, nor anything of their own: they go too.
pub fn emptied(d: &Data, left: &BTreeSet<String>, steps: &[Step]) -> Vec<Step> {
    const PLAIN: [&str; 5] = ["name", "owner", "start", "end", "destination"];
    let gone = |i: &String, t: &str| steps.iter().any(|s| match s { Step::Delete(x) => x == i, Step::Set(x, f, v) => x == i && f == "trip" && v != t, _ => false });
    left.iter().filter_map(|t| d.trip(t)).filter(|t| t.items.iter().all(|i| gone(i, &t.id))).filter(|t| d.get(&t.id).is_some_and(|r| r.fields().all(|f| PLAIN.contains(&f) || f.starts_with("people/") || empty(r.get(f))))).map(|t| Step::Delete(t.id.clone())).collect()
}

/// Steps that would make `new`, turned into those that fill in one that is there: only what is empty, and nothing at all if there is no news.
pub fn onto(d: &Data, keep: &Record, new: &str, steps: Vec<Step>) -> Vec<Step> {
    // An hour takes the place of a day alone.
    let hour = |f: &str, v: &Value| keep.moment(f).is_some_and(|m| m.day_only) && serde_json::from_value::<Moment>(v.clone()).is_ok_and(|m| !m.day_only);
    let mut out: Vec<Step> = steps.into_iter().filter_map(|s| match s {
        Step::Create(r) if r == new => None,
        Step::Set(r, f, v) if r == new => (f != "trip" && (empty(keep.get(&f)) || hour(&f, &v))).then(|| Step::Set(keep.id.clone(), f, v)),
        Step::Set(r, f, v) if d.get(&r).and_then(|x| x.get(&f)) == Some(&v) => None,
        s => Some(s),
    }).collect();
    // What was made only for a field that is not written: a booking, a place.
    while let Some(lone) = out.iter().find_map(|s| match s { Step::Create(c) if !out.iter().any(|o| matches!(o, Step::Set(r, f, v) if r != c && (v.as_str() == Some(c) || f.contains(c.as_str())))) => Some(c.clone()), _ => None }) {
        out.retain(|s| !matches!(s, Step::Create(r) | Step::Set(r, ..) if *r == lone));
    }
    out
}

#[cfg(test)]
#[path = "same_tests.rs"]
mod tests;
