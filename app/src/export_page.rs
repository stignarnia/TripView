//! In the settings: all the data into one zip, and such a zip taken in.
use super::*;
use crate::export::{self, Far, Found, Made};

/// What is going on with such a file, and what came of the last one.
#[derive(Default)]
pub(super) struct Moving { busy: Option<&'static str>, far: Far, /** And whether all went well. */ said: Option<(String, bool)>, pub found: Option<Found> }

fn megabytes(n: u64) -> String { format!("{} MB", stats_page::decimal(n as f64 / 1e6)) }
/// What came of an export, and what is missing from it and why.
fn told(m: &Made) -> (String, bool) {
    let mut out = vec![say("Exported: {}.", &[&megabytes(m.size)])];
    if let Some(e) = &m.unreached { out.push(say("Your server could not be reached ({}), so only what is on this device is in it.", &[e])) }
    if !m.years.is_empty() { out.push(say("Not in it, for they are not on this device: the trips of {}.", &[&m.years.join(", ")])) }
    if m.documents > 0 { out.push(say("Not in it, for they could not be found: {}.", &[&count(m.documents, "document")])) }
    if let Some(t) = m.troubles.first() { out.push(say("{} could not be read: {}", &[&count(m.troubles.len(), "file"), t])) }
    let all = m.unreached.is_none() && m.years.is_empty() && m.documents == 0 && m.troubles.is_empty();
    if all { out.push(tr("Nothing is missing.").into()) }
    (out.join(" "), all)
}

impl App_ {
    pub(super) fn moving_card(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let busy = self.moving.busy;
        let there = self.sync.server.is_some();
        let far = busy.filter(|b| *b == "out").map(|_| self.moving.far.now()).filter(|f| f.1 > 0).map(|(n, of)| say("Exporting: {} of {}", &[&n.to_string(), &of.to_string()]));
        let out = self.pill(Button::Stat("export".into()), &far.unwrap_or_else(|| tr(if busy == Some("out") { "Exporting…" } else { "Export" }).into()), false, look, |a, w, cx| a.export(w, cx), cx);
        let into = self.pill(Button::Stat("import".into()), tr(if busy == Some("in") { "Importing…" } else { "Import" }), false, look, |a, w, cx| a.import(w, cx), cx);
        let said = self.moving.said.clone().map(|(s, good)| div().pt_2().text_color(if good { rgb(0x16a34a) } else { rgba(ORANGE) }).child(s));
        div().child(div().text_color(look.soft).child(tr(if there { "Everything in one zip file: what is on this device, and what is only on your server. It is not encrypted, and your keys for the services are in it, but not the password of the server." } else { "Everything on this device in one zip file. It is not encrypted, and your keys for the services are in it." })))
            .child(div().pt_3().flex().gap_2().child(out).child(into)).children(said)
    }

    fn export(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.moving.busy.is_some() { return }
        let name = format!("TripView-{}.zip", jiff::ZonedDateTime::now().date());
        #[cfg(target_os = "android")]
        {
            // What an earlier one left, if it was only shared.
            for f in std::fs::read_dir(&self.folder).into_iter().flatten().flatten() { let n = f.file_name(); let n = n.to_string_lossy(); if n.starts_with("TripView-") && n.contains(".zip") { let _ = std::fs::remove_file(f.path()); } }
            self.export_to(self.folder.join(name), window, cx)
        }
        #[cfg(not(target_os = "android"))]
        {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            let to = cx.prompt_for_new_path(&home, Some(&name));
            cx.spawn_in(window, async move |this, cx| match to.await {
                Ok(Ok(Some(p))) => { let _ = this.update_in(cx, |a, w, cx| a.export_to(p, w, cx)); }
                Ok(Err(e)) => { let _ = this.update(cx, |a, cx| a.moved(Err(format!("{e:#}")), cx)); }
                _ => (),
            }).detach();
        }
    }
    pub(super) fn export_to(&mut self, to: PathBuf, window: &Window, cx: &mut Context<Self>) {
        let Some(store) = &mut self.store else { return };
        let now = jiff::ZonedDateTime::now();
        let local = match export::local(store, &self.folder, now.date()) { Ok(l) => l, Err(e) => return self.moved(Err(format!("{e:#}")), cx) };
        let (server, runtime, far) = (self.sync.server.clone(), self.runtime.clone(), Far::default());
        self.moving = Moving { busy: Some("out"), far: far.clone(), ..Default::default() };
        cx.notify();
        // How far it is, until it is done.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(400)).await;
            if !this.update(cx, |a, cx| { cx.notify(); a.moving.busy.is_some() }).unwrap_or(false) { break }
        }).detach();
        cx.spawn_in(window, async move |this, cx| {
            // Beside it first: half a file never has the good name.
            let part = to.with_extension("zip.part");
            let p = part.clone();
            let made = runtime.spawn(async move { export::write(server.as_ref(), local, &p, &far, now).await }).await.map_err(anyhow::Error::from).flatten();
            let done = cx.background_executor().spawn(async move {
                let made = made.and_then(|m| { std::fs::rename(&part, &to)?; Ok(m) }).inspect_err(|_| { let _ = std::fs::remove_file(&part); }).map_err(|e| format!("{e:#}"))?;
                // Among the downloads of the phone, where every app can take it from.
                #[cfg(target_os = "android")]
                if crate::download(&to)? { let _ = std::fs::remove_file(&to); return Ok((made, true)) }
                Ok((made, false))
            }).await;
            let _ = this.update(cx, |a, cx| {
                a.moved(done.map(|(m, among)| { let s = told(&m); if among { (format!("{} {}", s.0, tr("It is among the downloads, in the folder TripView.")), s.1) } else { s } }), cx)
            });
        }).detach();
    }
    fn moved(&mut self, said: Result<(String, bool), String>, cx: &mut Context<Self>) {
        self.moving.busy = None;
        self.moving.said = Some(said.unwrap_or_else(|e| { log::error!("export or import: {e}"); (say("That did not work: {}", &[&e]), false) }));
        cx.notify();
    }

    fn import(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.moving.busy.is_some() { return }
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            let said = match picked.await { Ok(Ok(Some(p))) => p.into_iter().next().ok_or_else(String::new), Ok(Err(e)) => Err(format!("{e:#}")), _ => return };
            let _ = this.update_in(cx, |a, w, cx| match said { Ok(p) => a.import_from(p, w, cx), Err(e) => a.moved(Err(e), cx) });
        }).detach();
    }
    /// Looks into it, and asks before anything of it is taken in.
    pub(super) fn import_from(&mut self, path: PathBuf, window: &Window, cx: &mut Context<Self>) {
        self.moving = Moving { busy: Some("in"), ..Default::default() };
        cx.notify();
        let looked = cx.background_spawn(async move { export::look(&path) });
        cx.spawn_in(window, async move |this, cx| {
            let found = looked.await;
            let _ = this.update_in(cx, |a, w, cx| match found {
                Ok(f) => { a.moving.busy = None; a.moving.found = Some(f); a.ask(Ask::Import, w, cx) }
                Err(e) => a.moved(Err(format!("{e:#}")), cx),
            });
        }).detach();
    }
    /// What is asked: what is in it, and how much of that is new here.
    pub(super) fn import_words(&self) -> Option<(String, String)> {
        let f = self.moving.found.as_ref()?;
        let news = self.store.as_ref().and_then(|s| export::news(s, f).ok()).unwrap_or(0);
        let what = [count(f.counts[0], "trip"), count(f.counts[1], "flight"), count(f.counts[2], "document")].join(", ");
        let mut note = vec![match f.made.as_deref().and_then(|m| jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", m).ok()) { Some(m) => say("Made on {} at {}: {}.", &[&date(m.date()), &m.strftime("%H:%M").to_string(), &what]), None => format!("{what}.") }, tr("Where something was changed or deleted here since then, that stays. All your devices get what is taken in.").to_string()];
        if let Some(t) = f.troubles.first() { note.push(say("{} could not be read: {}", &[&count(f.troubles.len(), "file"), t])) }
        Some((if news == 0 { tr("All of it is here already").to_string() } else { say("{} new or newer than here", &[&count(news, "record")]) }, note.join(" ")))
    }
    pub(super) fn import_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_ask(window, cx);
        let Some(found) = self.moving.found.take() else { return };
        self.moving.busy = Some("in");
        let folder = self.folder.join("files");
        // The documents first: a record without its document would be looked for elsewhere.
        let papers = cx.background_spawn(async move { let p = tripview_core::Files::open(folder).and_then(|f| export::documents(&found.path, &f)); (found, p) });
        cx.spawn_in(window, async move |this, cx| {
            let (found, papers) = papers.await;
            let _ = this.update_in(cx, |a, w, cx| {
                let Some(store) = &mut a.store else { return };
                let done = papers.and_then(|(n, bad)| Ok((export::take_in(store, &found.entries, jiff::ZonedDateTime::now().date())?, n, bad)));
                // Android gives a copy of the file that was chosen.
                if cfg!(target_os = "android") { let _ = std::fs::remove_file(&found.path); }
                if done.is_ok() { a.show_again(w, cx); a.heed_settings(); a.sync.dirty = true; a.sync_soon(w, cx) }
                a.moved(done.map(|(n, papers, bad)| {
                    let mut s = say("Imported: {} and {}.", &[&count(n, "record"), &count(papers, "document")]);
                    if let Some(b) = bad.first() { s = format!("{s} {}", say("{} could not be read: {}", &[&count(bad.len(), "file"), b])) }
                    (s, bad.is_empty())
                }).map_err(|e| format!("{e:#}")), cx)
            });
        }).detach();
    }
    /// `TRIP_SCRIPT=export:<file>` writes it, `TRIP_SCRIPT=import:<file>` asks and takes it in: the latter only on a copy of the data.
    pub(super) fn play_moving(&mut self, what: &str, file: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Settings { self.go(Page::Settings, window, cx) }
        self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y));
        if t > 3. && self.moving.busy.is_none() && self.moving.said.is_none() && self.ask.is_none() { if what == "export" { self.export_to(file.into(), window, cx) } else { self.import_from(file.into(), window, cx) } }
        if t > 9. && self.ask.is_some() { self.import_now(window, cx) }
        if t > 16. { cx.quit() }
    }
}
