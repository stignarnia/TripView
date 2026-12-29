//! Between which airports flights with a callsign go: the list of Virtual Radar Server (CC0), which its users keep, new almost every day. No key, and nobody counts.
//! A file for each airline is fetched when one of its planes is followed or one of its flights is looked at, and again only if it changed: never the whole list.
//! The list may be wrong or old, so it only counts where the plane itself agrees with it: it left from there, and is on the way.
use crate::data::Spot;
use std::{collections::HashMap, path::Path, sync::LazyLock, time::Duration};
use tripview_core::airports::{self, Airport, distance};

const LIST: &str = "https://raw.githubusercontent.com/vradarserver/standing-data/main/routes/schema-01";
/// Airlines with so many flights that each first digit has a file of its own.
const SPLIT: [&str; 7] = ["AFR", "EJU", "EZY", "RYR", "THY", "VLG", "WZZ"];

/// "EZY0012AB" is written "EZY", "12AB".
fn parts(callsign: &str) -> Option<(&str, &str)> {
    let (code, rest) = callsign.split_at_checked(3)?;
    if !code.bytes().all(|b| b.is_ascii_uppercase()) || !rest.bytes().all(|b| b.is_ascii_alphanumeric()) || !rest.starts_with(|c: char| c.is_ascii_digit()) { return None }
    let short = rest.trim_start_matches('0');
    Some((code, if short.starts_with(|c: char| c.is_ascii_digit()) { short } else { &rest[rest.len() - short.len() - 1..] }))
}
/// The airports of a callsign, in their order.
fn read<'a>(list: &'a str, code: &str, number: &str) -> Vec<&'a str> {
    let want = format!("{code}{number},");
    list.lines().find(|l| l.trim_start_matches('\u{feff}').starts_with(&want)).and_then(|l| l.trim().rsplit(',').next()).map(|r| r.split('-').collect()).unwrap_or_default()
}
/// By the four letters of pilots, as the list has them.
fn airport(icao: &str) -> Option<&'static Airport> {
    static ALL: LazyLock<HashMap<&'static str, &'static Airport>> = LazyLock::new(|| airports::all().filter_map(|a| Some((airports::about(a.code)?.icao, a))).collect());
    ALL.get(icao).copied()
}
/// Where it goes from there, if a plane at this spot may be on its way to it.
fn onward(route: &[&str], from: &Airport, at: Spot) -> Option<&'static Airport> {
    let mut goals: Vec<&Airport> = route.windows(2).filter(|w| airport(w[0]).is_some_and(|a| a.code == from.code)).filter_map(|w| airport(w[1])).collect();
    goals.dedup_by_key(|a| a.code);
    let [to] = goals[..] else { return None };
    let (a, z, p) = ([from.lon, from.lat], [to.lon, to.lat], [at.0, at.1]);
    (to.code != from.code && distance(a, p) + distance(p, z) < 1.2 * distance(a, z) + 150.).then_some(to)
}
/// The file of an airline, new or as it is kept on this device.
async fn list(folder: &Path, name: &str, code: &str) -> Result<Option<String>, String> {
    kept(folder, name, format!("{LIST}/{}/{name}", &code[..1])).await
}
async fn kept(folder: &Path, name: &str, url: String) -> Result<Option<String>, String> {
    let (file, mark) = (folder.join(name), folder.join(format!("{name}.etag")));
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let had = std::fs::read_to_string(&file).ok();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(20)).user_agent("TripView").build().map_err(lost)?;
    let mut ask = client.get(url);
    if had.is_some() && let Ok(m) = std::fs::read_to_string(&mark) { ask = ask.header("If-None-Match", m) }
    let r = match ask.send().await { Ok(r) => r, Err(e) => return had.map(Some).ok_or_else(|| lost(e)) };
    match r.status().as_u16() {
        200 => {
            let tag = r.headers().get("etag").and_then(|t| t.to_str().ok()).map(String::from);
            let text = r.text().await.map_err(lost)?;
            let keep = || { std::fs::create_dir_all(folder)?; std::fs::write(&file, &text)?; match &tag { Some(t) => std::fs::write(&mark, t), None => Ok(()) } };
            if let Err(e) = keep() { log::warn!("a list of routes is not kept: {e}") }
            Ok(Some(text))
        }
        304 => Ok(had),
        404 => Ok(None),
        s => had.map(Some).ok_or_else(|| format!("the list of routes: {s}")),
    }
}
/// Its line in the file of its airline.
async fn route(folder: &Path, code: &str, number: &str) -> Result<Vec<String>, String> {
    // One that has grown since may have been split, too.
    let mut names = [format!("{code}-all.csv"), format!("{code}-{}.csv", &number[..1])];
    if SPLIT.contains(&code) { names.reverse() }
    for name in names { if let Some(l) = list(folder, &name, code).await? { return Ok(read(&l, code, number).into_iter().map(String::from).collect()) } }
    Ok(vec![])
}
/// The way of a flight by its number, "EK209", if it holds these two airports and a stop. Codes of one airline are shared by its daughters: the first that has such a flight counts.
pub async fn whole(folder: &Path, number: &str, from: &str, to: &str) -> Result<Vec<&'static str>, String> {
    let Some((code, digits)) = number.split_at_checked(2) else { return Ok(vec![]) };
    let short = digits.trim_start_matches('0');
    if !short.starts_with(|c: char| c.is_ascii_digit()) || !short.bytes().all(|b| b.is_ascii_alphanumeric()) { return Ok(vec![]) }
    let all = kept(folder, "airlines.csv", LIST.replace("routes/", "airlines/") + "/airlines.csv").await?.unwrap_or_default();
    for airline in icao(&all, code).into_iter().take(6) {
        let way: Vec<&'static str> = route(folder, airline, short).await?.iter().map(|a| airport(a).map(|a| a.code)).collect::<Option<_>>().unwrap_or_default();
        if crate::legs::holds(&way, from, to) { return Ok(way) }
    }
    Ok(vec![])
}
/// The three letters of the airlines with this code of two.
fn icao<'a>(all: &'a str, code: &str) -> Vec<&'a str> { all.lines().map(|l| l.split(',').collect::<Vec<_>>()).filter(|f| f.len() > 3 && f[3] == code && f[2].len() == 3).map(|f| f[2]).collect() }
/// Where the plane with this callsign goes, which left from there and is at this spot now. None: the list does not know it, or it does not agree with the plane.
pub async fn goal(folder: &Path, callsign: &str, from: &Airport, at: Spot) -> Result<Option<&'static Airport>, String> {
    let Some((code, number)) = parts(callsign) else { return Ok(None) };
    let way = route(folder, code, number).await?;
    Ok(onward(&way.iter().map(String::as_str).collect::<Vec<_>>(), from, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_counts_only_where_the_plane_agrees() {
        assert_eq!((parts("ITY1765"), parts("EZY0012"), parts("BAW00A"), parts("EIIMO"), parts("I")), (Some(("ITY", "1765")), Some(("EZY", "12")), Some(("BAW", "0A")), None, None));
        let l = "\u{feff}Callsign,Code,Number,AirlineCode,AirportCodes\r\nITY1765,ITY,1765,ITY,LIML-LICJ\r\nITY17,ITY,17,ITY,LIML-LIRF-LICJ\r\n";
        assert_eq!((read(l, "ITY", "1765"), read(l, "ITY", "17"), read(l, "ITY", "176").len()), (vec!["LIML", "LICJ"], vec!["LIML", "LIRF", "LICJ"], 0));
        let port = |c: &str| airports::airport(c).unwrap();
        let to = |r: &[&str], from: &str, at: Spot| onward(r, port(from), at).map(|a| a.code);
        let (rome, oslo) = ((12.2, 41.8), (11.1, 60.2));
        assert_eq!(to(&["LIML", "LICJ"], "LIN", rome), Some("PMO"));
        assert_eq!(to(&["LIML", "LIRF", "LICJ"], "FCO", rome), Some("PMO"), "the second leg");
        // It left from elsewhere, or flies the other way.
        assert_eq!((to(&["LIPH", "LOWW"], "MXP", rome), to(&["LIML", "LICJ"], "LIN", oslo)), (None, None));
    }
}
