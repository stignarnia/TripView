use crate::{Moment, Stamp};
use serde_json::Value;
use std::collections::BTreeMap;

/// The value of a field, and when it was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact { pub value: Value, pub stamp: Stamp }

pub(crate) const DELETED: &str = "deleted";

/// One thing. Its id starts with its kind: `trip:…`, `flight:…`.
#[derive(Clone, Debug, PartialEq)]
pub struct Record { pub id: String, pub(crate) fields: BTreeMap<String, Fact> }

impl Record {
    pub fn kind(&self) -> &str { kind_of(&self.id) }

    /// A field that was emptied holds null, and counts as missing.
    pub fn get(&self, field: &str) -> Option<&Value> { self.fields.get(field).map(|f| &f.value).filter(|v| !v.is_null()) }
    pub fn text(&self, field: &str) -> Option<&str> { self.get(field)?.as_str().filter(|t| !t.is_empty()) }
    pub fn moment(&self, field: &str) -> Option<Moment> { serde_json::from_value(self.get(field)?.clone()).ok() }
    pub fn fields(&self) -> impl Iterator<Item = &str> { self.fields.keys().map(String::as_str).filter(|f| *f != DELETED && self.get(f).is_some()) }

    /// Members of a set kept as fields: `people/<id>` = true. Two devices can add to it at once.
    pub fn members<'a>(&'a self, set: &'a str) -> impl Iterator<Item = &'a str> {
        self.fields().filter_map(move |f| f.strip_prefix(set)?.strip_prefix('/')).filter(move |m| !m.contains('/') && self.get(&format!("{set}/{m}")) == Some(&Value::Bool(true)))
    }

    /// Shows what another record knows where nothing is said here. For looking at only: nothing is written.
    pub fn fill(&mut self, from: &Record, fields: &serde_json::Map<String, Value>) {
        let Some(stamp) = from.fields.values().map(|f| &f.stamp).max() else { return };
        for (k, v) in fields { if self.get(k).is_none() { self.fields.insert(k.clone(), Fact { value: v.clone(), stamp: stamp.clone() }); } }
    }

    pub(crate) fn deleted_at(&self) -> Option<&Stamp> { self.fields.get(DELETED).filter(|f| f.value == Value::Bool(true)).map(|f| &f.stamp) }
    /// Deleted, and not edited since.
    pub fn is_deleted(&self) -> bool { self.deleted_at().is_some_and(|gone| !self.fields.values().any(|f| f.stamp > *gone)) }
}

pub(crate) fn kind_of(id: &str) -> &str { id.split(':').next().unwrap_or_default() }
