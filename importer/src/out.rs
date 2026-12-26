use anyhow::Result;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use tripview_core::{Source, Store};

/// What the sources say, gathered before anything is written.
#[derive(Default)]
pub struct Out { pub said: BTreeMap<(String, String, String), Value>, pub notes: BTreeSet<String> }

impl Out {
    pub fn say(&mut self, source: &Source, record: &str, field: &str, value: impl Into<Value>) {
        let value = value.into();
        if empty(&value) { return }
        let key = (source.0.clone(), record.to_string(), field.to_string());
        // The first word stays: one source cannot say two things of one field.
        if let Some(old) = self.said.get(&key) { if *old != value { self.notes.insert(format!("{} says two things about {record} {field}: the first is kept", source.0)); } return }
        self.said.insert(key, value);
    }
    pub fn note(&mut self, text: impl Into<String>) { self.notes.insert(text.into()); }
    pub fn get(&self, source: &Source, record: &str, field: &str) -> Option<&Value> { self.said.get(&(source.0.clone(), record.into(), field.into())) }
    pub fn write(&self, store: &mut Store) -> Result<()> {
        let sources: BTreeSet<_> = self.said.keys().map(|k| k.0.clone()).collect();
        for s in sources {
            store.edit(&Source(s.clone()), |e| self.said.iter().filter(|(k, _)| k.0 == s).try_for_each(|((_, r, f), v)| e.set(r, f, v.clone())))?;
        }
        Ok(())
    }
}

pub fn empty(v: &Value) -> bool {
    match v { Value::Null => true, Value::String(s) => s.trim().is_empty(), Value::Array(a) => a.is_empty(), Value::Object(o) => o.is_empty(), _ => false }
}

/// Which fields a source has, and which of them were read.
#[derive(Default)]
pub struct Seen { fields: BTreeMap<(String, String), usize>, read: BTreeSet<(String, String)> }

impl Seen {
    pub fn all(&mut self, kind: &str, v: &Value) { self.walk(kind, "", v) }
    fn walk(&mut self, kind: &str, path: &str, v: &Value) {
        match v {
            Value::Object(o) => for (k, v) in o { self.walk(kind, &if path.is_empty() { k.clone() } else { format!("{path}.{k}") }, v) },
            Value::Array(a) => for v in a { self.walk(kind, path, v) },
            v if empty(v) => {}
            _ => *self.fields.entry((kind.into(), path.into())).or_default() += 1,
        }
    }
    /// `at` is where `v` sits in the whole, `path` is inside `v`.
    pub fn take(&mut self, kind: &str, at: &str, v: &Value, path: &str) -> Option<Value> {
        self.read.insert((kind.into(), if at.is_empty() { path.into() } else { format!("{at}.{path}") }));
        let found = path.split('.').try_fold(v, |v, k| v.get(k))?;
        (!empty(found)).then(|| found.clone())
    }
    pub fn text(&mut self, kind: &str, at: &str, v: &Value, path: &str) -> Option<String> { Some(self.take(kind, at, v, path)?.as_str()?.trim().to_string()) }

    /// Fields nobody read: those left out on purpose, with the reason, and those simply forgotten.
    pub fn unread<'a>(&'a self, on_purpose: &'a [(&str, &str)]) -> (Vec<(String, &'a str)>, Vec<String>) {
        let (mut meant, mut forgotten) = (Vec::new(), Vec::new());
        for ((kind, path), n) in &self.fields {
            if self.read.iter().any(|(k, p)| k == kind && (p == path || path.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with('.')))) { continue }
            match on_purpose.iter().find(|(p, _)| path == p || path.ends_with(&format!(".{p}")) || path.strip_prefix(p).is_some_and(|r| r.starts_with('.')) || path.contains(&format!(".{p}."))) {
                Some((_, why)) => meant.push((format!("{kind}: {path} ({n})"), *why)),
                None => forgotten.push(format!("{kind}: {path} ({n})")),
            }
        }
        (meant, forgotten)
    }
}
