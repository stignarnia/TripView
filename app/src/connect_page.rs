//! Two windows to connect a new device of the user's: the one that syncs shows a QR code and the secret in it, the other scans or pastes it. See `connect.rs`.
use super::*;
use crate::{cloud::App, connect::{self, Invite, Login}};
use serde_json::json;
use std::sync::Arc;

pub(super) struct Connecting {
    mine: Option<(Invite, Arc<Image>)>, making: bool, /** The other device has taken it. */ taken: bool, bad: Option<String>,
    pub field: Entity<Field>, joining: bool, refused: Option<String>,
    #[cfg(target_os = "linux")] eye: Option<crate::camera::Eye>,
    #[cfg(target_os = "linux")] seen: Option<Arc<RenderImage>>,
}
impl Connecting {
    pub fn new(cx: &mut Context<App_>) -> Self {
        Self { mine: None, making: false, taken: false, bad: None, field: cx.new(|cx| Field::new("", "", false, cx)), joining: false, refused: None, #[cfg(target_os = "linux")] eye: None, #[cfg(target_os = "linux")] seen: None }
    }
}
/// Where this device notes a secret that has to go, for the app may be closed before.
const NOTED: &str = "invite";
fn told(p: dav::Problem) -> String { if p.1.is_empty() { tr(p.0).into() } else { format!("{} ({})", tr(p.0), p.1) } }

impl App_ {
    // ── The device that syncs ────────────────────────────────────────────────
    pub(super) fn open_invite(&mut self, cx: &mut Context<Self>) {
        self.open_modal(modal::About::Invite, cx);
        if self.connect.taken || self.connect.mine.as_ref().is_none_or(|m| m.0.until <= jiff::Timestamp::now()) { self.new_invite(cx) }
    }
    /// Another secret. The one before is worth nothing from then on.
    fn new_invite(&mut self, cx: &mut Context<Self>) {
        let Some(server) = self.sync.server.clone().filter(|_| !self.connect.making) else { return };
        let old = self.store.as_ref().and_then(|s| s.here(NOTED).ok().flatten()).filter(|f| !f.is_empty());
        (self.connect.mine, self.connect.making, self.connect.taken, self.connect.bad) = (None, true, false, None);
        cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let done = runtime.spawn(async move {
                if let Some(f) = old { connect::withdraw(&server, &f).await? }
                let i = connect::invite(&server, jiff::Timestamp::now()).await?;
                let p = connect::picture(&i.code).map_err(|e| dav::Problem("Could not create the QR code.", e.to_string()))?;
                Ok::<_, dav::Problem>((i, p))
            }).await;
            let file = this.update(cx, |a, cx| {
                a.connect.making = false; cx.notify();
                match done {
                    Ok(Ok((i, p))) => {
                        let file = i.file.clone();
                        if let Some(s) = &a.store { for (k, v) in [(NOTED, file.as_str()), ("together", "yes")] { if let Err(e) = s.set_here(k, v) { log::error!("{e:#}") } } }
                        a.connect.mine = Some((i, Arc::new(Image::from_bytes(ImageFormat::Png, p)))); Some(file)
                    }
                    Ok(Err(p)) => { a.connect.bad = Some(told(p)); None }
                    Err(e) => { a.connect.bad = Some(e.to_string()); None }
                }
            });
            // While it is shown: whether the other device has it. And after its time it goes.
            let Ok(Some(file)) = file else { return };
            loop {
                cx.background_executor().timer(Duration::from_secs(3)).await;
                let Ok(Some((server, over, shown))) = this.update(cx, |a, _| {
                    let i = &a.connect.mine.as_ref().filter(|m| m.0.file == file && !a.connect.taken)?.0;
                    Some((a.sync.server.clone()?, i.until <= jiff::Timestamp::now(), a.modals.open == Some(modal::About::Invite)))
                }) else { return };
                if over { let _ = this.update(cx, |a, cx| { a.connect.mine = None; a.end_invite(cx); cx.notify() }); return }
                if !shown { continue }
                let f = file.clone();
                if let Ok(Ok(None)) = runtime.spawn(async move { server.read(&f).await }).await { let _ = this.update(cx, |a, cx| { a.connect.taken = true; if let Some(s) = &a.store { let _ = s.set_here(NOTED, ""); } cx.notify() }); return }
            }
        }).detach();
    }
    /// A secret of before that nobody took, once nothing shows it any more.
    pub(super) fn end_invite(&mut self, cx: &mut Context<Self>) {
        if self.connect.mine.is_some() || self.connect.making { return }
        let (Some(server), Some(file)) = (self.sync.server.clone(), self.store.as_ref().and_then(|s| s.here(NOTED).ok().flatten()).filter(|f| !f.is_empty())) else { return };
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let f = file.clone();
            match runtime.spawn(async move { connect::withdraw(&server, &f).await }).await {
                Ok(Ok(())) => { let _ = this.update(cx, |a, _| if let Some(s) = &a.store && s.here(NOTED).ok().flatten().as_ref() == Some(&file) { let _ = s.set_here(NOTED, ""); }); }
                Ok(Err(p)) => log::warn!("an old secret: {} {}", p.0, p.1),
                Err(e) => log::warn!("an old secret: {e}"),
            }
        }).detach();
    }
    pub(super) fn invite_window(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        if self.connect.taken { return vec![div().py_6().text_center().font_weight(FontWeight::BOLD).text_color(rgb(0x16a34a)).child(tr("Device connected. This QR code can no longer be used.")).into_any_element(), self.again(look, cx)] }
        let mut out = vec![soft(tr("On the new device, go to Settings > Sync > Connect to another device. Scan this QR code or paste the key.")).into_any_element()];
        let Some((i, p)) = self.connect.mine.clone() else {
            let bad = self.connect.bad.clone();
            out.push(div().h(px(280.)).flex().items_center().justify_center().text_center().text_color(if bad.is_some() { rgb(0xe11d48).into() } else { look.soft }).child(bad.clone().unwrap_or_else(|| tr("Creating QR code…").into())).into_any_element());
            if bad.is_some() { out.push(self.again(look, cx)) }
            return out
        };
        out.push(div().py_4().flex().justify_center().child(div().rounded(px(16.)).overflow_hidden().bg(white()).p_2().child(img(p).size(px(264.)))).into_any_element());
        let inside = div().py_1().text_xs().child(i.code.clone());
        out.push(self.copyable("the secret", i.code, look, inside, cx));
        let until = i.until.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string();
        out.push(div().pt_2().child(soft(&say("Expires at {}. Works once. Do not share it: it gives full access to your trips.", &[&until]))).into_any_element());
        if self.sync.server.as_ref().is_some_and(|s| s.cloud().is_none()) { out.push(div().pt_2().text_sm().text_color(rgba(ORANGE)).child(tr("With WebDAV, this QR code contains your server password. Do not share it, even after it expires.")).into_any_element()) }
        out.push(self.again(look, cx));
        out
    }
    fn again(&mut self, look: Look, cx: &mut Context<Self>) -> AnyElement { div().pt_3().flex().justify_center().child(self.pill(Button::Stat("new secret".into()), tr("Generate new code"), false, look, |a, _, cx| a.new_invite(cx), cx)).into_any_element() }

    // ── The new device ───────────────────────────────────────────────────────
    pub(super) fn open_join(&mut self, cx: &mut Context<Self>) {
        self.connect.refused = None; self.connect.field.update(cx, |f, cx| f.set("", cx));
        self.open_modal(modal::About::Join, cx);
    }
    /// The camera goes off with its window.
    pub(super) fn close_eye(&mut self) { #[cfg(target_os = "linux")] { self.connect.eye = None; self.connect.seen = None; } }
    #[cfg(target_os = "android")]
    fn scan(&mut self, window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| if let Some(t) = crate::camera::scan(tr("Scan the QR code on the other device")).await { let _ = this.update_in(cx, |a, w, cx| a.join(t, w, cx)); }).detach();
    }
    /// A guest in the browser connects no device.
    #[cfg(target_family = "wasm")]
    fn scan(&mut self, _: &Window, _: &mut Context<Self>) {}
    #[cfg(target_os = "linux")]
    fn scan(&mut self, window: &Window, cx: &mut Context<Self>) {
        use crate::camera::Seen;
        if self.connect.eye.is_some() { self.close_eye(); return cx.notify() }
        self.connect.refused = None;
        // One picture waits at most: the page may be slower than the camera.
        let (to, mut from) = tokio::sync::mpsc::channel(2);
        self.connect.eye = Some(crate::camera::look(move |s| if matches!(s, Seen::Picture(_)) { let _ = to.try_send(s); } else { let _ = to.blocking_send(s); }));
        cx.notify();
        cx.spawn_in(window, async move |this, cx| while let Some(s) = from.recv().await {
            let more = this.update_in(cx, |a, w, cx| {
                if a.connect.eye.is_none() { return false }
                cx.notify();
                match s {
                    Seen::Picture(p) => { if let Some(old) = a.connect.seen.replace(Arc::new(RenderImage::new(vec![image::Frame::new(p)]))) { cx.drop_image(old, Some(w)) } true }
                    Seen::Secret(t) => { a.close_eye(); a.join(t, w, cx); false }
                    Seen::Failed(e) => { a.close_eye(); a.connect.refused = Some(say("Camera error: {}", &[&e])); false }
                }
            });
            if !more.unwrap_or(false) { break }
        }).detach();
    }
    pub(super) fn join(&mut self, code: String, window: &Window, cx: &mut Context<Self>) {
        if self.connect.joining { return }
        (self.connect.joining, self.connect.refused) = (true, None); cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let done = match runtime.spawn(async move { connect::join(&code, jiff::Timestamp::now()).await }).await { Ok(Ok(x)) => Ok(x), Ok(Err(p)) => Err(told(p)), Err(e) => Err(e.to_string()) };
            // First into the keyring: what is not in there would be lost at the next start.
            let done = match done {
                Err(e) => Err(e),
                Ok((l, s)) => {
                    let (at, name, secret) = match &l { Login::Dav { address, user, password } => (address.clone(), user.clone(), password.clone().into_bytes()), Login::Cloud { address, app: App { id, secret }, refresh } => (format!("{address}#cloudreve"), id.clone(), json!({ "secret": secret, "refresh": refresh }).to_string().into_bytes()) };
                    let Ok(write) = cx.update(|_, cx| cx.write_credentials(&at, &name, &secret)) else { return };
                    write.await.map(|()| (l, s)).map_err(|e| say("Could not save the password in the keyring: {}", &[&format!("{e:#}")]))
                }
            };
            let _ = this.update_in(cx, |a, w, cx| {
                a.connect.joining = false; cx.notify();
                let (l, s) = match done { Ok(x) => x, Err(e) => { a.connect.refused = Some(e); return } };
                let here = match &l { Login::Dav { address, user, .. } => [("dav_address", address.clone()), ("dav_user", user.clone())], Login::Cloud { address, app, .. } => [("cloud_address", address.clone()), ("cloud_app", app.id.clone())] };
                if let Some(st) = &a.store { for (k, v) in here.iter().map(|x| (x.0, x.1.as_str())).chain([("together", "yes")]) { if let Err(e) = st.set_here(k, v) { a.connect.refused = Some(format!("{e:#}")); return } } }
                a.cloud.on = s.cloud().is_some();
                match l {
                    Login::Dav { address, user, password } => for (f, t) in [(&a.address, address), (&a.user, user), (&a.password, password)] { f.update(cx, |f, cx| f.set(&t, cx)) },
                    Login::Cloud { address, app, .. } => for (f, t) in [(&a.cloud.address, address), (&a.cloud.app, app.id)] { f.update(cx, |f, cx| f.set(&t, cx)) },
                }
                a.sync = Sync { server: Some(s), dirty: true, busy: a.sync.busy, ..Default::default() };
                a.cloud.assistants = Default::default();
                a.close_modal(cx); a.sync_now(w, cx); a.hear(w, cx);
                a.say_so(tr("Connected. Syncing your trips…"), cx);
            });
        }).detach();
    }
    pub(super) fn join_window(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let mut out = vec![soft(tr("On a device that is already synced, go to Settings > Sync > Connect a new device. Scan the QR code or paste the key.")).into_any_element()];
        #[cfg(target_os = "linux")]
        let (on, seen) = (self.connect.eye.is_some(), self.connect.seen.clone());
        #[cfg(not(target_os = "linux"))]
        let (on, seen) = (false, None::<Arc<RenderImage>>);
        if on { out.push(div().pt_4().flex().justify_center().child(div().w(px(360.)).h(px(270.)).rounded(px(16.)).overflow_hidden().bg(gpui::black()).flex().items_center().justify_center().text_color(white()).map(|d| match seen { Some(p) => d.child(img(p).size_full().object_fit(ObjectFit::Cover)), None => d.child(tr("Starting camera…")) })).into_any_element()) }
        if crate::camera::can_scan() { out.push(div().pt_4().flex().justify_center().child(self.pill(Button::Stat("scan".into()), tr(if on { "Turn off camera" } else { "Scan QR code" }), !on, look, |a, w, cx| a.scan(w, cx), cx)).into_any_element()); }
        let busy = self.connect.joining;
        out.push(self.input(tr(if crate::camera::can_scan() { "Or paste the key" } else { "Key" }), &self.connect.field, look).pt_4().into_any_element());
        out.push(div().pt_3().flex().justify_center().child(self.pill(Button::Stat("join".into()), tr(if busy { "Connecting…" } else { "Connect" }), false, look, |a, w, cx| { let t = a.connect.field.read(cx).text().to_string(); a.join(t, w, cx) }, cx)).into_any_element());
        if let Some(e) = self.connect.refused.clone() { out.push(div().pt_3().text_sm().text_center().text_color(rgb(0xe11d48)).child(e).into_any_element()) }
        out
    }
}
