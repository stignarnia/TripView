//! A trip that a friend shares by link, among one's own: the window that asks before it is added, what keeps it fresh, the sign that says so, and the button that cuts the link. What is written is worked out in `follow.rs`.
//! And the button for guests, on the page of a shared trip in the browser, that opens the app with it.
use super::*;
use crate::{compare::{self, Totals}, follow::{self, Copy, FOLLOWED}};

/// What lies behind a link.
#[derive(Clone)]
enum Found { Trip(Copy), Statistics(Totals) }

#[derive(Default)]
pub(super) struct Following {
    /// The link that was opened, and what lies there once it is known.
    asked: Option<(String, Option<Result<Found, String>>)>,
    pub busy: bool,
    /// Not to be looked at again before, by trip.
    pub next: BTreeMap<String, Instant>,
    /// When the copy was written, and what was wrong the last time.
    updated: BTreeMap<String, jiff::Timestamp>, bad: BTreeMap<String, String>,
    /// Which year is compared with a friend's. None: all.
    pub year: Option<i16>,
    /// A guest has pressed the button.
    tried: bool,
}
/// Where this device notes since when a trip seems not to be shared any more.
const GONE: &str = "unshared";
const EVERY: (u64, u64) = (120, 3600);

fn green() -> Hsla { rgb(0x16a34a).into() }
/// The sign of what is kept fresh by somebody else.
pub(super) fn live_sign() -> Div {
    div().flex_none().h(px(20.)).px_2().rounded_full().bg(green().opacity(0.14)).flex().items_center().gap_1().text_xs().font_weight(FontWeight::BOLD).text_color(green()).child(div().size(px(6.)).rounded_full().bg(green())).child(tr("Live"))
}

impl App_ {
    /// A link was opened, or pasted. Nothing is added before the user says so.
    pub(super) fn open_link(&mut self, text: &str, cx: &mut Context<Self>) {
        if crate::guest::is() { return }
        let Some(link) = follow::address(text) else { return self.say_so(tr("This link is not valid."), cx) };
        self.follow.asked = Some((link.clone(), None));
        self.open_modal(modal::About::Follow, cx);
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let l = link.clone();
            let found = match runtime.spawn(follow::fetch(l)).await.map_err(anyhow::Error::from).and_then(|r| r) {
                Ok(Some(b)) => compare::read(&b).map(Found::Statistics).or_else(|_| follow::read(&b).map(Found::Trip)).map_err(|e| { log::warn!("a shared trip: {e:#}"); tr("This link is not valid.").to_string() }),
                Ok(None) => Err(tr("This link is no longer active.").into()),
                Err(e) => { log::warn!("a shared trip: {e:#}"); Err(tr("Could not reach the server.").into()) }
            };
            let _ = this.update(cx, |a, cx| if let Some(x) = a.follow.asked.as_mut().filter(|x| x.0 == link) { x.1 = Some(found); cx.notify() });
        }).detach();
    }
    pub(super) fn follow_window(&mut self, look: Look, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let middle = |e: AnyElement| div().pt_4().flex().justify_center().child(e).into_any_element();
        let (link, found) = self.follow.asked.clone()?;
        let copy = match found {
            None => return Some(vec![div().py_6().text_center().child(soft(tr("Loading…"))).into_any_element()]),
            Some(Err(e)) => { let again = self.pill(Button::Stat("follow again".into()), tr("Try again"), false, look, move |a, _, cx| a.open_link(&format!("{}{}", follow::SCHEME, link.trim_start_matches("https://")), cx), cx); return Some(vec![div().py_4().text_center().text_color(rgb(0xe11d48)).child(e).into_any_element(), middle(again)]) }
            Some(Ok(Found::Statistics(t))) => return self.whose_totals(&link, &t, look, cx),
            Some(Ok(Found::Trip(c))) => c,
        };
        let [first, last] = copy.days();
        let name = copy.text("name").unwrap_or(tr("Trip")).to_string();
        let sub = [span(first, last), copy.contents().into_iter().map(|(k, n)| count(n, k)).collect::<Vec<_>>().join(", ")].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        let mut out = vec![div().text_xl().font_weight(FontWeight::BOLD).child(name).into_any_element(), soft(&sub).into_any_element()];
        let d = self.data.as_ref().ok()?;
        // The user's own trip, or one that is followed already. One whose link was cut can be taken up again.
        let cut = d.get(FOLLOWED).and_then(|r| r.get(&copy.trip)).is_some_and(|v| v["over"] == true);
        if d.trip(&copy.trip).is_some() && !cut {
            out.push(div().pt_3().child(soft(tr("This trip is already in TripView."))).into_any_element());
            let id = copy.trip.clone();
            out.push(middle(self.pill(Button::Stat("follow open".into()), tr("Open trip"), true, look, move |a, w, cx| { a.close_modal(cx); a.go(Page::Trip(id.clone()), w, cx) }, cx)));
            return Some(out)
        }
        out.push(div().pt_3().child(soft(tr("Gates, times and delays update automatically while this trip is shared with you. You can stop at any time."))).into_any_element());
        out.push(middle(self.pill(Button::Stat("follow".into()), tr("Add to Friends and family"), true, look, move |a, w, cx| a.follow_now(w, cx), cx)));
        Some(out)
    }
    /// The title of the window: a trip, unless it is known to be something else.
    pub(super) fn found_is(&self) -> &'static str { if matches!(self.follow.asked, Some((_, Some(Ok(Found::Statistics(_)))))) { "Shared statistics" } else if matches!(self.follow.asked, Some((_, Some(Ok(_))))) { "Shared trip" } else { "Shared link" } }
    /// The statistics that were opened, with their link.
    pub(super) fn asked_totals(&self) -> Option<(String, Totals)> { match &self.follow.asked { Some((l, Some(Ok(Found::Statistics(t))))) if self.modals.open.is_some() => Some((l.clone(), t.clone())), _ => None } }
    fn stored(&self) -> impl Fn(&str) -> Option<Record> + '_ { |id| self.store.as_ref()?.record(id).ok().flatten() }
    /// Adds it, and asks whose it is: the link does not say, for that is private.
    pub(super) fn follow_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((link, Some(Ok(Found::Trip(copy))))) = self.follow.asked.clone() else { return };
        self.follow.asked = None;
        let steps = follow::steps(self.stored(), &copy, &link, true);
        self.close_modal(cx);
        self.change(tr("Trip added.").into(), steps, window, cx);
        self.follow.next.insert(copy.trip.clone(), Instant::now() + Duration::from_secs(EVERY.0));
        if let Some(t) = copy.updated { self.follow.updated.insert(copy.trip.clone(), t); }
        let id = copy.trip;
        let Some(nobody) = self.data.as_ref().ok().and_then(|d| d.trip(&id)).map(|t| t.owner == UNNAMED) else { return };
        self.go(Page::People, window, cx); self.go(Page::Trip(id.clone()), window, cx);
        // What was said of it lies where the button of the question is.
        if nobody { self.toast = None; self.ask(Ask::Aboard(id), window, cx) }
    }

    /// Looks whether a followed trip has changed: often while it goes on, hourly else, and at once with the sync button. One after the other.
    pub(super) fn keep_following(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.follow.busy || self.script.is_some() && !std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "follow" || s == "compare") { return }
        let Ok(d) = &self.data else { return };
        let due = follow::all(d.get(FOLLOWED)).into_iter().filter(|(t, _)| self.follow.next.get(t).is_none_or(|n| *n <= Instant::now())).find_map(|(t, l)| d.follows(&t, self.today).map(|near| (t, l, near)));
        let Some((trip, link, near)) = due else { if let Some((p, l)) = self.totals_due() { self.keep_comparing(p, l, window, cx) } return };
        self.follow.busy = true;
        self.follow.next.insert(trip.clone(), Instant::now() + Duration::from_secs(if near { EVERY.0 } else { EVERY.1 }));
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let l = link.clone();
            let found = runtime.spawn(follow::fetch(l)).await.map_err(anyhow::Error::from).and_then(|r| r);
            let _ = this.update_in(cx, |a, w, cx| {
                a.follow.busy = false;
                // Cut meanwhile, or taken up anew under another link.
                if !a.data.as_ref().is_ok_and(|d| follow::all(d.get(FOLLOWED)).contains(&(trip.clone(), link.clone()))) { return }
                match found.and_then(|b| b.map(|b| follow::read(&b)).transpose()) {
                    Ok(Some(c)) if c.trip == trip => { a.follow.bad.remove(&trip); a.unshared(&trip, false); a.take_copy(c, &link, w, cx) }
                    Ok(Some(_)) => log::warn!("a followed trip: another one lies there"),
                    Ok(None) => if a.unshared(&trip, true) { a.link_is_gone(&trip, w, cx) } else { a.follow.next.insert(trip.clone(), Instant::now() + Duration::from_secs(follow::SURE as u64)); }
                    Err(e) => { log::warn!("a followed trip: {e:#}"); a.follow.bad.insert(trip.clone(), tr("Could not reach the server.").into()); a.trouble(tr("Shared trips: could not reach the server.").into()) }
                }
                cx.notify();
            });
        }).detach();
    }
    /// Notes whether it seems to be shared no more. True: it has been so for long enough to be sure.
    pub(super) fn unshared(&self, trip: &str, gone: bool) -> bool {
        let Some(s) = &self.store else { return false };
        let mut all: BTreeMap<String, i64> = s.here(GONE).ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let now = jiff::Timestamp::now().as_second();
        let since = if gone { Some(*all.entry(trip.into()).or_insert(now)) } else { all.remove(trip) };
        let sure = gone && since.is_some_and(|t| now - t >= follow::SURE);
        if sure { all.remove(trip); }
        if (since.is_some() || gone) && let Err(e) = serde_json::to_string(&all).map_err(anyhow::Error::from).and_then(|t| s.set_here(GONE, &t)) { log::error!("{e:#}") }
        sure
    }
    fn take_copy(&mut self, copy: Copy, link: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(t) = copy.updated { self.follow.updated.insert(copy.trip.clone(), t); }
        let steps = follow::steps(self.stored(), &copy, link, false);
        if steps.is_empty() { return }
        let flights: Vec<Record> = self.data.as_ref().map(|d| d.flights().filter(|r| d.followed(&r.id).as_ref() == Some(&copy.trip)).cloned().collect()).unwrap_or_default();
        if let Some(s) = &mut self.store && let Err(e) = edit::apply(s, &steps) { return log::error!("a followed trip: {e:#}") }
        self.reload(window, cx);
        // Told like what a service says.
        let Ok(d) = &self.data else { return };
        let news: Vec<(String, String)> = flights.iter().filter_map(|b| { let r = d.get(&b.id)?; let n = live::news(b, r); let town = |f| r.text(f).map(|p| d.town(p)).unwrap_or_default(); (!n.is_empty()).then(|| (format!("{} · {} → {}", d.called_by(r), town("from"), town("to")), n.iter().map(live::sentence).collect::<Vec<_>>().join("\n"))) }).collect();
        if !news.is_empty() { self.say_so(&news.iter().map(|(t, n)| format!("{t}\n{n}")).collect::<Vec<_>>().join("\n"), cx) }
        for (t, n) in news { tell(t, n) }
    }
    /// Whoever shared it has stopped: the trip stays, and is one like any other from now on.
    fn link_is_gone(&mut self, trip: &str, window: &Window, cx: &mut Context<Self>) {
        let name = self.data.as_ref().ok().and_then(|d| d.trip(trip)).map(|t| t.name.clone()).unwrap_or(tr("Trip").into());
        let steps = follow::cut(self.data.as_ref().ok().and_then(|d| d.get(FOLLOWED)), trip);
        if let Some(s) = &mut self.store && let Err(e) = edit::apply(s, &steps) { return log::error!("a followed trip: {e:#}") }
        self.reload(window, cx);
        let text = tr("No longer shared with you. The trip stays in TripView without live updates.");
        self.say_so(&format!("{name}\n{text}"), cx); tell(name, text.into());
    }

    /// On the page of a trip, or of a thing that was moved into another one: that it is live, since when, and the way out.
    pub(super) fn live_card(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let d = self.data.as_ref().ok()?;
        let trip = d.followed(id)?;
        let on = d.trip(id).map(|t| (t.people.clone(), t.people.iter().any(|p| p == ME)));
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let mut out = card(look).p_4().flex().flex_col().gap_2().child(div().flex().items_center().gap_2().child(div().font_weight(FontWeight::BOLD).child(tr("Shared with you"))).child(live_sign()));
        out = out.child(soft(tr("Updates automatically while it is shared with you. Your seats, notes and bookings stay private.")));
        if let Some(b) = self.follow.bad.get(&trip) { out = out.child(div().text_sm().text_color(rgb(0xe11d48)).child(b.clone())) }
        if let Some(t) = self.follow.updated.get(&trip) { out = out.child(div().text_xs().text_color(look.soft).child(say("Updated {}.", &[&crate::words::by_the_clock(*t)]))) }
        let me = on.filter(|o| !o.1).map(|(people, _)| {
            let id = id.to_string();
            self.pill(Button::Stat("me too".into()), tr("I'm going too"), true, look, move |a, w, cx| {
                let all: Vec<String> = people.iter().cloned().chain([ME.to_string()]).collect();
                let Ok(d) = &a.data else { return };
                match edit::aboard(d, &id, &all, "new:") { Ok(steps) => a.change(tr("Added to your trips.").into(), steps, w, cx), Err(e) => log::error!("{e:#}") }
            }, cx)
        });
        let stop = self.pill(Button::Stat("unfollow".into()), tr("Stop live updates"), false, look, move |a, w, cx| {
            let steps = follow::cut(a.data.as_ref().ok().and_then(|d| d.get(FOLLOWED)), &trip);
            a.change(tr("Live updates stopped. The trip stays in TripView.").into(), steps, w, cx)
        }, cx);
        Some(out.child(button_rows(None, me.into_iter().chain([stop]).collect())))
    }

    /// For the scripts: every five seconds.
    pub(super) fn look_often(&mut self, window: &Window, cx: &mut Context<Self>) {
        let soon = Instant::now() + Duration::from_secs(5);
        for n in self.follow.next.values_mut() { *n = (*n).min(soon) }
        self.keep_following(window, cx);
    }
    /// `TRIP_SCRIPT=follow` with `TRIP_FOLLOW=tripview://share/http://127.0.0.1:<port>/f/t/<file>`: adds the trip that lies there in its fourth second, looks at it every five seconds, and ends after `TRIP_LONG` seconds. Only on a copy of the data.
    pub(super) fn play_follow(&mut self, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if t > 4. && self.follow.asked.is_some() { self.follow_now(window, cx) }
        if t > 8. {
            if self.ask.is_some() { self.leave_ask(window, cx) }
            self.look_often(window, cx);
        }
        if t > std::env::var("TRIP_LONG").ok().and_then(|l| l.parse().ok()).unwrap_or(12.) { cx.quit() }
    }

    /// For guests, on the page of the trip or of the statistics: opens TripView on this computer or phone, with the same.
    pub(super) fn guest_card(&mut self, words: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let link = crate::guest::app_link()?;
        let add = self.press_pill(Button::Stat("open in app".into()), words, true, look, move |a, _, cx| { crate::guest::open_app(&link); a.follow.tried = true; cx.notify() }, cx);
        Some(div().flex().flex_col().gap_2().child(add)
            .when(self.follow.tried, |e| e.child(div().px_1().text_sm().text_color(look.soft).child(tr("Opening TripView… If nothing happens, install TripView on this device, or copy this page's address and paste it in TripView under +.")))))
    }
}
