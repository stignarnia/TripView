//! A new device of the user's takes over where another one syncs: by a secret, as a QR code or as text. Either way round, PC and phone, WebDAV and Cloudreve.
//! Each secret is good once, for ten minutes, and until another is made:
//! - Cloudreve: the sign-in lies sealed on the user's own server, behind a link. The secret is that link and the key to it. Whoever takes it deletes it, and so does the next secret: then the old one opens nothing, for anybody.
//! - WebDAV has no links, so the login is in the secret itself. A file on the server says that it is still good, and TripView refuses one that is not. But whoever read it knows the password: the page says so.
use crate::{cloud::{self, App, Cloud}, dav::{self, Problem, Server, client, lost, no}, links};
#[cfg(not(target_family = "wasm"))]
use aws_lc_rs::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use jiff::Timestamp;
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

/// So that a QR code of something else is known at once.
pub const MARK: &str = "TRIPVIEW-";
/// How long one is good, in seconds. No longer than `sync::PATIENCE`, after which `tidy` takes the file of a WebDAV one away.
pub const GOOD: i64 = 600;
const STRANGE: &str = "This is not a TripView QR code or key.";
const OVER: &str = "This QR code or key has expired or was already used. Generate a new one on the other device.";
const FAILED: &str = "Could not create the QR code.";

pub enum Login { Dav { address: String, user: String, password: String }, Cloud { address: String, app: App, refresh: String } }
/// `file`: what has to go for it to be worth nothing.
#[derive(Clone)]
pub struct Invite { pub code: String, pub until: Timestamp, pub file: String }

#[cfg(not(target_family = "wasm"))]
fn key(k: &[u8]) -> Result<LessSafeKey, Problem> { UnboundKey::new(&CHACHA20_POLY1305, k).map(LessSafeKey::new).map_err(|_| no(STRANGE)) }
/// Every key seals one thing only, so it needs no number of its own for each.
#[cfg(not(target_family = "wasm"))]
fn once() -> Nonce { Nonce::assume_unique_for_key([0; 12]) }
#[cfg(not(target_family = "wasm"))]
fn seal(k: &[u8], v: &Value) -> Result<Vec<u8>, Problem> { let mut b = v.to_string().into_bytes(); key(k)?.seal_in_place_append_tag(once(), Aad::empty(), &mut b).map_err(|_| no(FAILED))?; Ok(b) }
#[cfg(not(target_family = "wasm"))]
fn unseal(k: &[u8], mut b: Vec<u8>) -> Result<Value, Problem> { let open = key(k)?.open_in_place(once(), Aad::empty(), &mut b).map_err(|_| no(STRANGE))?; serde_json::from_slice(open).map_err(|_| no(STRANGE)) }
// A browser connects no devices.
#[cfg(target_family = "wasm")]
fn seal(_: &[u8], _: &Value) -> Result<Vec<u8>, Problem> { Err(no(FAILED)) }
#[cfg(target_family = "wasm")]
fn unseal(_: &[u8], _: Vec<u8>) -> Result<Value, Problem> { Err(no(STRANGE)) }

fn write(v: &Value) -> String { format!("{MARK}{}", cloud::base64(v.to_string().as_bytes())) }
/// What a secret says. Spaces and line breaks that came along with it do no harm.
fn read(code: &str) -> Result<Value, Problem> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    code.strip_prefix(MARK).and_then(unbase64).and_then(|b| serde_json::from_slice(&b).ok()).ok_or(no(STRANGE))
}
fn unbase64(t: &str) -> Option<Vec<u8>> {
    let mut out = vec![]; let (mut bits, mut have) = (0u32, 0);
    for c in t.bytes() {
        let n = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'-' => 62, b'_' => 63, _ => return None };
        bits = bits << 6 | n as u32; have += 6;
        if have >= 8 { have -= 8; out.push((bits >> have) as u8); bits &= (1 << have) - 1 }
    }
    Some(out)
}
fn word(v: &Value, k: &str) -> Result<String, Problem> { v[k].as_str().map(Into::into).ok_or(no(STRANGE)) }

/// A new secret for the server this device syncs with. The one before has to be withdrawn first.
pub async fn invite(server: &Server, now: Timestamp) -> Result<Invite, Problem> {
    let until = now + jiff::SignedDuration::from_secs(GOOD);
    let Some(c) = server.cloud() else {
        let (user, password) = server.login();
        let file = format!("taken/connect-{}", links::secret_name().map_err(|e| Problem(FAILED, e.to_string()))?.trim_start_matches("shared/"));
        server.make_folder("taken").await?;
        server.write(&file, json!({ "at": now.to_string() }).to_string().into_bytes()).await?;
        return Ok(Invite { code: write(&json!({ "a": server.url(), "u": user, "p": password, "f": file })), until, file })
    };
    let file = links::secret_name().map_err(|e| Problem(FAILED, e.to_string()))?;
    let k: [u8; 32] = cloud::random()?;
    let app = c.app();
    let sealed = seal(&k, &json!({ "address": c.base().as_str(), "id": app.id, "secret": app.secret, "refresh": c.for_another().await?, "file": file, "until": until.to_string() }))?;
    c.write(&file, sealed).await?;
    let made = c.link(std::slice::from_ref(&file)).await;
    let link = match made { Ok(l) => l[0].clone(), Err(e) => { let _ = c.remove(&file).await; return Err(e) } };
    Ok(Invite { code: write(&json!({ "l": link, "k": cloud::base64(&k) })), until, file })
}
pub async fn withdraw(server: &Server, file: &str) -> Result<(), Problem> { server.remove(file).await }

/// What lies behind a link, which may lead on to another address. None: nothing any more.
async fn fetch(link: &str) -> Result<Option<Vec<u8>>, Problem> {
    let mut url: reqwest::Url = link.parse().map_err(|_| no(STRANGE))?;
    for _ in 0..4 {
        let a = client(&url, Duration::from_secs(30), false)?.get(url.clone()).send().await.map_err(lost)?;
        if a.status().is_redirection() { url = a.headers().get("Location").and_then(|l| l.to_str().ok()).and_then(|l| url.join(l).ok()).ok_or(no(STRANGE))?; continue }
        if a.status().as_u16() == 404 { return Ok(None) }
        if !a.status().is_success() { return Err(Problem("Could not reach the server.", a.status().to_string())) }
        let b = a.bytes().await.map_err(lost)?.to_vec();
        return Ok((!b.starts_with(b"{\"code\":")).then_some(b))
    }
    Err(no("Could not reach the server."))
}
/// Takes a secret, tries what it leads to, and uses it up. Nothing is kept yet: that is for `connect_page.rs`.
pub async fn join(code: &str, now: Timestamp) -> Result<(Login, Server), Problem> {
    let v = read(code)?;
    if v["l"].is_string() {
        let k = unbase64(&word(&v, "k")?).filter(|k| k.len() == 32).ok_or(no(STRANGE))?;
        let v = unseal(&k, fetch(&word(&v, "l")?).await?.ok_or(no(OVER))?)?;
        if word(&v, "until")?.parse::<Timestamp>().map_err(|_| no(STRANGE))? < now { return Err(no(OVER)) }
        let (address, app, refresh) = (word(&v, "address")?, App { id: word(&v, "id")?, secret: word(&v, "secret")? }, word(&v, "refresh")?);
        let c = Arc::new(Cloud::new(dav::address(&address)?, app.clone(), &refresh)?);
        // To delete it shows as well that the sign-in is good.
        c.remove(&word(&v, "file")?).await?;
        return Ok((Login::Cloud { address: c.base().to_string(), app, refresh: c.for_another().await? }, Server::of_cloud(c)?))
    }
    let (address, user, password, file) = (word(&v, "a")?, word(&v, "u")?, word(&v, "p")?, word(&v, "f")?);
    if !file.starts_with("taken/connect-") { return Err(no(STRANGE)) }
    let url = dav::address(&address)?;
    let s = Server::new(url.clone(), &user, &password)?;
    let at = s.read(&file).await?.and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["at"].as_str()?.parse::<Timestamp>().ok()).ok_or(no(OVER))?;
    s.remove(&file).await?;
    if now.as_second() - at.as_second() > GOOD { return Err(no(OVER)) }
    dav::check(url, &user, &password).await?;
    Ok((Login::Dav { address: s.url().into(), user, password }, s))
}

/// The secret as a QR code: a PNG with white around it, for a camera needs that.
pub fn picture(code: &str) -> anyhow::Result<Vec<u8>> {
    use rxing::Writer;
    let m = rxing::MultiFormatWriter.encode(code, &rxing::BarcodeFormat::QR_CODE, 1, 1)?;
    const DOT: u32 = 8;
    let p = image::GrayImage::from_fn(m.getWidth() * DOT, m.getHeight() * DOT, |x, y| image::Luma([if m.get(x / DOT, y / DOT) { 0 } else { 255 }]));
    let mut out = std::io::Cursor::new(vec![]); p.write_to(&mut out, image::ImageFormat::Png)?; Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dav::{address, pretend::Pretend};
    fn run<T>(f: impl Future<Output = T>) -> T { tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap().block_on(f) }
    fn why(x: Result<(Login, Server), Problem>) -> &'static str { match x { Ok(_) => "it worked", Err(p) => p.0 } }
    #[test]
    fn over_webdav_a_secret_is_good_once_and_the_next_one_ends_it() {
        let p = Pretend::new(true, true); let s = Server::new(address(&p.at).unwrap(), "ann", "secret").unwrap(); let now = Timestamp::now();
        run(async {
            let a = invite(&s, now).await.unwrap(); let b = invite(&s, now).await.unwrap(); assert_ne!(a.code, b.code);
            withdraw(&s, &a.file).await.unwrap(); assert_eq!(why(join(&a.code, now).await), OVER);
            // As it comes out of a chat, with a line break in it.
            let (x, y) = b.code.split_at(40); let (l, new) = join(&format!(" {x}\n{y} "), now).await.unwrap(); assert!(matches!(l, Login::Dav { user, password, .. } if user == "ann" && password == "secret")); assert_eq!(new.url(), s.url());
            assert_eq!(why(join(&b.code, now).await), OVER, "only once");
            let c = invite(&s, now).await.unwrap(); assert_eq!(why(join(&c.code, now + jiff::SignedDuration::from_secs(GOOD + 1)).await), OVER);
        });
        assert!(p.state().files.is_empty());
    }
    #[test]
    fn what_is_no_secret_is_said_to_be_none() {
        for t in ["", "hello", "TRIPVIEW-", "TRIPVIEW-e30", "TRIPVIEW-????", "https://example.org"] { assert_eq!(why(run(join(t, Timestamp::now()))), STRANGE, "{t}") }
        for b in [&b""[..], b"a", b"ab", b"abc", &[0, 255, 254, 1]] { assert_eq!(unbase64(&cloud::base64(b)).unwrap(), b) }
        let k = [7; 32]; let s = seal(&k, &json!({ "a": 1 })).unwrap(); assert_eq!(unseal(&k, s.clone()).unwrap()["a"], 1); assert!(unseal(&[8; 32], s.clone()).is_err()); let mut t = s; t[0] ^= 1; assert!(unseal(&k, t).is_err());
    }
    #[test]
    fn the_picture_is_read_again() {
        let code = write(&json!({ "l": "https://drive.example.org/f/AbCd1/0123456789abcdef0123456789abcdef.json", "k": cloud::base64(&[9; 32]) }));
        let p = image::load_from_memory(&picture(&code).unwrap()).unwrap().to_luma8(); assert_eq!(crate::codes::secret(p.width(), p.height(), p.as_raw()).as_deref(), Some(code.as_str()));
        // Off a screen, at an angle and with some noise.
        let turned = image::imageops::resize(&image::imageops::rotate90(&p), 420, 420, image::imageops::FilterType::Triangle); let mut scene = image::GrayImage::from_fn(640, 480, |x, y| image::Luma([90 + ((x * 7 + y * 13) % 40) as u8])); image::imageops::replace(&mut scene, &turned, 110, 30);
        assert_eq!(crate::codes::secret(640, 480, scene.as_raw()).as_deref(), Some(code.as_str())); assert_eq!(crate::codes::secret(640, 480, &vec![120; 640 * 480]), None);
    }
    /// `TRIP_CLOUD=file`: `{"address", "id", "secret", "refresh"}` of a Cloudreve on this computer.
    #[test]
    #[ignore = "needs a Cloudreve of one's own to try things on"]
    fn over_a_real_cloudreve_the_old_secret_opens_nothing() {
        let v: Value = serde_json::from_slice(&std::fs::read(std::env::var("TRIP_CLOUD").unwrap()).unwrap()).unwrap(); let k = |k: &str| v[k].as_str().unwrap().to_string(); assert!(k("address").contains("127.0.0.1")); let now = Timestamp::now();
        run(async {
            let s = Server::of_cloud(Arc::new(Cloud::new(address(&k("address")).unwrap(), App { id: k("id"), secret: k("secret") }, &k("refresh")).unwrap())).unwrap();
            let a = invite(&s, now).await.unwrap(); assert!(!a.code.contains(&k("secret")) && !String::from_utf8_lossy(&unbase64(&a.code[MARK.len()..]).unwrap()).contains(&k("id")), "the sign-in is not in it");
            let link = word(&read(&a.code).unwrap(), "l").unwrap(); assert!(!String::from_utf8_lossy(&fetch(&link).await.unwrap().unwrap()).contains(&k("id")), "nor to be read on the server");
            let b = invite(&s, now).await.unwrap(); withdraw(&s, &a.file).await.unwrap(); assert_eq!(why(join(&a.code, now).await), OVER); assert_eq!(fetch(&link).await.unwrap(), None);
            let (l, new) = join(&b.code, now).await.unwrap(); assert!(matches!(l, Login::Cloud { .. })); assert_eq!(why(join(&b.code, now).await), OVER, "only once");
            // Both go on, each with its own.
            new.write("trips/from-new.json", b"x".to_vec()).await.unwrap(); assert_eq!(s.read("trips/from-new.json").await.unwrap().unwrap(), b"x"); s.remove("trips/from-new.json").await.unwrap();
            let c = invite(&new, now).await.unwrap(); assert_eq!(why(join(&c.code, now + jiff::SignedDuration::from_secs(GOOD + 1)).await), OVER, "too old"); withdraw(&s, &c.file).await.unwrap();
        });
    }
}
