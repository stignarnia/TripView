//! The user's WebDAV server. For now only: is it there, does it let us in, and can it do what sync needs?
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

/// Writes a small file there, tries to write it again, reads it and removes it.
pub async fn check(url: reqwest::Url, user: &str, password: &str) -> Result<Works, Problem> {
    // A redirect could send the password somewhere else.
    let client = Client::builder().timeout(Duration::from_secs(20)).redirect(Policy::none()).user_agent("TripView").build().map_err(|e| Problem("The server cannot be reached.", e.to_string()))?;
    let ask = |method: &str, url: reqwest::Url| client.request(Method::from_bytes(method.as_bytes()).unwrap(), url).basic_auth(user, Some(password));
    let lost = |e: reqwest::Error| Problem("The server cannot be reached.", if e.is_timeout() { "timeout".into() } else { std::error::Error::source(&e).map_or(e.to_string(), |s| s.to_string()) });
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, io::{BufRead, BufReader, Read, Write}, net::TcpListener, sync::{Arc, Mutex}};
    type Kept = Arc<Mutex<HashMap<String, String>>>;
    /// A tiny WebDAV server on this computer. `careful`: it respects If-None-Match.
    fn server(careful: bool, writable: bool) -> (String, Kept) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap(); let at = format!("http://{}/dav", l.local_addr().unwrap());
        let kept = Kept::default();
        std::thread::spawn({ let kept = kept.clone(); move || for s in l.incoming() {
            let mut s = s.unwrap(); let mut r = BufReader::new(s.try_clone().unwrap());
            let mut line = String::new(); r.read_line(&mut line).unwrap(); if line.is_empty() { continue }
            let (mut size, mut auth, mut only_new) = (0, false, false);
            loop { let mut h = String::new(); r.read_line(&mut h).unwrap(); let h = h.trim().to_string(); if h.is_empty() { break } let (k, v) = h.split_once(':').unwrap(); match k.to_lowercase().as_str() { "content-length" => size = v.trim().parse().unwrap(), "authorization" => auth = v.trim() == "Basic YW5uOnNlY3JldA==", "if-none-match" => only_new = true, _ => {} } }
            let mut body = vec![0; size]; r.read_exact(&mut body).unwrap();
            let w: Vec<_> = line.split(' ').collect(); let (m, p) = (w[0], w[1].to_string());
            let mut k = kept.lock().unwrap();
            let (status, text) = if !auth { ("401 No", String::new()) } else { match m {
                "PROPFIND" => (if p == "/dav/" { "207 Multi" } else { "404 No" }, String::new()),
                "PUT" if !writable => ("403 No", String::new()),
                "PUT" if careful && only_new && k.contains_key(&p) => ("412 No", String::new()),
                "PUT" => { k.insert(p, String::from_utf8(body).unwrap()); ("201 Made", String::new()) }
                "GET" => ("200 OK", k.get(&p).cloned().unwrap_or_default()),
                "DELETE" => { k.remove(&p); ("204 Gone", String::new()) }
                _ => ("405 No", String::new()),
            } };
            write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).unwrap();
        }});
        (at, kept)
    }
    fn run(at: &str, password: &str) -> Result<Works, Problem> { tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap().block_on(check(address(at)?, "ann", password)) }
    #[test]
    fn a_good_server_works_and_nothing_stays_behind() {
        for careful in [true, false] { let (at, kept) = server(careful, true); assert_eq!(run(&at, "secret"), Ok(Works { careful })); assert!(kept.lock().unwrap().is_empty()) }
    }
    #[test]
    fn each_problem_is_told_apart() {
        let (at, _) = server(true, true);
        assert_eq!(run(&at, "wrong").unwrap_err().0, "The name or the password is wrong.");
        assert_eq!(run(&format!("{at}/other"), "secret").unwrap_err().0, "There is no such folder on the server.");
        assert_eq!(run(&server(true, false).0, "secret").unwrap_err().0, "The folder can be read but not written.");
        assert_eq!(run("http://127.0.0.1:9/", "secret").unwrap_err().0, "The server cannot be reached.");
        assert_eq!(run("ftp://example.org", "secret").unwrap_err().0, "This is not a web address.");
        assert_eq!(address("cloud.example.org/dav").unwrap().as_str(), "https://cloud.example.org/dav/");
    }
}
