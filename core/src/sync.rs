//! The file a device leaves on the server: all it knows, one field to a line, after a line about the file itself.
use crate::{Entry, Store};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

const VERSION: u32 = 1;
#[derive(Serialize, Deserialize)]
struct Head { tripview: u32, device: String, facts: usize }

pub fn write(store: &Store) -> Result<String> { write_some(store.device(), &store.entries()?.iter().collect::<Vec<_>>()) }
/// The same of one parcel.
pub fn write_some(device: &str, all: &[&Entry]) -> Result<String> {
    let mut out = serde_json::to_string(&Head { tripview: VERSION, device: device.into(), facts: all.len() })?;
    for e in all { out.push('\n'); out.push_str(&serde_json::to_string(e)?) }
    out.push('\n');
    Ok(out)
}

/// Whose file it is, and what is in it. A file cut short on its way is an error, not a shorter file.
pub fn read(text: &str) -> Result<(String, Vec<Entry>)> {
    let mut lines = text.lines();
    let head: Head = serde_json::from_str(lines.next().context("an empty file")?).context("not a TripView file")?;
    ensure!(head.tripview <= VERSION, "written by a newer TripView");
    let all: Vec<Entry> = lines.map(serde_json::from_str).collect::<serde_json::Result<_>>().context("a broken line")?;
    ensure!(all.len() == head.facts, "the file is not whole: {} of {}", all.len(), head.facts);
    Ok((head.device, all))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_new_device_gets_everything_from_the_file() {
        let (mut a, mut b) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
        a.edit(|e| { e.set("trip:1", "name", "Two\nlines, \"quoted\"")?; e.set("trip:1", "people/person:me", true)?; e.set("place:1", "at", json!([10.000000000000002, -3.5]))?; e.set("trip:2", "name", "Gone") }).unwrap();
        a.edit(|e| e.delete("trip:2")).unwrap();
        let text = write(&a).unwrap();
        assert_eq!(text.lines().count(), 1 + a.entries().unwrap().len());
        let (from, all) = read(&text).unwrap();
        b.merge(&all).unwrap();
        assert_eq!((from.as_str(), b.entries().unwrap()), (a.device(), a.entries().unwrap()));
        assert!(b.get("trip:2").unwrap().is_none());
    }
    #[test]
    fn half_a_file_is_refused() {
        let mut a = Store::in_memory().unwrap();
        a.edit(|e| { e.set("trip:1", "name", "X")?; e.set("trip:1", "note", "Y") }).unwrap();
        let text = write(&a).unwrap();
        let cut = text.lines().take(2).collect::<Vec<_>>().join("\n");
        assert!(read(&cut).is_err() && read(&text[..text.len() - 9]).is_err() && read("").is_err() && read("{}").is_err());
    }
}
