use super::*;

pub(super) fn listening_key(key: &Entity<Field>, window: &mut Window, cx: &mut Context<App_>) -> Subscription {
    cx.subscribe_in(key, window, |a, _, e: &Said, w, cx| match e { Said::Enter => a.check_key(w, cx), Said::Escape => { w.focus(&a.focus, cx); cx.notify() } _ => {} })
}
/// Says it on the desktop, for when the app is behind other windows.
pub(super) fn tell(title: String, text: String) {
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || if let Err(e) = notify_rust::Notification::new().appname("TripView").summary(&title).body(&text).show() { log::warn!("a notification: {e}") });
    #[cfg(not(target_os = "linux"))]
    let _ = (title, text);
}

impl App_ {
    /// Two arrows in a ring: they go round while the devices meet, always to the end of a turn, and are red when that failed.
    pub(super) fn meeting(&mut self, level: f32, look: Look, window: &Window) -> Svg {
        let angle = self.turning.map_or(0., |t| {
            let turns = t.elapsed().as_secs_f32() / 0.9;
            // The last turn ends where it began.
            if !self.sync.busy && self.round.is_none() && turns.fract() > 0.9 || turns > 140. { self.turning = None; 0. } else { window.request_animation_frame(); -turns.fract() * std::f32::consts::TAU }
        });
        let colour = if self.sync.bad.is_some() { rgb(0xe11d48).into() } else { look.soft };
        icon("sync", 22., mix_h(colour, rgba(ORANGE).into(), level.max(0.))).with_transformation(Transformation::rotate(radians(angle)))
    }
    /// Pressed: the devices meet now, and then every service is asked, without waiting for its turn.
    pub(super) fn meet(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.round.is_some() || self.script.is_some() { return }
        self.round = Some(Round { since: Instant::now(), met: false, alone: false, troubles: vec![] });
        // What failed before is tried again.
        self.live.rest.clear(); self.shown.rest.clear(); self.follow.next.clear(); self.live.sought = None;
        self.turning.get_or_insert(Instant::now());
        self.sync_now(window, cx);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            if !this.update_in(cx, |a, w, cx| a.go_round(w, cx)).unwrap_or(false) { break }
        }).detach();
    }
    /// One step of it. False once all is asked.
    pub(super) fn go_round(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(r) = &mut self.round else { return false };
        let long = r.since.elapsed() > Duration::from_secs(120);
        if self.sync.busy && !r.met && !long { return true }
        if !r.met {
            r.met = true;
            r.alone = self.sync.server.is_none() || self.sync.good.as_ref().is_none_or(|g| g.0 < r.since);
            if self.sync.server.is_none() { r.troubles.push(tr("Sync is not set up. Add a server in Settings.").into()) } else if let Some(b) = &self.sync.bad { r.troubles.push(b.clone()) }
            // The archive takes minutes for each flight: it goes on by itself.
            self.dig(window, cx);
        }
        self.keep_following(window, cx); self.watch_flights(window, cx); self.watch_plane(cx); self.watch_track(window, cx); self.find_places(window, cx); self.look_at_the_sky(window, cx); self.look_at_money(window, cx); self.look_at_lists(window, cx); self.look_for_ways(window, cx); self.look_at_the_board(cx); self.look_at_the_flight(window, cx); self.look_for_delays(window, cx);
        let waits = self.shown.found.is_some_and(|t| t.elapsed() < Duration::from_secs(3));
        if (self.follow.busy || self.live.busy || self.live.seeking || self.shown.busy || self.shown.finding || self.shown.sky || self.shown.money || self.shown.bags || self.delays.busy || self.boards_busy() || waits) && !long { return true }
        let mut said = self.round.take().map(|r| r.troubles).unwrap_or_default();
        said.extend(self.not_asked());
        said.dedup();
        let text = if said.is_empty() { tr("Everything is up to date.").to_string() } else { format!("{}\n{}", tr("Updated, except:"), said.join("\n")) };
        self.say_so(&text, cx);
        false
    }
    /// The services that have a key, are not resting and have questions left: they share the work.
    fn in_service(&self, d: &Data, now: jiff::Timestamp) -> Vec<&'static live::Shop> {
        let month = jiff::ZonedDateTime::now().strftime("%Y-%m").to_string();
        // A minute's rest, while another device asks, does not hand its share to others.
        let out = |s: &live::Shop| self.live.rest.iter().any(|r| r.0 == s.name && r.1 > Instant::now() + Duration::from_secs(60)) || { let (n, of) = d.spent(s, &month, now); n + s.cost > of };
        self.live.keys.iter().map(|k| k.shop()).filter(|s| !out(s)).collect()
    }
    /// Flights of these days that nobody could be asked about: without a key, or with nothing left this month.
    pub(super) fn not_asked(&self) -> Option<String> {
        let (d, now) = (self.data.as_ref().ok()?, jiff::Timestamp::now());
        if self.live.keys.is_empty() { return d.to_ask(now, &live::SHOPS[1], &[], true).map(|_| tr("Flights: no API key in Settings.").into()) }
        let on = self.in_service(d, now);
        self.live.keys.iter().find(|k| !self.live.rest.iter().any(|r| r.0 == k.shop().name) && d.to_ask(now, k.shop(), &on, true).is_some()).map(|k| { match d.told(k.shop(), now) {
            Some((left, of, ..)) => say("Flights: {} not used, {} of {} requests left.", &[k.shop().name, &left.to_string(), &of.to_string()]),
            None => say("Flights: {} not used, TripView's own request limit was reached.", &[k.shop().name]) } })
    }
    pub(super) fn trouble(&mut self, text: String) { if let Some(r) = &mut self.round { r.troubles.push(text) } }
    /// Another device may know the answer already: only right after hearing from them, and not at all while the server cannot be reached, unless the user asks for it.
    pub(super) fn may_ask(&self) -> bool {
        if let Some(r) = &self.round { return r.met }
        let synced = self.sync.server.is_some() || self.store.as_ref().and_then(|s| s.here("dav_address").ok().flatten()).is_some_and(|a| !a.is_empty());
        !synced || !self.sync.busy && self.sync.good.as_ref().is_some_and(|g| g.0.elapsed() <= Duration::from_secs(90))
    }
    /// Where a question is marked as taken, and by whom. Nowhere if the user asks without the server.
    pub(super) fn met(&self) -> Option<(dav::Server, String)> { if self.round.as_ref().is_some_and(|r| r.alone) { return None } self.sync.server.clone().zip(self.store.as_ref().map(|s| s.device().to_string())) }

    /// Takes in what the other devices changed, and sends what changed here.
    pub(super) fn sync_now(&mut self, window: &Window, cx: &mut Context<Self>) {
        // A tour for photographs meets nobody. While busy, what is new waits for the end of this round.
        if self.sync.busy || self.script.is_some() { return }
        let (Some(server), Some(store)) = (self.sync.server.clone(), &mut self.store) else { return };
        let (url, shared) = (server.url().to_string(), server.is_shared());
        let today = sync::today();
        // At the start, when the user asks, and every ten minutes, more is looked at than what changes all the time.
        let look = self.round.is_some() || self.sync.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(600));
        let want = match sync::want(store, &url, look || self.sync.dirty, today) { Ok(w) => w, Err(e) => { log::error!("sync: {e:#}"); return } };
        (self.sync.busy, self.sync.tried) = (true, Some(Instant::now()));
        self.turning.get_or_insert(Instant::now());
        if self.page == Page::Settings { cx.notify() }
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let off = |e: crate::system::JoinError| dav::Problem("Could not reach the server.", e.to_string());
            let pulled = { let s = server.clone(); runtime.spawn(async move { sync::pull(&s, want).await }).await.unwrap_or_else(|e| Err(off(e))) };
            // Forgotten or changed on the way: this round is for nothing.
            let still = |a: &Self| a.sync.server.as_ref().is_some_and(|s| s.url() == url);
            let next = this.update_in(cx, |a, w, cx| -> anyhow::Result<Option<(sync::Pack, tripview_core::Files)>> {
                if !still(a) { return Ok(None) }
                let mut pulled = pulled.map_err(|p| anyhow::anyhow!("{} {}", tr(p.0), p.1))?;
                let left = std::mem::take(&mut pulled.changes);
                let folder = a.folder.clone();
                let Some(store) = &mut a.store else { return Ok(None) };
                let quiet = pulled.quiet(&sync::Seen::load(store, &url)?);
                a.sync.devices = pulled.devices(store.device());
                let taken = sync::take_in(store, &url, pulled, today)?;
                a.sync.bad = taken.troubles.first().map(|t| say("Could not sync {}: {}", &[&t.file, &t.why]));
                if !taken.changed.is_empty() || taken.opened {
                    a.show_again(w, cx); a.bring_what_is_shown(w, cx);
                    a.heed_settings();
                }
                if !taken.back.is_empty() { a.say_so(tr("A deleted trip was restored because it was edited on another device."), cx) }
                if taken.more { a.sync.more = true }
                a.do_changes(left, w, cx);
                if quiet && !look && !a.sync.dirty && taken.changed.is_empty() { return Ok(None) }
                let Some(store) = &mut a.store else { return Ok(None) };
                if let Ok(d) = &a.data && a.sync.bad.is_none() { crate::years::keep(store, d, &sync::here(store)?, today)? }
                let pack = sync::pack(store, &url, shared, look, today)?;
                a.sync.dirty = false;
                Ok(Some((pack, tripview_core::Files::open(folder.join("files"))?)))
            });
            let done = match next {
                Err(_) => return, // the window is closed
                Ok(Err(e)) => Err(format!("{e:#}")),
                Ok(Ok(None)) => Ok(None),
                Ok(Ok(Some((pack, files)))) => { let s = server.clone(); runtime.spawn(async move { sync::push(&s, pack, &files).await }).await.unwrap_or_else(|e| Err(off(e))).map(Some).map_err(|p| format!("{} {}", tr(p.0), p.1)) }
            };
            let _ = this.update_in(cx, |a, w, cx| {
                a.sync.busy = false;
                a.keep_login(w, cx);
                if !still(a) { return a.sync_now(w, cx) }
                let again = a.sync.dirty; // changed while we were talking
                match done.and_then(|s| match (s, &a.store) { (Some(s), Some(store)) => sync::sent(store, &url, &s).map(|_| Some(s)).map_err(|e| format!("{e:#}")), _ => Ok(None) }) {
                    Ok(s) => {
                        if look {
                            a.sync.looked = Some(Instant::now());
                            let s = server.clone(); a.runtime.spawn(async move { if let Err(e) = sync::tidy(&s, jiff::Timestamp::now()).await { log::warn!("old questions: {e:?}") } });
                        }
                        a.sync.good = Some((Instant::now(), jiff::ZonedDateTime::now().strftime("%H:%M").to_string()));
                        if let Some(s) = s {
                            // Documents that failed, or are still on their way from another device, are looked for again next time.
                            if !s.troubles.is_empty() || s.awaited > 0 { a.sync.dirty = true }
                            if s.again { (a.sync.dirty, a.sync.more) = (true, true) }
                            if let Some(t) = s.troubles.first() { a.sync.bad = Some(say("Could not sync {}: {}", &[&t.file, &t.why])) }
                            if s.files_down > 0 { a.show_again(w, cx) }
                        }
                        let old: Vec<String> = a.sync.taken.extract_if(.., |t| t.1.elapsed().as_secs() as i64 > sync::PATIENCE).map(|t| t.0).collect();
                        if !old.is_empty() { let s = server.clone(); a.runtime.spawn(async move { for p in old { if let Err(e) = s.remove(&p).await { log::warn!("a question taken: {e:?}") } } }); }
                        // Something was opened, or told by the server, while this round went on: it is not in it.
                        let more = std::mem::take(&mut a.sync.more);
                        if more { a.sync.dirty = true }
                        if again || more { a.sync_soon(w, cx) }
                        a.clear_changes(&server, again, cx);
                        a.tend(w, cx);
                        a.end_invite(cx);
                    }
                    Err(e) => { log::warn!("sync: {e}"); a.sync.dirty = true; a.sync.bad = Some(e.trim().into()) }
                }
                if a.page == Page::Settings { cx.notify() }
            });
        }).detach();
    }

    /// The language and the units, which may have come from another device or out of a file.
    pub(super) fn heed_settings(&self) {
        let Ok(d) = &self.data else { return };
        if let Some(l) = d.get("setting:language").and_then(|r| by_code(r.text("value")?)) { speak(l) }
        use_miles(d.get("setting:distances").and_then(|r| r.text("value")) == Some("miles"));
        use_fahrenheit(d.get(weather::DEGREES).and_then(|r| r.text("value")) == Some("F"));
    }
    /// Reads everything again, and shows the page as it is now.
    pub(super) fn show_again(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(s) = &self.store else { return };
        self.data = Data::from(s, self.folder.clone()).map_err(|e| format!("{e:#}"));
        self.counts = Self::counted(&self.data, self.today);
        self.chosen.forget();
        self.look_for(cx);
        self.take_keys(cx);
        if let Ok(d) = &self.data {
            let there = |p: &Page| match p { Page::Trip(t) => d.trip(t).is_some(), Page::Person(p) | Page::Item(p) | Page::Pass(p) | Page::Edit(p) => d.get(p).is_some(), Page::Way(w) => !d.way(w).is_empty(), _ => true };
            self.past.retain(|p| there(&p.0));
            if !there(&self.page) { let (page, at) = self.past.pop().unwrap_or((Page::Trips, Point::default())); return self.enter(page, at, window, cx) }
        }
        self.marks(window);
        self.pins_at = vec![None; self.pins.len()];
        self.labels(cx); self.draw_arcs(9., cx);
        cx.notify();
    }

    /// Changes the data, says so, and offers to undo it.
    /// What was done, and for a while the way back.
    pub(super) fn say_done(&mut self, text: String, undo: Vec<Step>, cx: &mut Context<Self>) {
        self.toast = Some(Toast { text, undo, since: Instant::now() });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(9)).await;
            let _ = this.update(cx, |a, cx| if a.toast.as_ref().is_some_and(|t| t.since.elapsed() >= Duration::from_secs(9)) { a.toast = None; cx.notify() });
        }).detach();
    }
    pub(super) fn change(&mut self, text: String, steps: Vec<Step>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &mut self.store else { return };
        if steps.is_empty() { return }
        // What was open may become one with another of the same: then that is shown.
        let open = if let (Page::Item(i), Ok(d)) = (&self.page, &self.data) && steps.contains(&Step::Delete(i.clone())) { d.get(i).cloned() } else { None };
        let (text, undo) = match edit::apply(s, &steps) { Ok(undo) => (text, undo), Err(e) => (say("Something went wrong: {}", &[&format!("{e:#}")]), vec![]) };
        (self.ask, self.splitting) = (None, false);
        window.focus(&self.focus.clone(), cx);
        self.reload(window, cx);
        let other = open.and_then(|r| { let d = self.data.as_ref().ok()?; steps.iter().find_map(|s| match s { Step::Set(o, ..) if *o != r.id && d.get(o).is_some_and(|o| crate::same::is(d, &r, o)) => Some(o.clone()), _ => None }) });
        if let Some(o) = other { self.go(Page::Item(o), window, cx) }
        self.say_done(text, undo, cx);
    }
    /// A word at the foot of the panel, for a while.
    pub(super) fn say_so(&mut self, text: &str, cx: &mut Context<Self>) {
        self.toast = Some(Toast { text: text.into(), undo: vec![], since: Instant::now() });
        cx.notify();
        // Longer where there is more to read.
        let while_ = Duration::from_secs(3 + 3 * text.lines().count().saturating_sub(1) as u64);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(while_).await;
            let _ = this.update(cx, |a, cx| if a.toast.as_ref().is_some_and(|t| t.undo.is_empty() && t.since.elapsed() >= while_) { a.toast = None; cx.notify() });
        }).detach();
    }
    pub(super) fn undo(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(t), Some(s)) = (self.toast.take(), &mut self.store) else { return };
        if let Err(e) = edit::apply(s, &t.undo) { self.toast = Some(Toast { text: say("Something went wrong: {}", &[&format!("{e:#}")]), undo: vec![], since: Instant::now() }) }
        self.reload(window, cx);
    }
    pub(super) fn ask(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        let now = match (&ask, &self.data) { (Ask::Name(r), Ok(d)) => d.get(r).and_then(|r| r.text("name")).unwrap_or_default().to_string(), (Ask::Other(_, f), Ok(d)) => d.get(f).and_then(|f| f.text("sort_other")).unwrap_or_default().to_string(), _ => String::new() };
        self.name.update(cx, |f, cx| f.set(&now, cx));
        if let Ask::Name(_) | Ask::Other(..) = ask { window.focus(&self.name.read(cx).focus.clone(), cx) }
        if let Ask::Aboard(id) = &ask { self.begin_ticking(id) }
        self.ask = Some(ask);
        cx.notify();
    }
    pub(super) fn save_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).text().trim().to_string();
        if let (Some(Ask::Other(_, file)), Ok(d)) = (&self.ask, &self.data) { let steps = edit::sort_paper(d, file, "other", &name); return self.change(tr("Document type changed.").into(), steps, window, cx) }
        if name.is_empty() { return self.say_so(tr("Enter a name."), cx) }
        match self.ask.clone() {
            Some(Ask::Name(r)) => self.change(tr("Renamed.").into(), edit::rename(&r, &name), window, cx),
            _ => {}
        }
    }
    pub(super) fn look_for(&mut self, cx: &mut Context<Self>) {
        let all = self.search.read(cx).text().to_lowercase();
        if crate::board::flight_number(&all).is_some() { self.take_kept_boards() }
        let words: Vec<_> = all.split_whitespace().collect();
        self.found = match &self.data { Ok(d) if !words.is_empty() => Some(d.trips.iter().filter(|t| { let in_it = d.words(t); words.iter().all(|w| in_it.contains(w)) }).map(|t| t.id.clone()).collect()), _ => None };
        cx.notify();
    }

    pub(super) fn set_language(&mut self, l: Language, window: &Window, cx: &mut Context<Self>) {
        speak(l);
        let code = LANGUAGES.iter().find(|x| x.0 == l).unwrap().1;
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set("setting:language".into(), "value".into(), code.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }

    pub(super) fn set_miles(&mut self, yes: bool, window: &Window, cx: &mut Context<Self>) {
        use_miles(yes);
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set("setting:distances".into(), "value".into(), if yes { "miles" } else { "km" }.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }

    /// Tries the server, and keeps it if it works.
    pub(super) fn check(&mut self, window: &Window, cx: &mut Context<Self>) {
        if matches!(self.server, Server::Asking) { return }
        let (address, user, typed) = (self.address.read(cx).text().to_string(), self.user.read(cx).text().trim().to_string(), self.password.read(cx).text().to_string());
        let url = match dav::address(&address) { Ok(u) => u, Err(p) => { self.server = Server::Bad(tr(p.0).into()); return cx.notify() } };
        self.server = Server::Asking; cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            // Left empty, it is the one in the keyring. Without a name too, the server wants no login.
            let nameless = typed.is_empty() && user.is_empty();
            let password = if nameless { String::new() } else if typed.is_empty() { let Ok(read) = cx.update(|_, cx| cx.read_credentials(url.as_str())) else { return }; read.await.ok().flatten().and_then(|c| String::from_utf8(c.1).ok()).unwrap_or_default() } else { typed.clone() };
            // Android asks the user only now that such a server is wanted. What they say shows in the answer.
            if !crate::home_allowed() {
                let at = url.clone();
                if runtime.spawn(async move { dav::at_home(&at).await }).await.unwrap_or(false) { crate::ask_for_home().await }
            }
            let answer = { let (url, user, password) = (url.clone(), user.clone(), password.clone()); runtime.spawn(async move { dav::check(url, &user, &password).await }).await };
            let kept = if matches!(answer, Ok(Ok(_))) && !typed.is_empty() { let Ok(write) = cx.update(|_, cx| cx.write_credentials(url.as_str(), &user, password.as_bytes())) else { return }; write.await } else { Ok(()) };
            // An old password would be sent again after the next start.
            if nameless && matches!(answer, Ok(Ok(_))) && let Ok(gone) = cx.update(|_, cx| cx.delete_credentials(url.as_str())) && let Err(e) = gone.await { log::warn!("the keyring: {e:#}") }
            let _ = this.update_in(cx, |a, w, cx| {
                let mut found = None;
                a.server = match answer {
                    Ok(Ok(_)) => {
                        let saved = a.store.as_ref().map(|s| s.set_here("dav_address", url.as_str()).and_then(|_| s.set_here("dav_user", &user)));
                        match (saved, kept) {
                            (Some(Err(e)), _) => Server::Bad(say("Something went wrong: {}", &[&format!("{e:#}")])),
                            (_, Err(e)) => Server::Bad(say("Could not save the password in the keyring: {}", &[&format!("{e:#}")])),
                            _ => { a.forget_cloud(cx); found = dav::Server::new(url.clone(), &user, &password).ok(); a.password.update(cx, |f, cx| f.set(&password, cx)); Server::Good("Connected and saved.") }
                        }
                    }
                    Ok(Err(p)) => Server::Bad(if p.1.is_empty() { tr(p.0).into() } else { format!("{} ({})", tr(p.0), p.1) }),
                    Err(e) => Server::Bad(say("Something went wrong: {}", &[&e.to_string()])),
                };
                cx.notify();
                if let Some(s) = found { a.sync = Sync { server: Some(s), dirty: true, busy: a.sync.busy, ..Default::default() }; a.sync_now(w, cx) }
            });
        }).detach();
    }
    pub(super) fn watch_flights(&mut self, window: &Window, cx: &mut Context<Self>) {
        // A tour for photographs asks nobody.
        // What is asked for a flight of a board is the same question: its answer first.
        if self.live.busy || self.script.is_some() || self.boards.asking.is_some() { return }
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let (now, month) = (jiff::Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        let (pressed, on) = (self.round.is_some(), self.in_service(d, now));
        // The first service that has something to be asked, and room for it this month.
        let due = self.live.keys.iter().filter(|k| !self.live.rest.iter().any(|r| r.0 == k.shop().name && r.1 > Instant::now())).find_map(|k| {
            let f = d.to_ask(now, k.shop(), &on, pressed)?;
            d.room(f, k.shop(), &month, now).then(|| (k.clone(), f, d.known_as(f, k.shop())))
        });
        let Some((key, f, numbers)) = due else {
            // Nothing is due: since when does a plane fly? Once for each, and only while plenty is left for the flights.
            // Where the user asks, only that of the page that is open.
            let open = match &self.page { Page::Item(i) => d.get(i).and_then(|r| r.text("registration")).filter(|t| d.get(&live::plane_id(t)).is_none()), _ => None };
            let Some(tail) = open.or_else(|| if pressed { None } else { d.plane_unknown() }).map(String::from) else { return };
            let Some(key) = self.live.keys.iter().find(|k| !k.shop().today && !self.live.rest.iter().any(|r| r.0 == k.shop().name && r.1 > Instant::now()) && d.spare(k.shop(), &month, now)).cloned() else { return };
            self.live.busy = true;
            let runtime = self.runtime.clone();
            cx.spawn_in(window, async move |this, cx| {
                let shop = key.shop();
                let (answer, left) = runtime.spawn(live::since(key, tail.clone(), now)).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), None));
                let _ = this.update_in(cx, |a, window, cx| {
                    a.live.busy = false; a.heard(shop, left);
                    let Some(s) = &mut a.store else { return };
                    let (id, mine) = (live::budget_id(shop, &month), format!("calls/{}", s.device()));
                    let before = s.get(&id).ok().flatten().and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
                    if let Err(e) = s.edit(|e| { e.set(&id, &mine, before + 1)?; if let Ok(v) = &answer { e.set(&live::plane_id(&tail), "answer", v.clone())? } Ok(()) }) { log::error!("live: {e:#}") }
                    if let Err(e) = answer { log::warn!("the age of a plane: {e:?}"); a.live.rest.push((shop.name, Instant::now() + Duration::from_secs(3600))) }
                    a.reload(window, cx);
                });
            }).detach();
            return
        };
        // A ticket that names only both ends of a flight with a stop: no service knows such a flight, but its legs.
        let via = d.to_cut(f);
        let (flight, title) = (f.clone(), format!("{} · {} → {}", d.called_by(f), f.text("from").map(|p| d.town(p)).unwrap_or_default(), f.text("to").map(|p| d.town(p)).unwrap_or_default()));
        self.live.busy = true;
        // The same words on every device that knows the same.
        let question = format!("{} {} {}", key.shop().service, flight.id, d.get(&live::answer_id(&flight.id, key.shop().service)).and_then(|a| a.get("answer")?["asked"].as_str()).unwrap_or("never"));
        let meet = self.met();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let shop = key.shop();
            if let Some((server, device)) = meet {
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    // Another device is asking: its answer comes with the next round.
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a question: {other:?}") } a.live.busy = false; for s in live::SHOPS.iter().filter(|s| s.service == shop.service) { a.live.rest.retain(|r| r.0 != s.name); a.live.rest.push((s.name, Instant::now() + Duration::from_secs(60))) } false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let lost = |e: crate::system::JoinError| live::Trouble::Other(e.to_string());
            let mut hours = None;
            let (answer, asked, left) = if via.is_empty() { runtime.spawn(live::ask(key, flight.clone(), numbers, now)).await.unwrap_or_else(|e| (Err(lost(e)), 1, None)) } else {
                let (said, asked, left) = runtime.spawn(crate::legs::ask(key, flight.clone(), via, numbers, now)).await.unwrap_or_else(|e| (Err(lost(e)), 1, None));
                (said.map(|h| { hours = h; None }), asked, left)
            };
            let _ = this.update_in(cx, |a, window, cx| {
                a.live.busy = false; a.heard(shop, left);
                // The call is counted even if it failed: they count it too.
                let count = |a: &mut Self| -> anyhow::Result<()> {
                    let Some(s) = &mut a.store else { return Ok(()) };
                    let (id, mine) = (live::budget_id(shop, &month), format!("calls/{}", s.device()));
                    let before = s.get(&id)?.and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
                    s.edit(|e| e.set(&id, &mine, before + shop.cost * asked))
                };
                let failed = answer.is_err();
                let done = count(a).and_then(|_| match answer {
                    Ok(reply) => {
                        let id = live::answer_id(&flight.id, shop.service);
                        let Some(s) = &mut a.store else { return Ok(false) };
                        let before = s.get(&id)?.and_then(|r| r.get("answer").cloned());
                        // One that was known and is missing now is kept as it was, and only asked again later.
                        let after = reply.map(|r| match &before { Some(b) => live::kept(b, r), None => r }).unwrap_or_else(|| match &before { Some(b) => { let mut b = b.clone(); b["asked"] = now.to_string().into(); b } None => live::nothing(now) });
                        s.edit(|e| e.set(&id, "answer", after.clone()))?;
                        Ok(before.is_some())
                    }
                    Err(e) => {
                        // Try again later, not every minute.
                        let (wait, why) = match e { live::Trouble::Key => (6 * 3600, tr("Invalid key.").to_string()), live::Trouble::Enough => (if shop.service == "skylink" { live::REFUSED } else { 3600 }, tr("Too many requests. Try again later.").to_string()), live::Trouble::Other(e) => (600, say("Could not reach the service: {}", &[&e])) };
                        a.live.rest.retain(|r| r.0 != shop.name); a.live.rest.push((shop.name, Instant::now() + Duration::from_secs(wait))); a.live.tried = Server::Bad(format!("{}: {why}", shop.name)); a.trouble(format!("{}: {why}", shop.name));
                        Ok(false)
                    }
                });
                a.reload(window, cx);
                if let Some(h) = hours { a.cut_flight(&flight.id, &h, window, cx) }
                match done {
                    // What the very first answer says is no news.
                    // Nor is that of a flight in no trip: nobody the user knows is on it.
                    Ok(true) if flight.text("trip").is_some() => {
                        let news = a.data.as_ref().ok().and_then(|d| d.get(&flight.id)).map(|after| live::news(&flight, after)).unwrap_or_default();
                        if !news.is_empty() { let text = news.iter().map(live::sentence).collect::<Vec<_>>().join("\n"); a.say_so(&format!("{title}\n{text}"), cx); tell(title, text) }
                    }
                    Ok(_) => {}
                    Err(e) => log::error!("live: {e:#}"),
                }
                // Another shop of the same service may have the answer: not only at the next look.
                if failed && a.live.keys.iter().any(|k| k.shop().service == shop.service && k.shop().name != shop.name) { a.watch_flights(window, cx) }
            });
        }).detach();
    }
    /// The track of the flight on the page, if it is on this device.
    pub(super) fn open_track(&mut self) {
        let Page::Item(i) = &self.page else { (self.shown.flight, self.shown.track, self.shown.at, self.shown.whole) = (String::new(), None, None, None); return };
        if *i != self.shown.flight { (self.shown.flight, self.shown.track, self.shown.at, self.shown.whole) = (i.clone(), None, None, None) }
        if self.shown.track.is_some() && self.shown.whole.is_none() { return }
        let Ok(d) = &self.data else { return };
        let file = d.get(&track::id(i)).and_then(|a| d.path(a.get("answer")?["file"].as_str()?));
        if let Some(t) = file.and_then(|f| Track::open(&std::fs::read(f).ok()?)) { (self.shown.track, self.shown.whole, self.shown.at) = (Some(t), None, None) }
    }
    /// Fetches the real track: of the flight on the page, or of one that has just landed. Each once.
    pub(super) fn watch_track(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.busy || self.script.is_some() { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let page = match &self.page { Page::Item(i) => d.get(i), _ => None };
        let Some((flight, leg, flying)) = page.into_iter().chain(d.landed(now)).filter(|r| self.shown.rest.get(&r.id).is_none_or(|t| *t < Instant::now())).find_map(|r| { let (l, f) = d.leg(r, now)?; Some((r.id.clone(), l, f)) }) else { return };
        // It leaves about now, and may be heard any moment.
        let just = now.as_second() as f64 - leg.leaves < 3600.;
        let recent = flying && self.shown.flight == flight && self.shown.track.is_some() && self.shown.whole.is_some_and(|t| t.elapsed() < Duration::from_secs(300));
        let known = d.get(&track::hex_id(&leg.tail)).and_then(|a| a.get("answer").cloned());
        let said = live::SERVICES.iter().find_map(|s| d.get(&live::answer_id(&flight, s))?.get("answer")?["hex"].as_str().map(str::to_lowercase)).filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
        self.shown.busy = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            type Got = Result<(Option<String>, Option<Vec<u8>>, Option<Track>), String>;
            let (l, k) = (leg.clone(), known.clone());
            let got: Got = runtime.spawn(async move {
                let hex = match k.as_ref().map(|k| k["hex"].as_str()) { Some(Some(h)) => Some(h.to_string()), _ if said.is_some() => said, _ => track::hex(&l.tail).await? };
                let Some(h) = &hex else { return Ok((None, None, None)) };
                if flying { let t = track::follow(h, &l, recent).await?; return Ok((hex, None, t)) }
                let file = track::fetch(h, &l).await?;
                Ok((hex, file, None))
            }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.busy = false;
                let (hex, file, live) = match got { Ok(g) => g, Err(e) => { log::warn!("a track: {e}"); a.trouble(tr("Flight track: no response from the service.").into()); a.shown.rest.insert(flight, Instant::now() + Duration::from_secs(600)); return } };
                if flying {
                    a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(if live.is_some() { 55 } else if just { 120 } else { 600 }));
                    if let Some(t) = live && a.shown.flight == flight {
                        match &mut a.shown.track { Some(old) if recent => { let n = old.points.len(); old.grow(t); if old.points.len() == n { a.shown.whole = a.shown.whole.filter(|w| w.elapsed() < Duration::from_secs(120)) } } _ => (a.shown.track, a.shown.whole, a.shown.at) = (Some(t), Some(Instant::now()), None) }
                        a.where_it_goes(&flight, window, cx);
                        // Where it is now is the end of its track.
                        if let Some(p) = a.shown.track.as_ref().and_then(|t| t.points.last()) { a.live.aloft = (!p.ground && now.as_second() as f64 - p.at < 300.).then(|| (flight.clone(), live::Aloft { lon: p.lon, lat: p.lat, track: p.way, height: p.feet.map(|f| f * 0.3048), km_h: p.knots.map(|k| k * 1.852), old: 0., callsign: String::new() })) }
                        a.draw_arcs(9., cx);
                    }
                }
                let Some(s) = &mut a.store else { return };
                let folder = a.folder.join("files");
                let times = file.as_ref().and_then(|b| { let d = a.data.as_ref().ok()?; Some(Track::open(b)?.times(&leg, d.zones(d.get(&flight)?))) }).unwrap_or_else(|| json!({}));
                let write = || -> anyhow::Result<bool> {
                    let news = known.is_none() && hex.is_some();
                    if flying && !news { return Ok(false) }
                    let id = file.as_ref().map(|b| tripview_core::Files::open(folder)?.put(b).map(|f| (f, b.len()))).transpose()?;
                    s.edit(|e| {
                        if news { e.set(&track::hex_id(&leg.tail), "answer", json!({ "asked": now.to_string(), "hex": hex }))? }
                        if flying { return Ok(()) }
                        if let Some((f, n)) = &id { e.set(f, "name", format!("Track {} {}", leg.tail, now.strftime("%Y-%m-%d")))?; e.set(f, "type", "application/gzip")?; e.set(f, "bytes", *n)? }
                        e.set(&track::id(&flight), "answer", json!({ "asked": now.to_string(), "by": "adsb.lol", "file": id.map(|i| i.0), "fields": times }))
                    })?;
                    Ok(true)
                };
                match write() {
                    Ok(true) => { a.reload(window, cx); if a.shown.flight == flight && a.shown.track.is_some() && !flying { a.chart_map(window, cx) } }
                    Ok(false) => {}
                    Err(e) => { log::error!("a track: {e:#}"); a.shown.rest.insert(flight, Instant::now() + Duration::from_secs(600)); }
                }
            });
        }).detach();
    }
    /// Looks in the archive for the track of a flight that was added late, one at a time, and each once for all devices.
    pub(super) fn find_places(&mut self, window: &Window, cx: &mut Context<Self>) {
        // Not more than one question a second: their rule.
        if self.shown.finding || self.script.is_some() || self.shown.found.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) { return }
        // Another device may have it already.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let Some(service) = places::service(d) else { return };
        let Some(sought) = places::missing(d).into_iter().find(|s| self.shown.rest.get(&s.place).is_none_or(|t| *t < Instant::now())) else { return };
        let meet = self.met();
        self.shown.finding = true;
        let (runtime, now) = (self.runtime.clone(), jiff::Timestamp::now());
        cx.spawn_in(window, async move |this, cx| {
            if let Some((server, device)) = meet {
                let question = format!("place {} {}", sought.place, sought.words());
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a place: {other:?}") } a.shown.finding = false; a.shown.rest.insert(sought.place.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let s = sought.clone();
            let got = runtime.spawn(async move { places::ask(&service, &s).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.finding = false; a.shown.found = Some(Instant::now());
                let kept = got.and_then(|mut v| { v["asked"] = now.to_string().into(); let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| e.set(&places::answer_id(&sought.place), "answer", v)).map_err(|e| format!("{e:#}")) });
                match kept {
                    Ok(_) => a.reload(window, cx),
                    Err(e) => { log::warn!("looking for a place: {e}"); a.trouble(refused(&e, tr("New places: no response from the service."))); a.shown.rest.insert(sought.place, Instant::now() + Duration::from_secs(3600)); }
                }
            });
        }).detach();
    }
    /// Asks about the weather of the trips to come, one place at a time.
    pub(super) fn look_at_the_sky(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.sky || self.script.is_some() { return }
        // Another device may have it already.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let (now, rest) = (jiff::Timestamp::now(), |k: &str| self.shown.rest.get(&weather::answer_id(k)).is_some_and(|t| *t > Instant::now()));
        let Some((key, _)) = weather::due(d, now, self.today, if self.round.is_some() { weather::PRESSED } else { weather::FRESH }, match &self.page { Page::Airport(p) => Some(p.as_str()), _ => None }, rest) else { return self.look_back(window, cx) };
        let back = weather::back(d, &key, self.today);
        let meet = self.met();
        // The same for all who look within the same hour, and another one later.
        let question = format!("weather {key} {}", now.as_second() / if self.round.is_some() { 60 } else { 3600 });
        self.shown.sky = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let id = weather::answer_id(&key);
            if let Some((server, device)) = meet {
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking the weather: {other:?}") } a.shown.sky = false; a.shown.rest.insert(id.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let spot = key.clone();
            let got = runtime.spawn(async move { weather::ask(&spot, now, back).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.sky = false;
                let kept = got.and_then(|v| { let all = a.data.as_ref().map(|d| weather::keep(d, &key, &v)).unwrap_or_default(); let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| { for (id, v) in all { e.set(&id, "answer", v)? } Ok(()) }).map_err(|e| format!("{e:#}")) });
                match kept { Ok(_) => { a.reload(window, cx); a.look_at_the_sky(window, cx) } Err(e) => { log::warn!("the weather: {e}"); a.trouble(refused(&e, tr("Weather: no response from the service."))); a.shown.rest.insert(id, Instant::now() + Duration::from_secs(1800)); } }
            });
        }).detach();
    }
    /// Trips of long ago: many places in one question to the archive.
    fn look_back(&mut self, window: &Window, cx: &mut Context<Self>) {
        const REST: &str = "answer:sky";
        if self.shown.rest.get(REST).is_some_and(|t| *t > Instant::now()) { return }
        let Ok(d) = &self.data else { return };
        let (now, past) = (jiff::Timestamp::now(), weather::long_ago(d, self.today));
        // Nothing to ask: looking for it again now and then is enough.
        if past.is_empty() { self.shown.rest.insert(REST.into(), Instant::now() + Duration::from_secs(60)); return }
        let meet = self.met();
        let question = format!("sky {} {past:?}", now.as_second() / if self.round.is_some() { 60 } else { 3600 });
        self.shown.sky = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(async move {
                let path = match meet { None => None, Some((server, device)) => match sync::take(&server, &question, &device, now).await { Ok(Some(path)) => Some(path), Ok(None) => return Ok(None), Err(e) => return Err(format!("{e:?}")) } };
                Ok(Some((path, weather::ask_long_ago(&past, now).await)))
            }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.sky = false;
                let rest = |a: &mut Self, s| { a.shown.rest.insert(REST.into(), Instant::now() + Duration::from_secs(s)); };
                let (path, said) = match got { Ok(Some(g)) => g, other => { if let Err(e) = other { log::warn!("taking the weather of long ago: {e}") } return rest(a, 900) } };
                a.sync.taken.extend(path.map(|p| (p, Instant::now())));
                let kept = said.and_then(|all| { let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| { for (id, v) in all { e.set(&id, "answer", v)? } Ok(()) }).map_err(|e| format!("{e:#}")) });
                match kept { Ok(_) => { a.reload(window, cx); a.look_at_the_sky(window, cx) } Err(e) => { log::warn!("the weather of long ago: {e}"); a.trouble(refused(&e, tr("Weather: no response from the service."))); rest(a, 1800) } }
            });
        }).detach();
    }
    /// What foreign money is worth, once a day while a trip needs it, and as it was, for trips that are over.
    pub(super) fn look_at_money(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.money || self.script.is_some() || !self.may_ask() || self.shown.rest.get(money::ANSWER).is_some_and(|t| *t > Instant::now()) { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let (due, past) = (money::due(d, now, self.today, if self.round.is_some() { money::PRESSED } else { money::FRESH }, match &self.page { Page::Airport(p) => d.airport(p).map(|a| a.country), _ => None }), money::long_ago(d, self.today));
        let (days, years) = crate::owed::missing(d, match &self.modals.open { Some(modal::About::Owed(f, _)) => Some(f), _ => None }, self.today);
        let past: Vec<_> = days.into_iter().chain(past).collect();
        if !due && past.is_empty() && years.is_empty() { return }
        self.shown.money = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(async move { if due { Ok(vec![(money::ANSWER.to_string(), money::ask(now).await?)]) } else if let Some(y) = years.first() { Ok(vec![crate::owed::ask_prices(*y, now).await?]) } else { money::ask_long_ago(&past, now).await } }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.money = false;
                let kept = got.and_then(|v| { let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| { for (id, v) in v { e.set(&id, "answer", v)? } Ok(()) }).map_err(|e| format!("{e:#}")) });
                match kept { Ok(_) => { a.reload(window, cx); a.look_at_money(window, cx) } Err(e) => { log::warn!("money: {e}"); a.trouble(refused(&e, tr("Exchange rates: no response from the service."))); a.shown.rest.insert(money::ANSWER.into(), Instant::now() + Duration::from_secs(3600)); } }
            });
        }).detach();
    }
    /// The lists of all airlines, one after the other: what may be taken on board, and the websites. About once a month while a flight is to come.
    pub(super) fn look_at_lists(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.bags || self.script.is_some() || !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let (fresh, open) = (if self.round.is_some() { bags::PRESSED } else { bags::FRESH }, match &self.page { Page::Item(i) => Some(&**i), _ => None });
        let Some(list) = [bags::ANSWER, sites::ANSWER].into_iter().find(|l| self.shown.rest.get(*l).is_none_or(|t| *t <= Instant::now()) && bags::due(d, l, now, fresh, open)) else { return };
        self.shown.bags = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let asked = if list == bags::ANSWER { runtime.spawn(bags::ask(now)) } else { runtime.spawn(sites::ask(now)) };
            let got = asked.await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.bags = false;
                let kept = got.and_then(|v| a.store.as_mut().ok_or_else(|| "no data".to_string())?.edit(|e| e.set(list, "answer", v)).map_err(|e| format!("{e:#}")));
                let failed = if list == bags::ANSWER { "Hand baggage: no response from the service." } else { "Airline websites: no response from the service." };
                match kept { Ok(_) => a.reload(window, cx), Err(e) => { log::warn!("{list}: {e}"); a.trouble(refused(&e, tr(failed))); a.shown.rest.insert(list.into(), Instant::now() + Duration::from_secs(3600)); } }
            });
        }).detach();
    }
    /// What this page could tell and does not, each with the reason, and the sync button where that helps.
    pub(super) fn lacks(&mut self, all: Vec<crate::lacking::Lack>, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        use crate::lacking::Why;
        if all.is_empty() { return }
        let (again, asking) = (all.iter().any(|l| l.why == Why::Again), self.round.is_some() || matches!(&self.page, Page::Item(i) if self.asking_more(i)));
        let n = out.len(); out.push(self.heading(n, tr("Not available"), look));
        // With the number, where the service said it.
        let kept = self.live.keys.iter().map(|k| k.shop()).find(|s| !s.today).zip(self.data.as_ref().ok()).map(|(s, d)| d.why_not(s, &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), jiff::Timestamp::now()));
        let rows = all.into_iter().map(|l| div().flex().items_start().gap_2().text_sm().child(div().flex_none().pt(px(2.)).child(icon(l.sign, 16., look.soft)))
            .child(div().flex_1().min_w_0().child(l.name).child(div().text_xs().text_color(look.soft).child(match (&kept, l.why) { (Some(k), Why::Kept) => k.clone(), (_, Why::Again) if asking => tr("Loading…").to_string(), _ => l.why.words().to_string() }))));
        let mut inside = card(look).flex().flex_col().gap_2().children(rows);
        if again { let go = self.pill(Button::Stat("try again".into()), tr(if asking { "Loading…" } else { "Sync and try again" }), asking, look, |a, w, cx| a.meet(w, cx), cx); inside = inside.child(div().pt_1().flex().child(go)) }
        out.push(self.come(n + 1, inside));
    }
    /// What `lacking.rs` needs to know that is not in the data.
    pub(super) fn lacking<T>(&self, seen: bool, of: impl FnOnce(&Data, &crate::lacking::Here) -> Vec<T>) -> Vec<T> {
        let Ok(d) = self.data.as_ref() else { return vec![] };
        // A guest cannot do anything about it.
        if crate::guest::is() { return vec![] }
        let shops: Vec<_> = self.live.keys.iter().map(|k| k.shop()).collect();
        of(d, &crate::lacking::Here { now: jiff::Timestamp::now(), today: self.today, shops: &shops, month: &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), seen })
    }
    pub(super) fn keep_setting(&mut self, id: &str, to: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set(id.into(), "value".into(), to.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }
    /// Fetches the map around the places of a trip, for when there is no internet, or takes it away again.
    pub(super) fn keep_map(&mut self, trip: &str, window: &Window, cx: &mut Context<Self>) {
        let (Some(folder), Ok(d), None) = (kept_maps(&self.cache), &self.data, &self.shown.map) else { return };
        if maps::is_kept(&folder, trip) {
            let others = d.trips.iter().filter(|t| t.id != trip && maps::is_kept(&folder, &t.id)).flat_map(|t| maps::tiles(&maps::spots(d, &t.id))).collect();
            let gone = maps::remove(&folder, trip, maps::tiles(&maps::spots(d, trip)), others);
            self.shown.maps = None;
            return match gone { Ok(()) => self.say_so(tr("Offline map removed."), cx), Err(e) => { log::error!("removing a map: {e}"); self.say_so(tr("Could not remove the map."), cx) } };
        }
        let tiles = maps::tiles(&maps::spots(d, trip));
        if tiles.is_empty() { return self.say_so(tr("This trip has no places on the map yet."), cx) }
        let done = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        self.shown.map = Some((trip.into(), done.clone(), tiles.len()));
        let (runtime, trip) = (self.runtime.clone(), trip.to_string());
        let task = runtime.spawn(async move { maps::keep(maps::service(), folder, &trip, tiles, done).await });
        cx.spawn_in(window, async move |this, cx| {
            // How far it is, some times a second.
            while !task.is_finished() { cx.background_executor().timer(Duration::from_millis(250)).await; if this.update(cx, |_, cx| cx.notify()).is_err() { return } }
            let got = task.await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update(cx, |a, cx| {
                a.shown.map = None; a.shown.maps = None;
                match got { Ok((_, all)) => a.say_so(tr(if all { "Offline map downloaded." } else { "Download limit reached. Tap again to download the rest." }), cx), Err(e) => { log::warn!("keeping the map: {e}"); a.say_so(tr("Download incomplete. Try again later to finish it."), cx) } }
            });
        }).detach();
        cx.notify();
    }
    /// The days of a trip that the weather is known of, those that are over too: one narrow column each, with the town where it changes.
    pub(super) fn forecast(&self, trip: &str, look: Look) -> Option<Div> {
        let d = self.data.as_ref().ok()?;
        let now = jiff::Timestamp::now();
        let mut town = String::new();
        let all = weather::days(d, trip, self.today);
        // Room for how likely rain is, only where any is said.
        let wet = all.iter().any(|(day, p)| weather::on(d, p, *day, now).is_some_and(|w| w.rain >= Some(20)));
        let days: Vec<Div> = all.into_iter().filter_map(|(day, place)| {
            let w = weather::on(d, &place, day, now);
            // One that is still asked for has its place already.
            if w.is_none() && weather::why(d, &place, day, self.today) != Some(crate::lacking::Why::Again) { return None }
            let here = d.city(&place);
            // A hotel is not a town: only where one can be named, and only when it is another.
            let here = if d.code(&place).is_some() { here } else { d.get(&place).and_then(|p| p.text("city")).unwrap_or_default().into() };
            let new = !here.is_empty() && here != town; if new { town = here }
            let rainy = w.as_ref().and_then(|w| w.rain).filter(|r| *r >= 20);
            Some(div().w(px(62.)).flex().flex_col().items_center().gap_1().text_xs()
                .child(div().w_full().h(px(18.)).text_center().truncate().text_color(look.soft).when(new, |e| e.child(town.clone())))
                .child(div().font_weight(FontWeight::BOLD).child(format!("{} {}", crate::words::weekday_name(day.weekday().to_monday_zero_offset() as usize), day.day())))
                .child(match &w { Some(w) => icon(weather::called(w.code).1, 20., sky_colour(w.code, look)), None => icon("cloud", 20., look.line) })
                .child(match &w { Some(w) => div().flex().gap_1().child(div().font_weight(FontWeight::BOLD).child(warm(w.high))).child(div().text_color(look.soft).child(warm(w.low))), None => div().text_color(look.soft).child("…") })
                .when(wet, |e| e.child(div().h(px(18.)).text_color(mix(BLUE, 0x8db4ffff, look.night)).children(rainy.map(|r| format!("{r}%"))))))
        }).collect();
        (!days.is_empty()).then(|| card(look).child(div().flex().flex_wrap().gap_y_3().children(days)).child(div().pt_1().text_xs().text_color(look.soft).child(weather::CREDIT)))
    }
    pub(super) fn set_places(&mut self, to: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set(places::SETTING.into(), "value".into(), to.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }
    pub(super) fn dig(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.digging.is_some() || self.script.is_some() { return }
        // Another device may have it already, as with the questions about flights.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let page = match &self.page { Page::Item(i) => Some(i.as_str()), _ => None };
        let Some((flight, leg)) = d.to_dig(page, now).find(|(r, _)| self.shown.rest.get(&r.id).is_none_or(|t| *t < Instant::now())).map(|(r, l)| (r.id.clone(), l)) else { return };
        // Whose plane nobody said: it is looked for among all of that day.
        let unknown = d.get(&flight).filter(|_| leg.tail.is_empty()).and_then(|r| Some((d.airline(r)?.brand.code, r.moment("departed").is_some() && r.moment("arrived").is_some())));
        let known = d.get(&track::hex_id(&leg.tail)).and_then(|a| a.get("answer")?["hex"].as_str().map(String::from));
        let meet = self.met();
        self.shown.digging = Some(flight.clone()); cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (l, k) = (leg.clone(), known.clone());
            if let Some((server, device)) = meet {
                let question = format!("archive {flight} {}", leg.sought());
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a track: {other:?}") } a.shown.digging = None; a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let got: Result<(Option<String>, archive::Found), String> = runtime.spawn(async move {
                if let Some((brand, left)) = unknown {
                    return Ok(match archive::who(&l, brand, left).await? { Err(_) => (None, archive::Found::NotThere), Ok(None) => (None, archive::Found::Nothing), Ok(Some(h)) => { let f = archive::fetch(&h, &l).await?; (Some(h), f) } });
                }
                let Some(h) = (match k { Some(h) => Some(h), None => track::hex(&l.tail).await? }) else { return Ok((None, archive::Found::Nothing)) };
                let found = archive::fetch(&h, &l).await?;
                Ok((Some(h), found))
            }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.digging = None; cx.notify();
                let wait = |a: &mut Self, hours: u64| { a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(hours * 3600)); };
                let (hex, found) = match got { Ok(g) => g, Err(e) => { log::warn!("the archive: {e}"); return wait(a, 1) } };
                // A day may be published late. After two weeks it will not be.
                if found == archive::Found::NotThere && now.as_second() as f64 - leg.lands < 14. * 86400. { return wait(a, 6) }
                // What was looked for, before the plane says itself which it is.
                let (sought, mut leg) = (leg.sought(), leg);
                let mut plane = None;
                if leg.tail.is_empty() && let archive::Found::Days(days) = &found && let Some(v) = days.first() && let Some(tail) = v["r"].as_str() { leg.tail = tail.into(); plane = Some(live::named(v["t"].as_str().unwrap_or_default())) }
                let file = match &found { archive::Found::Days(days) => track::finish(days, &leg), _ => None };
                let times = file.as_ref().and_then(|b| { let d = a.data.as_ref().ok()?; Some(Track::open(b)?.times(&leg, d.zones(d.get(&flight)?))) });
                let folder = a.folder.join("files");
                let Some(s) = &mut a.store else { return };
                let write = || -> anyhow::Result<()> {
                    let id = file.as_ref().map(|b| tripview_core::Files::open(folder)?.put(b).map(|f| (f, b.len()))).transpose()?;
                    // What another source said of it stays, where the track says nothing.
                    let mut answer = s.get(&track::id(&flight))?.and_then(|r| r.get("answer").cloned()).filter(|a| a.is_object()).unwrap_or_else(|| json!({ "by": "adsb.lol", "file": null, "fields": {} }));
                    answer["asked"] = now.to_string().into(); answer["archive"] = sought.as_str().into();
                    if let Some((f, _)) = &id { answer["file"] = f.as_str().into(); answer["by"] = "adsb.lol".into() }
                    if !answer["fields"].is_object() { answer["fields"] = json!({}) }
                    // Only if its track is that of the flight.
                    if id.is_some() && let Some(kind) = &plane { answer["fields"]["registration"] = leg.tail.as_str().into(); if !kind.is_null() { answer["fields"]["aircraft"] = kind.clone() } }
                    for (k, v) in times.as_ref().and_then(|t| t.as_object()).into_iter().flatten() { answer["fields"][k] = v.clone() }
                    s.edit(|e| {
                        if known.is_none() && let Some(h) = &hex { e.set(&track::hex_id(&leg.tail), "answer", json!({ "asked": now.to_string(), "hex": h }))? }
                        if let Some((f, n)) = &id { let day = jiff::Timestamp::from_second(leg.leaves as i64)?.strftime("%Y-%m-%d"); e.set(f, "name", format!("Track {} {day}", leg.tail))?; e.set(f, "type", "application/gzip")?; e.set(f, "bytes", *n)? }
                        e.set(&track::id(&flight), "answer", answer)
                    })
                };
                match write() {
                    Ok(()) => { a.reload(window, cx); if file.is_some() && matches!(&a.page, Page::Item(i) if *i == flight) { a.chart_map(window, cx) } }
                    Err(e) => { log::error!("a track from the archive: {e:#}"); wait(a, 1) }
                }
            });
        }).detach();
    }
    /// The point of the track under the pointer.
    pub(super) fn track_near(&self, at: Point<Pixels>, reach: f32, cx: &App) -> Option<usize> {
        let t = self.shown.track.as_ref()?;
        let (p, at) = (self.map.read(cx).screen_projector(), at - self.area.origin);
        t.points.iter().enumerate().filter_map(|(i, x)| { let (a, b) = p.project(x.lon, x.lat)?; Some((i, (a - f32::from(at.x)).hypot(b - f32::from(at.y)))) }).filter(|x| x.1 < reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }
    /// What the plane said at a point: its colour and the time, and below it all the rest, in cells as wide as `cell`.
    pub(super) fn said_there(&self, i: usize, cell: f32, look: Look) -> Option<(Div, usize)> {
        let t = self.shown.track.as_ref()?;
        let [r, g, b] = track::colour(t.points.get(i)?);
        let zone = self.data.as_ref().ok().and_then(|d| d.get(&self.shown.flight)?.moment("departs")?.zone);
        let (time, all) = t.told(i, zone.as_deref());
        let many = all.len();
        let cell = |(k, v): (&'static str, String)| div().w(px(cell)).h(px(36.)).pt(px(5.)).child(div().text_size(px(10.)).line_height(px(13.)).text_color(look.soft).truncate().child(k)).child(div().text_xs().line_height(px(16.)).font_weight(FontWeight::BOLD).truncate().child(v));
        Some((div().text_color(look.text)
            .child(div().pb_1().flex().items_center().gap_2().child(div().size(px(9.)).rounded_full().bg(Rgba { r, g, b, a: 1. })).child(div().flex_1().text_sm().font_weight(FontWeight::BOLD).child(time)).child(div().text_size(px(10.)).text_color(look.soft).child("adsb.lol")))
            .child(div().flex().flex_wrap().children(all.into_iter().map(cell))), many))
    }
    /// Beside the point, over the map.
    pub(super) fn told(&self, look: Look, cx: &App) -> Option<Div> {
        let (t, i) = (self.shown.track.as_ref()?, self.shown.at?);
        let p = t.points.get(i)?;
        let (x, y) = self.map.read(cx).screen_projector().project(p.lon, p.lat)?;
        let (w, h) = (f32::from(self.area.size.width), f32::from(self.area.size.height));
        let wide = 2. * 212. + 28.;
        let two = w > wide + 40.;
        let width = if two { wide } else { 240. };
        let (inside, many) = self.said_there(i, 212., look)?;
        let tall = 58. + 36. * if two { many.div_ceil(2) } else { many } as f32;
        // Beside the point where there is room, and never past the edge of the map.
        let left = if x + 26. + width < w { x + 26. } else if x - 26. - width > 0. { x - 26. - width } else { (w - width) / 2. }.min(w - width - 8.).max(8.);
        let top = (y - tall / 2.).clamp(8., (h - tall - 8.).max(8.));
        Some(div().absolute().left(px(left)).top(px(top)).w(px(width)).p_3().rounded(px(14.)).bg(look.card).border_1().border_color(look.line).shadow(shade(1., look.night)).child(inside))
    }
    /// On a phone the map is too small for it: there it unfolds at the top of the panel.
    pub(super) fn told_below(&mut self, look: Look, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let id = id_of(&("tall", "told"));
        if self.shown.at.is_some() { self.shown.was = self.shown.at }
        let cell = (f32::from(window.viewport_size().width) - 32. - 26.) / 2.;
        let high = self.springs.to(Kind::Sheet, id, if self.shown.at.is_some() { self.tall.get(&id).copied().unwrap_or(0.) } else { 0. });
        if self.shown.at.is_none() {
            self.tall.insert(id, 0.);
            if high < 1. { self.shown.was = None; return None }
            // It folds up again, with what it said last.
            window.request_animation_frame();
            let (inside, _) = self.said_there(self.shown.was?, cell, look)?;
            return Some(card(look).p_0().h(px(high)).overflow_hidden().child(div().p_3().child(inside)))
        }
        if !self.tall.contains_key(&id) { self.tall.insert(id, 0.); self.springs.put(Kind::Sheet, id, 0.) }
        let (inside, _) = self.said_there(self.shown.at?, cell, look)?;
        if high != self.tall[&id] { window.request_animation_frame() }
        Some(self.growing("told", true, inside, look, cx))
    }
    /// Moves the page while the keyboard comes, so that the field typed in can be seen.
    pub(super) fn keep_in_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (now, high) = (window.focused(cx), crate::keyboard());
        if self.typing.0 != now || self.typing.1 != high { self.typing = (now, high, Some(Instant::now())) }
        if high == 0 || !self.typing.2.is_some_and(|t| t.elapsed() < Duration::from_millis(900)) { return }
        let typed = [&self.connect.field, &self.address, &self.user, &self.password, &self.key, &self.place_service, &self.adding.text].into_iter().chain(&self.adding.form).chain(self.editing.iter().flat_map(|e| e.fields())).map(|f| f.read(cx)).find(|f| Some(&f.focus) == self.typing.0.as_ref()).map(|f| f.bounds());
        if let Some(b) = typed {
            let seen = self.scroll.bounds();
            // Room for the button below it, too.
            let (below, above) = (b.bottom() + px(64.) - seen.bottom(), seen.top() + px(34.) - b.top());
            let by = if below > px(0.) { -below } else if above > px(0.) { above } else { px(0.) };
            if by != px(0.) { let at = self.scroll.offset(); self.scroll.set_offset(point(at.x, (at.y + by).min(px(0.)))) }
        }
        window.request_animation_frame();
    }
    /// Follows the plane while it flies. Costs nothing and needs no key.
    /// Kept on this device alone.
    fn aloft_file(&self) -> Option<PathBuf> { Some(self.cache.as_ref()?.parent()?.join("aloft.json")) }
    pub(super) fn watch_plane(&mut self, cx: &mut Context<Self>) {
        if self.live.seeking { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let flying = d.in_the_air(now).and_then(|r| Some((r.id.clone(), r.text("registration")?.to_string())));
        // Where it was when the app was closed, until it is heard again.
        if !std::mem::replace(&mut self.live.recalled, true) && let Some(f) = self.aloft_file() { self.live.aloft = live::aloft_kept(&f, now) }
        // That of the page is kept by its track.
        if flying.is_none() && self.live.aloft.as_ref().is_some_and(|a| !matches!(&self.page, Page::Item(i) if *i == a.0)) { self.live.aloft = None; cx.notify() }
        if self.script.is_some() { return }
        // Once a minute is enough.
        let Some((flight, tail)) = flying.filter(|_| self.live.sought.is_none_or(|t| t.elapsed() >= Duration::from_secs(55))) else { return };
        self.live.sought = Some(Instant::now());
        // The track on the page says it already. While another flight is on the page, the plane is that one's.
        if self.shown.whole.is_some() { return }
        self.live.seeking = true;
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let found = runtime.spawn(live::seek(tail)).await;
            let _ = this.update(cx, |a, cx| {
                a.live.seeking = false;
                match found {
                    // On the ground it is not drawn: it may not have left yet, or be there already.
                    Ok(Ok(p)) => { let p = p.filter(|p| p.height.is_some() && p.old < 300.).map(|p| (flight, p)); if p != a.live.aloft { a.live.aloft = p; cx.notify() } }
                    Ok(Err(e)) => { log::warn!("where the plane is: {e:?}"); a.trouble(tr("Aircraft position: no response from the service.").into()) }
                    Err(e) => log::warn!("where the plane is: {e}"),
                }
                if let Some(Err(e)) = a.aloft_file().map(|f| live::keep_aloft(&f, a.live.aloft.as_ref(), now)) { log::warn!("where the plane is, is not kept: {e}") }
            });
        }).detach();
    }
    /// Tries the key, and keeps it if it works.
    /// Puts the saved key of the chosen shop into the field.
    pub(super) fn show_key(&mut self, cx: &mut Context<Self>) {
        let key = self.live.keys.iter().find(|k| k.shop == self.live.shop).map(|k| k.key.clone()).unwrap_or_default();
        self.key.update(cx, |f, cx| f.set(&key, cx)); cx.notify();
    }

    /// Takes the keys out of the data: they may have come from another device.
    pub(super) fn take_keys(&mut self, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let keys = d.in_turn(jiff::Timestamp::now());
        if keys == self.live.keys { return }
        // Only their order changed, by what is left: no reason to begin anew.
        if keys.len() == self.live.keys.len() && keys.iter().all(|k| self.live.keys.contains(k)) { self.live.keys = keys; return }
        let none = self.live.keys.is_empty();
        self.live.keys = keys;
        self.live.rest.clear();
        if none && let Some(k) = self.live.keys.first() { self.live.shop = k.shop }
        self.show_key(cx);
    }
    /// Writes a key into the data, or takes it away. True if that worked.
    pub(super) fn keep_key(&mut self, shop: &live::Shop, key: Option<&str>, window: &Window, cx: &mut Context<Self>) -> bool {
        let id = live::key_id(shop);
        let mine = key.map(|k| format!("{} {k}", shop.name));
        let Some(s) = &mut self.store else { return false };
        let has = |id: &str| s.get(id).ok().flatten().and_then(|r| r.text("value").map(String::from));
        // What is left belongs to the key that goes.
        let other = has(&id) != mine;
        let mut steps = vec![];
        // When there was one place for all shops of a service, any of them may lie in the first: it goes to its own.
        for (at, k) in live::SHOPS.iter().filter(|s| s.service == shop.service).filter_map(|s| { let at = live::key_id(s); let k = live::Key::read(&has(&at)?)?; (k.shop().name != s.name).then_some((at, k)) }) {
            // Not where the new one goes: it is written over, and a deletion in the same moment would win.
            if at != id || mine.is_none() { steps.push(Step::Delete(at)) }
            if k.shop().name != shop.name { steps.push(Step::Set(live::key_id(k.shop()), "value".into(), format!("{} {}", k.shop().name, k.key).into())) }
        }
        match mine { Some(m) => steps.push(Step::Set(id, "value".into(), m.into())), None => if !steps.iter().any(|s| matches!(s, Step::Delete(i) if *i == id)) { steps.push(Step::Delete(id)) } }
        if other && s.get(&live::said_id(shop)).ok().flatten().is_some() { steps.push(Step::Delete(live::said_id(shop))) }
        if let Err(e) = edit::apply(s, &steps) { log::error!("a key: {e:#}"); return false }
        self.reload(window, cx);
        true
    }

    /// Writes down what a service says is left.
    pub(super) fn heard(&mut self, shop: &live::Shop, left: Option<serde_json::Value>) {
        if let (Some(left), Some(s)) = (left, &mut self.store) && let Err(e) = s.edit(|e| e.set(&live::said_id(shop), "said", left)) { log::error!("live: {e:#}") }
    }
    pub(super) fn check_key(&mut self, window: &Window, cx: &mut Context<Self>) {
        if matches!(self.live.tried, Server::Asking) { return }
        let typed = self.key.read(cx).text().trim().to_string();
        if typed.is_empty() { return }
        let key = live::Key { shop: self.live.shop, key: typed };
        self.live.tried = Server::Asking; cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (answer, left) = runtime.spawn(live::check(key.clone())).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), None));
            let _ = this.update_in(cx, |a, w, cx| {
                a.live.tried = match answer {
                    Ok(()) => if a.keep_key(key.shop(), Some(&key.key), w, cx) { Server::Good("Connected and saved.") } else { Server::Bad(say("Something went wrong: {}", &[""])) },
                    Err(live::Trouble::Key) => Server::Bad(tr("Invalid key.").into()),
                    Err(live::Trouble::Enough) => Server::Bad(tr("Too many requests. Try again later.").into()),
                    Err(live::Trouble::Other(e)) => Server::Bad(say("Could not reach the service: {}", &[&e])),
                };
                // After the key is kept: a new one takes away what was said of the old one. Of one that is not kept, nothing is written.
                if a.live.keys.contains(&key) { a.heard(key.shop(), left); a.reload(w, cx) }
                cx.notify();
            });
        }).detach();
    }

    pub(super) fn remind(&mut self, cx: &mut Context<Self>) {
        if self.script.is_some() { return }
        let (Ok(d), Some(s)) = (&self.data, &self.store) else { return };
        let mut said: Vec<String> = s.here("reminded").ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let due: Vec<_> = d.reminders(jiff::Timestamp::now()).into_iter().filter(|r| !said.contains(&r.key)).collect();
        if due.is_empty() { return }
        // Those of long ago are never due again.
        said.extend(due.iter().map(|r| r.key.clone())); let old = said.len().saturating_sub(200); said.drain(..old);
        if let Err(e) = s.set_here("reminded", &serde_json::to_string(&said).unwrap_or_default()) { return log::error!("{e:#}") }
        let all: Vec<_> = due.iter().filter_map(|r| Some((d.title(d.get(&r.item)?), say(r.text, &[&length(r.minutes as u64)])))).collect();
        self.say_so(&all.iter().map(|(a, b)| format!("{a}\n{b}")).collect::<Vec<_>>().join("\n"), cx);
        for (title, text) in all { tell(title, text) }
    }
}
