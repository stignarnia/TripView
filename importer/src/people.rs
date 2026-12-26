use std::collections::{BTreeMap, BTreeSet};
use tripview_core::kinds::ME;

/// Tickets write one person in many ways: "Sig.ra ROSSI ANNA", "Anna Rossi", "Rossi Annamrs".
pub struct People { ids: BTreeMap<BTreeSet<String>, String>, names: BTreeMap<String, String>, known: BTreeSet<BTreeSet<String>> }

const TITLES: &[&str] = &["sig", "sigra", "sigri", "signor", "signora", "mr", "mrs", "ms", "miss", "mstr", "dr", "chd", "inf"];
/// Phrases that KAYAK took for a passenger, and the title of a child on an Italian ticket.
const NOBODY: &[&str] = &["assegnazione automatica", "bagaglio a mano"];
const CHILD: &str = "bambino a ";

pub struct Read { words: Vec<String>, pub title: Option<String> }

fn read(name: &str) -> Option<Read> {
    let mut name = name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    if NOBODY.contains(&name.as_str()) || name.is_empty() { return None }
    let mut title = None;
    if let Some(rest) = name.strip_prefix(CHILD) { title = Some("child".to_string()); name = rest.into() }
    let mut words: Vec<String> = name.split(' ').map(Into::into).collect();
    words.retain(|w| { let is = TITLES.contains(&w.replace('.', "").as_str()); if is { title = Some(w.clone()) } !is });
    (!words.is_empty()).then_some(Read { words, title })
}
fn key(words: &[String]) -> BTreeSet<String> { words.iter().cloned().collect() }

impl People {
    /// From every name in the data. Whoever appears most often is the user.
    pub fn new(all: &[String]) -> Self {
        let reads: Vec<Read> = all.iter().filter_map(|n| read(n)).collect();
        let known: BTreeSet<_> = reads.iter().map(|r| key(&r.words)).collect();
        let mut count: BTreeMap<BTreeSet<String>, BTreeMap<Vec<String>, usize>> = BTreeMap::new();
        let mut seen: BTreeMap<BTreeSet<String>, usize> = BTreeMap::new();
        for r in &reads { let words = unstick(&r.words, &known); *seen.entry(key(&words)).or_default() += 1; *count.entry(key(&words)).or_default().entry(words).or_default() += if r.title.is_some() || words != r.words { 10 } else { 1 } }
        let me = seen.into_iter().max_by_key(|(_, n)| *n).map(|(k, _)| k);
        let (mut ids, mut names) = (BTreeMap::new(), BTreeMap::new());
        for (k, ways) in count {
            // Next to a title is the first name: "Sig. Bob Stone", "Stone Bobmr". Such a name counts more.
            let best = ways.iter().max_by_key(|(_, n)| **n).unwrap().0;
            let id = if Some(&k) == me.as_ref() { ME.to_string() } else { format!("person:kayak-{}", k.iter().cloned().collect::<Vec<_>>().join("-")) };
            names.insert(id.clone(), best.iter().map(|w| { let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect::<Vec<_>>().join(" "));
            ids.insert(k, id);
        }
        Self { ids, names, known }
    }
    pub fn find(&self, name: &str) -> Option<(&str, Option<String>)> {
        let r = read(name)?;
        Some((self.ids.get(&key(&unstick(&r.words, &self.known)))?, r.title))
    }
    pub fn names(&self) -> &BTreeMap<String, String> { &self.names }
}

/// "Annamrs" is Anna, if there is an Anna with otherwise the same name.
fn unstick(words: &[String], known: &BTreeSet<BTreeSet<String>>) -> Vec<String> {
    for (i, w) in words.iter().enumerate() {
        for t in ["mrs", "mr", "ms", "miss", "mstr"] {
            let Some(short) = w.strip_suffix(t).filter(|s| s.len() > 1) else { continue };
            let mut other = words.to_vec(); other[i] = short.into();
            if known.contains(&key(&other)) { let first = other.remove(i); other.insert(0, first); return other }
        }
    }
    words.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_person_written_in_many_ways_is_one_person() {
        let all = ["Ann Reed", "Ann Reed", "Ann Reed", "Sig.ra ANN REED", "Assegnazione automatica", "Stone Bobmr", "STONE BOB", "Sig. BOB STONE", "Bambino a CLEO DE REED", "Cleo De Reed"].map(String::from);
        let p = People::new(&all);
        assert_eq!(p.names().len(), 3);
        assert_eq!(p.find("REED  ann").unwrap().0, ME);
        assert_eq!(p.find("Stone Bobmr").unwrap().0, p.find("Bob Stone").unwrap().0);
        assert_eq!(p.names()[p.find("stone bob").unwrap().0], "Bob Stone");
        assert_eq!(p.find("Bambino a CLEO DE REED").unwrap().1.as_deref(), Some("child"));
        assert!(p.find("Bagaglio a mano").is_none());
    }
}
