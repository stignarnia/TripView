//! The website of each airline, where one checks in: from Wikidata. No list of our own.
//! One question for all airlines, about once a month and for all devices: it does not say which airline is wanted. The last answer stays, should there be no newer.
use crate::data::Data;
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use std::{collections::HashMap, time::Duration};

pub const ANSWER: &str = "answer:sites";
pub const CREDIT: &str = "Wikidata, CC0";
pub const SITE: &str = "https://www.wikidata.org";
const SERVICE: &str = "https://query.wikidata.org/sparql";
/// The official websites of airlines that still fly, with the language of each, and how many Wikipedias have a page about the airline.
const QUESTION: &str = "SELECT ?iata ?site ?lang ?links WHERE { ?a wdt:P229 ?iata; p:P856 ?s; wikibase:sitelinks ?links. ?s ps:P856 ?site; a wikibase:BestRank. \
    FILTER NOT EXISTS { ?a wdt:P576 [] } FILTER NOT EXISTS { ?s pq:P582 [] } OPTIONAL { ?s pq:P407/wdt:P218 ?lang } }";

pub fn has_come(d: &Data) -> bool { d.get(ANSWER).and_then(|a| a.get("answer")).is_some() }
pub fn of(d: &Data, brand: &str) -> Option<String> { Some(d.get(ANSWER)?.get("answer")?["all"][brand].as_str()?.into()) }

pub async fn ask(now: Timestamp) -> Result<Value, String> {
    let lost = |e: reqwest::Error| e.without_url().to_string();
    let client = crate::system::client(Duration::from_secs(60), false).map_err(lost)?;
    let url = reqwest::Url::parse_with_params(SERVICE, [("query", QUESTION)]).map_err(|e| e.to_string())?;
    let r = client.get(url).header("Accept", "application/sparql-results+json").send().await.map_err(lost)?;
    if r.status().as_u16() != 200 { return Err(format!("the service said {}", r.status().as_u16())) }
    read(&r.bytes().await.map_err(lost)?, now).ok_or_else(|| "not a list of websites".into())
}
/// Several airlines can have one code, its cargo airline too: the best known counts. Of its websites the English one, else the one for all languages.
fn read(bytes: &[u8], now: Timestamp) -> Option<Value> {
    let file: Value = serde_json::from_slice(bytes).ok()?;
    let mut best: HashMap<&str, ((u64, u8, std::cmp::Reverse<(usize, &str)>), &str)> = HashMap::new();
    for b in file["results"]["bindings"].as_array()? {
        let text = |k: &str| b[k]["value"].as_str();
        let (Some(code), Some(site)) = (text("iata"), text("site").filter(|s| s.starts_with("https://") || s.starts_with("http://"))) else { continue };
        let known = text("links").and_then(|l| l.parse().ok()).unwrap_or(0);
        let rank = (known, match text("lang") { Some("en") => 2, None => 1, _ => 0 }, std::cmp::Reverse((site.len(), site)));
        if best.get(code).is_none_or(|b| b.0 < rank) { best.insert(code, (rank, site)); }
    }
    let all: Map<String, Value> = best.into_iter().map(|(c, (_, s))| (c.into(), s.into())).collect();
    (all.len() > 50).then(|| json!({ "by": CREDIT, "asked": now.to_string(), "all": all }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::Store;
    #[test]
    fn the_best_known_airline_of_a_code_counts_and_its_english_website() {
        let one = |code: &str, site: &str, lang: Option<&str>, links: u32| { let mut b = json!({ "iata": { "value": code }, "site": { "value": site }, "links": { "value": links.to_string() } }); if let Some(l) = lang { b["lang"] = json!({ "value": l }) } b };
        let mut all = vec![one("LH", "https://cargo.example", Some("en"), 9), one("LH", "https://example.org/de", Some("de"), 90), one("LH", "https://example.org/en", Some("en"), 90), one("LH", "https://example.org", None, 90),
            one("SK", "https://example.se", Some("sv"), 50), one("SK", "https://example.com/all", None, 50), one("SK", "https://example.com", None, 50), one("ZZ", "javascript:alert(1)", None, 50)];
        let list = |all: &[Value]| serde_json::to_vec(&json!({ "results": { "bindings": all } })).unwrap();
        let now = Timestamp::UNIX_EPOCH;
        assert!(read(&list(&all), now).is_none() && read(b"<html>", now).is_none());
        all.extend((0..60).map(|n| one(&format!("X{n}"), "https://example.net", None, 1)));
        let mut s = Store::in_memory().unwrap(); s.edit(|e| e.set(ANSWER, "answer", read(&list(&all), now).unwrap())).unwrap();
        let d = Data::from(&s, std::env::temp_dir()).unwrap();
        assert_eq!(["LH", "SK", "ZZ", "QQ"].map(|c| of(&d, c)), [Some("https://example.org/en".into()), Some("https://example.com".into()), None, None]);
    }
    /// `cargo test --lib the_real_websites -- --ignored --nocapture` asks Wikidata, once, and tells which brands have none.
    #[test]
    #[ignore = "asks the service"]
    fn the_real_websites() {
        let v = tokio::runtime::Runtime::new().unwrap().block_on(ask(Timestamp::now())).unwrap();
        println!("{} airlines, {} bytes", v["all"].as_object().unwrap().len(), v.to_string().len());
        for c in crate::airlines::brands() { println!("{c} {}", v["all"][c].as_str().unwrap_or("–")) }
    }
}
