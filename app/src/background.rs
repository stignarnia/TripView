//! One round while the app is closed, on Android (`Watch.java`): it meets the server, asks the services what is due about flights of these days, and says what changed since.
//! The same steps as in `ui_live.rs`, without a window, and only what cannot wait: all else is done once the app is open.
use crate::{cloud::{App, Cloud}, data::{Data, State}, dav::{self, Server}, live, notify::Notice, remind::Reminder, sync, words::{by_code, of_system, speak}};
use anyhow::{Result, anyhow};
use jiff::Timestamp;
use std::{path::Path, sync::Arc, time::Duration};
use tripview_core::{Files, Record, Store};

/// So many questions in one round, at most.
const MOST: usize = 6;

/// `next`: in how many minutes another round is worth it. 0: never, for there is nobody to ask.
pub struct Round { pub news: Vec<Notice>, pub plan: Vec<Reminder>, pub next: i64, /** The sign-in, if the server changed it. */ pub login: Option<Vec<u8>> }

fn open(folder: &Path) -> Result<Store> { Store::open(&folder.join("tripview.db")) }
/// Under which name the login of the server is kept: Cloudreve, else WebDAV.
pub fn login_of(folder: &Path) -> Option<String> {
    let s = open(folder).ok()?;
    let kept = |k: &str| s.here(k).ok().flatten().filter(|t| !t.is_empty());
    kept("cloud_address").map(|a| crate::cloud::key_of(&a)).or_else(|| kept("dav_address"))
}
/// `login`: the name, a zero, and the password, as gpui-mobile keeps them.
fn server(s: &Store, login: &[u8]) -> Result<Option<Server>> {
    let kept = |k: &str| s.here(k).ok().flatten().filter(|t| !t.is_empty());
    let wrong = |p: dav::Problem| anyhow!("{} {}", p.0, p.1);
    let (user, secret) = login.iter().position(|b| *b == 0).map_or((&[][..], &[][..]), |i| (&login[..i], &login[i + 1..]));
    if let (Some(at), Some(id)) = (kept("cloud_address"), kept("cloud_app")) {
        let v: serde_json::Value = serde_json::from_slice(secret)?;
        let (Some(own), Some(refresh)) = (v["secret"].as_str(), v["refresh"].as_str()) else { return Err(anyhow!("no sign-in")) };
        let c = Cloud::new(dav::address(&at).map_err(wrong)?, App { id, secret: own.into() }, refresh).map_err(wrong)?;
        return Server::of_cloud(Arc::new(c)).map(Some).map_err(wrong)
    }
    let Some(at) = kept("dav_address") else { return Ok(None) };
    Server::new(dav::address(&at).map_err(wrong)?, std::str::from_utf8(user)?, std::str::from_utf8(secret)?).map(Some).map_err(wrong)
}
/// Takes in what the others changed, and sends what is new here.
async fn meet(s: &mut Store, server: &Server, folder: &Path) -> Result<()> {
    let wrong = |p: dav::Problem| anyhow!("{} {}", p.0, p.1);
    let (url, today) = (server.url().to_string(), sync::today());
    // Another device was first with a file: once more.
    for _ in 0..3 {
        let want = sync::want(s, &url, false, today)?;
        let taken = sync::take_in(s, &url, sync::pull(server, want).await.map_err(wrong)?, today)?;
        if taken.troubles.is_empty() { let d = Data::from(s, folder.into())?; crate::years::keep(s, &d, &sync::here(s)?, today)?; }
        let pack = sync::pack(s, &url, server.is_shared(), false, today)?;
        let sent = sync::push(server, pack, &Files::open(folder.join("files"))?).await.map_err(wrong)?;
        sync::sent(s, &url, &sent)?;
        if !sent.again && !taken.more { break }
    }
    Ok(())
}
/// Asks what is due, one question after the other. How often it asked.
async fn ask(s: &mut Store, server: Option<&Server>, folder: &Path) -> Result<usize> {
    let (mut rest, mut asked) = (vec![], 0);
    while asked < MOST {
        let (d, now, month) = (Data::from(s, folder.into())?, Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        let keys = d.in_turn(now);
        let on: Vec<_> = keys.iter().map(|k| k.shop()).filter(|s| !rest.contains(&s.name) && { let (n, of) = d.spent(s, &month, now); n + s.cost <= of }).collect();
        // Old ones, and tickets that are to be cut into their legs, wait for the app.
        let due = keys.iter().filter(|k| !rest.contains(&k.shop().name)).find_map(|k| {
            let f = d.to_ask(now, k.shop(), &on, false).filter(|f| !live::late(f, now) && d.to_cut(f).is_empty())?;
            d.room(f, k.shop(), &month, now).then(|| (k.clone(), f.clone(), d.known_as(f, k.shop())))
        });
        let Some((key, flight, numbers)) = due else { break };
        let shop = key.shop();
        if let Some(server) = server {
            let question = live::question(&d, &flight, shop);
            // Another device is asking: its answer comes with the next round.
            if sync::take(server, &question, s.device(), now).await.map_err(|p| anyhow!("{} {}", p.0, p.1))?.is_none() { rest.extend(live::SHOPS.iter().filter(|o| o.service == shop.service).map(|o| o.name)); continue }
        }
        asked += 1;
        let (answer, times, left) = live::ask(key, flight.clone(), numbers, now).await;
        if answer.is_err() { rest.push(shop.name) }
        live::keep(s, &flight.id, shop, times, answer.ok(), left, now)?;
    }
    Ok(asked)
}
/// The flights that still matter: of a trip, from three days before until an hour after they are over.
fn of_these_days(d: &Data, now: Timestamp) -> impl Iterator<Item = (&Record, i64)> {
    d.flights().filter(|r| r.text("trip").is_some() && r.get("cancelled") != Some(&true.into())).filter_map(move |r| {
        let hours = |keys: &[&str]| Some(keys.iter().find_map(|k| r.moment(k)?.instant())?.duration_since(now).as_secs().div_euclid(3600));
        let (to, end) = (hours(&["departs_expected", "departs"])?, hours(&["arrived", "landed", "arrives_expected", "arrives"]));
        (to < 72 && (end.is_some_and(|e| e >= -1) || d.state(&[r], now) != State::Done)).then_some((r, to))
    })
}
/// In how many minutes to look again.
fn next(d: &Data, now: Timestamp) -> i64 { match of_these_days(d, now).map(|f| f.1).min() { Some(h) if h < 24 => 15, Some(_) => 60, None => 360 } }
/// What is new of these flights. The very first answer is no news.
fn news(before: &Data, after: &Data, now: Timestamp) -> Vec<Notice> {
    let answered = |id: &str| live::SERVICES.iter().any(|s| before.get(&live::answer_id(id, s)).is_some());
    of_these_days(after, now).filter(|(r, _)| answered(&r.id)).filter_map(|(r, _)| {
        let all = live::news(before.get(&r.id)?, r);
        (!all.is_empty()).then(|| Notice::of(&r.id, live::titled(after, r), all.iter().map(live::sentence).collect::<Vec<_>>().join("\n")))
    }).collect()
}

pub async fn round(folder: &Path, login: &[u8]) -> Result<Round> {
    let mut s = open(folder)?;
    let before = Data::from(&s, folder.into())?;
    speak(before.get("setting:language").and_then(|r| by_code(r.text("value")?)).unwrap_or(of_system()));
    let server = server(&s, login)?;
    let work = async {
        if let Some(v) = &server { meet(&mut s, v, folder).await? }
        // Nobody is asked while the server cannot be reached: then it has ended above.
        if ask(&mut s, server.as_ref(), folder).await? > 0 && let Some(v) = &server { meet(&mut s, v, folder).await?; if let Err(e) = sync::tidy(v, Timestamp::now()).await { log::warn!("old questions: {e:?}") } }
        anyhow::Ok(())
    };
    // Android ends it after ten minutes. What was learnt until then is kept, and said.
    match tokio::time::timeout(Duration::from_secs(300), work).await { Ok(Ok(())) => {} Ok(Err(e)) => log::warn!("a round while closed: {e:#}"), Err(_) => log::warn!("a round while closed: too slow") }
    let (d, now) = (Data::from(&s, folder.into())?, Timestamp::now());
    let said: Vec<String> = s.here("reminded")?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let login = match server.as_ref().and_then(|s| s.cloud()) { Some(c) => c.fresh().await.map(|r| [c.app().id.as_bytes(), b"\0", &crate::cloud::login(c.app(), &r)].concat()), None => None };
    Ok(Round { news: news(&before, &d, now), plan: d.reminders(now).into_iter().filter(|r| !said.contains(&r.key)).collect(), next: if server.is_none() && d.in_turn(now).is_empty() { 0 } else { next(&d, now) }, login })
}

#[cfg(target_os = "android")]
mod android {
    use jni::{EnvUnowned, errors::LogErrorAndDefault, objects::{JByteArray, JClass, JObject, JString}};
    use gpui_mobile::android::jni::get_string;
    #[unsafe(no_mangle)]
    extern "system" fn Java_xyz_stignarnia_tripview_Watch_nativeLogin<'l>(mut env: EnvUnowned<'l>, _class: JClass<'l>, data: JObject<'l>) -> JString<'l> {
        env.with_env(|env| -> jni::errors::Result<JString> { let data = get_string(env, &data); env.new_string(super::login_of(data.as_ref()).unwrap_or_default()) }).resolve::<LogErrorAndDefault>()
    }
    #[unsafe(no_mangle)]
    extern "system" fn Java_xyz_stignarnia_tripview_Watch_nativeRound<'l>(mut env: EnvUnowned<'l>, _class: JClass<'l>, context: JObject<'l>, data: JObject<'l>, login: JByteArray<'l>) -> JString<'l> {
        android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("tripview"));
        env.with_env(|env| -> jni::errors::Result<JString> {
            rustls_platform_verifier::android::init_with_env(env, context)?;
            let (data, login) = (get_string(env, &data), env.convert_byte_array(&login)?);
            let done = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(anyhow::Error::from).and_then(|r| r.block_on(super::round(data.as_ref(), &login)));
            crate::notify::CHANGED.store(true, std::sync::atomic::Ordering::Release);
            env.new_string(match done {
                Ok(r) => serde_json::json!({ "news": r.news.iter().map(crate::notify::Notice::json).collect::<Vec<_>>(), "plan": crate::notify::list(&r.plan), "next": r.next, "login": r.login }).to_string(),
                Err(e) => { log::error!("a round while closed: {e:#}"); String::new() }
            })
        }).resolve::<LogErrorAndDefault>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tripview_core::kinds::ME;
    #[test]
    fn a_round_without_anybody_to_ask_still_plans_the_reminders() {
        let folder = std::env::temp_dir().join(format!("tripview-background-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let soon = jiff::tz::TimeZone::UTC.to_datetime(Timestamp::now() + Duration::from_secs(30 * 3600)).strftime("%Y-%m-%dT%H:%M").to_string();
        { let mut s = open(&folder).unwrap(); s.edit(|e| { e.set("trip:1", &format!("people/{ME}"), true)?; e.set("flight:1", "trip", "trip:1")?; e.set("flight:1", "departs", json!({ "local": soon, "zone": "UTC" })) }).unwrap(); }
        assert_eq!(login_of(&folder), None);
        let run = || tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(round(&folder, &[])).unwrap();
        let r = run();
        assert_eq!((r.news.len(), r.plan.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), r.next, r.login), (0, vec!["flight:1 check-in", "flight:1 leaves"], 0, None));
        // As the phone gets them.
        let list: serde_json::Value = serde_json::from_str(&crate::notify::list(&r.plan)).unwrap();
        assert_eq!((list[0]["link"].as_str(), list[0]["at"].as_i64()), (Some("tripview://item/flight:1"), Some(r.plan[0].at.as_millisecond())));
        // What was said while the app was open is not said again.
        open(&folder).unwrap().set_here("reminded", "[\"flight:1 check-in\"]").unwrap();
        assert_eq!(run().plan.len(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn only_what_changed_about_flights_of_these_days_is_news() {
        let now: Timestamp = "2030-03-10T12:00:00Z".parse().unwrap();
        let mut s = Store::in_memory().unwrap();
        s.edit(|e| {
            e.set("trip:1", "name", "North")?;
            for (f, day) in [("flight:now", "10T20:00"), ("flight:first", "11T20:00"), ("flight:old", "01T20:00")] { e.set(f, "trip", "trip:1")?; e.set(f, "departs", json!({ "local": format!("2030-03-{day}"), "zone": "UTC" }))?; e.set(f, "arrives", json!({ "local": format!("2030-03-{day}").replace("T20", "T22"), "zone": "UTC" }))?; }
            for f in ["flight:now", "flight:old"] { e.set(&live::answer_id(f, live::SERVICES[0]), "answer", json!({ "asked": "2030-03-01T00:00:00Z" }))?; }
            Ok(())
        }).unwrap();
        let data = |s: &Store| Data::from(s, std::env::temp_dir()).unwrap();
        let before = data(&s);
        assert!(news(&before, &data(&s), now).is_empty());
        s.edit(|e| { for f in ["flight:now", "flight:first", "flight:old"] { e.set(f, "from_gate", "B12")? } Ok(()) }).unwrap();
        let after = data(&s);
        assert_eq!(news(&before, &after, now).iter().map(|n| (n.key.as_str(), n.text.as_str(), n.link.as_str())).collect::<Vec<_>>(), [("flight:now news", "Gate B12", "tripview://item/flight:now")]);
        assert_eq!([now, "2030-03-08T12:00:00Z".parse().unwrap(), "2030-03-20T12:00:00Z".parse().unwrap()].map(|t| next(&after, t)), [15, 60, 360]);
    }
}
