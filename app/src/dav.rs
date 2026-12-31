//! The user's server: is it there, does it let us in, can it do what sync needs, and the few things sync asks of it. Here for WebDAV; a Cloudreve does the same in `cloud.rs`.
use crate::cloud::Cloud;
use reqwest::{Client, Method, StatusCode};
use std::{error::Error, net::{IpAddr, SocketAddr, ToSocketAddrs}, sync::Arc, time::Duration};

/// What is wrong, in words for the user, with what the server said if that helps.
#[derive(Debug, PartialEq)]
pub struct Problem(pub &'static str, pub String);
pub(crate) fn no(what: &'static str) -> Problem { Problem(what, String::new()) }

#[derive(Debug, PartialEq)]
pub struct Works {
    /// It refuses to overwrite a file when asked to: two devices then cannot both take the same task.
    pub careful: bool,
}

/// The address as a folder, or what is wrong with it.
pub fn address(text: &str) -> Result<reqwest::Url, Problem> {
    let text = text.trim();
    let whole = if text.contains("://") { text.to_string() } else { format!("https://{text}") };
    let mut url: reqwest::Url = whole.parse().map_err(|_| no("Invalid web address."))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none_or(str::is_empty) { return Err(no("Invalid web address.")) }
    if !url.path().ends_with('/') { let p = format!("{}/", url.path()); url.set_path(&p) }
    Ok(url)
}

/// In a network of one's own: at home, or a VPN such as Tailscale (100.64.0.0/10).
fn is_local(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(a) => a.is_private() || a.is_link_local() || a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64,
        IpAddr::V6(a) => a.is_unique_local() || a.is_unicast_link_local(),
    }
}
/// The host, if it is written as a number.
fn number(url: &reqwest::Url) -> Option<IpAddr> { url.host_str()?.trim_matches(['[', ']']).parse().ok() }
async fn look_up(name: String) -> std::io::Result<Vec<SocketAddr>> {
    tokio::task::spawn_blocking(move || (name.as_str(), 0).to_socket_addrs().map(Iterator::collect)).await.map_err(std::io::Error::other)?
}
/// Whether the server is in the local network, for which Android 17 wants a permission.
pub async fn at_home(url: &reqwest::Url) -> bool {
    if let Some(ip) = number(url) { return is_local(ip) }
    let Some(name) = url.host_str() else { return false };
    // Names that only a local network knows: to look them up may be what is forbidden.
    if name.ends_with(".local") || !name.contains('.') && name != "localhost" { return true }
    look_up(name.into()).await.is_ok_and(|all| all.iter().any(|a| is_local(a.ip())))
}

const OPEN: &str = "Servers outside your local network require HTTPS.";
#[derive(Debug)]
struct Open;
impl std::fmt::Display for Open { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(OPEN) } }
impl Error for Open {}
/// Finds only addresses that may be spoken to without https. What it finds is what is connected to, so a name cannot lead elsewhere afterwards.
#[cfg(not(target_family = "wasm"))]
struct OnlyOwn;
#[cfg(not(target_family = "wasm"))]
impl reqwest::dns::Resolve for OnlyOwn {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let mut all = look_up(name.as_str().into()).await?;
            all.retain(|a| may_be_open(a.ip()));
            if all.is_empty() { return Err(Open.into()) }
            Ok(Box::new(all.into_iter()) as reqwest::dns::Addrs)
        })
    }
}
#[cfg(not(target_family = "wasm"))]
fn may_be_open(ip: IpAddr) -> bool { ip.to_canonical().is_loopback() || is_local(ip) }

/// Every connection to the server is made by this one. Without https it reaches only the user's own network, and goes through no proxy, which could be anywhere.
#[cfg(target_family = "wasm")]
pub(crate) fn client(_: &reqwest::Url, _: Duration, _: bool) -> Result<Client, Problem> { Client::builder().build().map_err(|e| Problem("Could not reach the server.", e.to_string())) }
/// `whole`: that time is for all of it, else for each part, however long all takes.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn client(url: &reqwest::Url, wait: Duration, whole: bool) -> Result<Client, Problem> {
    // A redirect could send the password somewhere else.
    let b = Client::builder();
    let b = if whole { b.timeout(wait) } else { b.connect_timeout(Duration::from_secs(20)).read_timeout(wait) };
    let mut b = b.redirect(reqwest::redirect::Policy::none()).user_agent("TripView");
    if url.scheme() != "https" {
        // A number is not looked up, so it is checked here.
        if number(url).is_some_and(|ip| !may_be_open(ip)) { return Err(no(OPEN)) }
        b = b.no_proxy().dns_resolver(Arc::new(OnlyOwn));
    }
    b.build().map_err(|e| Problem("Could not reach the server.", e.to_string()))
}
/// A server without a login is told none: it may refuse an empty one.
fn signed(r: reqwest::RequestBuilder, user: &str, password: &str) -> reqwest::RequestBuilder {
    if user.is_empty() && password.is_empty() { r } else { r.basic_auth(user, Some(password)) }
}

/// A file in a folder there. `tag` changes whenever its contents do; not every server gives one.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed { pub name: String, pub tag: Option<String>, pub size: Option<u64> }

/// The server, once it is known to work. "It is not there" is an answer (None); that the server cannot be asked is a problem.
#[derive(Clone)]
pub struct Server { client: Client, url: reqwest::Url, user: String, password: String, shared: bool, cloud: Option<Arc<Cloud>> }

impl Server {
    pub fn new(url: reqwest::Url, user: &str, password: &str) -> Result<Self, Problem> {
        // No limit on the whole: a large document may take its time, as long as something moves.
        let client = client(&url, Duration::from_secs(60), false)?;
        Ok(Self { client, url, user: user.into(), password: password.into(), shared: false, cloud: None })
    }
    /// A Cloudreve, spoken to in its own way. Its address has a mark, so that nobody takes it for the WebDAV folder there.
    pub fn of_cloud(cloud: Arc<Cloud>) -> Result<Self, Problem> { let mut url = cloud.base().clone(); url.set_fragment(Some("cloudreve")); let mut s = Self::new(url, "", "")?; (s.shared, s.cloud) = (true, Some(cloud)); Ok(s) }
    pub fn login(&self) -> (&str, &str) { (&self.user, &self.password) }
    pub fn cloud(&self) -> Option<&Arc<Cloud>> { self.cloud.as_ref() }
    pub fn url(&self) -> &str { self.url.as_str() }

    async fn ask(&self, method: &str, path: &str, more: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder) -> Result<reqwest::Response, Problem> {
        let url = self.url.join(path).map_err(|_| no("Invalid web address."))?;
        let answer = match more(signed(self.client.request(Method::from_bytes(method.as_bytes()).unwrap(), url), &self.user, &self.password)).send().await { Ok(a) => a, Err(e) => return Err(unreached(&self.url, e).await) };
        match answer.status() {
            StatusCode::UNAUTHORIZED => Err(no("Wrong user name or password.")),
            s if s.is_redirection() => Err(no("The server redirects to another address. Use that address instead.")),
            _ => Ok(answer),
        }
    }

    /// The files in a folder, without the folders in it. None if there is no such folder.
    pub async fn list(&self, folder: &str) -> Result<Option<Vec<Listed>>, Problem> {
        if let Some(c) = &self.cloud { return c.list(folder).await }
        const WANTED: &str = r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/><d:getcontentlength/></d:prop></d:propfind>"#;
        let answer = self.ask("PROPFIND", &format!("{folder}/"), |r| r.header("Depth", "1").header("Content-Type", "application/xml; charset=utf-8").body(WANTED)).await?;
        match answer.status() {
            StatusCode::MULTI_STATUS => listed(&answer.text().await.map_err(lost)?).map(Some),
            StatusCode::NOT_FOUND => Ok(None),
            s => Err(Problem("This is not a WebDAV folder.", s.to_string())),
        }
    }

    pub async fn make_folder(&self, folder: &str) -> Result<(), Problem> {
        if let Some(c) = &self.cloud { return c.make_folder(folder).await }
        match self.ask("MKCOL", &format!("{folder}/"), |r| r).await?.status() {
            s if s.is_success() || s == StatusCode::METHOD_NOT_ALLOWED => Ok(()), // the latter: another device was faster
            StatusCode::NOT_FOUND | StatusCode::CONFLICT => Err(no("Folder not found on the server.")),
            s => Err(Problem("TripView does not have permission to write to this folder.", s.to_string())),
        }
    }

    pub async fn read(&self, path: &str) -> Result<Option<Vec<u8>>, Problem> {
        if let Some(c) = &self.cloud { return c.read(path).await }
        let answer = self.ask("GET", path, |r| r).await?;
        match answer.status() {
            StatusCode::OK => Ok(Some(answer.bytes().await.map_err(lost)?.to_vec())),
            StatusCode::NOT_FOUND => Ok(None),
            s => Err(Problem("Could not reach the server.", s.to_string())),
        }
    }

    /// Returns the tag of what was written, if the server says it.
    pub async fn write(&self, path: &str, bytes: Vec<u8>) -> Result<Option<String>, Problem> {
        if let Some(c) = &self.cloud { return c.write(path, bytes).await }
        let answer = self.ask("PUT", path, |r| r.body(bytes)).await?;
        if !answer.status().is_success() { return Err(Problem("TripView does not have permission to write to this folder.", answer.status().to_string())) }
        Ok(answer.headers().get("ETag").and_then(|t| t.to_str().ok()).map(Into::into))
    }

    /// As if it could refuse, for tests.
    #[cfg(test)]
    pub fn shared_by_all(mut self) -> Self { self.shared = true; self }
    /// Whether all devices write the same files here: only where a write is refused if another device was first.
    pub fn is_shared(&self) -> bool { self.shared }
    /// Writes a file that was made from the version with this tag, or from none. None: another device was first. Where each device has its own files, there is nobody to be first.
    pub async fn write_over(&self, path: &str, bytes: Vec<u8>, from: Option<&str>) -> Result<Option<Option<String>>, Problem> {
        if let Some(c) = &self.cloud { return c.write_over(path, bytes, from).await }
        if !self.shared { return self.write(path, bytes).await.map(Some) }
        let answer = self.ask("PUT", path, |r| match from { Some(t) => r.header("If-Match", t), None => r.header("If-None-Match", "*") }.body(bytes)).await?;
        match answer.status() {
            s if s.is_success() => Ok(Some(answer.headers().get("ETag").and_then(|t| t.to_str().ok()).map(Into::into))),
            StatusCode::PRECONDITION_FAILED => Ok(None),
            s => Err(Problem("TripView does not have permission to write to this folder.", s.to_string())),
        }
    }

    /// Writes a file only if there is none. False: another device was faster.
    pub async fn claim(&self, path: &str, bytes: Vec<u8>) -> Result<bool, Problem> {
        if let Some(c) = &self.cloud { return c.claim(path, bytes).await }
        match self.ask("PUT", path, |r| r.header("If-None-Match", "*").body(bytes)).await?.status() {
            s if s.is_success() => Ok(true),
            StatusCode::PRECONDITION_FAILED => Ok(false),
            s => Err(Problem("TripView does not have permission to write to this folder.", s.to_string())),
        }
    }
    /// It does not matter if it is gone already.
    pub async fn remove(&self, path: &str) -> Result<(), Problem> {
        if let Some(c) = &self.cloud { return c.remove(path).await }
        match self.ask("DELETE", path, |r| r).await?.status() {
            s if s.is_success() || s == StatusCode::NOT_FOUND => Ok(()),
            s => Err(Problem("TripView does not have permission to delete files in this folder.", s.to_string())),
        }
    }
}

/// Each server has its own prefix for the names, so only what follows it counts.
fn listed(xml: &str) -> Result<Vec<Listed>, Problem> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| Problem("This is not a WebDAV folder.", e.to_string()))?;
    let one = |r: roxmltree::Node| {
        let text = |name: &str| r.descendants().find(|n| n.tag_name().name() == name).and_then(|n| n.text()).map(str::trim).filter(|t| !t.is_empty());
        if r.descendants().any(|n| n.tag_name().name() == "collection") { return None }
        let href = text("href")?;
        Some(Listed { name: href.rsplit('/').next().filter(|n| !n.is_empty())?.into(), tag: text("getetag").map(Into::into), size: text("getcontentlength").and_then(|s| s.parse().ok()) })
    };
    Ok(doc.descendants().filter(|n| n.tag_name().name() == "response").filter_map(one).collect())
}

/// No connection: Android only lets it time out when the permission is missing, so that is looked at here.
pub(crate) async fn unreached(url: &reqwest::Url, e: reqwest::Error) -> Problem {
    if !crate::home_allowed() && at_home(url).await { return no("TripView cannot access your local network. Allow \"Nearby devices\" in the Android settings.") }
    lost(e)
}
pub(crate) fn lost(e: reqwest::Error) -> Problem {
    if std::iter::successors(e.source(), |e| (*e).source()).any(|e| e.is::<Open>()) { return no(OPEN) }
    Problem("Could not reach the server.", if e.is_timeout() { "timeout".into() } else { e.source().map_or(e.to_string(), |s| s.to_string()) })
}

/// Writes a small file there, tries to write it again, reads it and removes it.
pub async fn check(url: reqwest::Url, user: &str, password: &str) -> Result<Works, Problem> {
    let client = client(&url, Duration::from_secs(20), true)?;
    let ask = |method: &str, url: reqwest::Url| signed(client.request(Method::from_bytes(method.as_bytes()).unwrap(), url), user, password);
    let answer = match ask("PROPFIND", url.clone()).header("Depth", "0").send().await { Ok(a) => a.status(), Err(e) => return Err(unreached(&url, e).await) };
    match answer {
        StatusCode::MULTI_STATUS => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(no("Wrong user name or password.")),
        StatusCode::NOT_FOUND => return Err(no("Folder not found on the server.")),
        s if s.is_redirection() => return Err(no("The server redirects to another address. Use that address instead.")),
        s => return Err(Problem("This is not a WebDAV folder.", s.to_string())),
    }
    let name = tripview_core::new_id("tripview-test").map_err(|e| Problem("Could not reach the server.", e.to_string()))?.replace(':', "-");
    let file = url.join(&name).map_err(|_| no("Invalid web address."))?;
    let put = |text: &'static str| ask("PUT", file.clone()).header("If-None-Match", "*").body(text).send();
    let first = put("one").await.map_err(lost)?.status();
    if !first.is_success() { return Err(Problem("TripView does not have permission to write to this folder.", first.to_string())) }
    // From here on the file is there, so it is removed whatever happens.
    let rest = async {
        let again = put("two").await.map_err(lost)?.status();
        let back = ask("GET", file.clone()).send().await.map_err(lost)?.text().await.map_err(lost)?;
        let careful = again == StatusCode::PRECONDITION_FAILED;
        if back != if careful { "one" } else { "two" } { return Err(no("The server returned different data than what was saved.")) }
        Ok(Works { careful })
    }.await;
    let gone = ask("DELETE", file.clone()).send().await.map_err(lost)?.status();
    let works = rest?;
    if !gone.is_success() { return Err(Problem("TripView does not have permission to delete files in this folder.", name)) }
    Ok(works)
}

/// A small WebDAV server on this computer, for tests, that can misbehave in the ways real ones do.
#[cfg(test)]
pub mod pretend {
    use std::{collections::{BTreeMap, BTreeSet}, io::{BufRead, BufReader, Read, Write}, net::TcpListener, sync::{Arc, Mutex, MutexGuard}};
    #[derive(Default)]
    pub struct State {
        /// By path, such as `/dav/trips/now-a.json`, with how many times it was written.
        pub files: BTreeMap<String, (Vec<u8>, u32)>,
        pub folders: BTreeSet<String>,
        /// Such as `PUT /dav/trips/now-a.json`.
        pub asked: Vec<String>,
        pub careful: bool, pub writable: bool, pub no_tags: bool,
        /// It wants no login, and refuses one.
        pub nameless: bool,
        /// Requests whose line contains this get an error 500.
        pub fails: Option<String>,
    }
    #[derive(Clone)]
    pub struct Pretend { pub at: String, /** All devices write the same files. */ pub shared: bool, state: Arc<Mutex<State>> }
    impl Pretend {
        /// `careful`: it respects If-None-Match.
        pub fn new(careful: bool, writable: bool) -> Self {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let me = Self { at: format!("http://{}/dav", l.local_addr().unwrap()), shared: false, state: Arc::new(Mutex::new(State { careful, writable, folders: ["/dav/".to_string()].into(), ..Default::default() })) };
            let state = me.state.clone();
            std::thread::spawn(move || for s in l.incoming() { let _ = answer(s.unwrap(), &state); });
            me
        }
        pub fn state(&self) -> MutexGuard<'_, State> { self.state.lock().unwrap() }
    }
    fn answer(mut s: std::net::TcpStream, state: &Mutex<State>) -> std::io::Result<()> {
        let mut r = BufReader::new(s.try_clone()?);
        let mut line = String::new(); r.read_line(&mut line)?; if line.is_empty() { return Ok(()) }
        let (mut size, mut auth, mut only_new, mut only_over) = (0, None, false, None);
        loop { let mut h = String::new(); r.read_line(&mut h)?; let h = h.trim().to_string(); if h.is_empty() { break } let (k, v) = h.split_once(':').unwrap(); match k.to_lowercase().as_str() { "content-length" => size = v.trim().parse().unwrap(), "authorization" => auth = Some(v.trim() == "Basic YW5uOnNlY3JldA=="), "if-none-match" => only_new = true, "if-match" => only_over = Some(v.trim().trim_matches('"').to_string()), _ => {} } }
        let mut body = vec![0; size]; r.read_exact(&mut body)?;
        let w: Vec<_> = line.split(' ').collect(); let (m, p) = (w[0], w[1].to_string());
        let mut k = state.lock().unwrap();
        k.asked.push(format!("{m} {p}"));
        let auth = if k.nameless { auth.is_none() } else { auth == Some(true) };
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
            "PUT" if only_over.is_some_and(|o| k.files.get(&p).is_none_or(|f| f.1.to_string() != o)) => ("412 No", vec![]),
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
        assert_eq!(run(&at, "wrong").unwrap_err().0, "Wrong user name or password.");
        assert_eq!(run(&format!("{at}/other"), "secret").unwrap_err().0, "Folder not found on the server.");
        assert_eq!(run(&Pretend::new(true, false).at, "secret").unwrap_err().0, "TripView does not have permission to write to this folder.");
        assert_eq!(run("http://127.0.0.1:9/", "secret").unwrap_err().0, "Could not reach the server.");
        assert_eq!(run("ftp://example.org", "secret").unwrap_err().0, "Invalid web address.");
        assert_eq!(address("cloud.example.org/dav").unwrap().as_str(), "https://cloud.example.org/dav/");
    }
    #[test]
    fn a_server_without_a_login_is_told_none() {
        let p = Pretend::new(true, true); p.state().nameless = true;
        let go = |user: &str, password: &str| tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(async {
            let url = address(&p.at)?;
            check(url.clone(), user, password).await?;
            Server::new(url, user, password)?.write("a.txt", vec![1]).await
        });
        assert!(go("", "").is_ok());
        assert_eq!(go("ann", "secret").unwrap_err().0, "Wrong user name or password.");
    }
    #[test]
    fn without_https_only_the_own_network_is_spoken_to() {
        for (ip, local) in [("192.168.1.191", true), ("10.0.0.2", true), ("172.16.0.1", true), ("169.254.1.1", true), ("100.64.0.1", true), ("fd00::1", true), ("fe80::1", true), ("::ffff:192.168.1.2", true),
            ("127.0.0.1", false), ("::1", false), ("100.128.0.1", false), ("172.32.0.1", false), ("93.184.216.34", false), ("2606:4700::1111", false), ("::ffff:93.184.216.34", false)] {
            let ip: IpAddr = ip.parse().unwrap();
            assert_eq!(is_local(ip), local, "{ip}");
            assert_eq!(may_be_open(ip), local || ip.to_canonical().is_loopback(), "{ip}");
        }
        for at in ["http://93.184.216.34/", "http://[2606:4700::1111]/", "http://1572395042/"] {
            assert_eq!(run(at, "secret").unwrap_err().0, OPEN, "{at}");
            assert_eq!(Server::new(address(at).unwrap(), "ann", "secret").err().unwrap().0, OPEN, "{at}");
        }
        assert!(Server::new(address("https://93.184.216.34/").unwrap(), "ann", "secret").is_ok());
        // By its name, one of the own computer is let through.
        let at = Pretend::new(true, true).at.replace("127.0.0.1", "localhost");
        assert!(run(&at, "secret").is_ok());
    }
    /// What the look-up refuses is told apart from a server that is not there, however deep reqwest puts it.
    #[test]
    fn a_refused_name_is_told_as_such() {
        struct Never;
        impl reqwest::dns::Resolve for Never { fn resolve(&self, _: reqwest::dns::Name) -> reqwest::dns::Resolving { Box::pin(async { Err(Open.into()) }) } }
        let e = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(Client::builder().no_proxy().dns_resolver(Arc::new(Never)).build().unwrap().get("http://example.org/").send()).unwrap_err();
        assert_eq!(lost(e).0, OPEN);
    }
    #[test]
    fn a_server_at_home_is_known() {
        let at_home = |at: &str| tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(super::at_home(&address(at).unwrap()));
        for at in ["http://nas.local:5000/", "nas", "https://192.168.1.2/", "http://[fd00::1]/"] { assert!(at_home(at), "{at}") }
        for at in ["https://93.184.216.34/", "http://127.0.0.1/", "http://localhost/"] { assert!(!at_home(at), "{at}") }
    }
    #[test]
    fn listings_of_different_servers_are_understood() {
        let nextcloud = r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
            <d:response><d:href>/remote.php/dav/sync/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><d:getetag>&quot;x&quot;</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat><d:propstat><d:prop><d:getcontentlength/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
            <d:response><d:href>/remote.php/dav/trips/ab.json</d:href><d:propstat><d:prop><d:resourcetype/><d:getetag>&quot;1f&quot;</d:getetag><d:getcontentlength>12</d:getcontentlength></d:prop></d:propstat></d:response></d:multistatus>"#;
        assert_eq!(listed(nextcloud).unwrap(), [Listed { name: "ab.json".into(), tag: Some("\"1f\"".into()), size: Some(12) }]);
        let bare = r#"<multistatus xmlns="DAV:"><response><href>http://x/trips/ab.json</href><propstat><prop><getetag/></prop></propstat></response></multistatus>"#;
        assert_eq!(listed(bare).unwrap(), [Listed { name: "ab.json".into(), tag: None, size: None }]);
        assert!(listed("<html><p>Log in").is_err());
    }
}
