//! The seats of a plane, from the layouts in `seats/`: how such a file is written is told in its README. Which one a flight has, `planes.rs` finds.

/// What stands where a group of seats would be.
#[derive(Clone, Debug, PartialEq)]
pub enum Block { Seats(String), Toilet, Galley, Nothing }
#[derive(Clone, Debug, PartialEq)]
pub enum Line { /** `more`: the seats with more room for the legs. `dark`: those at the side, but without a window. `exit`: those at an emergency exit. */ Row { n: u8, blocks: Vec<Block>, more: String, dark: String, exit: String }, Exit, /** What begins here, as it is in `CLASSES`. */ Class(&'static str), /** Another deck begins. */ Deck(bool), Rooms(Vec<Block>) }
/// As they are written in the files, and as the class of a traveller is.
const CLASSES: &[(&str, &str)] = &[("first", "first"), ("business", "business"), ("premium", "premium economy"), ("economy", "economy")];
#[derive(Clone, Debug, PartialEq)]
pub struct Cabin { /** The most seats of each group. */ pub groups: Vec<usize>, pub lines: Vec<Line>, /** The rows between the wings. */ pub wing: Option<(u8, u8)> }

fn span(s: &str) -> Option<(u8, u8)> { let (a, b) = s.split_once('-').unwrap_or((s, s)); Some((a.parse().ok()?, b.parse().ok()?)).filter(|(a, b)| a <= b) }
fn block(s: &str) -> Block { match s { "wc" => Block::Toilet, "galley" => Block::Galley, s if s.chars().all(|c| c == '-') => Block::Nothing, s => Block::Seats(s.into()) } }

impl Cabin {
    pub fn read(text: &str) -> Option<Self> {
        let (head, body) = text.split_once("\n\n")?;
        let wing = head.lines().find_map(|l| span(l.strip_prefix("wing ")?.trim()));
        let mut lines = vec![];
        for l in body.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let mut words: Vec<&str> = l.split_whitespace().collect();
            if words == ["exit"] { lines.push(Line::Exit); continue }
            if let ["class", c] = words[..] { lines.extend(CLASSES.iter().find(|x| x.0 == c).map(|x| Line::Class(x.1))); continue }
            if let ["deck", d] = words[..] { lines.push(Line::Deck(d == "upper")); continue }
            let Some((a, b)) = span(words[0]) else { lines.push(Line::Rooms(words.into_iter().map(block).collect())); continue };
            words.remove(0);
            let mut mark = |name: &str| { let at = words.iter().position(|w| w.split(':').next() == Some(name))?; Some(words.remove(at).split_once(':').map_or(String::new(), |m| m.1.to_string())) };
            let marks = [mark("more"), mark("dark"), mark("exit")];
            let blocks: Vec<Block> = words.into_iter().map(block).collect();
            let all: String = blocks.iter().filter_map(|b| match b { Block::Seats(s) => Some(s.replace('-', "")), _ => None }).collect();
            let [more, dark, exit] = marks.map(|m| match m { Some(m) if m.is_empty() => all.clone(), Some(m) => m, None => String::new() });
            lines.extend((a..=b).map(|n| Line::Row { n, blocks: blocks.clone(), more: more.clone(), dark: dark.clone(), exit: exit.clone() }));
        }
        let wide = lines.iter().map(|l| match l { Line::Row { blocks, .. } | Line::Rooms(blocks) => blocks.len(), _ => 0 }).max()?;
        let mut groups = vec![0; wide];
        for l in &lines { if let Line::Row { blocks, .. } = l { for (i, b) in blocks.iter().enumerate() { if let Block::Seats(s) = b { groups[i] = groups[i].max(s.chars().count()) } } } }
        let c = Self { groups, lines, wing };
        (c.count() > 0).then_some(c)
    }
    pub fn seats(&self) -> impl Iterator<Item = String> + '_ {
        self.lines.iter().flat_map(|l| match l { Line::Row { n, blocks, .. } => blocks.iter().flat_map(|b| match b { Block::Seats(s) => s.as_str(), _ => "" }.chars()).filter(|c| *c != '-').map(|c| format!("{n}{c}")).collect(), _ => vec![] })
    }
    /// What is special about a seat, by what is around it. The first and the last are so in their own column.
    pub fn special(&self, seat: &str) -> Vec<&'static str> {
        let has = |l: &Line, c: char| matches!(l, Line::Row { blocks, .. } if blocks.iter().any(|b| matches!(b, Block::Seats(s) if s.contains(c))));
        let Some(c) = seat.chars().last() else { return vec![] };
        let Some(at) = self.lines.iter().position(|l| has(l, c) && matches!(l, Line::Row { n, .. } if format!("{n}{c}") == seat)) else { return vec![] };
        let Line::Row { n, more, dark, exit, .. } = &self.lines[at] else { return vec![] };
        let (first, last) = (!self.lines[..at].iter().any(|l| has(l, c)), !self.lines[at + 1..].iter().any(|l| has(l, c)));
        // The door before the first row is no emergency exit one sits at.
        let door = !first && exit.contains(c);
        [(more.contains(c), "More legroom"), (dark.contains(c), "No window"), (door, "Exit row"), (first, "First row"), (last, "Last row"), (self.wing.is_some_and(|(a, b)| (a..=b).contains(n)), "Over the wing")].into_iter().filter_map(|(is, w)| is.then_some(w)).collect()
    }
    pub fn count(&self) -> usize { self.seats().count() }
    pub fn has(&self, seat: &str) -> bool { self.seats().any(|s| s == seat) }
}
/// "012 a" is seat 12A. None if it is not one seat.
pub fn typed(text: &str) -> Option<String> {
    let t: String = text.trim().to_uppercase().split_whitespace().collect();
    let at = t.find(|c: char| !c.is_ascii_digit())?;
    let n: u8 = t[..at].parse().ok()?;
    (t.len() == at + 1 && t.as_bytes()[at].is_ascii_uppercase()).then(|| format!("{n}{}", &t[at..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planes::{Match, Pictures};
    use jiff::civil::date;
    fn folder() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../seats") }
    #[test]
    fn every_layout_is_read_and_has_as_many_seats_as_it_says() {
        let mut n = 0;
        for f in std::fs::read_dir(folder()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "txt")) {
            let text = std::fs::read_to_string(&f).unwrap();
            let c = Cabin::read(&text).unwrap_or_else(|| panic!("{f:?}"));
            assert!(text.lines().next().unwrap().ends_with(&format!(": {} seats", c.count())), "{f:?} has {}", c.count());
            let mut all: Vec<_> = c.seats().collect(); all.sort(); all.dedup();
            assert_eq!(all.len(), c.count(), "{f:?} has a seat twice");
            for l in &c.lines { if let Line::Row { blocks, .. } | Line::Rooms(blocks) = l { assert_eq!(blocks.len(), c.groups.len(), "{f:?}: {l:?}") } }
            n += 1;
        }
        assert!(n > 0);
        // A map of a type the app has no name for could never be found.
        let index = std::fs::read_to_string(folder().join("index.json")).unwrap(); let named: Vec<String> = crate::live::planes().collect();
        for (_, rest) in index.match_indices("\"type\": \"").map(|(at, m)| index.split_at(at + m.len())) { let code = rest.split('"').next().unwrap(); assert!(named.iter().any(|n| n.ends_with(&format!("({code})"))), "{code} has no name in live.rs") }
    }
    #[test]
    fn a_max_is_shown_a_similar_one() {
        let p = Pictures::open(&folder());
        let near = |k, y| p.find(Some("FR"), Some(k), None, Some(date(y, 5, 1))).map(|p| (p.path.file_name().unwrap().to_str().unwrap().to_string(), p.near));
        let file = || "FR-B738.txt".to_string();
        assert_eq!((near("B738", 2024), near("B738", 2010), near("B38M", 2030), near("A388", 2024)), (Some((file(), Match::Same)), Some((file(), Match::Similar)), Some((file(), Match::Similar)), None));
        let c = Cabin::read(&std::fs::read_to_string(folder().join(file())).unwrap()).unwrap();
        assert_eq!((c.has("1A"), c.has("1D"), c.has("13A"), c.has("33F"), c.has("34A")), (true, false, false, true, false));
        assert_eq!((c.special("1A"), c.special("1D"), c.special("2D"), c.special("5C"), c.special("16A"), c.special("15A"), c.special("33F")), (vec!["More legroom", "First row"], vec![], vec!["More legroom", "First row"], vec![], vec!["More legroom", "Exit row", "Over the wing"], vec!["Over the wing"], vec!["Last row"]));
        assert_eq!((typed(" 02 c"), typed("12"), typed("12AB"), typed("")), (Some("2C".into()), None, None, None));
    }
}
