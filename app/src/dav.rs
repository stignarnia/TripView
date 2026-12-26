//! The user's WebDAV server: is it there, does it let us in, can it do what sync needs, and the few things sync asks of it.
use reqwest::{Client, Method, StatusCode, redirect::Policy};
use std::time::Duration;

/// What is wrong, in words for the user, with what the server said if that helps.
#[derive(Debug, PartialEq)]
pub struct Problem(pub &'static str, pub String);
fn no(what: &'static str) -> Problem { Problem(what, String::new()) }

#[derive(Debug, PartialEq)]
pub struct Works {
    /// It refuses to overwrite a file when asked to: two devices then cannot both take the same task.
    pub careful: bool,
}

/// The address as a folder, or what is wrong with it.
pub fn address(text: &str) -> Result<reqwest::Url, Problem> {
    let text = text.trim();
    let whole = if text.contains("://") { text.to_string() } else { format!("https://{text}") };
    let mut url: reqwest::Url = whole.parse().map_err(|_| no("This is not a web address."))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none_or(str::is_empty) { return Err(no("This is not a web address.")) }
    if !url.path().ends_with('/') { let p = format!("{}/", url.path()); url.set_path(&p) }
    Ok(url)
}

/// A file in a folder there. `tag` changes whenever its contents do; not every server gives one.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed { pub name: String, pub tag: Option<String>, pub size: Option<u64> }

/// The server, once it is known to work. "It is not there" is an answer (None); that the server cannot be asked is a problem.
#[derive(Clone)]
pub struct Server { client: Client, url: reqwest::Url, user: String, password: String }

impl Server {
    pub fn new(url: reqwest::Url, user: &str, password: &str) -> Result<Self, Problem> {
        // No limit on the whole: a large document may take its time, as long as something moves.
        let client = Client::builder().connect_timeout(Duration::from_secs(20)).read_timeout(Duration::from_secs(60)).redirect(Policy::none()).user_agent("TripView").build().map_err(|e| Problem("The server cannot be reached.", e.to_string()))?;
        Ok(Self { client, url, user: user.into(), password: password.into() })
    }
    pub fn url(&self) -> &str { self.url.as_str() }

    async fn ask(&self, method: &str, path: &str, more: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder) -> Result<reqwest::Response, Problem> {
        let url = self.url.join(path).map_err(|_| no("This is not a web address."))?;
        let answer = more(self.client.request(Method::from_bytes(method.as_bytes()).unwrap(), url).basic_auth(&self.user, Some(&self.password))).send().await.map_err(lost)?;
        match answer.status() {
            StatusCode::UNAUTHORIZED => Err(no("The name or the password is wrong.")),
            s if s.is_redirection() => Err(no("The server sends us to another address: use that one.")),
            _ => Ok(answer),
        }
    }

    /// The files in a folder, without the folders in it. None if there is no such folder.
    pub async fn list(&self, folder: &str) -> Result<Option<Vec<Listed>>, Problem> {
        const WANTED: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/><d:getcontentlength/></d:prop></d:propfind>"#;
        let answer = self.ask("PROPFIND", &format!("{folder}/"), |r| r.header("Depth", "1").header("Content-Type", "application/xml; charset=utf-8").body(WANTED)).await?;
        match answer.status() {
            StatusCode::MULTI_STATUS => listed(&answer.text().await.map_err(lost)?).map(Some),
            StatusCode::NOT_FOUND => Ok(None),
            s => Err(Problem("This does not look like a WebDAV folder.", s.to_string())),
        }
    }

    pub async fn make_folder(&self, folder: &str) -> Result<(), Problem> {
        match self.ask("MKCOL", &format!("{folder}/"), |r| r).await?.status() {
            s if s.is_success() || s == StatusCode::METHOD_NOT_ALLOWED => Ok(()), // the latter: another device was faster
            StatusCode::NOT_FOUND | StatusCode::CONFLICT => Err(no("There is no such folder on the server.")),
            s => Err(Problem("The folder can be read but not written.", s.to_string())),
        }
    }

    pub async fn read(&self, path: &str) -> Result<Option<Vec<u8>>, Problem> {
        let answer = self.ask("GET", path, |r| r).await?;
        match answer.status() {
            StatusCode::OK => Ok(Some(answer.bytes().await.map_err(lost)?.to_vec())),
            StatusCode::NOT_FOUND => Ok(None),
            s => Err(Problem("The server cannot be reached.", s.to_string())),
        }
    }

    /// Returns the tag of what was written, if the server says it.
    pub async fn write(&self, path: &str, bytes: Vec<u8>) -> Result<Option<String>, Problem> {
        let answer = self.ask("PUT", path, |r| r.body(bytes)).await?;
        if !answer.status().is_success() { return Err(Problem("The folder can be read but not written.", answer.status().to_string())) }
        Ok(answer.headers().get("ETag").and_then(|t| t.to_str().ok()).map(Into::into))
    }

    /// Writes a file only if there is none. False: another device was faster.
    pub async fn claim(&self, path: &str, bytes: Vec<u8>) -> Result<bool, Problem> {
        match self.ask("PUT", path, |r| r.header("If-None-Match", "*").body(bytes)).await?.status() {
            s if s.is_success() => Ok(true),
            StatusCode::PRECONDITION_FAILED => Ok(false),
            s => Err(Problem("The folder can be read but not written.", s.to_string())),
        }
    }
    /// It does not matter if it is gone already.
    pub async fn remove(&self, path: &str) -> Result<(), Problem> {
        match self.ask("DELETE", path, |r| r).await?.status() {
            s if s.is_success() || s == StatusCode::NOT_FOUND => Ok(()),
            s => Err(Problem("Files cannot be removed from the folder.", s.to_string())),
        }
    }
}

/// Each server has its own prefix for the names, so only what follows it counts.
fn listed(xml: &str) -> Result<Vec<Listed>, Problem> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| Problem("This does not look like a WebDAV folder.", e.to_string()))?;
    let one = |r: roxmltree::Node| {
        let text = |name: &str| r.descendants().find(|n| n.tag_name().name() == name).and_then(|n| n.text()).map(str::trim).filter(|t| !t.is_empty());
        if r.descendants().any(|n| n.tag_name().name() == "collection") { return None }
        let href = text("href")?;
        Some(Listed { name: href.rsplit('/').next().filter(|n| !n.is_empty())?.into(), tag: text("getetag").map(Into::into), size: text("getcontentlength").and_then(|s| s.parse().ok()) })
    };
    Ok(doc.descendants().filter(|n| n.tag_name().name() == "response").filter_map(one).collect())
}

fn lost(e: reqwest::Error) -> Problem { Problem("The server cannot be reached.", if e.is_timeout() { "timeout".into() } else { std::error::Error::source(&e).map_or(e.to_string(), |s| s.to_string()) }) }

/// Writes a small file there, tries to write it again, reads it and removes it.
pub async fn check(url: reqwest::Url, user: &str, password: &str) -> Result<Works, Problem> {
    // A redirect could send the password somewhere else.
    let client = Client::builder().timeout(Duration::from_secs(20)).redirect(Policy::none()).user_agent("TripView").build().map_err(|e| Problem("The server cannot be reached.", e.to_string()))?;
    let ask = |method: &str, url: reqwest::Url| client.request(Method::from_bytes(method.as_bytes()).unwrap(), url).basic_auth(user, Some(password));
    let answer = ask("PROPFIND", url.clone()).header("Depth", "0").send().await.map_err(lost)?.status();
    match answer {
        StatusCode::MULTI_STATUS => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(no("The name or the password is wrong.")),
        StatusCode::NOT_FOUND => return Err(no("There is no such folder on the server.")),
        s if s.is_redirection() => return Err(no("The server sends us to another address: use that one.")),
        s => return Err(Problem("This does not look like a WebDAV folder.", s.to_string())),
    }
    let name = tripview_core::new_id("tripview-test").map_err(|e| Problem("The server cannot be reached.", e.to_string()))?.replace(':', "-");
    let file = url.join(&name).map_err(|_| no("This is not a web address."))?;
    let put = |text: &'static str| ask("PUT", file.clone()).header("If-None-Match", "*").body(text).send();
    let first = put("one").await.map_err(lost)?.status();
    if !first.is_success() { return Err(Problem("The folder can be read but not written.", first.to_string())) }
    // From here on the file is there, so it is removed whatever happens.
    let rest = async {
        let again = put("two").await.map_err(lost)?.status();
        let back = ask("GET", file.clone()).send().await.map_err(lost)?.text().await.map_err(lost)?;
        let careful = again == StatusCode::PRECONDITION_FAILED;
        if back != if careful { "one" } else { "two" } { return Err(no("The server does not give back what was written.")) }
        Ok(Works { careful })
    }.await;
    let gone = ask("DELETE", file.clone()).send().await.map_err(lost)?.status();
    let works = rest?;
    if !gone.is_success() { return Err(Problem("Files cannot be removed from the folder.", name)) }
    Ok(works)
}

/// A small WebDAV server on this computer, for tests, that can misbehave in the ways real ones do.
#[cfg(test)]
pub mod pretend {
    use std::{collections::{BTreeMap, BTreeSet}, io::{BufRead, BufReader, Read, Write}, net::TcpListener, sync::{Arc, Mutex, MutexGuard}};
    #[derive(Default)]
    pub struct State {
        /// By path, such as `/dav/sync/a.jsonl`, with how many times it was written.
        pub files: BTreeMap<String, (Vec<u8>, u32)>,
        pub folders: BTreeSet<String>,
        /// Such as `PUT /dav/sync/a.jsonl`.
        pub asked: Vec<String>,
        pub careful: bool, pub writable: bool, pub no_tags: bool,
        /// Requests whose line contains this get an error 500.
        pub fails: Option<String>,
    }
    #[derive(Clone)]
    pub struct Pretend { pub at: String, state: Arc<Mutex<State>> }
    impl Pretend {
        /// `careful`: it respects If-None-Match.
        pub fn new(careful: bool, writable: bool) -> Self {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let me = Self { at: format!("http://{}/dav", l.local_addr().unwrap()), state: Arc::new(Mutex::new(State { careful, writable, folders: ["/dav/".to_string()].into(), ..Default::default() })) };
            let state = me.state.clone();
            std::thread::spawn(move || for s in l.incoming() { let _ = answer(s.unwrap(), &state); });
            me
        }
        pub fn state(&self) -> MutexGuard<'_, State> { self.state.lock().unwrap() }
    }
    fn answer(mut s: std::net::TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
        let mut r = BufReader::new(s.try_clone()?);
        let mut line = String::new(); r.read_line(&mut line)?; if line.is_empty() { return Ok(()) }
        let (mut size, mut auth, mut only_new) = (0, false, false);
        loop { let mut h = String::new(); r.read_line(&mut h)?; let h = h.trim().to_string(); if h.is_empty() { break } let (k, v) = h.split_once(':').unwrap(); match k.to_lowercase().as_str() { "content-length" => size = v.trim().parse().unwrap(), "authorization" => auth = v.trim() == "Basic YW5uOnNlY3JldA==", "if-none-match" => only_new = true, _ => {} } }
        let mut body = vec![0; size]; r.read_exact(&mut body)?;
        let w: Vec<_> = line.split(' ').collect(); let (m, p) = (w[0], w[1].to_string());
        let mut k = state.lock().unwrap();
        k.asked.push(format!("{m} {p}"));
        let parent = |p: &str| p.trim_end_matches('/').rsplit_once('/').map(|x| format!("{}/", x.0)).unwrap_or_default();
        let mut tag = None;
        let (status, out) = if !auth { ("401 No", vec![]) } else if k.fails.as_ref().is_some_and(|f| line.contains(f.as_str())) { ("500 Broken", vec![]) } else { match m {
            "PROPFIND" if !k.folders.contains(&p) => ("404 No", vec![]),
            "PROPFIND" => {
                let mut x = format!(r#"<?xml version="1.0"?><D:multistatus xmlns:D="DAV:"><D:response><D:href>{p}</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop></D:propstat></D:response>"#);
                for (f, (b, n)) in k.files.iter().filter(|f| parent(f.0) == p) {
                    let tag = if k.no_tags { String::new() } else { format!("<D:getetag>&quot;{n}&quot;</D:getetag>") };
                    x += &format!("<D:response><D:href>{f}</D:href><D:propstat><D:prop><D:resourcetype/>{tag}<D:getcontentlength>{}</D:getcontentlength></D:prop></D:propstat></D:response>", b.len());
                }
                ("207 Multi", (x + "</D:multistatus>").into_bytes())
            }
            "MKCOL" if k.folders.contains(&p) => ("405 No", vec![]),
            "MKCOL" | "PUT" if !k.writable => ("403 No", vec![]),
            "MKCOL" | "PUT" if !k.folders.contains(&parent(&p)) => ("409 No", vec![]),
            "MKCOL" => { k.folders.insert(p); ("201 Made", vec![]) }
            "PUT" if k.careful && only_new && k.files.contains_key(&p) => ("412 No", vec![]),
            "PUT" => { let n = k.files.get(&p).map_or(1, |f| f.1 + 1); if !k.no_tags { tag = Some(n) } k.files.insert(p, (body, n)); ("201 Made", vec![]) }
            "GET" => k.files.get(&p).map_or(("404 No", vec![]), |f| ("200 OK", f.0.clone())),
            "DELETE" => { k.files.remove(&p); ("204 Gone", vec![]) }
            _ => ("405 No", vec![]),
        } };
        let tag = tag.map(|n| format!("ETag: \"{n}\"\r\n")).unwrap_or_default();
        write!(s, "HTTP/1.1 {status}\r\n{tag}Content-Length: {}\r\nConnection: close\r\n\r\n", out.len())?;
        s.write_all(&out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::pretend::Pretend;
    fn run(at: &str, password: &str) -> Result<Works, Problem> { tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(check(address(at)?, "ann", password)) }
    #[test]
    fn a_good_server_works_and_nothing_stays_behind() {
        for careful in [true, false] { let p = Pretend::new(careful, true); assert_eq!(run(&p.at, "secret"), Ok(Works { careful })); assert!(p.state().files.is_empty()) }
    }
    #[test]
    fn each_problem_is_told_apart() {
        let at = Pretend::new(true, true).at;
        assert_eq!(run(&at, "wrong").unwrap_err().0, "The name or the password is wrong.");
        assert_eq!(run(&format!("{at}/other"), "secret").unwrap_err().0, "There is no such folder on the server.");
        assert_eq!(run(&Pretend::new(true, false).at, "secret").unwrap_err().0, "The folder can be read but not written.");
        assert_eq!(run("http://127.0.0.1:9/", "secret").unwrap_err().0, "The server cannot be reached.");
        assert_eq!(run("ftp://example.org", "secret").unwrap_err().0, "This is not a web address.");
        assert_eq!(address("cloud.example.org/dav").unwrap().as_str(), "https://cloud.example.org/dav/");
    }
    #[test]
    fn listings_of_different_servers_are_understood() {
        let nextcloud = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
            <d:response><d:href>/remote.php/dav/sync/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><d:getetag>&quot;x&quot;</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat><d:propstat><d:prop><d:getcontentlength/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
            <d:response><d:href>/remote.php/dav/sync/ab.jsonl</d:href><d:propstat><d:prop><d:resourcetype/><d:getetag>&quot;1f&quot;</d:getetag><d:getcontentlength>12</d:getcontentlength></d:prop></d:propstat></d:response></d:multistatus>"#;
        assert_eq!(listed(nextcloud).unwrap(), [Listed { name: "ab.jsonl".into(), tag: Some("\"1f\"".into()), size: Some(12) }]);
        let bare = r#"<multistatus xmlns="DAV:"><response><href>http://x/sync/ab.jsonl</href><propstat><prop><getetag/></prop></propstat></response></multistatus>"#;
        assert_eq!(listed(bare).unwrap(), [Listed { name: "ab.jsonl".into(), tag: None, size: None }]);
        assert!(listed("<html><p>Log in").is_err());
    }
}
