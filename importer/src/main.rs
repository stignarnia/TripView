//! Brings KAYAK and byAir into TripView, once: `cargo run -p tripview-importer -- <import folder> <byAir csv> <data folder>`.
//! Doing it again changes nothing. `homes.json` in the import folder says where the user lived, and when.
mod byair;
mod kayak;
mod out;
mod people;
mod trips;
mod zones;

use anyhow::{Context, Result, bail};
use std::{collections::BTreeMap, fs, path::PathBuf};
use tripview_core::{Files, Record, Store, kinds::{KINDS, ME, TRAVELLER}};

fn main() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    let [import, csv, data] = &args[..] else { bail!("tripview-importer <import folder> <byAir csv> <data folder>") };
    let homes = serde_json::from_slice::<Vec<trips::Home>>(&fs::read(import.join("homes.json")).context("reading homes.json")?)?;
    let files = Files::open(data.join("files"))?;
    let mut store = Store::open(&data.join("tripview.db"))?;
    let (mut out, mut seen) = (out::Out::default(), out::Seen::default());
    let found = kayak::read(&import.join("kayak/raw"), &files, &mut out, &mut seen)?;
    byair::read(csv, &homes, &found, &mut out, &mut seen)?;
    let before = store.entries()?;
    out.write(&mut store)?;
    let after = store.entries()?;
    report(&store, &out, &seen, &found, before.len(), after.len(), before == after)
}

fn report(store: &Store, out: &out::Out, seen: &out::Seen, found: &kayak::Found, before: usize, after: usize, same: bool) -> Result<()> {
    println!("# Import\n\n{before} -> {after} facts{}\n", if same { ", nothing changed" } else { "" });
    let mut all: BTreeMap<&str, Vec<Record>> = BTreeMap::new();
    for k in KINDS { let r = store.all(k.id)?; if !r.is_empty() { println!("- {}: {}", k.name, r.len()); all.insert(k.id, r); } }
    let (meant, forgotten) = seen.unread(kayak::ON_PURPOSE);
    println!("\n## Not mapped: {}\n", forgotten.len()); for f in forgotten { println!("- {f}") }
    println!("\n## Left out on purpose, still in the original\n"); let mut why: BTreeMap<&str, Vec<String>> = BTreeMap::new(); for (f, w) in meant { why.entry(w).or_default().push(f) } for (w, f) in why { println!("- {w}: {}", f.join("; ")) }
    println!("\n## Shown under Other, because no kind describes them\n");
    let mut other: BTreeMap<String, usize> = BTreeMap::new();
    for (k, rs) in &all { let kind = tripview_core::kinds::kind(k).unwrap(); for r in rs { for f in r.fields() {
        let known = kind.fields.iter().any(|d| d.key == f) || match f.split('/').collect::<Vec<_>>()[..] { [set, _] => kind.fields.iter().any(|d| d.key == set), [_, _, what] => TRAVELLER.iter().any(|d| d.key == what), _ => false };
        if !known { *other.entry(format!("{k}.{f}")).or_default() += 1 }
    } } }
    for (f, n) in other { println!("- {f} ({n})") }
    println!("\n## Sources that disagree\n");
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    for (k, rs) in &all { for r in rs { for f in r.fields().filter(|f| *f != "raw") { if !r.disputed(f).is_empty() { *n.entry(format!("{k}.{f}")).or_default() += 1 } } } }
    for (f, n) in n { println!("- {f}: {n}") }
    println!("\n## Worth knowing\n"); for n in &out.notes { println!("- {n}") }
    println!("\n## People\n"); for (id, name) in &found.people { println!("- {name}{}", if id == ME { " (you)" } else { "" }) }

    println!("\n## Trips\n");
    let mut trips = all.remove("trip").unwrap_or_default(); trips.sort_by_key(|t| t.text("start").unwrap_or_default().to_string());
    for (title, whose) in [("Yours", true), ("Friends', whose?", false)] {
        println!("### {title}\n");
        for t in trips.iter().filter(|t| (t.text("owner") == Some(ME)) == whose) {
            let mut items = Vec::new(); for i in store.pointing("trip", &t.id)? { items.push((i.moment("departs").filter(|_| i.kind() != "stay").or(i.moment("arrives")).map(|m| m.order()), i)) } items.sort_by_key(|i| i.0);
            let mut line = Vec::new();
            for (_, i) in &items { line.push(match i.kind() { "flight" => format!("{}-{}", end(i, "from"), end(i, "to")), k => k.to_string() }) }
            println!("- {} to {} **{}**{}: {}", t.text("start").unwrap_or("?"), t.text("end").unwrap_or("?"), t.text("name").unwrap_or("?"), if t.get("guessed").is_some() { "" } else { " (KAYAK)" }, line.join(", "));
        }
        println!();
    }
    let stray = store.stray_items()?; println!("Items without a trip: {}", stray.len());
    Ok(())
}
fn end<'a>(r: &'a Record, f: &str) -> &'a str { r.text(f).unwrap_or("?").trim_start_matches("place:airport-") }
