//! TripView as whoever gets a trip by link sees it: that trip alone, on the same pages, and nothing to press that changes or asks anything. In a browser it is always this (`web.rs`).
//! On the PC, `TRIP_GUEST=file` shows a shared trip out of a file, to look at it without a browser.
use anyhow::{Context, Result};
use jiff::Timestamp;
use serde_json::Value;
use std::sync::Mutex;
use tripview_core::Store;

static GIVEN: Mutex<Option<Vec<u8>>> = Mutex::new(None);

/// From here on this is a guest, with this trip. An error: it is no shared trip, and all stays as it was.
pub fn begin(file: Vec<u8>) -> Result<()> { if crate::compare::read(&file).is_err() { trip_in(&file)?; } *GIVEN.lock().unwrap() = Some(file); Ok(()) }
pub fn is() -> bool { GIVEN.lock().unwrap().is_some() }
fn trip_in(file: &[u8]) -> Result<String> {
    let v: Value = serde_json::from_slice(file)?;
    crate::format::read(file)?;
    v["trip"]["id"].as_str().filter(|_| v["updated"].is_string()).map(Into::into).context("not a shared trip")
}
pub fn trip() -> Option<String> { trip_in(GIVEN.lock().unwrap().as_deref()?).ok() }
/// Statistics were shared, and no trip: then the guest opens that page, as it is in the app.
pub fn totals() -> Option<crate::compare::Totals> { crate::compare::read(GIVEN.lock().unwrap().as_deref()?).ok() }
pub fn updated() -> Option<Timestamp> { serde_json::from_slice::<Value>(GIVEN.lock().unwrap().as_deref()?).ok()?["updated"].as_str()?.parse().ok() }
/// Only in memory: nothing of it stays with the guest.
pub fn store() -> Result<Store> {
    let mut s = Store::in_memory()?;
    if let Some(f) = GIVEN.lock().unwrap().as_deref() { s.merge(&crate::format::read(f)?.entries)?; }
    Ok(s)
}
/// What opens TripView with the trip on this page. Only in a browser; `TRIP_FOLLOW` stands for it on the PC, to look at the button.
#[cfg(target_family = "wasm")]
pub fn app_link() -> Option<String> { let h = web_sys::window()?.location().hash().ok()?; Some(format!("{}{}", crate::follow::SCHEME, h.strip_prefix('#')?)) }
#[cfg(not(target_family = "wasm"))]
pub fn app_link() -> Option<String> { std::env::var("TRIP_FOLLOW").ok() }
#[cfg(target_family = "wasm")]
pub fn open_app(link: &str) { if let Some(Err(e)) = web_sys::window().map(|w| w.location().set_href(link)) { log::warn!("the app: {e:?}") } }
#[cfg(not(target_family = "wasm"))]
pub fn open_app(_: &str) {}
