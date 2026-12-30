//! What lies on the server and not here: it is fetched when it is opened, and taken away again when the user wants room.
use super::*;
use crate::data::Year;

/// What is being fetched, and what did not come, and when.
#[derive(Default)]
pub(super) struct Fetching { files: BTreeSet<String>, bad: BTreeMap<String, Instant>, /** To be opened once it is here. */ open: Option<String>, freeing: bool }

impl App_ {
    /// Fetches what the page needs and this device lacks: a trip that is over, and the documents and tracks that belong to it.
    pub(super) fn bring_what_is_shown(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.script.is_some() { return }
        let Ok(d) = &self.data else { return };
        let mut parcels: Vec<String> = vec![];
        let files = match &self.page {
            Page::Trip(t) => { parcels.extend(d.trip(t).and_then(|t| t.away.clone())); d.files_away(t) }
            Page::Item(i) => d.files_away(i),
            Page::Airport(p) | Page::Board(p) => { if let Some(a) = d.airport(p) { let m = tripview_core::parcels::looked(a.code, self.today); if self.looked_away(a.code).contains(&m) { parcels.push(m) } } d.files_away(&crate::floors::id(p)) }
            _ => vec![],
        };
        self.bring(parcels, window, cx);
        self.fetch_files(files, window, cx);
    }
    /// The months of an airport whose flights were looked at on another device, and are not here.
    pub(super) fn looked_away(&self, airport: &str) -> Vec<String> {
        let (Some(s), Some(server)) = (&self.store, &self.sync.server) else { return vec![] };
        let (seen, held) = (sync::Seen::load(s, server.url()).unwrap_or_default(), s.held().unwrap_or_default());
        let begin = format!("{airport}-"); seen.there.iter().filter(|p| p.starts_with(&begin) && !held.contains(*p)).cloned().collect()
    }
    /// From now on this device holds these parcels: they come with the next round, which begins at once.
    pub(super) fn bring(&mut self, parcels: Vec<String>, window: &Window, cx: &mut Context<Self>) {
        let Some(s) = &self.store else { return };
        if parcels.is_empty() || self.sync.server.is_none() { return }
        for p in &parcels { if let Err(e) = s.hold(p) { log::error!("{p}: {e:#}"); return } }
        self.sync.more = true;
        self.sync_now(window, cx);
        cx.notify();
    }
    pub(super) fn fetch_files(&mut self, ids: Vec<String>, window: &Window, cx: &mut Context<Self>) {
        let Some(server) = self.sync.server.clone() else { return };
        let ids: Vec<String> = ids.into_iter().filter(|i| !self.fetching.files.contains(i) && self.fetching.bad.get(i).is_none_or(|t| t.elapsed() > Duration::from_secs(60))).collect();
        if ids.is_empty() { return }
        self.fetching.files.extend(ids.iter().cloned());
        let (runtime, folder) = (self.runtime.clone(), self.folder.join("files"));
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let all = ids.clone();
            let got = runtime.spawn(async move { Ok::<_, anyhow::Error>(sync::fetch(&server, &tripview_core::Files::open(folder)?, &all).await) }).await.map_err(anyhow::Error::from).flatten();
            let _ = this.update_in(cx, |a, window, cx| {
                for i in &ids { a.fetching.files.remove(i); a.fetching.bad.remove(i); }
                let came = match got { Ok((n, bad)) => { for t in bad { log::warn!("{}: {}", t.file, t.why); a.fetching.bad.insert(t.file, Instant::now()); } n } Err(e) => { log::warn!("documents: {e:#}"); a.fetching.bad.extend(ids.iter().map(|i| (i.clone(), Instant::now()))); 0 } };
                if came > 0 { a.show_again(window, cx); if matches!(a.page, Page::Item(_)) && a.shown.track.is_none() { a.open_track(); a.chart_map(window, cx) } }
                if let Some(o) = a.fetching.open.take_if(|o| ids.contains(o)) {
                    if a.fetching.bad.contains_key(&o) { a.say_so(tr("This document is on the server, which cannot be reached now."), cx) } else { a.open_paper(&o, window, cx) }
                }
                cx.notify();
            });
        }).detach();
    }
    /// Opens a document in the program the system has for it, and fetches it first if it is not here.
    pub(super) fn open_paper(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        match d.open(id) {
            Ok(Some(p)) => cx.open_with_system(&p),
            Ok(None) if self.sync.server.is_some() => { self.fetching.bad.remove(id); self.fetching.open = Some(id.into()); self.fetch_files(vec![id.into()], window, cx) }
            Ok(None) => self.say_so(tr("This document is not on this device."), cx),
            Err(e) => log::error!("{e:#}"),
        }
    }
    /// `TRIP_SWEEP=list` says what lies on the server and serves nobody, and `TRIP_SWEEP=yes` takes it away. Only from a device that holds everything.
    pub(super) fn sweep(&self, server: dav::Server) {
        let (Ok(how), Some(s)) = (std::env::var("TRIP_SWEEP"), &self.store) else { return };
        let whole = s.keeps_all().unwrap_or(false) && sync::here(s).is_ok_and(|h| sync::Seen::load(s, server.url()).is_ok_and(|x| x.there.iter().all(|p| p == "now" || h.contains(p))));
        if !whole { return eprintln!("sweep: this device does not hold everything") }
        let documents = s.all("file").unwrap_or_default().into_iter().map(|r| r.id).collect();
        self.runtime.spawn(async move {
            match sync::litter(&server, &documents, jiff::Timestamp::now()).await {
                Ok(all) => { for (path, size, why) in &all { eprintln!("sweep: {path} ({size} bytes): {why}"); if how == "yes" && !why.starts_with("KEPT") { eprintln!("  taken away: {:?}", server.remove(path).await) } } eprintln!("sweep: {} in all", all.len()) }
                Err(p) => eprintln!("sweep: {} {}", p.0, p.1),
            }
        });
    }
    pub(super) fn is_coming(&self, file: &str) -> bool { self.fetching.files.contains(file) }

    /// In place of a trip that is still on the server.
    pub(super) fn away_trip(&mut self, year: &str, dates: String, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let bad = self.sync.server.is_none() || self.sync.bad.is_some() && !self.sync.busy;
        let text = if bad { say("This trip is on your server, with the rest of {}. The server cannot be reached now.", &[year]) } else { say("Fetching {} from your server…", &[year]) };
        let y = year.to_string();
        let again = bad.then(|| self.pill(Button::Stat("fetch year".into()), tr("Try again"), true, look, move |a, w, cx| a.bring(vec![y.clone()], w, cx), cx));
        vec![self.come(0, div().px_1().text_color(look.soft).text_sm().child(dates)), self.come(1, card(look).p_4().flex().flex_col().gap_3().text_sm().child(text).children(again.map(|p| div().flex().child(p))))]
    }
    /// Says which years are not here, and fetches them.
    pub(super) fn years_away(&mut self, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let mut all: Vec<String> = self.data.as_ref().ok()?.years.iter().map(|y: &Year| y.year.clone()).collect(); all.sort();
        if all.is_empty() { return None }
        let held = self.store.as_ref().and_then(|s| s.held().ok()).unwrap_or_default();
        let coming = self.sync.busy && all.iter().all(|y| held.contains(y));
        let text = say(if coming { "Fetching from your server: {}" } else { "On your server and not on this device: {}" }, &[&all.join(", ")]);
        let go = (!coming).then(|| self.pill(Button::Stat("fetch years".into()), tr("Fetch them"), true, look, move |a, w, cx| a.bring(all.clone(), w, cx), cx));
        Some(card(look).p_3().flex().items_center().gap_3().text_sm().child(div().flex_1().min_w_0().child(text)).children(go))
    }

    /// In the settings: whether this device keeps everything, and a button that makes room.
    pub(super) fn keeping(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let all = self.store.as_ref().is_some_and(|s| s.keeps_all().unwrap_or(false));
        let which = self.choice(vec![("Everything", all), ("Only what I open", !all)], look, |a, i, w, cx| {
            if let Some(s) = &a.store && let Err(e) = s.keep_all(i == 0) { log::error!("{e:#}") }
            (a.sync.looked, a.sync.more) = (None, true); a.sync_now(w, cx); cx.notify()
        }, cx);
        let free = (!all).then(|| { let busy = self.fetching.freeing; self.pill(Button::Stat("make room".into()), tr(if busy { "Making room…" } else { "Make room" }), false, look, |a, w, cx| a.make_room(w, cx), cx) });
        div().pt_4().child(div().pb_2().text_color(look.soft).child(tr("What this device keeps. Trips to come are always here. Past years and their documents can stay on the server, and come when you open them."))).child(which)
            .children(free.map(|f| div().pt_3().flex().items_center().justify_between().gap_2().child(div().flex_1().min_w_0().text_color(look.soft).child(tr("Takes past years off this device, but only what the server has in full."))).child(f)))
    }
    fn make_room(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.fetching.freeing || self.script.is_some() { return }
        let Some(server) = self.sync.server.clone() else { return self.say_so(tr("Your devices do not meet yet: enter a server in the settings."), cx) };
        if self.sync.busy || self.sync.dirty { self.sync_now(window, cx); return self.say_so(tr("Your devices are meeting now. Try again in a moment."), cx) }
        let (folder, today) = (self.folder.join("files"), sync::today());
        let shared = server.is_shared();
        let Some(s) = &mut self.store else { return };
        let list = match tripview_core::Files::open(folder.clone()).and_then(|f| sync::leaving(s, &f, shared, today)) { Ok(l) => l, Err(e) => { log::error!("making room: {e:#}"); return } };
        self.fetching.freeing = true;
        let (runtime, url) = (self.runtime.clone(), server.url().to_string());
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let sure = runtime.spawn(async move { sync::verify(&server, list).await }).await;
            let _ = this.update_in(cx, |a, window, cx| {
                a.fetching.freeing = false;
                let Some(s) = &mut a.store else { return };
                let done = match sure { Ok(Ok(l)) => tripview_core::Files::open(folder).and_then(|f| sync::free(s, &f, &url, shared, l, today)).map_err(|e| format!("{e:#}")), Ok(Err(p)) => Err(format!("{} {}", tr(p.0), p.1)), Err(e) => Err(e.to_string()) };
                match done {
                    Ok(bytes) => { a.show_again(window, cx); a.say_so(&say("Room made: {} MB of documents, and the years they belong to.", &[&format!("{:.1}", bytes as f64 / 1e6)]), cx) }
                    Err(e) => a.say_so(&say("That did not work: {}", &[e.trim()]), cx),
                }
                cx.notify();
            });
        }).detach();
    }
}
