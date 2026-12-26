use crate::{Moment, Stamp};
use serde_json::Value;
use std::collections::BTreeMap;

/// Who says so. Text, so that a source added later survives in an older version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Source(pub String);

impl Source {
    pub fn me() -> Self { Self("me".into()) }
    /// An online service, such as `live:aerodatabox`.
    pub fn live(service: &str) -> Self { Self(format!("live:{service}")) }
    pub fn kayak() -> Self { Self("kayak".into()) }
    pub fn byair() -> Self { Self("byair".into()) }
    /// Lower is believed first.
    fn rank(&self) -> u8 {
        match self.0.split(':').next() { Some("me") => 0, Some("live") => 1, Some("kayak") => 2, Some("byair") => 3, _ => 4 }
    }
}

/// One source's word on one field.
#[derive(Clone, Debug, PartialEq)]
pub struct Said { pub source: Source, pub value: Value, pub stamp: Stamp }

pub(crate) const DELETED: &str = "deleted";

/// Everything known about one thing. Its id starts with its kind: `trip:…`, `flight:…`.
#[derive(Clone, Debug, PartialEq)]
pub struct Record { pub id: String, pub(crate) fields: BTreeMap<String, Vec<Said>> }

impl Record {
    pub fn kind(&self) -> &str { kind_of(&self.id) }

    /// What to show: the most trusted source, and its newest word. Null withdraws what a source said.
    pub fn get(&self, field: &str) -> Option<&Value> { self.said(field).first().map(|s| &s.value) }
    pub fn text(&self, field: &str) -> Option<&str> { self.get(field)?.as_str().filter(|t| !t.is_empty()) }
    pub fn moment(&self, field: &str) -> Option<Moment> { serde_json::from_value(self.get(field)?.clone()).ok() }

    /// Every source's word, most trusted first.
    pub fn said(&self, field: &str) -> Vec<&Said> {
        let mut all: Vec<_> = self.fields.get(field).into_iter().flatten().filter(|s| !s.value.is_null()).collect();
        all.sort_by(|a, b| a.source.rank().cmp(&b.source.rank()).then_with(|| b.stamp.cmp(&a.stamp)));
        all
    }
    /// The words that disagree with the one shown.
    pub fn disputed(&self, field: &str) -> Vec<&Said> {
        let mut all = self.said(field);
        if all.is_empty() { return all }
        let shown = all.remove(0);
        all.retain(|s| s.value != shown.value);
        all
    }
    pub fn fields(&self) -> impl Iterator<Item = &str> { self.fields.keys().map(String::as_str).filter(|f| *f != DELETED && self.get(f).is_some()) }

    /// Members of a set kept as fields: `people/<id>` = true. Two devices can add to it at once.
    pub fn members<'a>(&'a self, set: &'a str) -> impl Iterator<Item = &'a str> {
        self.fields().filter_map(move |f| f.strip_prefix(set)?.strip_prefix('/')).filter(move |m| !m.contains('/') && self.get(&format!("{set}/{m}")) == Some(&Value::Bool(true)))
    }

    pub(crate) fn deleted_at(&self) -> Option<&Stamp> {
        let last = self.fields.get(DELETED)?.iter().max_by(|a, b| a.stamp.cmp(&b.stamp))?;
        (last.value == Value::Bool(true)).then_some(&last.stamp)
    }
    /// Deleted, and not edited by the user since. An import or an online service cannot bring it back.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at().is_some_and(|gone| !self.fields.iter().any(|(name, said)| name != DELETED && said.iter().any(|s| s.source.rank() == 0 && s.stamp > *gone)))
    }
}

pub(crate) fn kind_of(id: &str) -> &str { id.split(':').next().unwrap_or_default() }
