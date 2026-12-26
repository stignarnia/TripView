//! byAir knows flights, not trips. This guesses which belong together, and the user has the last word.
use jiff::civil::DateTime;

#[derive(Clone, Debug)]
pub struct Hop { pub id: String, pub from: String, pub to: String, pub departs: DateTime, pub arrives: DateTime }

/// Where the user lived, and when. Without dates: always a place to come back to.
#[derive(serde::Deserialize, Debug)]
pub struct Home { pub airports: Vec<String>, #[serde(default)] pub from: String, #[serde(default)] pub to: String }

fn home(homes: &[Home], airport: &str, day: &str) -> bool {
    homes.iter().any(|h| h.airports.iter().any(|a| a == airport) && (h.from.is_empty() || h.from.as_str() <= day) && (h.to.is_empty() || day <= h.to.as_str()))
}
fn day(t: DateTime) -> String { t.date().to_string() }
fn days(a: DateTime, b: DateTime) -> f64 { b.duration_since(a).as_secs_f64() / 86400. }

/// A trip starts by leaving home, and ends by coming back. After two months somewhere, it is another trip.
pub fn mine(hops: &[Hop], homes: &[Home]) -> Vec<Vec<Hop>> {
    let mut out: Vec<Vec<Hop>> = Vec::new();
    for h in hops {
        let goes_on = out.last().and_then(|t| t.last()).is_some_and(|l| {
            let connects = l.to == h.from && days(l.arrives, h.departs) < 0.5;
            let at_home = home(homes, &l.to, &day(l.arrives)) || home(homes, &h.from, &day(h.departs));
            // Changing planes at home is still the same trip only if the flight before did not end it.
            days(l.arrives, h.departs) < 60. && (!at_home || connects && !home(homes, &l.to, &day(l.arrives)))
        });
        if goes_on { out.last_mut().unwrap().push(h.clone()) } else { out.push(vec![h.clone()]) }
    }
    out
}

/// Of friends' flights only what surely belongs together: a connection, or the way back, when just one fits.
pub fn friends(hops: &[Hop]) -> Vec<Vec<Hop>> {
    let fits = |a: &Hop, b: &Hop| { let d = days(a.arrives, b.departs); a.to == b.from && (0. ..0.5).contains(&d) || a.to == b.from && a.from == b.to && (0. ..30.).contains(&d) };
    let mut out: Vec<Vec<Hop>> = Vec::new();
    for h in hops {
        let before: Vec<_> = hops.iter().filter(|a| fits(a, h)).collect();
        let only = before.len() == 1 && hops.iter().filter(|b| fits(before[0], b)).count() == 1;
        match out.iter_mut().find(|t| only && t.last().unwrap().id == before[0].id) { Some(t) => t.push(h.clone()), None => out.push(vec![h.clone()]) }
    }
    out
}

/// Where a trip went: the longest stop on the way, or the end of a single flight that does not lead home.
pub fn destination<'a>(trip: &'a [Hop], homes: &[Home]) -> &'a str {
    let longest = trip.windows(2).max_by(|a, b| days(a[0].arrives, a[1].departs).total_cmp(&days(b[0].arrives, b[1].departs)));
    let (first, last) = (&trip[0], &trip[trip.len() - 1]);
    // Going on without coming back: the end counts more than a change of planes.
    if let Some(w) = longest { if days(w[0].arrives, w[1].departs) > 0.6 || last.to == first.from { return &w[0].to } }
    if home(homes, &last.to, &day(last.arrives)) && !home(homes, &first.from, &day(first.departs)) { &first.from } else { &last.to }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hops(all: &[(&str, &str, &str, &str)]) -> Vec<Hop> { all.iter().map(|(f, t, d, a)| Hop { id: format!("{f}{t}{d}"), from: f.to_string(), to: t.to_string(), departs: d.parse().unwrap(), arrives: a.parse().unwrap() }).collect() }
    fn homes() -> Vec<Home> { serde_json::from_str(r#"[{"airports":["OSL"]},{"airports":["DUB"],"from":"2020-01-01","to":"2020-12-31"}]"#).unwrap() }
    fn shape(t: &[Vec<Hop>]) -> Vec<(usize, String)> { t.iter().map(|t| (t.len(), destination(t, &homes()).to_string())).collect() }
    #[test]
    fn flights_become_trips() {
        let t = mine(&hops(&[
            ("OSL", "LHR", "2019-03-01T08:00", "2019-03-01T10:00"), ("LHR", "JFK", "2019-03-01T12:00", "2019-03-01T15:00"), ("BOS", "OSL", "2019-03-10T18:00", "2019-03-11T08:00"), // back from another town
            ("OSL", "NCE", "2019-07-01T08:00", "2019-07-01T10:00"), // back by train
            ("OSL", "DUB", "2020-01-05T08:00", "2020-01-05T10:00"), ("DUB", "FAO", "2020-04-01T08:00", "2020-04-01T10:00"), ("FAO", "DUB", "2020-04-08T08:00", "2020-04-08T10:00"), // living in Dublin
            ("FAO", "OSL", "2021-04-08T08:00", "2021-04-08T10:00"),
        ]), &homes());
        assert_eq!(shape(&t), [(3, "JFK".into()), (1, "NCE".into()), (1, "DUB".into()), (2, "FAO".into()), (1, "FAO".into())]);
    }
    #[test]
    fn friends_are_not_mixed_up() {
        let t = friends(&hops(&[
            ("VIE", "DUB", "2020-05-01T08:00", "2020-05-01T10:00"), ("VIE", "DUB", "2020-05-01T18:00", "2020-05-01T20:00"), ("DUB", "VIE", "2020-05-03T08:00", "2020-05-03T10:00"), // either could be going back
            ("CDG", "FRA", "2020-06-01T08:00", "2020-06-01T10:00"), ("FRA", "VIE", "2020-06-01T12:00", "2020-06-01T14:00"),
        ]));
        assert_eq!(t.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 1, 2]);
    }
}
