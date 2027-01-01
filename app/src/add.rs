//! A new flight: read from what was typed or pasted, shown to the user, and only then written.
use crate::{airlines, data::{Data, Trip}, edit::Step, rides::{self, Ride}, stays::{self, Stay}};
use anyhow::Result;
use jiff::{ToSpan, civil::{Date, Time}, tz::TimeZone};
use serde_json::{Value, json};
use tripview_core::{Moment, Record, airports::{self, Airport}, kinds::{ME, UNNAMED}, new_id};

/// As it stands in the form. What was not found is empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft { pub number: String, pub date: String, pub from: String, pub to: String, pub leaves: String, pub lands: String, pub code: String, pub seat: String, /// The code of the airline that flies it for the one that sells it.
    pub operator: String, /// When boarding begins: only a boarding pass says it.
    pub boarding: String, /// Whom the bar codes are for, as they write it ("REED/ANN"), each with their seat.
    pub riders: Vec<(String, String)> }

/// Whether a boarding pass that says "REED/ANNMARIAMRS" is for this person. It has room for twenty letters, and runs first names and title together.
pub fn is_named(person: &str, pass: &str) -> bool {
    let plain = |t: &str| -> String { t.to_lowercase().chars().filter_map(|c| match c { 'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => Some('a'), 'è' | 'é' | 'ê' | 'ë' => Some('e'), 'ì' | 'í' | 'î' | 'ï' => Some('i'), 'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'ø' => Some('o'), 'ù' | 'ú' | 'û' | 'ü' => Some('u'), 'ç' => Some('c'), 'ñ' => Some('n'), c => c.is_alphanumeric().then_some(c) }).collect() };
    let words: Vec<String> = person.split_whitespace().map(plain).filter(|w| !w.is_empty()).collect();
    let cut = pass.trim().len() >= 20;
    let Some((last, first)) = pass.split_once('/').map(|(a, b)| (plain(a), plain(b))) else { let p = plain(pass); let all = words.concat(); return p == all || cut && !p.is_empty() && all.starts_with(&p) };
    if last.is_empty() || first.is_empty() { return false }
    let firsts: Vec<&str> = std::iter::once(first.as_str()).chain(["mstr", "miss", "mrs", "mr", "ms", "dr"].iter().filter_map(|t| first.strip_suffix(t)).filter(|f| f.len() > 1)).collect();
    (1..words.len()).any(|k| [(&words[..k], &words[k..]), (&words[k..], &words[..k])].iter().any(|(f, l)| l.concat() == last
        // All first names, or only the first of them, or cut short.
        && (1..=f.len()).any(|n| { let name = f[..n].concat(); firsts.contains(&name.as_str()) || cut && name.starts_with(&first) })))
}

/// All flights in a text: the code of a boarding pass, a line typed by hand, or a whole confirmation.
pub fn read(text: &str, today: Date) -> Vec<Draft> {
    let mut all = with_boarding(text, today);
    // Certain only if one airline is named for the only flight, or the same one as many times as there are flights.
    let flown = operators(text);
    if let Some(Some(o)) = flown.first() && flown.iter().all(|x| *x == Some(*o)) && (all.len() == 1 || flown.len() >= all.len()) { for f in &mut all { f.operator = o.to_string() } }
    all
}
/// Boarding as every language that airlines print says it.
pub(crate) const BOARDING: &[&str] = &["boarding", "imbarco", "embarque", "embarquement", "einsteige", "abordaje"];
/// What is not when it begins: "boarding pass", "boarding group 3", "boarding closes 09:40".
const NOT_BOARDING: &[&str] = &["pass", "card", "group", "gruppo", "grupo", "zone", "zona", "priority", "close", "chiu", "cierr", "cierre", "ferm", "schlie", "end", "fine", "until"];
/// So many minutes lie between boarding and leaving.
fn fits(boarding: Time, leaves: Time) -> bool { (10..=120).contains(&((leaves - boarding).total(jiff::Unit::Minute).unwrap_or(0.) as i64).rem_euclid(1440)) }
/// The flights, and when boarding begins: the hour behind that word, or below it, where names and values stand in columns.
/// It is taken out first, or it would be read as the hour the flight leaves.
fn with_boarding(text: &str, today: Date) -> Vec<Draft> {
    let show = |t: Time| t.strftime("%H:%M").to_string();
    let parts: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    let plain = |p: &str| p.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let words: Vec<(usize, String)> = parts.iter().enumerate().map(|(i, p)| (i, plain(p))).filter(|w| !w.1.is_empty()).collect();
    let hour = |n: usize| { let (i, w) = &words[n]; let half = words.get(n + 1).map(|w| w.1.as_str()).filter(|h| ["am", "pm"].contains(h)); Some((*i, clock(&format!("{}{}", w.replace('.', ":"), half.unwrap_or_default()))?)) };
    let found: Vec<(usize, Time)> = (0..words.len()).filter(|n| BOARDING.iter().any(|b| words[*n].1.starts_with(b))).filter_map(|n| {
        let end = (n + 1..words.len().min(n + 7)).find(|m| hour(*m).is_some())?;
        (!words[n + 1..end].iter().any(|w| NOT_BOARDING.iter().any(|x| w.1.starts_with(x)))).then(|| hour(end)).flatten()
    }).collect();
    for (at, b) in found {
        let rest: String = parts.iter().enumerate().map(|(i, p)| if i == at { " " } else { *p }).collect();
        let mut all = flights(&rest, today);
        // In columns the other one may stand first.
        let Some((f, b, leaves)) = all.iter_mut().find_map(|f| match clock(&f.leaves) { None => Some((f, b, None)), Some(l) if fits(b, l) => Some((f, b, Some(l))), Some(l) if fits(l, b) => Some((f, l, Some(b))), _ => None }) else { continue };
        f.boarding = show(b); if let Some(l) = leaves { f.leaves = show(l) }
        // With no hour of leaving to hold it against, only for a single flight.
        if leaves.is_some() || all.len() == 1 { return all }
    }
    flights(text, today)
}
/// Whoever a text names after "operated by", in its order. None is one the app does not know.
fn operators(text: &str) -> Vec<Option<&'static str>> {
    const SAID: &[&str] = &["operated by", "operato da", "operado por", "operada por", "opéré par", "durchgeführt von"];
    let text = text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    let mut found: Vec<_> = SAID.iter().flat_map(|s| text.match_indices(s).map(|(i, s)| (i, airlines::named(text[i + s.len()..].trim_start_matches([':', ' ']))))).collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}
fn flights(text: &str, today: Date) -> Vec<Draft> {
    if let Some(all) = boarding_pass(text.trim_matches(['\n', '\r']), today) { return all }
    let words = words(&without_links(text));
    let numbers: Vec<(usize, usize, String)> = numbers(&words);
    let code = booking_code(&words);
    let typed = words.len() <= 14;
    let Some(first) = numbers.first() else {
        let one = Draft { code, ..part(&words, today, typed) };
        // A long text without a flight is about something else, such as a hotel.
        return if one == Draft::default() || one.from.is_empty() && !typed { vec![] } else { vec![one] };
    };
    let framed: Vec<Draft> = numbers.iter().filter_map(|n| framed(&words, n, today)).map(|d| Draft { code: code.clone(), ..d }).collect();
    if !framed.is_empty() && numbers.iter().all(|n| framed.iter().any(|d| d.number == n.2)) { let mut out: Vec<Draft> = vec![]; for d in framed { if !out.contains(&d) { out.push(d) } } return out }
    // Only one flight, however often it is named: everything in the text is about it.
    if numbers.iter().all(|n| n.2 == first.2) {
        let (whole, after) = (part(&words, today, typed), part(&words[first.1..], today, typed));
        // Some write the hour it leaves just before the number, and the other one after it.
        let near = part(&words[first.0.saturating_sub(8)..], today, typed);
        let or = |a: String, b: String| if a.is_empty() { b } else { a };
        let (from, to) = if !after.from.is_empty() { (after.from, after.to) } else if !whole.from.is_empty() { (whole.from, whole.to) } else { by_names(&words[..first.0], &words[first.1..]).unwrap_or_default() };
        // Named in passing, as on the voucher of a car: nothing says when or where.
        if !typed && from.is_empty() && near.lands.is_empty() { return vec![] }
        let (leaves, lands) = if near.lands.is_empty() { (whole.leaves, whole.lands) } else { (near.leaves, near.lands) };
        return vec![Draft { number: first.2.clone(), date: or(near.date, or(after.date, whole.date)), from, to, leaves, lands, code, ..Default::default() }];
    }
    let mut out: Vec<Draft> = vec![];
    for (n, (_, to, number)) in numbers.iter().enumerate() {
        // What belongs to a flight stands after its number.
        let mut one = Draft { number: number.clone(), code: code.clone(), ..part(&words[*to..numbers.get(n + 1).map_or(words.len(), |x| x.0)], today, typed) };
        if one.from.is_empty() && let Some((a, b)) = by_names(&words[if n == 0 { 0 } else { numbers[n - 1].1 }..numbers[n].0], &words[*to..numbers.get(n + 1).map_or(words.len(), |x| x.0)]) { (one.from, one.to) = (a, b) }
        // A confirmation often says the same flight again.
        match out.iter_mut().find(|d| d.number == one.number && (d.date == one.date || d.date.is_empty() || one.date.is_empty())) {
            Some(d) => {
                // Hours beside a route are those of this flight. Without one they may be those of the whole way.
                if !one.from.is_empty() && d.from.is_empty() { (d.from, d.to) = (one.from, one.to); if !one.leaves.is_empty() { (d.leaves, d.lands) = (one.leaves, one.lands) } }
                else if d.leaves.is_empty() { (d.leaves, d.lands) = (one.leaves, one.lands) }
                if d.date.is_empty() { d.date = one.date }
            }
            None => out.push(one),
        }
    }
    // The next flight of a connection often has no day of its own: it is that of the one before, if it leaves from where that landed, and later.
    for i in 1..out.len() {
        let (a, b) = out.split_at_mut(i); let (a, b) = (&a[i - 1], &mut b[0]);
        if b.date.is_empty() && !a.to.is_empty() && a.to == b.from && let (Some(landed), Some(leaves)) = (clock(&a.lands), clock(&b.leaves)) && leaves > landed { b.date = a.date.clone() }
    }
    out
}
/// Airports written out: "from Milano Malpensa (T2) to Nantes" behind the number, or, on electronic tickets, both names just before it.
fn by_names(before: &[String], after: &[String]) -> Option<(String, String)> {
    let found = |w: &[String]| airports::by_words(&w.iter().filter(|w| !w.starts_with('(')).map(|w| w.to_lowercase()).collect::<Vec<_>>());
    let is = |w: &String, all: &[&str]| all.contains(&w.to_lowercase().as_str());
    let told = |w: &[String]| (0..w.len()).filter(|i| is(&w[*i], &["da", "from"])).find_map(|i| (i + 2..(i + 8).min(w.len())).filter(|j| is(&w[*j], &["a", "to", "→"])).find_map(|j| {
        let a = found(&w[i + 1..j])?;
        (1..=5).rev().filter_map(|n| found(w.get(j + 1..j + 1 + n)?)).find(|b| b.code != a.code).map(|b| (a.code.to_string(), b.code.to_string()))
    }));
    if let Some(r) = told(after) { return Some(r) }
    // Up to the heading above, without the terminals.
    let start = before.iter().rposition(|w| is(w, &["from", "_"]))? + 1;
    let names: Vec<String> = before[start..].iter().scan(false, |cut, w| { let t = is(w, &["terminal", "terminal:", "/"]); let gone = t || *cut && w.len() < 3; *cut = t; Some((!gone).then(|| w.clone())) }).flatten().collect();
    if !(2..=12).contains(&names.len()) { return None }
    let mut all: Vec<_> = (1..names.len()).filter_map(|i| Some((found(&names[..i])?.code.to_string(), found(&names[i..])?.code.to_string()))).filter(|r| r.0 != r.1).collect();
    all.dedup();
    if all.len() == 1 { all.pop() } else { None }
}
/// "10:00 LIN Milan, AZ 1234, 1 March, 12:10 LIS Lisbon": the number stands between where it leaves and where it lands.
fn framed(words: &[String], n: &(usize, usize, String), today: Date) -> Option<Draft> {
    let stop = |i: usize| Some((clock(words.get(i)?)?.strftime("%H:%M").to_string(), words.get(i + 1).filter(|w| known(w))?.clone()));
    let (leaves, from) = (n.0.saturating_sub(8)..n.0).rev().find_map(stop)?;
    let end = (n.1..(n.1 + 9).min(words.len())).find(|i| stop(*i).is_some())?;
    let (lands, to) = stop(end)?;
    Some(Draft { number: n.2.clone(), date: part(&words[n.1..end], today, false).date, from, to, leaves, lands, ..Default::default() })
}
/// Links are full of digits and codes that say nothing.
pub(crate) fn without_links(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    // Thin spaces and those that keep words together are spaces.
    let t = &t.replace(['\u{a0}', '\u{2009}', '\u{202f}'], " ");
    for w in t.split_inclusive(char::is_whitespace) {
        if !w.contains("://") { out.push_str(w); continue }
        out.push_str(w.split_once('<').map_or("", |w| w.0));
        out.push(w.chars().next_back().filter(|c| c.is_whitespace()).unwrap_or(' '));
    }
    out
}

/// The bar code of a boarding pass, as text (IATA resolution 792). It has the day of the year, but no year: the nearest one is taken.
pub(crate) fn boarding_pass(t: &str, today: Date) -> Option<Vec<Draft>> {
    if !t.is_ascii() || t.len() < 58 || !t.starts_with('M') { return None }
    let legs = t[1..2].parse::<usize>().ok().filter(|n| (1..=4).contains(n))?;
    let (mut at, mut out) = (23, vec![]);
    let who = t.get(2..22)?.trim();
    for _ in 0..legs {
        let leg = t.get(at..at + 37)?;
        let cut = |a: usize, b: usize| leg[a..b].trim();
        let (from, to) = (airports::airport(cut(7, 10))?, airports::airport(cut(10, 13))?);
        let day: i16 = cut(21, 24).parse().ok().filter(|d| (1..=366).contains(d))?;
        let date = (-1..=1).filter_map(|y| Date::new(today.year() + y, 1, 1).ok()?.checked_add((day as i32 - 1).days()).ok()).min_by_key(|d| today.until(*d).map_or(i32::MAX, |s| s.get_days().abs()))?;
        let digits = cut(16, 21).trim_start_matches('0');
        out.push(Draft { number: format!("{}{digits}", cut(13, 16)), date: date.to_string(), from: from.code.into(), to: to.code.into(), code: cut(0, 7).into(), seat: cut(25, 29).trim_start_matches('0').into(), riders: if who.is_empty() { vec![] } else { vec![(who.into(), cut(25, 29).trim_start_matches('0').into())] }, ..Default::default() });
        at += 37 + usize::from_str_radix(&leg[35..37], 16).ok()?;
    }
    Some(out)
}

/// Split at spaces, and at the signs between a time or a code and the next. What stands in brackets keeps them.
pub(crate) fn words(t: &str) -> Vec<String> {
    let mut out = String::with_capacity(t.len() + 16);
    for c in t.chars() { match c { '→' | '–' | '—' | '>' => out.push_str(" → "), '<' | '|' | ',' | ';' | '•' | '·' | '=' => out.push(' '), '(' => out.push_str(" ("), ')' => out.push_str(") "), c => out.push(c) } }
    let mut all = vec![];
    for w in out.split_whitespace() {
        let w = w.trim_end_matches(['.', ':', '!', '?']);
        // LIN-LIS and 10:00-12:00
        match w.split_once(['-', '/']) { Some((a, b)) if known(a) && known(b) || clock(a).is_some() && clock(b).is_some() => all.extend([a.to_string(), "→".into(), b.to_string()]), _ => if !w.is_empty() { all.push(w.to_string()) } }
    }
    all
}
fn known(w: &str) -> bool { w.len() == 3 && w.bytes().all(|b| b.is_ascii_uppercase()) && airports::airport(w).is_some() }

fn numbers(words: &[String]) -> Vec<(usize, usize, String)> {
    let digits = |d: &str| (1..=4).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()) && !d.starts_with('0');
    let mut out = vec![];
    for (i, whole) in words.iter().enumerate() {
        // "Airbus A321" is no flight of A3.
        if i > 0 && matches!(words[i - 1].to_lowercase().as_str(), "airbus" | "aircraft" | "aeromobile" | "aereo" | "equipment" | "equipamento") { continue }
        if words.len() > 14 && matches!(whole.as_str(), "A318" | "A319" | "A320" | "A321" | "A330" | "A340" | "A350" | "A380") { continue }
        let w = whole.trim_matches(['(', ')']).to_uppercase();
        // The code with its number in one word: AZ1234, U25449.
        if let Some((a, d)) = [3, 2].into_iter().filter_map(|n| Some((w.get(..n)?, w.get(n..)?))).find(|(a, d)| airlines::airline(a, None).is_some() && digits(d)) { out.push((i, i + 1, format!("{a}{d}"))) }
        // Or in two. Then only as it is written on tickets, in capitals: "la 20" is no flight.
        else if w.len() == 2 && (whole.len() == 2 && *whole == w || *whole == format!("({w})")) && airlines::airline(&w, None).is_some() && let Some(d) = words.get(i + 1).filter(|d| d.len() >= 2 && digits(d)) { out.push((i, i + 2, format!("{w}{d}"))) }
    }
    out
}

/// Day, route and times in a part of the text.
fn part(words: &[String], today: Date, typed: bool) -> Draft {
    let mut out = Draft::default();
    if let Some(d) = (0..words.len()).find_map(|i| day(&words[i..], today)) { out.date = d.to_string() }
    // Three capitals are often a word (THE, FOR): they count in brackets, or two in a row, "to" between them or not.
    let inside: Vec<(&str, bool)> = words.iter().enumerate().filter_map(|(i, w)| { let w = w.strip_prefix('(')?.strip_suffix(')').filter(|w| known(w))?; Some((w, words[i.saturating_sub(2)..i].iter().any(|n| !matches!(n.to_lowercase().as_str(), "airport" | "arpt" | "international") && airports::is_called(w, &n.to_lowercase())))) }).collect();
    // Without a sign between them, only in a line typed by hand: a page of small print has any two words beside each other.
    let pair = (0..words.len()).find_map(|i| { let a = words[i].as_str(); let b = words.get(i + 1)?; let b = if matches!(b.as_str(), "to" | "a" | "-" | "per" | "→") { words.get(i + 2)? } else if typed { b } else { return None }; { let bare = |w: &'_ str| w.trim_matches(['(', ')']).len() == 3; let (x, y) = (a.trim_matches(['(', ')']), b.trim_matches(['(', ')'])); let arrow = matches!(words[i + 1].as_str(), "→" | "-"); (bare(a) && known(x) && known(y) && x != y && (arrow || x == a && y == b)).then_some((x, y)) } });
    // "(CDW)" is an airport too, but here it is an insurance: at least one of the two has to stand behind its name.
    let route = pair.or_else(|| (0..inside.len()).find_map(|i| { let (a, sure) = inside[i]; let (b, also) = inside[i + 1..].iter().find(|b| b.0 != a)?; (sure || *also || typed).then_some((a, *b)) }));
    if let Some((a, b)) = route { (out.from, out.to) = (a.into(), b.into()) }
    let mut times = words.iter().enumerate().filter_map(|(i, w)| { let t = clock(w)?; let late = words.get(i + 1).map(|n| n.to_lowercase()); Some(match late.as_deref() { Some("pm") if t.hour() < 12 => t.checked_add(12.hours()).ok()?, Some("am") if t.hour() == 12 => t.checked_sub(12.hours()).ok()?, _ => t }) });
    if let Some(t) = times.next() { out.leaves = t.strftime("%H:%M").to_string() }
    // The same hour again is said twice, not the other one.
    if let Some(t) = times.find(|t| t.strftime("%H:%M").to_string() != out.leaves) { out.lands = t.strftime("%H:%M").to_string() }
    out
}

/// 9:05, 09.05 only in the form: in a text it could be a price.
pub(crate) fn clock(w: &str) -> Option<Time> {
    let (h, m) = w.trim_matches(['(', ')']).split_once(':')?;
    // Seconds, or +1 for the next day.
    let m = m.get(..2).filter(|_| m.len() == 2 || m[2..].starts_with([':', '+', 'a', 'p', 'A', 'P']))?;
    let t = Time::new(h.parse().ok().filter(|_| h.len() <= 2)?, m.parse().ok()?, 0, 0).ok()?;
    let half = w.to_lowercase();
    if half.ends_with("pm") && t.hour() < 12 { t.checked_add(12.hours()).ok() } else if half.ends_with("am") && t.hour() == 12 { t.checked_sub(12.hours()).ok() } else { Some(t) }
}

const MONTHS: [[&str; 2]; 12] = [["jan", "gen"], ["feb", "feb"], ["mar", "mar"], ["apr", "apr"], ["may", "mag"], ["jun", "giu"], ["jul", "lug"], ["aug", "ago"], ["sep", "set"], ["oct", "ott"], ["nov", "nov"], ["dec", "dic"]];
const WHOLE: [[&str; 2]; 12] = [["january", "gennaio"], ["february", "febbraio"], ["march", "marzo"], ["april", "aprile"], ["may", "maggio"], ["june", "giugno"], ["july", "luglio"], ["august", "agosto"], ["september", "settembre"], ["october", "ottobre"], ["november", "novembre"], ["december", "dicembre"]];
fn month(w: &str) -> Option<i8> {
    let w = w.to_lowercase();
    (0..12).find(|i| MONTHS[*i].contains(&w.as_str()) || WHOLE[*i].contains(&w.as_str()) || w == "sept" && *i == 8).map(|i| i as i8 + 1)
}
/// A day at the start of these words. Where the year is missing, the next time that day comes.
pub(crate) fn day(words: &[String], today: Date) -> Option<Date> {
    let w = words.first()?.trim_matches(['(', ')']);
    let year = |w: Option<&String>| w.and_then(|y| y.trim_start_matches('\'').parse::<i16>().ok().filter(|_| y.len() == 4)).filter(|y| (1950..2100).contains(y));
    let coming = |m: i8, d: i8| (0..5).filter_map(|y| Date::new(today.year() + y, m, d).ok()).find(|x| *x >= today);
    let number = |w: &str| w.trim_end_matches(|c: char| c.is_alphabetic() || c == '.' || c == '°').parse::<i8>().ok().filter(|d| (1..=31).contains(d) && w.len() <= 4);
    if let Some(d) = w.get(..10).and_then(|x| x.parse::<Date>().ok()) { return Some(d) }
    // 01/03/2030 and 01.03.30: the day first, as in Europe, unless it cannot be.
    let parts: Vec<&str> = w.split(['/', '.', '-']).collect();
    if let [a, b, y] = parts[..] && let (Ok(a), Ok(b), Ok(year)) = (a.parse::<i8>(), b.parse::<i8>(), y.parse::<i16>()) {
        let year = if y.len() == 2 { 2000 + year } else { year };
        if (1950..2100).contains(&year) { return Date::new(year, b, a).or_else(|_| Date::new(year, a, b)).ok() }
    }
    // 1-Mar-2030
    if let [a, b, y] = parts[..] && let (Some(d), Some(m), Ok(y)) = (number(a), month(b), y.parse::<i16>()) { return Date::new(if y < 100 { 2000 + y } else { y }, m, d).ok() }
    // 27DEC, 27DEC26, 27DEC2026
    if w.is_ascii() && w.len() >= 5 && let (Some(d), Some(m)) = (w[..2].parse::<i8>().ok(), month(&w[2..5])) {
        return match &w[5..] { "" => match year(words.get(1)) { Some(y) => Date::new(y, m, d).ok(), None => coming(m, d) }, y if y.len() == 2 || y.len() == 4 => { let n: i16 = y.parse().ok()?; Date::new(if y.len() == 2 { 2000 + n } else { n }, m, d).ok() } _ => None };
    }
    // 1 March 2030, 1st of March, 1 marzo; March 1, 2030
    let next = words.get(1)?;
    let (d, m, rest) = if let Some(d) = number(w) { if next == "of" { (d, month(words.get(2)?)?, 3) } else { (d, month(next)?, 2) } } else { (number(next)?, month(w)?, 2) };
    match year(words.get(rest)) { Some(y) => Date::new(y, m, d).ok(), None => coming(m, d) }
}

/// The first day named in a text.
pub fn a_day(t: &str) -> Option<Date> { let w = words(t); (0..w.len()).find_map(|i| day(&w[i..], Date::MIN).filter(|d| d.year() > 1950)) }

/// The code after the words that announce it.
fn booking_code(words: &[String]) -> String {
    let fits = |w: &str| (5..=7).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) && w.bytes().any(|b| b.is_ascii_uppercase());
    for (i, w) in words.iter().enumerate() {
        if !matches!(w.to_lowercase().trim_matches(['(', ')', ':']), "pnr" | "code" | "codice" | "reference" | "reservation" | "prenotazione" | "booking" | "confirmation" | "number" | "locator") { continue }
        // Not a heading in capitals: a code nearly always has a digit, or stands right after "PNR" or "code".
        if let Some(c) = words[i + 1..].iter().take(3).map(|w| w.trim_matches(['(', ')', ':', '#'])).find(|w| fits(w) && (w.bytes().any(|b| b.is_ascii_digit()) || w.len() == 6 && matches!(words[i].to_lowercase().as_str(), "pnr" | "code" | "codice" | "prenotazione" | "reference")) && numbers(&[w.to_string()]).is_empty()) { return c.into() }
    }
    String::new()
}

/// The route the user flew before under this number, if it was always the same.
pub fn route(d: &Data, number: &str) -> Option<(String, String)> {
    let mut all: Vec<(String, String)> = d.trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(|r| r.kind() == "flight" && r.text("number").is_some_and(|n| tidy(n) == tidy(number)))
        .filter_map(|r| Some((d.code(r.text("from")?)?.to_string(), d.code(r.text("to")?)?.to_string()))).collect();
    all.sort(); all.dedup();
    if all.len() == 1 { all.pop() } else { None }
}
pub(crate) fn tidy(n: &str) -> String { n.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase() }

/// Checked, and ready to be written.
#[derive(Debug)]
pub struct Ready { pub number: String, airline: Option<String>, pub date: Date, from: &'static Airport, pub to: &'static Airport, departs: Moment, arrives: Moment, boarding: Option<Moment>, code: String, seat: String, operator: String, riders: Vec<(String, String)> }
impl Ready {
    /// Those it is for whom the app knows, with their seats. Where no name is said it is the user's own.
    fn known(&self, d: &Data) -> Vec<(String, String)> {
        let name = |p: &str| d.get(p).and_then(|p| p.text("name")).map(String::from);
        if self.riders.is_empty() || name(ME).is_none() { return vec![(ME.into(), self.seat.clone())] }
        let mut out: Vec<(String, String)> = vec![];
        for (n, seat) in &self.riders {
            let Some(p) = d.people.iter().find(|p| name(p).is_some_and(|x| is_named(&x, n))) else { continue };
            // The one seat stands in the form, where it may have been corrected.
            if !out.iter().any(|o| o.0 == *p) { out.push((p.clone(), if self.riders.len() == 1 { self.seat.clone() } else { seat.clone() })) }
        }
        out
    }
    /// Whose trip it is: the user's if a pass is theirs, else a friend's.
    pub fn owner(&self, d: &Data) -> String { let k = self.known(d); if k.iter().any(|p| p.0 == ME) { ME.into() } else { k.into_iter().next().map_or(UNNAMED.into(), |p| p.0) } }
}

/// By its code, or by its city if that has only one.
pub(crate) fn place(t: &str) -> Option<&'static Airport> { let t = t.trim(); airports::airport(&t.to_uppercase()).or_else(|| airports::only_one_in(t)) }

/// Or what is missing, in words for the user.
pub fn check(f: &Draft, today: Date) -> std::result::Result<Ready, &'static str> {
    let number = tidy(&f.number);
    let airline = match number.as_str() { "" => None, n => Some(numbers(&[n.to_string()]).pop().and_then(|_| [3, 2].into_iter().find_map(|k| n.get(..k).filter(|a| airlines::airline(a, None).is_some() && n[k..].bytes().all(|b| b.is_ascii_digit()))))
        // One the app does not know, with two letters or a digit among them, as they all are.
        .or_else(|| n.get(..2).filter(|a| a.bytes().any(|b| b.is_ascii_uppercase()) && n.len() > 2 && n[2..].bytes().all(|b| b.is_ascii_digit()))).ok_or("Invalid flight number.")?.to_string()) };
    let date = words(&f.date); let date = day(&date, today).ok_or("Enter the departure date.")?;
    let (from, to) = (place(&f.from).ok_or("Enter the three-letter code of the departure airport.")?, place(&f.to).ok_or("Enter the three-letter code of the arrival airport.")?);
    if from.code == to.code { return Err("Departure and arrival must be different.") }
    let hour = |t: &str| match t.trim() { "" => Ok(None), t => clock(&t.replace('.', ":")).map(Some).ok_or("Enter times like this: 9:05.") };
    let (leaves, lands) = (hour(&f.leaves)?, hour(&f.lands)?);
    let at = |d: Date, t: Option<Time>, a: &Airport| Moment { local: d.to_datetime(t.unwrap_or_default()), day_only: t.is_none(), zone: Some(a.zone.into()) };
    let departs = at(date, leaves, from);
    // The first day on which it lands after it left: often the next, and going east over the Pacific the one before.
    let lands_on = match (departs.instant(), lands) { (Some(gone), Some(t)) => (-1..=2).filter_map(|n| date.checked_add(n.days()).ok()).find(|d| TimeZone::get(to.zone).ok().and_then(|z| z.to_timestamp(d.to_datetime(t)).ok()).is_some_and(|x| x > gone)).unwrap_or(date), _ => date };
    // Shortly after midnight, it began the day before.
    let boarding = hour(&f.boarding)?.and_then(|b| Some(at(if leaves.is_some_and(|l| b > l) { date.yesterday().ok()? } else { date }, Some(b), from)));
    Ok(Ready { number, airline, date, from, to, boarding, departs, arrives: at(lands_on, lands, to), code: tidy(&f.code), seat: tidy(&f.seat), operator: f.operator.clone(), riders: f.riders.clone() })
}

/// The user's trips it could belong to: those that are on, then those that end or begin the day before or after.
pub fn trips(d: &Data, date: Date) -> Vec<String> {
    let mut all: Vec<String> = d.trips.iter().filter(|t| t.owner == ME && t.start.zip(t.end).is_some_and(|(a, b)| a.yesterday().is_ok_and(|a| a <= date) && b.tomorrow().is_ok_and(|b| date <= b))).map(|t| t.id.clone()).collect();
    all.sort_by_key(|t| !d.trip(t).is_some_and(|t| t.start.is_some_and(|a| a <= date) && t.end.is_some_and(|b| date <= b)));
    all
}
/// Too far from each other to be one trip, when nobody says that they are.
pub fn apart(a: Date, b: Date) -> bool { (b - a).get_days().abs() > 30 }
/// The same flight of the same day. The legs of a flight with a stop have one number: where it leaves tells them apart.
fn is(d: &Data, r: &Ready, x: &Record) -> bool {
    x.kind() == "flight" && d.begins(x).is_some_and(|m| m.local.date() == r.date) && x.text("from") == Some(&format!("place:{}", r.from.code))
        && match x.text("number").map(tidy).filter(|n| !n.is_empty() && !r.number.is_empty()) { Some(n) => n == r.number, None => x.text("to") == Some(&format!("place:{}", r.to.code)) }
}
/// The one that whoever it is for is on already.
pub fn there<'a>(d: &'a Data, r: &Ready) -> Option<&'a Record> {
    // Only among the trips of the one it is for: a friend on the same plane has a pass of their own.
    let owner = r.owner(d);
    d.trips.iter().filter(|t| t.people.contains(&owner)).flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(|x| owner == ME || x.members("people").any(|p| p == owner)).find(|x| is(d, r, x))
}
#[cfg(test)]
pub fn twice(d: &Data, r: &Ready) -> bool { there(d, r).is_some() }

pub(crate) fn set(id: &str, f: &str, v: Value) -> Step { Step::Set(id.into(), f.into(), v) }
/// The trip, made longer if need be, or a new one.
pub(crate) fn in_trip(d: &Data, trip: Option<&str>, a: Date, b: Date, name: String, to: &str, owner: &str, out: &mut Vec<Step>) -> Result<String> {
    if let Some(t) = trip.and_then(|t| d.trip(t)) {
        if t.start.is_none_or(|s| a < s) { out.push(set(&t.id, "start", json!(a.to_string()))) }
        if t.end.is_none_or(|e| b > e) { out.push(set(&t.id, "end", json!(b.to_string()))) }
        return Ok(t.id.clone())
    }
    let t = new_id("trip")?;
    out.push(Step::Create(t.clone()));
    for (f, v) in [("name", json!(name)), ("owner", json!(owner)), ("destination", json!(to)), ("start", json!(a.to_string())), ("end", json!(b.to_string()))] { out.push(set(&t, f, v)) }
    out.push(set(&t, &format!("people/{owner}"), json!(true)));
    Ok(t)
}
/// The booking of a code. One may hold the way out and the way back, in the same trip.
pub(crate) fn booking(d: &Data, trip: &str, code: &str, owner: &str, out: &mut Vec<Step>) -> Result<Option<String>> {
    if code.is_empty() { return Ok(None) }
    let known = d.trip(trip).into_iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)?.text("booking")).find(|b| d.get(b).is_some_and(|b| b.text("code") == Some(code))).map(String::from);
    Ok(Some(match known { Some(b) => b, None => { let b = new_id("booking")?; out.extend([Step::Create(b.clone()), set(&b, "code", json!(code)), set(&b, &format!("people/{owner}"), json!(true))]); b } }))
}

/// The place of an airport, made if there is none yet.
pub(crate) fn port(d: &Data, a: &Airport, out: &mut Vec<Step>) -> String {
    let id = format!("place:{}", a.code);
    if d.get(&id).is_none() { out.push(Step::Create(id.clone())); for (f, v) in [("name", json!(a.name)), ("code", json!(a.code)), ("city", json!(a.city)), ("country", json!(a.country)), ("at", json!([a.lon, a.lat])), ("zone", json!(a.zone)), ("type", json!("airport"))] { out.push(set(&id, f, v)) } }
    id
}

/// Everything to write, and the id of the flight. Without a trip it gets one of its own, named after where it goes.
pub fn steps(d: &Data, r: &Ready, trip: Option<&str>) -> Result<(Vec<Step>, String)> {
    use Step::Create;
    let mut out = vec![];
    for a in [r.from, r.to] { port(d, a, &mut out); }
    let (who, owner) = (r.known(d), r.owner(d));
    let to = format!("place:{}", r.to.code);
    let flight = new_id("flight")?;
    out.push(Create(flight.clone()));
    let trip = in_trip(d, trip, r.date, r.arrives.local.date(), if d.get(&to).is_some() { d.city(&to) } else { r.to.city.into() }, &to, &owner, &mut out)?;
    for (f, v) in [("trip", json!(trip)), ("from", json!(format!("place:{}", r.from.code))), ("to", json!(to)), ("departs", serde_json::to_value(&r.departs)?), ("arrives", serde_json::to_value(&r.arrives)?)] { out.push(set(&flight, f, v)) }
    let on = d.trip(&trip).map(|t| t.people.clone()).unwrap_or_default();
    for (p, seat) in who.iter().cloned().chain(who.is_empty().then(|| (owner.clone(), r.seat.clone()))) {
        out.push(set(&flight, &format!("people/{p}"), json!(true)));
        // With several passes the form has no seat, unless the user wrote their own.
        let seat = if p == owner && !r.seat.is_empty() { r.seat.clone() } else { tidy(&seat) };
        if !seat.is_empty() { out.push(set(&flight, &format!("people/{p}/seat"), json!(seat))) }
        if p != owner && !on.contains(&p) { out.push(set(&trip, &format!("people/{p}"), json!(true))) }
    }
    if !r.number.is_empty() { out.push(set(&flight, "number", json!(r.number))) }
    if let Some(a) = &r.airline {
        let id = format!("company:{a}");
        if d.get(&id).is_none() { out.extend([Create(id.clone()), set(&id, "code", json!(a))]) }
        out.push(set(&flight, "airline", json!(id)));
    }
    if let Some(b) = &r.boarding { out.push(set(&flight, "boarding", serde_json::to_value(b)?)) }
    if !r.operator.is_empty() {
        let id = format!("company:{}", r.operator);
        if d.get(&id).is_none() && r.airline.as_ref() != Some(&r.operator) { out.extend([Create(id.clone()), set(&id, "code", json!(r.operator))]) }
        out.push(set(&flight, "operator", json!(id)));
    }
    if let Some(b) = booking(d, &trip, &r.code, &owner, &mut out)? { out.push(set(&flight, "booking", json!(b))) }
    Ok((out, flight))
}

/// Whatever can be added. The page knows no more than this of what it shows.
#[derive(Clone, Debug, PartialEq)]
pub enum New { Flight(Draft), Ride(Ride), Stay(Stay) }
pub enum Checked { Flight(Ready), Ride(rides::Ready), Stay(stays::Ready) }
/// Trains and buses, for they are known by who sells them. Else flights, or else a stay.
pub fn read_all(text: &str, today: Date) -> Vec<New> {
    let rides = rides::read(text, today);
    if !rides.is_empty() { return rides.into_iter().map(New::Ride).collect() }
    let flights = read(text, today);
    if flights.is_empty() { stays::read(text, today).into_iter().map(New::Stay).collect() } else { flights.into_iter().map(New::Flight).collect() }
}
/// All that is in a file: its words, and the bar codes of boarding passes in its pictures.
pub fn read_file(bytes: &[u8], today: Date) -> Vec<New> {
    let (text, sent) = crate::mail::text_of(bytes).unwrap_or_default();
    let day = sent.unwrap_or(today);
    let codes: Vec<String> = crate::mail::inside(bytes).iter().flat_map(|b| crate::codes::passes(b)).collect();
    let wallet = crate::mail::inside(bytes).iter().flat_map(|b| crate::pkpass::read(b, day)).collect::<Vec<_>>();
    with_passes(read_all(&text, day), wallet.into_iter().chain(codes.iter().filter_map(|c| boarding_pass(c, day)).flatten()).collect())
}
/// What a boarding pass tells of a flight that is there already: when boarding begins, unless that is known.
pub fn boarding_of(d: &Data, flight: &Record, bytes: &[u8], today: Date) -> Option<Step> {
    if flight.kind() != "flight" || flight.moment("boarding").is_some() { return None }
    let mut all = crate::pkpass::read(bytes, today);
    if all.is_empty() { let (text, sent) = crate::mail::text_of(bytes)?; all = read(&text, sent.unwrap_or(today)) }
    let r = all.into_iter().filter(|f| !f.boarding.is_empty()).filter_map(|f| check(&f, today).ok()).find(|r| is(d, r, flight))?;
    Some(set(&flight.id, "boarding", serde_json::to_value(r.boarding?).ok()?))
}
/// A code fills in what the words leave out. Several passes for one flight are of several people, each with a seat of their own.
fn with_passes(mut all: Vec<New>, passes: Vec<Draft>) -> Vec<New> {
    let mut seen: Vec<Draft> = vec![];
    for p in passes {
        match seen.iter_mut().find(|s| s.number == p.number && s.date == p.date) {
            Some(s) => { for (a, b) in [(&mut s.leaves, &p.leaves), (&mut s.boarding, &p.boarding)] { if a.is_empty() { a.clone_from(b) } } if s.seat != p.seat { s.seat.clear() } if s.code != p.code { s.code.clear() } for r in p.riders { if !s.riders.contains(&r) { s.riders.push(r) } } }
            None => seen.push(p),
        }
    }
    for p in seen {
        // The code says no year.
        let day = |f: &Draft| f.date.get(4..) == p.date.get(4..);
        let numbered = |f: &Draft| tidy(&f.number) == tidy(&p.number) && (f.date.is_empty() || day(f));
        // The words may have the hours without the number.
        let nameless = |f: &Draft| f.number.is_empty() && day(f) && [(&f.from, &p.from), (&f.to, &p.to)].iter().all(|(a, b)| a.is_empty() || a == b);
        let find = |is: &dyn Fn(&Draft) -> bool| { let mut i = all.iter().enumerate().filter(|(_, n)| matches!(n, New::Flight(f) if is(f))).map(|x| x.0); let first = i.next(); (first, i.next().is_some()) };
        let at = match find(&numbered) { (Some(i), _) => Some(i), _ => match find(&nameless) { (Some(i), false) => Some(i), _ => None } };
        let Some(New::Flight(f)) = at.and_then(|i| all.get_mut(i)) else { all.push(New::Flight(p)); continue };
        if f.from.is_empty() && f.to.is_empty() { (f.from, f.to) = (p.from, p.to) }
        f.riders = p.riders;
        for (a, b) in [(&mut f.number, p.number), (&mut f.date, p.date), (&mut f.seat, p.seat), (&mut f.code, p.code), (&mut f.leaves, p.leaves), (&mut f.boarding, p.boarding)] { if a.is_empty() { *a = b } }
    }
    all
}
impl New {
    pub fn parts(&mut self) -> [&mut String; 8] {
        match self {
            New::Flight(d) => [&mut d.number, &mut d.date, &mut d.from, &mut d.to, &mut d.leaves, &mut d.lands, &mut d.code, &mut d.seat],
            New::Ride(r) => [&mut r.number, &mut r.date, &mut r.from, &mut r.to, &mut r.leaves, &mut r.lands, &mut r.coach, &mut r.seats],
            New::Stay(s) => [&mut s.name, &mut s.city, &mut s.arrives, &mut s.from, &mut s.departs, &mut s.until, &mut s.address, &mut s.code],
        }
    }
    pub fn check(&self, data: &Data, today: Date) -> std::result::Result<Checked, &'static str> { Ok(match self { New::Flight(d) => Checked::Flight(check(d, today)?), New::Ride(r) => Checked::Ride(rides::check(data, r, today)?), New::Stay(s) => Checked::Stay(stays::check(s, today)?) }) }
}
impl Checked {
    pub fn first(&self) -> Date { match self { Checked::Flight(r) => r.date, Checked::Ride(r) => r.first, Checked::Stay(r) => r.first } }
    pub fn owner(&self, d: &Data) -> String { match self { Checked::Flight(r) => r.owner(d), Checked::Ride(r) => r.owner(d), Checked::Stay(_) => ME.into() } }
    /// The one that is there already, for whoever this is for.
    pub fn there<'a>(&self, d: &'a Data) -> Option<&'a Record> { match self { Checked::Flight(r) => there(d, r), Checked::Ride(r) => rides::there(d, r), Checked::Stay(r) => stays::there(d, r) } }
    /// The one of a friend, if the user is about to add their own: they may want to join them.
    pub fn of_a_friend<'a>(&self, d: &'a Data) -> Option<(&'a Record, &'a Trip)> {
        if self.owner(d) != ME || self.there(d).is_some() { return None }
        d.trips.iter().filter(|t| !t.people.iter().any(|p| p == ME)).flat_map(|t| t.items.iter().map(move |i| (i, t))).filter_map(|(i, t)| Some((d.get(i)?, t))).find(|(x, _)| match self { Checked::Flight(r) => is(d, r, x), Checked::Ride(r) => rides::is(d, r, x), Checked::Stay(_) => false })
    }
    /// Puts the user on that one, or beside it if theirs is another booking. Returns what is theirs now too.
    pub fn join(&self, d: &Data, friend: &Record, trip: &str) -> Result<(Vec<Step>, String)> {
        let (steps, id) = self.steps(d, Some(trip))?;
        let code = |b: &str| steps.iter().find_map(|s| match s { Step::Set(r, f, v) if r == b && f == "code" => v.as_str(), _ => None }).or_else(|| d.get(b)?.text("code")).map(tidy);
        let mine = steps.iter().find_map(|s| match s { Step::Set(r, f, v) if *r == id && f == "booking" => code(v.as_str()?), _ => None });
        let theirs = friend.text("booking").and_then(code);
        let (mut out, id) = if mine.is_some() && theirs.is_some() && mine != theirs { (steps, id) } else { (crate::same::onto(d, friend, &id, steps), friend.id.clone()) };
        out.push(set(trip, &format!("people/{ME}"), json!(true)));
        Ok((out, id))
    }
    /// What it adds to that one: only what is empty there.
    pub fn news(&self, d: &Data, keep: &Record) -> Result<Vec<Step>> { let (steps, id) = self.steps(d, keep.text("trip"))?; Ok(crate::same::onto(d, keep, &id, steps)) }
    pub fn steps(&self, d: &Data, trip: Option<&str>) -> Result<(Vec<Step>, String)> { match self { Checked::Flight(r) => steps(d, r, trip), Checked::Ride(r) => rides::steps(d, r, trip), Checked::Stay(r) => stays::steps(d, r, trip) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::apply;
    use tripview_core::Store;
    fn today() -> Date { "2030-02-10".parse().unwrap() }
    fn one(t: &str) -> [String; 7] { let mut all = read(t, today()); assert_eq!(all.len(), 1, "{t}: {all:?}"); let d = all.remove(0); [d.number, d.date, d.from, d.to, d.leaves, d.lands, d.code] }

    #[test]
    fn a_pass_for_the_wallet_says_when_boarding_begins() {
        let pass = |hour: &str| crate::pkpass::tests::pass(json!([{ "key": "boarding", "value": hour }, { "key": "departure", "value": "00:10" }]), json!({}));
        let mut s = Store::in_memory().unwrap();
        let data = |s: &Store| Data::from(s, std::env::temp_dir().join(format!("tripview-wallet-{}", std::process::id()))).unwrap();
        let [New::Flight(f)] = &read_file(&pass("23:30"), today())[..] else { panic!() };
        // Shortly after midnight it began the day before.
        let (all, id) = { let d = data(&s); steps(&d, &check(f, today()).unwrap(), None).unwrap() }; apply(&mut s, &all).unwrap();
        assert_eq!(data(&s).get(&id).unwrap().moment("boarding").unwrap().local.to_string(), "2030-02-28T23:30:00");
        // As a document of a flight that is there: it fills in what nobody said, and changes nothing else.
        let d = data(&s); assert!(boarding_of(&d, d.get(&id).unwrap(), &pass("23:40"), today()).is_none());
        s.edit(|e| e.set(&id, "boarding", Value::Null)).unwrap();
        let d = data(&s); let step = boarding_of(&d, d.get(&id).unwrap(), &pass("23:40"), today()).unwrap(); apply(&mut s, &[step]).unwrap();
        assert_eq!(data(&s).get(&id).unwrap().moment("boarding").unwrap().local.to_string(), "2030-02-28T23:40:00");
    }
    #[test]
    fn the_hour_of_boarding_is_read_from_the_words_of_a_pass() {
        let of = |t: &str| { let all = read(t, today()); assert_eq!(all.len(), 1, "{t}: {all:?}"); [all[0].leaves.clone(), all[0].boarding.clone()] };
        for (t, leaves, boarding) in [
            ("BOARDING PASS\nAnn Reed\nAZ1234 1 March 2030 LIN → LIS\nBoarding 09:20\nDeparture 10:00 Arrival 12:00\nGate B12 Seat 12A", "10:00", "09:20"),
            ("Carta d'imbarco AZ1234 1 marzo 2030 LIN → LIS Ora imbarco: 09:20 Partenza 10:00 Posto 12A", "10:00", "09:20"),
            ("AZ1234 1 March 2030 LIN → LIS\nGATE BOARDING TIME SEAT\nB12 09:20 12A\nDEPARTS 10:00", "10:00", "09:20"),
            ("AZ1234 1 March 2030 LIN → LIS\nDEPARTURE BOARDING SEAT\n10:00 09:20 12A", "10:00", "09:20"),
            ("AZ1234 1 March 2030 LIN → LIS Boarding time 9:20 AM Departure 10:00 AM", "10:00", "09:20"),
            ("AZ1234 1 March 2030 LIN → LIS Boarding 23:30 Departure 00:10", "00:10", "23:30"),
            // None of these says when it begins.
            ("AZ1234 1 March 2030 LIN → LIS Departure 10:00 Boarding closes 09:40", "10:00", ""),
            ("AZ1234 1 March 2030 LIN → LIS 10:00 12:00 Boarding group 3", "10:00", ""),
        ] { assert_eq!(of(t), [leaves, boarding], "{t}") }
    }
    #[test]
    fn a_pass_is_known_by_its_name() {
        for (person, pass, yes) in [("Ann Reed", "REED/ANN", true), ("Ann Reed", "REED/ANNMRS", true), ("Ann Maria Reed", "REED/ANN", true), ("Ann Maria Reed", "REED/ANNMARIA MS", true), ("Ann De Rossi", "DE ROSSI/ANN", true), ("Reed Ann", "REED/ANN", true), ("Zoë D'Arc", "DARC/ZOE", true), ("Bartholomew Longsurname", "LONGSURNAME/BARTHOLO", true), ("Omr Reed", "REED/OMR", true),
            ("Ann Reed", "REED/ANNA", false), ("Anna Reed", "REED/ANN", false), ("Ann Reed", "REEDER/ANN", false), ("Ben Reed", "REED/ANN", false), ("Ann", "REED/ANN", false), ("Ann Reed", "/", false), ("", "REED/ANN", false)] { assert_eq!(is_named(person, pass), yes, "{person} {pass}") }
    }
    #[test]
    fn a_pass_belongs_to_the_one_it_names() {
        use crate::codes::tests::PASS;
        let folder = std::env::temp_dir().join(format!("tripview-passes-{}", std::process::id()));
        let day: Date = "2030-02-10".parse().unwrap();
        let ready = |passes: &[&str]| match &with_passes(vec![], passes.iter().flat_map(|p| boarding_pass(p, day).unwrap()).collect())[..] { [New::Flight(f)] => check(f, day).unwrap(), x => panic!("{x:?}") };
        let (ben, eve) = (PASS.replace("ANN", "BEN").replace("001A", "001B"), PASS.replace("ANN", "EVE").replace("001A", "001C"));
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| { e.set(ME, "name", "Ann Reed")?; e.set("person:ben", "name", "Ben Reed") }).unwrap();
        let data = |s: &Store| Data::from(s, folder.clone()).unwrap();
        assert_eq!([&[PASS][..], &[&ben], &[&eve], &[&ben, PASS]].map(|p| ready(p).owner(&data(&s))), [ME, "person:ben", UNNAMED, ME]);
        // Ben's alone is no flight of the user's, and does not stop the user's own from being added.
        let r = ready(&[&ben]); let d = data(&s); let (steps, id) = steps(&d, &r, None).unwrap(); crate::edit::apply(&mut s, &steps).unwrap();
        let d = data(&s); let f = d.get(&id).unwrap();
        assert_eq!((f.members("people").collect::<Vec<_>>(), f.text("people/person:ben/seat"), d.trip(f.text("trip").unwrap()).unwrap().owner.as_str()), (vec!["person:ben"], Some("1B"), "person:ben"));
        assert!(twice(&d, &r) && !twice(&d, &ready(&[PASS])));
        // Both together: one flight, two travellers, two seats.
        let (steps, id) = super::steps(&d, &ready(&[&ben, PASS]), None).unwrap(); crate::edit::apply(&mut s, &steps).unwrap();
        let d = data(&s); let f = d.get(&id).unwrap(); let t = d.trip(f.text("trip").unwrap()).unwrap();
        assert_eq!((f.text("people/person:me/seat"), f.text("people/person:ben/seat"), t.owner.as_str(), t.people.len()), (Some("1A"), Some("1B"), ME, 2));
        let _ = std::fs::remove_dir_all(folder);
    }
    #[test]
    fn bar_codes_fill_in_what_the_words_leave_out() {
        use crate::codes::tests::{PASS, code, png};
        let picture = png(&code(rxing::BarcodeFormat::AZTEC, 4));
        let one = |all: &[New]| match all { [New::Flight(f)] => f.clone(), x => panic!("{x:?}") };
        let f = one(&read_file(&picture, "2030-02-10".parse().unwrap()));
        assert_eq!((f.number.as_str(), f.date.as_str(), f.from.as_str(), f.to.as_str(), f.seat.as_str(), f.code.as_str()), ("XX12", "2030-03-01", "LIN", "LIS", "1A", "ZZZZZZ"));
        // In an email whose words have the hours, and the right year.
        const SIX: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let b64: String = picture.chunks(3).flat_map(|c| { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; (0..4).map(move |i| if i <= c.len() { SIX[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }).collect();
        let mail = format!("From: a@example.com\r\nSubject: Your flight\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"x\"\r\n\r\n--x\r\nContent-Type: text/plain\r\n\r\nXX 12 1 March 2028 LIN 10:00 LIS 12:00\r\n--x\r\nContent-Type: image/png\r\nContent-Transfer-Encoding: base64\r\n\r\n{b64}\r\n--x--\r\n");
        let f = one(&read_file(mail.as_bytes(), "2030-02-10".parse().unwrap()));
        assert_eq!((f.date.as_str(), f.leaves.as_str(), f.lands.as_str(), f.seat.as_str(), f.code.as_str()), ("2028-03-01", "10:00", "12:00", "1A", "ZZZZZZ"));
        // Two people, one flight.
        let day = "2030-02-10".parse().unwrap(); let other = PASS.replace("001A", "001B").replace("ANN", "BEN");
        let f = one(&with_passes(vec![], [PASS, &other].iter().flat_map(|p| boarding_pass(p, day).unwrap()).collect()));
        assert_eq!((f.seat.as_str(), f.code.as_str(), f.riders.len()), ("", "ZZZZZZ", 2));
    }
    #[test]
    fn a_line_typed_by_hand_is_understood() {
        assert_eq!(one("AZ1234 1 marzo"), ["AZ1234", "2030-03-01", "", "", "", "", ""]);
        assert_eq!(one("u2 5449 on 01/03/2030 LIN-LIS 11:35 - 13:30"), ["U25449", "2030-03-01", "LIN", "LIS", "11:35", "13:30", ""].map(String::from).map(|s| if s == "U25449" { String::new() } else { s }));
        assert_eq!(one("U2 5449 on 01/03/2030 LIN-LIS 11:35 - 13:30"), ["U25449", "2030-03-01", "LIN", "LIS", "11:35", "13:30", ""]);
        assert_eq!(one("LIN to LIS 12 January"), ["", "2031-01-12", "LIN", "LIS", "", "", ""]);
        assert_eq!(one("FR12 March 3rd 9:05 pm"), ["FR12", "2030-03-03", "", "", "21:05", "", ""]);
        assert!(read("Hello THE cat AND 12 dogs", today()).is_empty());
        for (t, d) in [("27DEC", "2030-12-27"), ("27DEC2031", "2031-12-27"), ("27dic31", "2031-12-27"), ("1-Mar-2030", "2030-03-01"), ("2030-03-01T10:00", "2030-03-01"), ("03/25/2030", "2030-03-25"), ("1st of May", "2030-05-01"), ("29 feb", "2032-02-29")] { assert_eq!(day(&words(t), today()).map(|d| d.to_string()).as_deref(), Some(d), "{t}") }
    }
    /// `TRIP_MAILS=folder cargo test --lib mails_are_read -- --ignored --nocapture`: what is understood of real texts, which stay out of here.
    #[test] #[ignore]
    fn mails_are_read() {
        let mut all: Vec<_> = std::fs::read_dir(std::env::var("TRIP_MAILS").unwrap()).unwrap().map(|f| f.unwrap().path()).collect(); all.sort();
        for f in all { println!("{:?}", f.file_name().unwrap()); let Ok(b) = std::fs::read(&f) else { continue }; let t0 = std::time::Instant::now(); let n = crate::mail::inside(&b).iter().flat_map(|b| crate::codes::passes(b)).count(); println!("   {n} codes, {} ms", t0.elapsed().as_millis()); let Some((t, sent)) = crate::mail::text_of(&b) else { println!("   no text"); continue }; for d in read_all(&t, sent.unwrap_or("2026-12-26".parse().unwrap())) { println!("   {d:?}") } }
    }
    #[test]
    fn a_confirmation_gives_every_flight_once() {
        let t = "Dear ANN, thank you FOR flying. Booking code: AB12CD\nFlight AZ 1234 Friday 1 March 2030\nMilan (LIN) 10:00 → Lisbon (LIS) 12:10\nFlight AZ 1235 5 March 2030\nLisbon (LIS) 18:00 Milan (LIN) 21:45\nTotal 123.45 EUR\nRemember: AZ1234 needs a passport.";
        let all = read(t, today());
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!((all[0].number.as_str(), all[0].date.as_str(), all[0].from.as_str(), all[0].to.as_str(), all[0].leaves.as_str(), all[0].lands.as_str(), all[0].code.as_str()), ("AZ1234", "2030-03-01", "LIN", "LIS", "10:00", "12:10", "AB12CD"));
        assert_eq!((all[1].number.as_str(), all[1].date.as_str(), all[1].from.as_str(), all[1].lands.as_str()), ("AZ1235", "2030-03-05", "LIS", "21:45"));
        assert_eq!(one("Volo del 1 marzo 2030 da Milano (LIN) a Lisbona (LIS), codice prenotazione QWERTY. Volo AZ1234"), ["AZ1234", "2030-03-01", "LIN", "LIS", "", "", "QWERTY"]);
    }
    #[test]
    fn a_connection_and_hours_around_the_number_are_understood() {
        // As airlines write them, with invented flights.
        let t = "PNR è: QWERTY i tuoi voli LIN LIS\nAZ2001 - 1 scalo 12:00 1 Mar 18:15\nOperato da ITA | AZ2001\n12:00 Durata 01h 10m 13:10 Milano (LIN) Roma (FCO)\nOperato da ITA | AZ501\n15:25 Durata 02h 50m 18:15 Roma (FCO) Lisbona (LIS)\n<https://x.example/AZ999?d=11:11>";
        let all: Vec<_> = read(t, today()).into_iter().map(|d| [d.number, d.date, d.from, d.to, d.leaves, d.lands, d.code]).collect();
        assert_eq!(all, [["AZ2001", "2030-03-01", "LIN", "FCO", "12:00", "13:10", "QWERTY"], ["AZ501", "2030-03-01", "FCO", "LIS", "15:25", "18:15", "QWERTY"]].map(|a| a.map(String::from)));
        assert_eq!(one("(PNR) · A1B2CD Ritorno\n06:10\nLIN Milano\nFR12\n1 mar 2030\n08:00\nLIS Lisbona\nCheck-in per LIN → LIS\nParte 06:10"), ["FR12", "2030-03-01", "LIN", "LIS", "06:10", "08:00", "A1B2CD"]);
        assert_eq!(one("Prenotazione: QWERTY\nA Lisbona FR12\n01/03/2030\nOra di partenza - 22:25 Ora di arrivo - 23:25\n(LIN) - (LIS)\nVolo di andata: FR12\nVolo di andata: FR12"), ["FR12", "2030-03-01", "LIN", "LIS", "22:25", "23:25", "QWERTY"]);
        let both = read("PNR A1B2CD Andata 14:55 LIN Milano FR12 1 mar 2030 16:40 LIS Lisbona Ritorno 06:10 LIS Lisbona FR13 5 mar 2030 08:00 LIN Milano Check-in LIN → LIS", today());
        assert_eq!(both.iter().map(|d| [&d.number, &d.date, &d.from, &d.to, &d.leaves, &d.lands].map(String::as_str)).collect::<Vec<_>>(), [["FR12", "2030-03-01", "LIN", "LIS", "14:55", "16:40"], ["FR13", "2030-03-05", "LIS", "LIN", "06:10", "08:00"]]);
        assert!(read("Your stay in Lisbon is confirmed. Arrival on Friday 1 March 2030 from 15:00 to 20:00, departure on 2 March", today()).is_empty());
    }
    #[test]
    fn who_flies_is_read_only_where_it_is_certain() {
        let by = |t: &str| read(t, today()).into_iter().map(|d| d.operator).collect::<Vec<_>>();
        assert_eq!(by("FR12 LIN LIS 1 mar 2030 10:00 12:00 operated by Malta Air"), ["MW"]);
        assert_eq!(by("FR12 LIN LIS 1 mar 2030 10:00 12:00 operated by Somebody Else"), [""]);
        let two = "PNR A1B2CD Andata 14:55 LIN Milano FR12 1 mar 2030 16:40 LIS Lisbona Ritorno 06:10 LIS Lisbona FR13 5 mar 2030 08:00 LIN Milano ";
        assert_eq!(by(&format!("{two} operated by Buzz")), ["", ""]);
        assert_eq!(by(&format!("{two} operated by Buzz, operated by Buzz")), ["RR", "RR"]);
        assert_eq!(by(&format!("{two} operated by Buzz, operated by Malta Air")), ["", ""]);
    }
    /// What is pasted is read while the app waits: whatever it is, it may not end the app.
    #[test]
    fn no_text_however_broken_stops_the_app() {
        const BASE: [&str; 9] = ["Booking code: AB12CD. AZ1234 1 March 2030 Milan (LIN) 10:00 Lisbon (LIS) 12:10pm. AZ1235 5 mar 2030 LIS-LIN 18:00–21:45 operated by: Iberia",
            "M1REED/ANN            EABC123 LINLISAZ 1234 060Y012A0001 100", "Da Milano Malpensa (T2) a Nantes EJU3999 27DEC26 1-Mar-2030 01/03/30 https://example.com/a?b=1<x>",
            "Trenitalia\nIntercity 999 del 01/03/2030\nMilano (09:30) - Savona (12:10)\nCarrozza/Posto: 3/5D; PNR: ABC123\nPasseggero | Ann Reed\nImporto totale: 7,30 €\nVIAGGIO PNR:\nStazione di Partenza\nOslo\nOre 09:30 - 01/03/2030\nStazione di Arrivo\nBergen\nOre 12:10 - 01/03/2030\nTreno: Intercity 998",
            "FlixBus\nvenerdì 1 mar 2030\n20:45\n22:40\nOslo\n\u{e884} Tratta 823\nGestito da X\nBergen\n\u{e986} Adulto/a\nAnn Reed 5A\nTariffa totale: 9,99 €\n/order/123", "www.alsa.es\n1 marzo 2030\n16:45\nTOLEDO\n1 marzo 2030\n12:30\nOVIEDO\nSedile\n4",
            "ONCF\nDEPARTURE 01/03/2030 \u{627}\nFES 11:35 \u{627}\nTrain N° 120\n/Coach: 24\n/Seat: 14\nRABAT 14:33\nFirst Name: ANN\n59,00 dh", "La tua prenotazione per Casa è confermata\nArrivo venerdì 1 marzo 2030 (15:00)\nPartenza lunedì 4 marzo 2030 (11:00)\nPosizione\nRua 5, Lisbona, 1000, Portogallo\nTelefono +351 0\nImporto totale € 1.203,90",
            "From: a@example.com\nDate: Sat, 09 Feb 2030\nContent-Type: multipart/mixed; boundary=x\n\n--x\nContent-Type: text/html\nContent-Transfer-Encoding: quoted-printable\n\n<p>AZ1234 &nbsp;&#x27; =C3=A8 1 March 2030 (LIN) (LIS)</p><style>x</style>\n--x\nContent-Transfer-Encoding: base64\n\nQVoxMjM0\n--x--"];
        const ODD: [&str; 16] = ["è", "İ", "ß", "€", "\u{1f6eb}", "\u{2009}", "\u{627}", "\n", "(", ")", "/", ":", "-", "=", "<", "99999999999999999999"];
        let mut n = 0x9e37_79b9u32; let mut some = |k: usize| { n ^= n << 13; n ^= n >> 17; n ^= n << 5; n as usize % k.max(1) };
        for i in 0..6000 {
            let mut c: Vec<char> = BASE[i % BASE.len()].chars().collect();
            for _ in 0..1 + some(5) {
                let at = some(c.len());
                match some(4) { 0 => c.truncate(at), 1 => { let to = (at + some(12)).min(c.len()); c.drain(at..to); } 2 => { let o = ODD[some(ODD.len())]; c.splice(at..at, o.chars()); } _ => { let to = (at + some(30)).min(c.len()); let again = c[at..to].to_vec(); let to = some(c.len()); c.splice(to..to, again); } }
            }
            let t: String = c.into_iter().collect();
            let all = std::panic::catch_unwind(|| { let all = read_all(&t, today()); if let Some((t, _)) = crate::mail::text_of(t.as_bytes()) { read_all(&t, today()); } all });
            let Ok(all) = all else { panic!("this ends the app: {t:?}") };
            if i % 10 == 0 { let d = Data::from(&Store::in_memory().unwrap(), std::env::temp_dir().join(format!("tripview-odd-{}", std::process::id()))).unwrap(); for x in &all { assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if let Ok(c) = x.check(&d, today()) { c.there(&d); c.steps(&d, None).unwrap(); })).is_ok(), "this ends the app when kept: {t:?}") } }
        }
    }
    #[test]
    fn tickets_of_different_months_are_different_trips() {
        let d = |t: &str| t.parse::<Date>().unwrap();
        assert!(!apart(d("2030-03-01"), d("2030-03-20")) && !apart(d("2030-03-20"), d("2030-03-01")) && apart(d("2030-03-01"), d("2030-06-01")) && apart(d("2030-06-01"), d("2029-06-01")));
    }
    #[test]
    fn tickets_that_name_the_airports_are_understood() {
        let e = "Your booking AB12CD of 2 February 2030 ".to_string() + &"small print that BUT NOT says much ".repeat(3);
        assert_eq!(one(&format!("{e} EJU3999 flight 1 of 1 Da Milano Malpensa (T2) a Nantes Partenza: ven 1 mar 2030 11:30 Arrivo: ven 1 mar 2030 13:15"))[..6], ["EJU3999", "2030-03-01", "MXP", "NTE", "11:30", "13:15"]);
        assert_eq!(one(&format!("{e} To Departure From MARRAKECH MENARA Terminal / Terminal: 1 MILAN LINATE Terminal / Terminal: 1 TP1999 09:20 01Mar2030 11:55 01Mar2030 08:20"))[..6], ["TP1999", "2030-03-01", "RAK", "LIN", "09:20", "11:55"]);
        assert_eq!(one(&format!("{e} 01-03-2030 15:50 Vueling Airlines (VY) 6999 issued 02-02-2030 Partida: 15:50 Barcelona Arpt (BCN) Chegada: 01-03-2030 17:30 Malpensa (MXP) Airbus A321"))[..6], ["VY6999", "2030-03-01", "BCN", "MXP", "15:50", "17:30"]);
        // The voucher of a car names the flight, and is about something else.
        assert!(read(&format!("{e} Numero del volo EJU3999 Numero di conferma 28 ritiro alle 13:30"), today()).is_empty()); assert!(read(&e, today()).is_empty());
    }
    #[test]
    fn a_boarding_pass_is_read_with_all_its_legs() {
        let head = format!("M2{:<20}E", "REED/ANN");
        let t = format!("{head}{:<7}LINFCOAZ {:<5}060Y012A{:<5}103XYZ{:<7}FCOJFKAZ {:<5}061Y003C{:<5}100", "AB12CD", "1234", "0025", "AB12CD", "0610", "0031");
        let all = read(&t, today());
        assert_eq!(all.iter().map(|d| [&d.number, &d.date, &d.from, &d.to, &d.seat, &d.code].map(String::as_str)).collect::<Vec<_>>(), [["AZ1234", "2030-03-01", "LIN", "FCO", "12A", "AB12CD"], ["AZ610", "2030-03-02", "FCO", "JFK", "3C", "AB12CD"]]);
        // Early in January, the pass of the end of December.
        assert_eq!(read(&t.replace("060Y", "360Y"), "2030-01-03".parse().unwrap())[0].date, "2029-12-26");
        assert_eq!(boarding_pass(&t[..70], today()), None);
    }
    #[test]
    fn what_is_missing_or_wrong_is_said() {
        let f = |n: &str, d: &str, a: &str, b: &str, x: &str, y: &str| check(&Draft { number: n.into(), date: d.into(), from: a.into(), to: b.into(), leaves: x.into(), lands: y.into(), ..Default::default() }, today());
        assert!(f("hello", "1 mar", "LIN", "LIS", "", "").is_err()); assert!(f("AZ1", "", "LIN", "LIS", "", "").is_err()); assert!(f("AZ1", "1 mar", "LIN", "XQX", "", "").is_err());
        assert!(f("AZ1", "1 mar", "LIN", "lin", "", "").is_err()); assert!(f("AZ1", "1 mar", "LIN", "LIS", "25:00", "").is_err());
        let r = f("az 1234", "1 mar", "lin", "Lisbon", "", "").unwrap();
        assert_eq!((r.number.as_str(), r.to.code, r.departs.day_only, r.airline.as_deref()), ("AZ1234", "LIS", true, Some("AZ")));
        let lands = |a, b, x, y| f("", "1 mar 2030", a, b, x, y).unwrap().arrives.local.to_string();
        assert_eq!(lands("LIN", "LIS", "11.35", "13:30"), "2030-03-01T13:30:00");
        assert_eq!(lands("JFK", "FCO", "18:00", "8:00"), "2030-03-02T08:00:00");
        assert_eq!(lands("NRT", "LAX", "00:30", "17:30"), "2030-02-28T17:30:00");
    }
    #[test]
    fn it_joins_a_trip_or_makes_one_and_can_be_undone() {
        let mut s = Store::in_memory().unwrap();
        let data = |s: &Store| Data::from(s, std::env::temp_dir().join(format!("tripview-add-{}", std::process::id()))).unwrap();
        let put = |s: &mut Store, n: &str, day: &str, a: &str, b: &str, trip: Option<&str>| { let r = check(&Draft { number: n.into(), date: day.into(), from: a.into(), to: b.into(), leaves: "10:00".into(), lands: "12:00".into(), code: "AB12CD".into(), seat: "1a".into(), ..Default::default() }, today()).unwrap(); let d = data(s); assert!(!twice(&d, &r)); let (st, id) = steps(&d, &r, trip).unwrap(); let undo = apply(s, &st).unwrap(); assert!(twice(&data(s), &r)); (id, undo) };
        let (a, _) = put(&mut s, "AZ1234", "1 mar 2030", "LIN", "LIS", None);
        let trip = data(&s).trips[0].id.clone();
        assert_eq!(trips(&data(&s), "2030-03-02".parse().unwrap()), [trip.clone()]); assert!(trips(&data(&s), "2030-03-09".parse().unwrap()).is_empty());
        let (b, undo) = put(&mut s, "AZ1235", "5 mar 2030", "LIS", "LIN", Some(&trip));
        let d = data(&s); let t = d.trip(&trip).unwrap();
        assert_eq!((d.trips.len(), t.name.as_str(), t.end.unwrap().to_string().as_str(), t.items.len()), (1, "Lisbon", "2030-03-05", 2));
        assert_eq!(d.get(&a).unwrap().text("booking"), d.get(&b).unwrap().text("booking"));
        assert_eq!((d.get(&a).unwrap().text(&format!("people/{ME}/seat")), route(&d, "AZ 1234")), (Some("1A"), Some(("LIN".into(), "LIS".into()))));
        apply(&mut s, &undo).unwrap();
        assert_eq!((data(&s).trip(&trip).unwrap().items.len(), data(&s).trip(&trip).unwrap().end.unwrap().to_string()), (1, "2030-03-01".into()));
    }
}
