//! In the settings: which server the user's devices meet on. WebDAV, or a Cloudreve, which can do more and is signed in to in the browser.
use super::*;
use crate::cloud::{self, App, Cloud};
use serde_json::{Value, json};
use std::sync::Arc;

/// What is typed for a Cloudreve, and what goes on with it.
pub(super) struct CloudForm { pub on: bool, pub address: Entity<Field>, pub app: Entity<Field>, pub secret: Entity<Field>, signing: Option<Ear>, state: Server, /** Links are being made or taken back. */ pub tending: bool, /** What did not work with them. */ pub trouble: Option<String>, pub assistants: link_page::Assistants }
/// Something that goes on in the background until nobody wants it any more.
pub(super) struct Ear(crate::system::AbortHandle);
impl Drop for Ear { fn drop(&mut self) { self.0.abort() } }

/// What the keyring has a Cloudreve under. Not its address alone: the WebDAV folder there may have that.
fn key_of(base: &str) -> String { format!("{base}#cloudreve") }
fn login(app: &App, refresh: &str) -> Vec<u8> { json!({ "secret": app.secret, "refresh": refresh }).to_string().into_bytes() }

impl CloudForm {
    pub fn new(on: bool, address: &str, app: &str, cx: &mut Context<App_>) -> Self {
        let field = |text: &str, secret: bool, cx: &mut Context<App_>| cx.new(|cx| Field::new(text, "", secret, cx));
        Self { on, address: field(address, false, cx), app: field(app, false, cx), secret: field("", true, cx), signing: None, state: Server::Unasked, tending: false, trouble: None, assistants: Default::default() }
    }
    pub fn fields(&self) -> [&Entity<Field>; 3] { [&self.address, &self.app, &self.secret] }
}

impl App_ {
    /// The Cloudreve the user signed in to before, or what is wrong. None: there is none.
    pub(super) async fn cloud_of_before(this: &WeakEntity<Self>, cx: &mut AsyncWindowContext) -> Option<Result<dav::Server, String>> {
        let (at, id) = this.update(cx, |a, _| { let kept = |k: &str| a.store.as_ref()?.here(k).ok()?.filter(|t| !t.is_empty()); Some((kept("cloud_address")?, kept("cloud_app")?)) }).ok().flatten()?;
        let read = cx.update(|_, cx| cx.read_credentials(&key_of(&at))).ok()?;
        let kept = read.await.ok().flatten().and_then(|c| serde_json::from_slice::<Value>(&c.1).ok()).unwrap_or_default();
        let (Some(secret), Some(refresh)) = (kept["secret"].as_str(), kept["refresh"].as_str()) else { return Some(Err(tr("Sign-in not found in the keyring. Sign in again.").into())) };
        Some(dav::address(&at).and_then(|u| Cloud::new(u, App { id, secret: secret.into() }, refresh)).and_then(|c| dav::Server::of_cloud(Arc::new(c))).map_err(|p| tr(p.0).into()))
    }
    /// The server changes the sign-in as it goes: the newest is kept, so that the next start needs no browser.
    pub(super) fn keep_login(&self, window: &Window, cx: &mut Context<Self>) {
        let Some(c) = self.sync.server.as_ref().and_then(|s| s.cloud().cloned()) else { return };
        // One for this run only.
        if self.store.as_ref().and_then(|s| s.here("cloud_address").ok().flatten()).is_none_or(|a| a != c.base().as_str()) { return }
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |_, cx| {
            let (at, app) = (key_of(c.base().as_str()), c.app().clone());
            let Ok(Some(refresh)) = runtime.spawn(async move { c.fresh().await }).await else { return };
            let Ok(write) = cx.update(|_, cx| cx.write_credentials(&at, &app.id, &login(&app, &refresh))) else { return };
            if let Err(e) = write.await { log::warn!("the keyring: {e:#}") }
        }).detach();
    }
    /// Lets the server say when another device changed something, instead of asking it every minute.
    pub(super) fn hear(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(c) = self.sync.server.as_ref().and_then(|s| s.cloud().cloned()) else { return };
        if self.script.is_some() { return }
        let (say, mut heard) = tokio::sync::mpsc::unbounded_channel();
        let ear = self.runtime.spawn(async move { loop {
            let to = say.clone();
            if let Err(e) = c.listen(move |_| { let _ = to.send(true); }).await { log::info!("nothing is told: {} {}", e.0, e.1) }
            if say.send(false).is_err() { break }
            tokio::time::sleep(Duration::from_secs(30)).await;
        } });
        self.sync.ear = Some(Ear(crate::system::end_of(&ear)));
        cx.spawn_in(window, async move |this, cx| while let Some(mut on) = heard.recv().await {
            // Several changes come together: one round takes them all.
            cx.background_executor().timer(Duration::from_millis(700)).await;
            while let Ok(x) = heard.try_recv() { on = x }
            if this.update_in(cx, |a, w, cx| { a.sync.hears = on; if on { if a.sync.busy { a.sync.more = true } else { a.sync_now(w, cx) } } }).is_err() { break }
        }).detach();
    }
    /// Whether it is time to look at the server again.
    pub(super) fn sync_is_due(&self) -> bool {
        let s = &self.sync;
        let rest = if s.hears && !s.dirty && s.bad.is_none() { 600 } else { 55 };
        s.tried.is_none_or(|t| t.elapsed() > Duration::from_secs(rest))
    }

    /// `TRIP_CLOUD=file`, as `{"address": "…", "id": "…", "secret": "…"}`: as if typed in and pressed, for this run only. Nothing of it is kept.
    pub(super) fn try_cloud(&mut self, window: &Window, cx: &mut Context<Self>) {
        // `TRIP_JOIN=file`: the secret of another device in it, as if pasted. An empty one only shows where.
        if let Some(t) = std::env::var_os("TRIP_JOIN").and_then(|f| std::fs::read_to_string(f).ok()) { self.go(Page::Settings, window, cx); self.open_join(cx); if !t.trim().is_empty() { self.join(t, window, cx) } return }
        let Some(g) = std::env::var_os("TRIP_CLOUD").and_then(|f| serde_json::from_slice::<Value>(&std::fs::read(f).ok()?).ok()) else { return };
        for (f, k) in self.cloud.fields().into_iter().zip(["address", "id", "secret"]) { let t = g[k].as_str().unwrap_or_default().to_string(); f.update(cx, |f, cx| f.set(&t, cx)) }
        self.cloud.on = true; self.go(Page::Settings, window, cx); self.sign_in(false, window, cx);
        // `"then": "invite"` shows the window for a new device a little later, for photographs.
        if g["then"] == "invite" { cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_secs(8)).await; let _ = this.update(cx, |a, cx| a.open_invite(cx)); }).detach() }
    }
    /// `keep`: it goes into the keyring, and is there at the next start.
    fn sign_in(&mut self, keep: bool, window: &Window, cx: &mut Context<Self>) {
        let [address, id, secret] = self.cloud.fields().map(|f| f.read(cx).text().trim().to_string());
        let bad = |t: &'static str| Server::Bad(tr(t).into());
        let url = match dav::address(&address) { Ok(u) => u, Err(p) => { self.cloud.state = bad(p.0); return cx.notify() } };
        if id.is_empty() || secret.is_empty() { self.cloud.state = bad("Enter the client ID and client secret. Your server admin can provide them."); return cx.notify() }
        let app = App { id, secret };
        self.cloud.state = Server::Asking; cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            if !crate::home_allowed() { let at = url.clone(); if runtime.spawn(async move { dav::at_home(&at).await }).await.unwrap_or(false) { crate::ask_for_home().await } }
            let (to, page) = tokio::sync::oneshot::channel();
            let (at, own, done) = (url.clone(), app.clone(), tr("You are signed in. You can close this page and return to TripView.").to_string());
            let signing = runtime.spawn(async move { cloud::sign_in(at, own, done, move |u| { let _ = to.send(u); }).await });
            if this.update(cx, |a, _| a.cloud.signing = Some(Ear(crate::system::end_of(&signing)))).is_err() { return }
            if let Ok(u) = page.await { let _ = cx.update(|_, cx| cx.open_url(&u)); }
            let found = match signing.await {
                Err(e) if e.is_cancelled() => return,
                Err(e) => Err(say("Something went wrong: {}", &[&e.to_string()])),
                Ok(Err(p)) => Err(if p.1.is_empty() { tr(p.0).into() } else { format!("{} ({})", tr(p.0), p.1) }),
                Ok(Ok(c)) if !keep => Ok(c),
                Ok(Ok(c)) => {
                    let refresh = c.fresh().await.unwrap_or_default();
                    let Ok(write) = cx.update(|_, cx| cx.write_credentials(&key_of(url.as_str()), &app.id, &login(&app, &refresh))) else { return };
                    match write.await { Ok(()) => Ok(c), Err(e) => Err(say("Could not save the password in the keyring: {}", &[&format!("{e:#}")])) }
                }
            };
            let _ = this.update_in(cx, |a, w, cx| {
                a.cloud.signing = None;
                let kept = found.and_then(|c| {
                    let s = dav::Server::of_cloud(c).map_err(|p| tr(p.0).to_string())?;
                    // One server at a time: what was there before stays there.
                    if keep { a.forget_dav(cx) }
                    if let Some(st) = a.store.as_ref().filter(|_| keep) { for (k, v) in [("cloud_address", url.as_str()), ("cloud_app", app.id.as_str())] { st.set_here(k, v).map_err(|e| format!("{e:#}"))? } }
                    Ok(s)
                });
                a.cloud.state = match kept {
                    Ok(s) => { a.sync = Sync { server: Some(s), dirty: true, busy: a.sync.busy, ..Default::default() }; a.sync_now(w, cx); a.hear(w, cx); a.cloud.assistants = Default::default(); Server::Unasked }
                    Err(e) => Server::Bad(e),
                };
                cx.notify();
            });
        }).detach();
    }
    /// What this device knows of a WebDAV folder.
    pub(super) fn forget_dav(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.store else { return };
        if let Ok(Some(old)) = s.here("dav_address") { if !old.is_empty() { cx.delete_credentials(&old).detach_and_log_err(cx) } }
        for k in ["dav_address", "dav_user"] { if let Err(e) = s.set_here(k, "") { log::error!("{e:#}") } }
        for f in [&self.address, &self.user, &self.password] { f.update(cx, |f, cx| f.set("", cx)) }
    }
    /// And of a Cloudreve. It is told that this sign-in is over.
    pub(super) fn forget_cloud(&mut self, cx: &mut Context<Self>) {
        // Another device may have the same sign-in (`connect.rs`): that one goes on.
        let together = self.store.as_ref().and_then(|s| s.here("together").ok().flatten()).is_some_and(|t| t == "yes");
        if let Some(c) = self.sync.server.as_ref().and_then(|s| s.cloud().cloned()).filter(|_| !together) { self.runtime.spawn(async move { if let Err(e) = c.sign_out().await { log::warn!("signing out: {} {}", e.0, e.1) } }); }
        let Some(s) = &self.store else { return };
        if let Ok(Some(old)) = s.here("cloud_address") { if !old.is_empty() { cx.delete_credentials(&key_of(&old)).detach_and_log_err(cx) } }
        for k in ["cloud_address", "cloud_app", "together"] { if let Err(e) = s.set_here(k, "") { log::error!("{e:#}") } }
        self.cloud.secret.update(cx, |f, cx| f.set("", cx));
    }
    pub(super) fn forget(&mut self, cx: &mut Context<Self>) {
        self.forget_cloud(cx); self.forget_dav(cx);
        self.sync = Sync { busy: self.sync.busy, dirty: true, ..Default::default() };
        if self.cloud.on { self.cloud.state = Server::Good("Removed.") } else { self.server = Server::Good("Removed.") }
        cx.notify();
    }

    /// The part of the settings about the server.
    pub(super) fn syncing(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let readers = if self.cloud.on { self.readers(look, cx) } else { None };
        let kept = |k: &str| self.store.as_ref().and_then(|s| s.here(k).ok().flatten()).filter(|t| !t.is_empty());
        let (dav, cloud) = (kept("dav_address"), kept("cloud_address"));
        let on = self.cloud.on;
        let used = self.sync.server.as_ref().map(|s| s.cloud().is_some());
        let which = self.choice(vec![("WebDAV", !on), ("Cloudreve", on)], look, |a, i, _, cx| { a.cloud.on = i == 1; cx.notify() }, cx);
        let soft = |t: &str| div().text_color(look.soft).child(t.to_string());
        let what = soft(tr(if on { "Sync your devices, share trips with a link and connect AI assistants." } else { "Sync your devices. Sharing with a link and AI assistants require Cloudreve." }));
        // The other kind is in use: one server at a time.
        let other = used.filter(|u| *u != on).map(|_| div().pt_2().child(soft(tr(if on { "You are syncing with WebDAV. If you sign in here, TripView switches to Cloudreve. The files in the WebDAV folder are not deleted." } else { "You are syncing with Cloudreve. If you save a folder here, TripView switches to WebDAV. The files on Cloudreve are not deleted." }))));
        let http = if on { &self.cloud.address } else { &self.address }.read(cx).text().trim_start().to_lowercase().starts_with("http://");
        let answer = match if on { &self.cloud.state } else { &self.server } { Server::Good(s) => Some((tr(s).to_string(), rgb(0x16a34a))), Server::Bad(s) => Some((s.clone(), rgb(0xe11d48))), _ => None };
        let state = match &self.sync { _ if used.is_some_and(|u| u != on) => None, s if s.bad.is_some() => s.bad.as_ref().map(|e| (say("Not in sync: {}", &[e]), rgb(0xe11d48))), s if s.good.is_some() => s.good.as_ref().map(|g| (match s.devices { Some(n) => say("Synced at {} · {}", &[&g.1, &count(n.max(1), "device")]), None => say("Synced at {}", &[&g.1]) }, rgb(0x16a34a))), s if s.busy => Some((tr("Syncing…").into(), rgb(0x64748b))), _ => None };
        let mut buttons = vec![];
        let body = if on { self.cloud_fields(look, &mut buttons, cx) } else {
            let asking = matches!(self.server, Server::Asking);
            buttons.push(self.pill(Button::Check, if asking { tr("Checking…") } else { tr("Check and save") }, true, look, |a, w, cx| a.check(w, cx), cx));
            div().child(div().pt_2().child(soft(tr("Your devices sync through this folder. TripView checks it by writing and deleting a small file. Your password is stored in this device's keyring."))))
                .child(self.input(tr("Address of the WebDAV folder"), &self.address, look)).child(self.input(tr("User name"), &self.user, look)).child(self.input(tr("Password"), &self.password, look))
        };
        if used == Some(on) { buttons.push(self.pill(Button::SyncNow, tr("Sync now"), false, look, |a, w, cx| a.meet(w, cx), cx)) }
        if used == Some(on) || if on { cloud.is_some() } else { dav.is_some() } { buttons.push(self.pill(Button::Forget, tr(if on { "Sign out" } else { "Remove server" }), false, look, |a, _, cx| a.forget(cx), cx)) }
        if used == Some(on) { buttons.insert(0, self.pill(Button::Stat("invite".into()), tr("Connect a new device"), true, look, |a, _, cx| a.open_invite(cx), cx)) }
        // Nothing to type, where another device of theirs syncs already.
        let join = used.is_none().then(|| div().pt_3().child(soft(tr("Already using TripView on another device? Connect with a QR code."))).child(div().pt_2().flex().flex_col().child(self.pill(Button::Stat("open join".into()), tr("Connect to another device"), true, look, |a, _, cx| a.open_join(cx), cx))));
        let keeping = used.is_some().then(|| self.keeping(look, cx));
        div().text_sm().children(join.map(|j| j.pb_4())).child(which).child(div().pt_3().child(what)).children(other).child(body)
            .when(http, |e| e.child(div().pt_2().text_color(rgba(ORANGE)).child(tr(if on { "This connection is not encrypted (no HTTPS). Others on the network can read your data and your sign-in." } else { "This connection is not encrypted (no HTTPS). Others on the network can read your password." }))))
            .child(div().pt_3().flex().flex_col().gap_2().children(buttons)).children(keeping).children(answer.map(|(s, c)| div().pt_2().text_color(c).child(s)))
            .children(state.map(|(s, c)| div().pt_2().text_color(c).child(s)))
            .child(div().pt_2().text_xs().text_color(look.soft).child(tr("Your changes sync within seconds. Changes from other devices arrive within a minute."))).children(readers)
    }
    fn cloud_fields(&mut self, look: Look, buttons: &mut Vec<AnyElement>, cx: &mut Context<Self>) -> Div {
        let soft = |t: &str| div().text_color(look.soft).child(t.to_string());
        // Signed in: nothing to type.
        let at = self.sync.server.as_ref().and_then(|s| s.cloud()).map(|c| c.base().to_string());
        if let Some(at) = at.filter(|_| !self.sync.bad.as_deref().is_some_and(|b| b.starts_with(tr(cloud::ENDED)))) {
            return div().child(div().pt_3().child(say("Signed in to {}. Folder: TripView", &[at.trim_start_matches("https://").trim_end_matches('/')])))
        }
        let asking = matches!(self.cloud.state, Server::Asking);
        if asking { buttons.push(self.pill(Button::Stat("cancel sign-in".into()), tr("Cancel"), false, look, |a, _, cx| { a.cloud.signing = None; a.cloud.state = Server::Unasked; cx.notify() }, cx)) }
        else { buttons.push(self.pill(Button::Check, tr("Sign in with browser"), true, look, |a, w, cx| a.sign_in(true, w, cx), cx)) }
        let form = dav::address(self.cloud.address.read(cx).text()).ok().and_then(|u| u.join("admin/oauth/new").ok()).map(|u| self.pill(Button::Stat("register".into()), tr("Open OAuth Apps"), false, look, move |_, _, cx| cx.open_url(u.as_str()), cx));
        let mut lines = vec![];
        for (name, value) in [(tr("App name"), "TripView".to_string()), (tr("Redirect URI"), cloud::BACK.into()), (tr("Permissions"), cloud::SCOPES.join(" "))] {
            let inside = div().py_1().child(div().text_xs().text_color(look.soft).child(name)).child(div().child(value.clone()));
            lines.push(self.copyable(&format!("oauth {name}"), value, look, inside, cx));
        }
        div().child(self.input(tr("Address of Cloudreve"), &self.cloud.address, look))
            .child(div().pt_3().child(soft(tr("First, a server admin must add TripView under OAuth Apps in the Cloudreve dashboard, with the values below. Tap a value to copy it."))))
            .children(lines).children(form.map(|f| div().pt_1().flex().child(f)))
            .child(div().pt_3().child(soft(tr("Then enter the client ID and client secret shown by Cloudreve."))))
            .child(self.input(tr("Client ID"), &self.cloud.app, look)).child(self.input(tr("Client secret"), &self.cloud.secret, look))
            .child(div().pt_2().text_xs().child(soft(tr("You sign in through your browser. TripView never sees your password. If you do not use a device for 14 days, you may have to sign in again (the server admin can change this)."))))
            .when(asking, |e| e.child(div().pt_2().child(tr("Continue in your browser…"))))
    }
}
