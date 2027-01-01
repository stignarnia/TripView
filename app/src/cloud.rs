//! The user's own Cloudreve, over its own API: the same few things as `dav.rs`, and what only it can do. All files lie in `cloudreve://my/TripView`.
//! The user signs in in their browser (OAuth with PKCE), so the app never sees their password. An admin registers TripView there once: the app has an entry of its own, never one of Cloudreve's.
//! A write says which version it was made from (`previous`), and is refused if another device was first. So all devices write the same files.
//! Read in the source of github.com/Dvorinka/cloudreve and tried on 4.23.30. What is only in that one says so.
use crate::dav::{Listed, Problem, client, lost, no, unreached};
#[cfg(not(target_family = "wasm"))]
use crate::words::{Language, language, t};
use reqwest::{Client, Method, Url};
use serde_json::{Value, json};
#[cfg(not(target_family = "wasm"))]
use sha2::{Digest, Sha256};
use crate::system::Instant;
use std::{sync::Arc, time::Duration};
use tokio::sync::Mutex;
#[cfg(not(target_family = "wasm"))]
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener};

pub const FOLDER: &str = "cloudreve://my/TripView";
/// What an admin enters when registering the app. Any port is good for such an address (RFC 8252).
pub const BACK: &str = "http://127.0.0.1/callback";
/// Writing includes reading, and the page of the admin keeps only the one: whoever asks for both is refused.
pub const SCOPES: [&str; 4] = ["openid", "offline_access", "Files.Write", "Shares.Write"];
/// So long the user may take in the browser.
#[cfg(not(target_family = "wasm"))]
const PATIENCE: Duration = Duration::from_secs(600);
pub const ENDED: &str = "Your session has expired. Sign in again in Settings.";
const STRANGE: &str = "This is not a Cloudreve server.";

// What the server says in `code`.
const EXISTS: i64 = 40004;
const NO_PATH: i64 = 40016;
const NOT_THERE: i64 = 40044;
const LOCKED: i64 = 40073;
pub const NO_CHANGES: &str = "This Cloudreve server does not accept files without signing in. This requires the Dvorinka edition.";
pub const NO_ASSISTANTS: &str = "Not available on this server. AI assistants require the Dvorinka edition of Cloudreve.";
const STALE: i64 = 40076;
const BUSY: i64 = 40090;
/// How many seconds a file has to stay empty to be nobody's.
const ABANDONED: u64 = 10;
const SEVERAL: i64 = 40081;
/// Its database: with SQLite that is mostly another write at the same moment.
const DATABASE: i64 = 50001;

/// Under which name the sign-in is in the keyring, and what is in there.
pub fn key_of(base: &str) -> String { format!("{base}#cloudreve") }
pub fn login(app: &App, refresh: &str) -> Vec<u8> { json!({ "secret": app.secret, "refresh": refresh }).to_string().into_bytes() }

/// The entry of TripView on that server.
#[derive(Clone, Debug, PartialEq)]
pub struct App { pub id: String, pub secret: String }
struct Tokens { access: String, until: Instant, refresh: String, /** Not in the keyring yet. */ fresh: bool }
/// The key of an assistant, without its secret.
#[derive(Clone, Debug, PartialEq)]
pub struct Token { /** It can leave changes too. */ pub write: bool, pub id: String, pub made: jiff::Timestamp }
pub struct Cloud { client: Client, base: Url, app: App, tokens: Mutex<Tokens>, /** So that the server does not tell us of our own changes. */ me: String }

/// Something the server did not do: its own number for it, if it said one.
struct Refused { code: i64, why: Problem }
impl From<Problem> for Refused { fn from(why: Problem) -> Self { Self { code: 0, why } } }
impl From<Refused> for Problem { fn from(r: Refused) -> Self { r.why } }

fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
pub(crate) fn random<const N: usize>() -> Result<[u8; N], Problem> { let mut b = [0; N]; getrandom::fill(&mut b).map_err(|e| Problem("Could not reach the server.", e.to_string()))?; Ok(b) }
/// Base64 for addresses, without padding.
pub(crate) fn base64(b: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    b.chunks(3).flat_map(|c| { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; (0..=c.len()).map(move |i| L[(n >> (18 - 6 * i)) as usize & 63] as char) }).collect()
}
/// The address with these words behind it, written as they must be.
fn with(mut url: Url, words: &[(&str, &str)]) -> Url { if !words.is_empty() { url.query_pairs_mut().extend_pairs(words); } url }
#[cfg(not(target_family = "wasm"))]
fn form(words: &[(&str, &str)]) -> String { with("http://x/".parse().expect("an address"), words).query().unwrap_or_default().to_string() }
use crate::changes::FOLDER as FOLDER_OF_CHANGES;
fn at(path: &str) -> String { if path == "." { FOLDER.into() } else { format!("{FOLDER}/{path}") } }

impl Cloud {
    /// `refresh`: what the keyring holds since the user signed in.
    pub fn new(base: Url, app: App, refresh: &str) -> Result<Self, Problem> {
        let client = client(&base, Duration::from_secs(60), false)?;
        let mut me = random::<16>()?; me[6] = me[6] & 0x0f | 0x40; me[8] = me[8] & 0x3f | 0x80;
        let h = hex(&me);
        Ok(Self { client, base, app, tokens: Mutex::new(Tokens { access: String::new(), until: Instant::now(), refresh: refresh.into(), fresh: false }), me: format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]) })
    }
    pub fn base(&self) -> &Url { &self.base }
    pub fn app(&self) -> &App { &self.app }
    /// What to keep in the keyring instead of the last one, if it changed.
    pub async fn fresh(&self) -> Option<String> { let mut t = self.tokens.lock().await; std::mem::take(&mut t.fresh).then(|| t.refresh.clone()) }

    /// A sign-in for another device of the user, from the same one: whoever signs out at the server, signs out both.
    pub async fn for_another(&self) -> Result<String, Problem> { let old = self.tokens.lock().await.access.clone(); self.token(Some(&old)).await?; Ok(self.tokens.lock().await.refresh.clone()) }
    pub async fn sign_out(&self) -> Result<(), Problem> {
        let refresh = self.tokens.lock().await.refresh.clone(); if refresh.is_empty() { return Ok(()) }
        said(self.send(self.client.delete(self.api("session/token")?).header("Content-Type", "application/json").body(json!({ "refresh_token": refresh }).to_string())).await?).await.map(|_| ())
    }

    fn api(&self, path: &str) -> Result<Url, Problem> { self.base.join(&format!("api/v4/{path}")).map_err(|_| no("Invalid web address.")) }
    async fn send(&self, r: reqwest::RequestBuilder) -> Result<reqwest::Response, Problem> {
        let answer = match r.header("X-Cr-Client-Id", &self.me).send().await { Ok(a) => a, Err(e) => return Err(unreached(&self.base, e).await) };
        if answer.status().is_redirection() { return Err(no("The server redirects to another address. Use that address instead.")) }
        Ok(answer)
    }
    /// The key for the next hour. `old`: one that was just refused.
    async fn token(&self, old: Option<&str>) -> Result<String, Problem> {
        let mut t = self.tokens.lock().await;
        if !t.access.is_empty() && old != Some(&t.access) && t.until > Instant::now() { return Ok(t.access.clone()) }
        if t.refresh.is_empty() { return Err(no(ENDED)) }
        let answer = self.send(self.client.post(self.api("session/token/refresh")?).header("Content-Type", "application/json").body(json!({ "refresh_token": t.refresh }).to_string())).await?;
        let v = said(answer).await?;
        // Only the server itself can say that it is over. A server that is starting or behind something broken does not.
        let (Some(access), Some(refresh)) = (v["data"]["access_token"].as_str(), v["data"]["refresh_token"].as_str()) else { return Err(if v["code"].as_i64().is_some_and(|c| c == 401 || (40000..50000).contains(&c)) { Problem(ENDED, words(&v)) } else { Problem("Could not reach the server.", words(&v)) }) };
        *t = Tokens { access: access.into(), until: Instant::now() + life(v["data"]["access_expires"].as_str()), refresh: refresh.into(), fresh: true };
        Ok(t.access.clone())
    }
    async fn try_once(&self, method: &Method, url: &Url, token: &str, body: Option<(&'static str, &[u8])>) -> Result<Value, Problem> {
        let mut r = self.client.request(method.clone(), url.clone()).bearer_auth(token);
        if let Some((kind, b)) = body { r = r.header("Content-Type", kind).body(b.to_vec()) }
        said(self.send(r).await?).await
    }
    async fn ask(&self, method: Method, path: &str, words: &[(&str, &str)], body: Option<(&'static str, &[u8])>) -> Result<Value, Refused> {
        for wait in [200, 600, 1500] {
            match self.ask_once(&method, path, words, body).await { Err(r) if r.code == DATABASE => tokio::time::sleep(Duration::from_millis(wait)).await, x => return x }
        }
        self.ask_once(&method, path, words, body).await
    }
    async fn ask_once(&self, method: &Method, path: &str, words_: &[(&str, &str)], body: Option<(&'static str, &[u8])>) -> Result<Value, Refused> {
        let url = with(self.api(path)?, words_);
        let token = self.token(None).await?;
        let mut v = self.try_once(method, &url, &token, body).await?;
        if v["code"] == 401 { let token = self.token(Some(&token)).await?; v = self.try_once(method, &url, &token, body).await?; }
        match v["code"].as_i64() {
            Some(0) => Ok(v["data"].take()),
            // Of several files each has a problem of its own, and we ask about one.
            Some(SEVERAL) => { let first = v["aggregated_error"].as_object().and_then(|a| a.values().next()).cloned().unwrap_or(v); Err(Refused { code: first["code"].as_i64().unwrap_or(SEVERAL), why: Problem("Cloudreve rejected the request.", words(&first)) }) }
            Some(401) => Err(no(ENDED).into()),
            Some(code) => Err(Refused { code, why: Problem("Cloudreve rejected the request.", words(&v)) }),
            None => Err(no(STRANGE).into()),
        }
    }
    async fn tell(&self, method: Method, path: &str, body: Value) -> Result<Value, Refused> { self.ask(method, path, &[], Some(("application/json", body.to_string().as_bytes()))).await }

    pub async fn list(&self, folder: &str) -> Result<Option<Vec<Listed>>, Problem> {
        let (uri, mut out, mut next) = (at(folder), vec![], String::new());
        loop {
            let mut words = vec![("uri", uri.as_str()), ("page_size", "1000")];
            if !next.is_empty() { words.push(("next_page_token", &next)) }
            let v = match self.ask(Method::GET, "file", &words, None).await { Ok(v) => v, Err(r) if r.code == NO_PATH || r.code == NOT_THERE => return Ok(None), Err(r) => return Err(r.into()) };
            for f in v["files"].as_array().ok_or(no(STRANGE))?.iter().filter(|f| f["type"] == 0) { if let Some(n) = f["name"].as_str() { out.push(Listed { name: n.into(), tag: f["primary_entity"].as_str().map(Into::into), size: f["size"].as_u64() }) } }
            match v["pagination"]["next_token"].as_str().filter(|t| !t.is_empty() && *t != next) { Some(t) => next = t.into(), None => return Ok(Some(out)) }
        }
    }
    pub async fn read(&self, path: &str) -> Result<Option<Vec<u8>>, Problem> {
        let v = match self.tell(Method::POST, "file/url", json!({ "uris": [at(path)] })).await { Ok(v) => v, Err(r) if r.code == NO_PATH || r.code == NOT_THERE => return Ok(None), Err(r) => return Err(r.into()) };
        let mut url: Url = v["urls"][0]["url"].as_str().and_then(|u| u.parse().ok()).ok_or(no(STRANGE))?;
        // Cloudreve gives the address it believes to have. What it serves itself, we fetch where we reached it.
        if let Some(i) = url.path().find("/api/v4/file/content/") { let mut own = self.base.join(&url.path()[i + 1..]).map_err(|_| no(STRANGE))?; own.set_query(url.query()); url = own }
        // A signed address of its own: it gets no key, for the file may lie elsewhere.
        let answer = if url.origin() == self.base.origin() { self.client.get(url.clone()).send().await } else { client(&url, Duration::from_secs(60), false)?.get(url.clone()).send().await };
        let answer = match answer { Ok(a) => a, Err(e) => return Err(unreached(&url, e).await) };
        match answer.status() {
            // What is wrong is said in JSON, with a status that says all is well. It must never be taken for the file.
            s if s.is_success() => { let b = answer.bytes().await.map_err(lost)?.to_vec(); match refusal(&b) { Some(v) if v["code"] == 404 => Ok(None), Some(v) => Err(Problem("Could not reach the server.", words(&v))), None => Ok(Some(b)) } }
            s if s.as_u16() == 404 => Ok(None),
            s => Err(Problem("Could not reach the server.", s.to_string())),
        }
    }
    async fn put(&self, path: &str, bytes: &[u8], from: Option<&str>) -> Result<Option<String>, Refused> {
        let uri = at(path); let mut words = vec![("uri", uri.as_str())];
        if let Some(f) = from { words.push(("previous", f)) }
        Ok(self.ask(Method::PUT, "file/content", &words, Some(("application/octet-stream", bytes))).await?["primary_entity"].as_str().map(Into::into))
    }
    pub async fn write(&self, path: &str, bytes: Vec<u8>) -> Result<Option<String>, Problem> { Ok(self.put(path, &bytes, None).await?) }
    /// An empty file. None: there is one already.
    async fn make(&self, path: &str) -> Result<Option<String>, Problem> {
        match self.tell(Method::POST, "file/create", json!({ "uri": at(path), "type": "file", "err_on_conflict": true })).await { Ok(v) => Ok(Some(v["primary_entity"].as_str().ok_or(no(STRANGE))?.into())), Err(r) if r.code == EXISTS || r.code == LOCKED => Ok(None), Err(r) => Err(r.into()) }
    }
    /// See `Server::write_over`. The same for every Cloudreve (tried with 4.20.0 of cloudreve/cloudreve, 4.23.30 and 4.23.32 of Dvorinka's):
    /// a file with something in it is replaced only in the version we know. A new one is made first, empty, which only one device can do, and that one fills it without naming a version: from 4.23.32 on, an empty file has none to name.
    pub async fn write_over(&self, path: &str, bytes: Vec<u8>, from: Option<&str>) -> Result<Option<Option<String>>, Problem> {
        if from.is_none() && self.make(path).await?.is_none() && !(self.take_away_empty(path).await? && self.make(path).await?.is_some()) { return Ok(None) }
        match self.put(path, &bytes, from).await { Ok(t) => Ok(Some(t)), Err(r) if r.code == STALE || r.code == LOCKED => Ok(None), Err(r) => Err(r.into()) }
    }
    /// A file is empty between being made and being filled, which takes an instant. One that stays so was left by a device that stopped in between.
    async fn take_away_empty(&self, path: &str) -> Result<bool, Problem> {
        let (folder, name) = path.rsplit_once('/').unwrap_or((".", path)); let mut first = None;
        for n in 0..=ABANDONED {
            if n > 0 { tokio::time::sleep(Duration::from_secs(1)).await }
            let Some(f) = self.list(folder).await?.unwrap_or_default().into_iter().find(|f| f.name == name && f.size == Some(0)) else { return Ok(false) };
            if first.get_or_insert_with(|| f.tag.clone()) != &f.tag { return Ok(false) }
        }
        self.remove(path).await?; Ok(true)
    }
    pub async fn claim(&self, path: &str, bytes: Vec<u8>) -> Result<bool, Problem> { Ok(self.write_over(path, bytes, None).await?.is_some()) }
    pub async fn make_folder(&self, folder: &str) -> Result<(), Problem> { self.tell(Method::POST, "file/create", json!({ "uri": if folder.is_empty() { FOLDER.into() } else { at(folder) }, "type": "folder", "err_on_conflict": false })).await?; Ok(()) }
    /// For good: the trash is for what the user threw away.
    pub async fn remove(&self, path: &str) -> Result<(), Problem> {
        match self.tell(Method::DELETE, "file", json!({ "uris": [at(path)], "skip_soft_delete": true })).await { Ok(_) => Ok(()), Err(r) if r.code == NO_PATH || r.code == NOT_THERE => Ok(()), Err(r) => Err(r.into()) }
    }

    /// A link that opens each of these files to whoever has it, for good. The same file gets the same link again.
    pub async fn link(&self, paths: &[String]) -> Result<Vec<String>, Problem> {
        let v = self.tell(Method::PUT, "file/source", json!({ "uris": paths.iter().map(|p| at(p)).collect::<Vec<_>>() })).await?;
        paths.iter().map(|p| v.as_array().into_iter().flatten().find(|l| l["file_url"] == at(p)).and_then(|l| l["link"].as_str()).map(Into::into).ok_or(no("Could not create the link. A server admin must enable direct links for your group."))).collect()
    }
    #[cfg(test)]
    pub async fn unlink(&self, link: &str) -> Result<(), Problem> {
        let Some(id) = link.split("/f/").nth(1).and_then(|r| r.split('/').next()).filter(|i| !i.is_empty() && i.bytes().all(|b| b.is_ascii_alphanumeric())) else { return Ok(()) };
        match self.ask(Method::DELETE, &format!("file/source/{id}"), &[], None).await { Ok(_) => Ok(()), Err(r) if r.code == 404 || r.code == NOT_THERE || r.code == NO_PATH => Ok(()), Err(r) => Err(r.into()) }
    }
    /// The keys that let an assistant read the trips. Only the Cloudreve of github.com/Dvorinka/cloudreve has them.
    pub async fn tokens(&self) -> Result<Vec<Token>, Problem> {
        let none = || no(NO_ASSISTANTS);
        let v = match self.ask(Method::GET, "user/mcp/token", &[], None).await { Ok(v) => v, Err(r) if r.code == 404 || r.why.0 == STRANGE => return Err(none()), Err(r) => return Err(r.into()) };
        let ours = |t: &&Value| t["roots"].as_array().is_some_and(|r| !r.is_empty() && r.iter().all(|r| r.as_str().is_some_and(|r| r.starts_with(FOLDER))));
        Ok(v.as_array().ok_or_else(none)?.iter().filter(ours).filter_map(|t| Some(Token { write: t["scopes"].as_array().is_none_or(|s| s.is_empty() || s.iter().any(|s| s == "Files.Write")), id: t["id"].as_str()?.into(), made: t["created_at"].as_str()?.parse().ok()? })).collect())
    }
    /// It reads the trips and what belongs to them, and nothing else: the settings hold the keys of the services. It is good until it is taken back.
    /// `write`: it can also leave changes in `changes/`, which the app then does (`changes.rs`). Cloudreve has one right for all folders of a key, so it could write over the other files as well: the app puts back what it holds.
    pub async fn make_token(&self, write: bool) -> Result<String, Problem> {
        let mut roots = vec![at("trips"), at("common"), at("files")];
        if write { self.make_folder(FOLDER_OF_CHANGES).await?; roots.push(at(FOLDER_OF_CHANGES)) }
        let v = self.tell(Method::POST, "user/mcp/token", json!({ "ttl_seconds": 0, "scopes": [if write { "Files.Write" } else { "Files.Read" }], "roots": roots })).await?;
        v["access_token"].as_str().map(Into::into).ok_or(no(STRANGE))
    }
    pub async fn drop_token(&self, id: &str) -> Result<(), Problem> { self.ask(Method::DELETE, &format!("user/mcp/token/{id}"), &[], None).await?; Ok(()) }

    /// The half of the private link that writes, for programs that cannot sign in: whoever has the address can leave a file in `changes/`, and can see and change nothing. The id of the share, to end it with, and the address, to which the name of the file is added.
    /// The short id in it can be guessed, the password cannot.
    pub async fn open_changes(&self) -> Result<(String, String), Problem> {
        let none = || no(NO_CHANGES);
        self.make_folder(FOLDER_OF_CHANGES).await?;
        let password = hex(&random::<16>()?);
        let v = self.tell(Method::PUT, "share", json!({ "uri": at(FOLDER_OF_CHANGES), "is_private": true, "password": password, "upload_only": true, "hide_readme": true })).await?;
        let id = v.as_str().and_then(|l| l.split("/s/").nth(1)?.split('/').next()).filter(|i| !i.is_empty()).ok_or(no(STRANGE))?.to_string();
        let into = |name: &str| Ok::<_, Problem>(with(self.api("file/content")?, &[("uri", &format!("cloudreve://{id}:{password}@share/{name}"))]));
        // Another edition of Cloudreve makes a share that only reads: better to know now.
        let name = format!("tripview-test-{}", hex(&random::<8>()?));
        let tried = async {
            let put = said(self.send(self.client.put(into(&name)?).header("Content-Type", "application/octet-stream").body("{}")).await?).await?;
            let list = self.client.get(with(self.api("file")?, &[("uri", &format!("cloudreve://{id}:{password}@share")), ("page_size", "50")]));
            let seen = said(self.send(list).await?).await?;
            if put["code"] == 0 && !seen["data"]["files"].as_array().is_some_and(|f| !f.is_empty()) { Ok(()) } else { Err(none()) }
        }.await;
        self.remove(&format!("{FOLDER_OF_CHANGES}/{name}")).await?;
        if let Err(e) = tried { self.close_changes(&id).await?; return Err(e) }
        Ok((id.clone(), into("")?.into()))
    }
    pub async fn close_changes(&self, id: &str) -> Result<(), Problem> { match self.ask(Method::DELETE, &format!("share/{id}"), &[], None).await { Ok(_) => Ok(()), Err(r) if r.code == 404 || r.code == NOT_THERE => Ok(()), Err(r) => Err(r.into()) } }

    /// Listens for what other devices change, and says each time that there is something. `heard(true)`: it listens now, for the first time. Ends when the connection does.
    #[cfg(target_family = "wasm")]
    pub async fn listen(&self, _: impl Fn(bool)) -> Result<(), Problem> { Err(no(STRANGE)) }
    #[cfg(not(target_family = "wasm"))]
    pub async fn listen(&self, heard: impl Fn(bool)) -> Result<(), Problem> {
        let url = with(self.api("file/events")?, &[("uri", FOLDER)]);
        let mut answer = self.send(self.client.get(url).bearer_auth(self.token(None).await?)).await?;
        if !answer.headers().get("Content-Type").and_then(|c| c.to_str().ok()).is_some_and(|c| c.starts_with("text/event-stream")) { return Err(Problem("Cloudreve rejected the request.", words(&said(answer).await?))) }
        let mut line = vec![];
        while let Some(part) = answer.chunk().await.map_err(lost)? { for b in part {
            if b != b'\n' { line.push(b); continue }
            match String::from_utf8_lossy(&line).trim().replace(' ', "").as_str() { "event:subscribed" | "event:resumed" => heard(true), "event:event" => heard(false), _ => {} }
            line.clear();
        } }
        Ok(())
    }

    /// The same as the check of a WebDAV folder: writes, is refused a second time, reads and removes.
    #[cfg(not(target_family = "wasm"))]
    async fn check(&self) -> Result<(), Problem> {
        self.make_folder("").await?;
        let name = format!("tripview-test-{}", hex(&random::<8>()?));
        let first = self.write_over(&name, b"one".to_vec(), None).await?.flatten().ok_or(no(STRANGE))?;
        let rest = async {
            if self.write_over(&name, b"two".to_vec(), Some(&first)).await?.is_none() || self.write_over(&name, b"three".to_vec(), Some(&first)).await?.is_some() || self.claim(&name, b"four".to_vec()).await? { return Err(no("The server returned different data than what was saved.")) }
            if self.read(&name).await?.as_deref() != Some(b"two") { return Err(no("The server returned different data than what was saved.")) }
            Ok(())
        }.await;
        self.remove(&name).await?;
        rest
    }
}

/// Whether this is not a file, but the server saying what is wrong.
fn refusal(b: &[u8]) -> Option<Value> { if b.len() > 4096 { return None } serde_json::from_slice::<Value>(b).ok().filter(|v| v["code"].as_i64().is_some_and(|c| c != 0) && v["msg"].is_string() && v["tripview"].is_null()) }
/// What the server answers, always in JSON.
async fn said(answer: reqwest::Response) -> Result<Value, Problem> {
    let status = answer.status();
    let bytes = answer.bytes().await.map_err(lost)?;
    let v: Result<Value, _> = serde_json::from_slice(&bytes);
    // It writes this one answer differently from all others.
    if v.as_ref().is_ok_and(|v| v["Code"] == BUSY || v["code"] == BUSY) { return Err(no("Too many requests to the server. Try again later.")) }
    v.map_err(|_| if status.is_server_error() { Problem("Could not reach the server.", status.to_string()) } else { no(STRANGE) })
}
fn words(v: &Value) -> String { ["msg", "error"].iter().find_map(|k| v[k].as_str().filter(|t| !t.is_empty())).unwrap_or_default().into() }
/// How long a key is good, less a minute for the way.
fn life(until: Option<&str>) -> Duration { Duration::from_secs(until.and_then(|u| u.parse::<jiff::Timestamp>().ok()).map_or(300, |u| (u.as_second() - jiff::Timestamp::now().as_second() - 60).clamp(30, 3600)) as u64) }

/// Lets the user sign in in their browser (`open` opens it), and tries what sync needs. `done` is what the browser shows afterwards.
#[cfg(not(target_family = "wasm"))]
pub async fn sign_in(base: Url, app: App, done: String, open: impl FnOnce(String)) -> Result<Arc<Cloud>, Problem> {
    let mut cloud = Cloud::new(base, app, "")?;
    let ping = said(cloud.send(cloud.client.get(cloud.api("site/ping")?)).await?).await?;
    if ping["code"] != 0 || !ping["data"].is_string() { return Err(no(STRANGE)) }
    let here = |e: std::io::Error| Problem("The browser could not return to TripView.", e.to_string());
    // Only this device can reach it, and only as long as this takes.
    let ear = TcpListener::bind("127.0.0.1:0").await.map_err(here)?;
    let back = BACK.replace("127.0.0.1", &ear.local_addr().map_err(here)?.to_string());
    let (state, verifier) = (base64(&random::<24>()?), base64(&random::<48>()?));
    let scopes = SCOPES.join(" ");
    open(with(cloud.base.join("session/authorize").map_err(|_| no("Invalid web address."))?, &[("client_id", &cloud.app.id), ("response_type", "code"), ("redirect_uri", &back), ("scope", &scopes), ("state", &state), ("code_challenge", &base64(&Sha256::digest(verifier.as_bytes()))), ("code_challenge_method", "S256")]).to_string());
    let code = tokio::time::timeout(PATIENCE, wait_for(&ear, &state, &done)).await.map_err(|_| no("Sign-in timed out. Try again."))??;
    drop(ear);
    let answer = cloud.send(cloud.client.post(cloud.api("session/oauth/token")?).header("Content-Type", "application/x-www-form-urlencoded")
        .body(form(&[("client_id", &cloud.app.id), ("client_secret", &cloud.app.secret), ("grant_type", "authorization_code"), ("code", &code), ("code_verifier", &verifier), ("redirect_uri", &back)]))).await?;
    let v = said(answer).await?;
    let (Some(access), Some(refresh)) = (v["access_token"].as_str(), v["refresh_token"].as_str()) else { return Err(Problem("Sign-in failed. Check the client ID and client secret.", words(&v))) };
    cloud.tokens = Mutex::new(Tokens { access: access.into(), until: Instant::now() + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(300).saturating_sub(60)), refresh: refresh.into(), fresh: true });
    cloud.check().await?;
    Ok(Arc::new(cloud))
}
/// What the browser shows at the end, looking like the app. All of it is in the page: whoever answers here is gone a moment later.
#[cfg(not(target_family = "wasm"))]
fn shown(done: &str, good: bool) -> String {
    let logo = include_str!("../linux/tripview.svg");
    let (sign, colour, text) = if good { ("M5 13l5 5L20 7", "#16a34a", done) } else { ("M6 6l12 12M18 6L6 18", "#e11d48", t("Access was denied.")) };
    format!(r#"<!doctype html><html lang="{}"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light dark"><title>TripView</title><style>
:root{{--back:#f3f5f8;--card:#fff;--line:#00000014;--text:#18202b;--soft:#5b6a7e}}@media(prefers-color-scheme:dark){{:root{{--back:#12161d;--card:#1d2430;--line:#ffffff1c;--text:#f2f6ff;--soft:#a3b1c6}}}}
body{{margin:0;min-height:100vh;display:grid;place-items:center;background:var(--back);color:var(--text);font:16px/1.5 Inter,system-ui,sans-serif}}
main{{width:min(360px,calc(100vw - 32px));box-sizing:border-box;padding:32px 28px;border:1px solid var(--line);border-radius:22px;background:var(--card);box-shadow:0 12px 32px #0000001f;text-align:center}}
header{{display:flex;align-items:center;justify-content:center;gap:10px;font-weight:700;font-size:18px}}header svg{{width:40px;height:40px}}
.sign{{width:64px;height:64px;margin:28px auto 18px;border-radius:50%;display:grid;place-items:center;background:{colour}}}.sign svg{{width:34px;height:34px;fill:none;stroke:#fff;stroke-width:3;stroke-linecap:round;stroke-linejoin:round}}
p{{margin:0;font-weight:700}}
</style><main><header>{logo}TripView</header><div class="sign"><svg viewBox="0 0 24 24"><path d="{sign}"/></svg></div><p>{text}</p></main></html>"#, if language() == Language::Italian { "it" } else { "en" })
}
/// Waits for the browser to come back with the code. Whoever does not know the `state` is not it.
#[cfg(target_family = "wasm")]
pub async fn sign_in(_: Url, _: App, _: String, _: impl FnOnce(String)) -> Result<Arc<Cloud>, Problem> { Err(no("Something went wrong: {}")) }
#[cfg(not(target_family = "wasm"))]
async fn wait_for(ear: &TcpListener, state: &str, done: &str) -> Result<String, Problem> {
    loop {
        let Ok((mut s, _)) = ear.accept().await else { continue };
        let mut asked = vec![];
        // A browser may open a connection and say nothing on it.
        let _ = tokio::time::timeout(Duration::from_secs(5), async { let mut b = [0; 2048]; while !asked.windows(4).any(|w| w == b"\r\n\r\n") && asked.len() < 32768 { match s.read(&mut b).await { Ok(n) if n > 0 => asked.extend(&b[..n]), _ => break } } }).await;
        let head = String::from_utf8_lossy(&asked);
        let url: Option<Url> = head.strip_prefix("GET ").and_then(|h| h.split(' ').next()).and_then(|p| format!("http://127.0.0.1{p}").parse().ok());
        let word = |k: &str| url.as_ref().filter(|u| u.path() == "/callback").and_then(|u| u.query_pairs().find(|q| q.0 == k).map(|q| q.1.into_owned()));
        let ours = word("state").as_deref() == Some(state);
        let status = if ours { "200 OK" } else { "404 Not Found" };
        let page = if ours { shown(done, word("code").is_some_and(|c| !c.is_empty())) } else { String::new() };
        let _ = s.write_all(format!("HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{page}", page.len()).as_bytes()).await;
        let _ = s.shutdown().await;
        if !ours { continue }
        return word("code").filter(|c| !c.is_empty()).ok_or(no("Access was denied."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dav::{Server, address};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    #[test]
    fn small_things() {
        assert_eq!((base64(b"a").as_str(), base64(b"ab").as_str(), base64(b"abc").as_str(), base64(&[251, 255, 190]).as_str()), ("YQ", "YWI", "YWJj", "-_--"));
        assert_eq!(form(&[("a", "x y&z"), ("b", "è")]), "a=x+y%26z&b=%C3%A8");
        assert!(refusal(br#"{"code":40005,"msg":"signature expired"}"#).is_some() && refusal(br#"{"tripview":2,"code":1,"msg":"x"}"#).is_none() && refusal(b"PDF").is_none() && refusal(br#"{"code":0,"msg":""}"#).is_none());
        assert_eq!((life(None), life(Some("2020-01-01T00:00:00Z")), life(Some("2090-01-01T00:00:00Z"))), (Duration::from_secs(300), Duration::from_secs(30), Duration::from_secs(3600)));
    }
    /// The browser comes back once with the right word, whatever else knocks before.
    #[test]
    fn only_the_right_browser_is_heard() {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        rt.block_on(async {
            let ear = TcpListener::bind("127.0.0.1:0").await.unwrap(); let at = ear.local_addr().unwrap();
            let knock = crate::system::spawn(async move { let mut said = vec![]; for p in ["/favicon.ico", "/callback?code=bad&state=wrong", "/callback?code=bad", "/callback?code=a%2Bb&state=right"] { said.push(client(&"http://127.0.0.1/".parse().unwrap(), Duration::from_secs(60), false).unwrap().get(format!("http://{at}{p}")).send().await.unwrap().status().as_u16()) } said });
            assert_eq!(wait_for(&ear, "right", "Done").await.unwrap(), "a+b"); assert_eq!(knock.await.unwrap(), [404, 404, 404, 200]);
            if let Some(f) = std::env::var_os("TRIP_OUT") { std::fs::write(f, shown("You are signed in. You can close this page and return to TripView.", true)).unwrap() }
        });
    }
    /// A real Cloudreve on this computer. `TRIP_CLOUD=file`: `{"address", "admin": a key of the user's own session, "id", "secret"}`.
    #[test]
    #[ignore = "needs a Cloudreve of one's own to try things on"]
    fn a_real_cloudreve_does_all_that_sync_needs() {
        let v: Value = serde_json::from_slice(&std::fs::read(std::env::var("TRIP_CLOUD").unwrap()).unwrap()).unwrap(); let s = |k: &str| v[k].as_str().unwrap().to_string();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap(); let h = rt.handle().clone();
        rt.block_on(async {
            let base = address(&s("address")).unwrap(); let app = App { id: s("id"), secret: s("secret") };
            // In place of the user in the browser: what its page does once they agree.
            let agree = |admin: String, base: Url| { let h = h.clone(); move |url: String| { h.spawn(async move {
                let u: Url = url.parse().unwrap(); assert_eq!(u.path(), "/session/authorize"); let mut q: serde_json::Map<String, Value> = u.query_pairs().map(|p| (p.0.into_owned(), json!(p.1))).collect(); q.remove("x");
                let c = client(&base, Duration::from_secs(60), false).unwrap(); let r = said(c.post(base.join("api/v4/session/oauth/consent").unwrap()).bearer_auth(admin).header("Content-Type", "application/json").body(Value::Object(q.clone()).to_string()).send().await.unwrap()).await.unwrap();
                let back = with(q["redirect_uri"].as_str().unwrap().parse().unwrap(), &[("code", r["data"]["code"].as_str().unwrap()), ("state", q["state"].as_str().unwrap())]); assert_eq!(c.get(back).send().await.unwrap().text().await.unwrap().contains("Done"), true);
            }); } };
            let a = sign_in(base.clone(), app.clone(), "Done".into(), agree(s("admin"), base.clone())).await.unwrap();
            let wrong = sign_in(base.clone(), App { secret: "no".into(), ..app.clone() }, "Done".into(), agree(s("admin"), base.clone())).await.err().unwrap(); assert!(wrong.0.starts_with("Sign-in failed"), "{wrong:?}");
            let refresh = a.fresh().await.unwrap(); assert!(a.fresh().await.is_none());
            // The next start: only what was in the keyring.
            let b = Arc::new(Cloud::new(base.clone(), app.clone(), &refresh).unwrap());
            for f in a.list("trips").await.unwrap().unwrap_or_default() { a.remove(&format!("trips/{}", f.name)).await.unwrap() }
            assert_eq!((b.list("nowhere").await.unwrap(), b.read("trips/none.json").await.unwrap()), (None, None)); b.remove("trips/none.json").await.unwrap();
            // One listens while the other writes.
            let heard = Arc::new((AtomicUsize::new(0), AtomicUsize::new(0))); let ear = { let (b, h) = (b.clone(), heard.clone()); crate::system::spawn(async move { b.listen(|first| { if first { &h.0 } else { &h.1 }.fetch_add(1, Relaxed); }).await }) };
            for _ in 0..50 { if heard.0.load(Relaxed) == 1 { break } tokio::time::sleep(Duration::from_millis(100)).await }
            b.write("trips/own.json", b"x".to_vec()).await.unwrap(); tokio::time::sleep(Duration::from_millis(300)).await; assert_eq!((heard.0.load(Relaxed), heard.1.load(Relaxed)), (1, 0), "nobody is told of their own changes");
            let t1 = a.write_over("trips/now-1.json", b"one".to_vec(), None).await.unwrap().unwrap().unwrap();
            for _ in 0..200 { if heard.1.load(Relaxed) > 0 { break } tokio::time::sleep(Duration::from_millis(100)).await } assert!(heard.1.load(Relaxed) > 0, "it is told"); ear.abort();
            assert!(b.write_over("trips/now-1.json", b"two".to_vec(), None).await.unwrap().is_none()); assert!(!b.claim("trips/now-1.json", vec![]).await.unwrap());
            let l = b.list("trips").await.unwrap().unwrap(); let f = l.iter().find(|f| f.name == "now-1.json").unwrap(); assert_eq!((f.tag.as_ref(), f.size), (Some(&t1), Some(3)));
            let t2 = b.write_over("trips/now-1.json", b"two!".to_vec(), Some(&t1)).await.unwrap().unwrap().unwrap(); assert!(t1 != t2 && a.write_over("trips/now-1.json", b"late".to_vec(), Some(&t1)).await.unwrap().is_none());
            assert_eq!(a.read("trips/now-1.json").await.unwrap().unwrap(), b"two!");
            // One that a device left empty is taken over, one that is being filled is not, and of several at once one is first.
            a.make("trips/left.json").await.unwrap().unwrap(); assert!(b.write_over("trips/left.json", b"x".to_vec(), None).await.unwrap().is_some()); assert_eq!(a.read("trips/left.json").await.unwrap().unwrap(), b"x");
            a.make("trips/soon.json").await.unwrap().unwrap(); let (r, _) = tokio::join!(b.write_over("trips/soon.json", b"b".to_vec(), None), async { tokio::time::sleep(Duration::from_secs(1)).await; a.put("trips/soon.json", b"a", None).await.ok() }); assert!(r.unwrap().is_none()); assert_eq!(a.read("trips/soon.json").await.unwrap().unwrap(), b"a");
            for n in 0..5 { let p = format!("trips/race{n}.json"); let (x, y) = tokio::join!(a.write_over(&p, b"a".to_vec(), None), b.write_over(&p, b"b".to_vec(), None)); let (x, y) = (x.unwrap().is_some(), y.unwrap().is_some()); assert!(x != y); assert_eq!(a.read(&p).await.unwrap().unwrap(), if x { b"a" } else { b"b" }); }
            // More than one page, and a paper of some size.
            let big = vec![7u8; 6_000_000]; a.write("files/big", big.clone()).await.unwrap(); assert!(b.read("files/big").await.unwrap().unwrap() == big); a.remove("files/big").await.unwrap(); assert_eq!(a.read("files/big").await.unwrap(), None);
            // Links and assistants.
            let l = a.link(&["trips/now-1.json".into(), "trips/own.json".into()]).await.unwrap(); assert!(l[0].ends_with("/now-1.json") && l[1].ends_with("/own.json")); assert_eq!(a.link(&["trips/now-1.json".into()]).await.unwrap()[0], l[0]);
            let open = |l: String| { let base = base.clone(); async move { let u: Url = l.parse().unwrap(); client(&base, Duration::from_secs(60), false).unwrap().get(base.join(u.path().trim_start_matches('/')).unwrap()).send().await.unwrap().status().as_u16() } };
            assert_eq!(open(l[0].clone()).await, 302); a.unlink(&l[0]).await.unwrap(); a.unlink(&l[0]).await.unwrap(); assert_eq!((open(l[0].clone()).await, open(l[1].clone()).await), (404, 302));
            let before = a.tokens().await.unwrap(); let writing = |t: &[Token]| t.iter().filter(|t| t.write).count(); for write in [false, true] { assert!(a.make_token(write).await.unwrap().len() > 100) } let all = a.tokens().await.unwrap(); assert_eq!((all.len(), writing(&all)), (before.len() + 2, writing(&before) + 1));
            // The link that writes: in goes a file, and nothing comes out.
            let (id, link) = a.open_changes().await.unwrap(); assert_eq!(a.list("changes").await.unwrap().unwrap().iter().filter(|f| f.name.starts_with("tripview-test")).count(), 0);
            let c = client(&base, Duration::from_secs(60), false).unwrap(); let put = |l: String| { let c = c.clone(); async move { said(c.put(l).header("Content-Type", "application/octet-stream").body("{\"changes\":[]}").send().await.unwrap()).await.ok().and_then(|v| v["code"].as_i64()) } };
            assert_eq!(put(format!("{link}one.json")).await, Some(0)); assert_eq!(a.read("changes/one.json").await.unwrap().unwrap(), b"{\"changes\":[]}"); assert_ne!(put(link.replace("%40share", "x%40share") + "two.json").await, Some(0));
            a.close_changes(&id).await.unwrap(); a.close_changes(&id).await.unwrap(); /* To one that is gone it says 500, with nothing in it. */ assert_ne!(put(format!("{link}three.json")).await, Some(0)); a.remove("changes/one.json").await.unwrap(); assert!(a.list("changes").await.unwrap().unwrap().is_empty());
            let all = a.tokens().await.unwrap(); for t in all { a.drop_token(&t.id).await.unwrap() } assert!(a.tokens().await.unwrap().is_empty());
            // A key that is refused is renewed once, and who was thrown out hears it in clear words.
            b.tokens.lock().await.access = "eyJhbGciOiJIUzI1NiJ9.e30.x".into(); assert!(b.list("trips").await.unwrap().is_some());
            let out = Cloud::new(base.clone(), app, "nonsense").unwrap(); assert_eq!(out.list("trips").await.unwrap_err().0, ENDED);
            assert!(Server::of_cloud(b.clone()).unwrap().is_shared());
            b.sign_out().await.unwrap(); b.tokens.lock().await.access.clear(); assert_eq!(b.list("trips").await.unwrap_err().0, ENDED);
        });
    }
}
