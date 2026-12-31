//! The page for shared trips: TripView in a browser, as a guest (`guest.rs`). The address after the # says where the trip lies: on the server of whoever shares it. That part never leaves the browser.
//! `web/build.py` puts it together. Beside the page lie the pictures of planes and logos, which come when they are shown.
use crate::{guest, system::{self, beside_the_page}, words::{Language, speak, t}};
use anyhow::{Context, Result, ensure};
use gpui::{AppContext, WindowOptions};
use std::{path::PathBuf, time::Duration};
use wasm_bindgen::prelude::*;

const OVER: &str = "This trip is no longer shared.";
const AWAY: &str = "Could not reach the server. TripView will keep trying.";

fn window() -> web_sys::Window { web_sys::window().expect("a page has a window") }
/// Whether the browser likes it dark.
pub fn dark() -> bool { window().match_media("(prefers-color-scheme: dark)").ok().flatten().is_some_and(|m| m.matches()) }
/// What the page says as long as there is no trip on it. None: it is there.
fn show(text: Option<&str>) {
    let Some(e) = window().document().and_then(|d| d.get_element_by_id("say")) else { return };
    match text { Some(t) => e.set_text_content(Some(t)), None => if let Some(p) = e.closest("#wait").ok().flatten() { p.remove() } }
}
/// Where the shared trip lies. A server without https only on one's own computer, to try things.
fn address() -> Result<String> {
    let l = window().location();
    let hash = l.hash().ok().and_then(|h| js_sys_decode(h.trim_start_matches('#'))).unwrap_or_default();
    let own = l.hostname().is_ok_and(|h| h == "127.0.0.1" || h == "localhost") && hash.starts_with("http://127.0.0.1:");
    let u = reqwest::Url::parse(&if own { hash } else { format!("https://{hash}") })?;
    let parts: Vec<&str> = u.path_segments().context("no path")?.collect();
    // `/f/<code>/<name>`, as Cloudreve makes them: this page asks nothing else.
    let n = parts.len(); ensure!(n >= 3 && parts[n - 3] == "f" && !parts[n - 1].is_empty() && u.query().is_none() && u.username().is_empty() && u.password().is_none(), "not a link to a trip");
    Ok(u.into())
}
fn js_sys_decode(t: &str) -> Option<String> { reqwest::Url::parse(&format!("http://x/?{t}")).ok()?.query_pairs().next().map(|q| q.0.into_owned()) }

/// None: it is not shared any more.
async fn fetch(url: &str) -> Result<Option<Vec<u8>>> {
    let r = reqwest::Client::new().get(url).fetch_cache_no_store().send().await?;
    if r.status().as_u16() == 404 { return Ok(None) }
    let b = r.error_for_status()?.bytes().await?.to_vec();
    // Cloudreve says so in JSON, with a status that says all is well.
    Ok((!b.starts_with(b"{\"code\":")).then_some(b))
}
/// The names of all pictures beside the page, and the lists that are needed at once.
async fn pictures() -> Result<()> {
    let names: Vec<String> = serde_json::from_slice(&reqwest::get(beside_the_page("files.json")?).await?.error_for_status()?.bytes().await?)?;
    for n in names {
        let bytes = if n.ends_with("index.json") { Some(reqwest::get(beside_the_page(&n)?).await?.error_for_status()?.bytes().await?.to_vec()) } else { None };
        system::tell(PathBuf::from(n), bytes);
    }
    Ok(())
}

/// WebGPU on the card that draws the browser too, or WebGL2: `start.js` has tried which of them really shows something.
fn graphics() -> gpui_platform_web::WebBackendPreference {
    use gpui_platform_web::WebBackendPreference::{Auto, WebGl};
    let found = window().document().and_then(|d| d.document_element()).and_then(|e| e.get_attribute("data-graphics"));
    let saves = match found.as_deref() { Some("low-power") => true, Some("high-performance") => false, _ => return WebGl };
    gpui_renderer_wgpu::save_power(saves); Auto
}

#[wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_renderer_wgpu::when_lost(|| if let Ok(e) = web_sys::Event::new("graphicslost") { let _ = window().dispatch_event(&e); });
    speak(if window().navigator().language().is_some_and(|l| l.to_lowercase().starts_with("it")) { Language::Italian } else { Language::English });
    system::spawn(async {
        let Ok(url) = address() else { return show(Some(t("This link is not valid."))) };
        if let Err(e) = pictures().await { log::warn!("the pictures: {e:#}") }
        loop {
            match fetch(&url).await { Ok(Some(b)) => match guest::begin(b) { Ok(()) => break, Err(e) => { log::error!("{e:#}"); return show(Some(t("This link is not valid."))) } }, Ok(None) => return show(Some(t(OVER))), Err(e) => { log::warn!("{e:#}"); show(Some(t(AWAY))) } }
            wait(30).await;
        }
        run(url);
    });
}
/// So many seconds, before there is an app to count them.
async fn wait(seconds: u32) {
    let (to, from) = tokio::sync::oneshot::channel::<()>();
    let call = Closure::once(move || { let _ = to.send(()); });
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(call.as_ref().unchecked_ref(), seconds as i32 * 1000);
    let _ = from.await; drop(call);
}
fn run(url: String) {
    gpui::Application::with_platform(std::rc::Rc::new(gpui_platform_web::WebPlatform::new_with_backend(false, graphics()))).with_assets(crate::Icons).run(move |cx| {
        let opened = crate::open_in(WindowOptions::default(), PathBuf::from("data"), None, cx);
        cx.spawn(async move |cx| {
            let w = match opened.await { Ok(w) => w, Err(e) => { log::error!("{e:#}"); return show(Some(&format!("{e:#}"))) } };
            show(None);
            loop {
                cx.background_executor().timer(Duration::from_secs(60)).await;
                // Nobody looks at it.
                if window().document().is_some_and(|d| d.hidden()) { continue }
                match fetch(&url).await {
                    Ok(Some(b)) => if guest::begin(b).is_ok() { let _ = w.update(cx, |a, w, cx| a.show_guest(w, cx)); },
                    Ok(None) => { let _ = w.update(cx, |a, w, cx| a.guest_says(t(OVER), w, cx)); return }
                    Err(e) => log::warn!("{e:#}"),
                }
            }
        }).detach();
    });
}
