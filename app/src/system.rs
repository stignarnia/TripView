//! What a browser does otherwise than a computer or a phone, so that all else can be the same code. In a browser TripView is only the page for shared trips: see `web.rs`.
pub use gpui_maps::exec::{Instant, RuntimeHandle as Runtime};
use std::{future::Future, pin::Pin, time::Duration};
#[cfg(not(target_family = "wasm"))]
use std::path::Path;

/// What comes later, from the internet. In a browser it stays on the one thread there is.
#[cfg(not(target_family = "wasm"))]
pub type Later<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
#[cfg(target_family = "wasm")]
pub type Later<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Several things at once. In a browser they take turns, and one that has begun runs to its end.
#[cfg(not(target_family = "wasm"))]
pub use tokio::{spawn, task::{AbortHandle, JoinError, JoinHandle, JoinSet}};
#[cfg(target_family = "wasm")]
pub use {gpui_maps::exec::{JoinError, JoinHandle}, turns::{AbortHandle, JoinSet, spawn}};
#[cfg(target_family = "wasm")]
mod turns {
    use super::*;
    use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
    pub fn spawn<F: Future + 'static>(f: F) -> JoinHandle<F::Output> where F::Output: 'static { Runtime.spawn(f) }
    pub struct AbortHandle;
    impl AbortHandle { pub fn abort(&self) {} }
    pub struct JoinSet<T> { to: UnboundedSender<T>, from: UnboundedReceiver<T>, on: usize }
    impl<T: 'static> JoinSet<T> {
        pub fn new() -> Self { let (to, from) = unbounded_channel(); Self { to, from, on: 0 } }
        pub fn len(&self) -> usize { self.on }
        pub fn spawn<F: Future<Output = T> + 'static>(&mut self, f: F) { let to = self.to.clone(); self.on += 1; drop(Runtime.spawn(async move { let _ = to.send(f.await); })) }
        pub async fn join_next(&mut self) -> Option<Result<T, JoinError>> { if self.on == 0 { return None } self.on -= 1; self.from.recv().await.map(Ok) }
    }
}
/// What ends it.
#[cfg(not(target_family = "wasm"))]
pub fn end_of<T>(h: &JoinHandle<T>) -> AbortHandle { h.abort_handle() }
#[cfg(target_family = "wasm")]
pub fn end_of<T>(_: &JoinHandle<T>) -> AbortHandle { AbortHandle }
/// What may go to another thread, where there are any.
#[cfg(not(target_family = "wasm"))]
pub trait Goes: Send {}
#[cfg(not(target_family = "wasm"))]
impl<T: Send> Goes for T {}
#[cfg(target_family = "wasm")]
pub trait Goes {}
#[cfg(target_family = "wasm")]
impl<T> Goes for T {}

/// Asks services. `follow`: where it is sent on to another address, it goes there. A key must not. A browser has its own rules for all of this.
#[cfg(not(target_family = "wasm"))]
pub fn client(wait: Duration, follow: bool) -> reqwest::Result<reqwest::Client> {
    let b = reqwest::Client::builder().timeout(wait).user_agent(concat!("TripView/", env!("CARGO_PKG_VERSION")));
    if follow { b } else { b.redirect(reqwest::redirect::Policy::none()) }.build()
}
#[cfg(target_family = "wasm")]
pub fn client(_: Duration, _: bool) -> reqwest::Result<reqwest::Client> { reqwest::Client::builder().build() }

/// The pictures that come with the app: planes, logos. In a browser they lie beside the page, and come when they are shown.
#[cfg(not(target_family = "wasm"))]
pub fn there(path: &Path) -> bool { path.exists() }
#[cfg(not(target_family = "wasm"))]
pub fn read(path: &Path) -> std::io::Result<Vec<u8>> { std::fs::read(path) }
#[cfg(not(target_family = "wasm"))]
pub fn names(folder: &Path) -> Vec<std::path::PathBuf> { std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path()).collect() }
/// The same, for those that are only shown: it may take a moment.
#[cfg(not(target_family = "wasm"))]
pub async fn picture(path: &Path) -> anyhow::Result<Vec<u8>> { Ok(std::fs::read(path)?) }

#[cfg(target_family = "wasm")]
mod web {
    use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::Mutex};
    /// Every file beside the page, and what is in it, if that was fetched before the start.
    static ALL: Mutex<BTreeMap<PathBuf, Option<Vec<u8>>>> = Mutex::new(BTreeMap::new());
    pub fn tell(path: PathBuf, bytes: Option<Vec<u8>>) { ALL.lock().unwrap().insert(path, bytes); }
    pub fn there(path: &Path) -> bool { ALL.lock().unwrap().contains_key(path) }
    pub fn read(path: &Path) -> std::io::Result<Vec<u8>> { ALL.lock().unwrap().get(path).cloned().flatten().ok_or_else(|| std::io::ErrorKind::NotFound.into()) }
    pub fn names(folder: &Path) -> Vec<PathBuf> { ALL.lock().unwrap().keys().filter(|p| p.parent() == Some(folder)).cloned().collect() }
    pub async fn picture(path: &Path) -> anyhow::Result<Vec<u8>> {
        anyhow::ensure!(there(path), "no such picture");
        let url = super::beside_the_page(&path.to_string_lossy())?;
        // Asked by the page itself: who waits for it may be of the kind that could go to another thread.
        super::spawn(async move { anyhow::Ok(reqwest::get(url).await?.error_for_status()?.bytes().await?.to_vec()) }).await?
    }
}
#[cfg(target_family = "wasm")]
pub use web::{names, picture, read, tell, there};
/// The address of a file that lies beside the page.
#[cfg(target_family = "wasm")]
pub fn beside_the_page(name: &str) -> anyhow::Result<String> {
    let base = web_sys::window().and_then(|w| w.document()).and_then(|d| d.base_uri().ok().flatten()).ok_or_else(|| anyhow::anyhow!("no page"))?;
    Ok(reqwest::Url::parse(&base)?.join(name)?.into())
}
