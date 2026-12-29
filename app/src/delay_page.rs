//! What may delay a flight, on its page: asked for while it is near, and shown with the least it can be.
use super::*;
use crate::delays::{self, AHEAD, Reason};

/// Whether it is being asked, and which flight has to wait until when, because asking failed or was done a moment ago.
#[derive(Default)]
pub(super) struct Delays { pub busy: bool, rest: BTreeMap<String, Instant>, /** Who did not answer about a flight. */ lost: BTreeMap<String, Vec<&'static str>> }

impl App_ {
    /// Asks what is due: about the flights of the trips by itself, about one that was only looked at while its page is open.
    pub(super) fn look_for_delays(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.delays.busy || !self.may_ask() || self.script.is_some() && !std::env::var("TRIP_SCRIPT").is_ok_and(|s| s.starts_with("delay:")) { return }
        let Ok(d) = &self.data else { return };
        let (now, pressed) = (jiff::Timestamp::now(), self.round.is_some());
        let open = match &self.page { Page::Item(i) => Some(i.as_str()), _ => None };
        let key = self.sky_key().filter(|k| d.spare(k.shop(), &jiff::ZonedDateTime::now().strftime("%Y-%m").to_string(), now));
        let Some(ask) = d.flights().filter(|r| (open == Some(&r.id) || r.text("trip").is_some()) && self.delays.rest.get(&r.id).is_none_or(|t| *t < Instant::now())).find_map(|r| delays::due(d, r, key.is_some(), pressed, now)) else { return };
        let (id, runtime) = (ask.flight.clone(), self.runtime.clone());
        let lists = self.cache.as_ref().and_then(|c| Some(c.parent()?.join("routes")));
        self.delays.busy = true; cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let (parts, asked, lost) = runtime.spawn(delays::gather(ask, key, lists)).await.unwrap_or_else(|e| { log::warn!("what may delay a flight: {e}"); (vec![], 0, vec![]) });
            let _ = this.update_in(cx, |a, window, cx| {
                a.delays.busy = false; cx.notify();
                // What failed is not asked again at once.
                if !lost.is_empty() || parts.is_empty() { a.delays.rest.insert(id.clone(), Instant::now() + Duration::from_secs(120)); }
                let mut names: Vec<_> = a.delays.lost.remove(&id).unwrap_or_default().into_iter().filter(|p| !parts.iter().any(|x| x.0 == *p)).chain(lost).collect();
                names.sort(); names.dedup();
                if !names.is_empty() { a.delays.lost.insert(id.clone(), names); }
                if asked > 0 { a.asked_sky(asked) }
                if !parts.is_empty() && let Some(s) = &mut a.store {
                    let name = delays::id(&id);
                    let mut said = s.get(&name).ok().flatten().and_then(|r| r.get("answer").cloned()).filter(|v| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
                    for (k, v) in parts { said[k] = v }
                    if let Err(e) = s.edit(|e| e.set(&name, "answer", said)) { log::error!("what may delay a flight: {e:#}") }
                    a.reload(window, cx);
                }
                // The next flight.
                a.look_for_delays(window, cx)
            });
        }).detach();
    }
    /// The least it will be late, each reason, and what was not looked at. `info`: the (i) beside it.
    pub(super) fn delay_card(&self, d: &Data, item: &str, look: Look, info: AnyElement) -> Option<Div> {
        let (r, now) = (d.get(item)?, jiff::Timestamp::now());
        let why = delays::reasons(d, r, now);
        let left = delays::left(r, now).filter(|_| d.is_soon(r, now));
        // It is there as long as the flight is near, and is filled as answers come.
        if why.is_empty() && !d.is_soon(r, now) { return None }
        let hours = r.moment("departs").zip(r.moment("arrives")).is_some_and(|(a, z)| !a.day_only && !z.day_only);
        let coming = self.delays.busy || self.asking_more(item) || self.sync.busy || self.may_ask() && self.delays.rest.get(item).is_none_or(|t| *t < Instant::now()) && delays::due(d, r, self.sky_key().is_some(), false, now).is_some();
        let c = late_colour(5, look);
        let small = |t: String| div().text_xs().text_color(look.soft).child(t);
        let mut all = div().flex().flex_col().gap_2();
        if let Some(m) = why.iter().filter_map(|w| w.least).max() { all = all.child(div().text_lg().font_weight(FontWeight::BOLD).text_color(late_colour(m, look)).child(say("At least {} late", &[&length(m as u64)]))) }
        let line = |w: &Reason| div().flex().items_start().gap_2().text_sm().child(div().flex_none().pt(px(2.)).child(icon(w.sign, 16., c))).child(div().flex_1().min_w_0().child(w.text.clone())).children(w.least.map(|m| div().flex_none().font_weight(FontWeight::BOLD).text_color(late_colour(m, look)).child(format!("+{}", length(m as u64)))));
        all = all.children(why.iter().map(line));
        if let Some(left) = left {
            let said = d.get(&delays::id(item)).and_then(|a| a.get("answer"));
            if left > AHEAD { all = all.child(small(tr("From 6 hours before, the plane, the airports and air traffic are looked at too.").into())) }
            else if let Some(said) = said {
                if coming { all = all.child(small(tr("Looking…").into())) } else if why.is_empty() { all = all.child(div().text_sm().child(tr("Nothing speaks for a delay so far"))) }
                if why.iter().any(|w| w.sign == "flight") { all = all.child(small(tr("If it stays this plane: the airline may change it.").into())) }
                if r.text("registration").is_none() { all = all.child(small(tr("Nobody has said yet which plane will fly it: whether it comes late is not known.").into())) }
                if let Some(why) = self.sky_key().and_then(|k| self.spared(k.shop())) { all = all.child(small(why)) }
                if self.sky_key().is_none() { all = all.child(small(tr("Without the key of SkyLink, the boards and the notices of the airports are not looked at.").into())) }
                if let Some(lost) = self.delays.lost.get(item) { let mut who: Vec<_> = lost.iter().map(|p| delays::who(p)).collect(); who.sort(); who.dedup(); all = all.child(small(say("Did not answer, so what it knows is missing here: {}", &[&who.join(", ")]))) }
                if let Some(t) = said.as_object().and_then(|o| o.values().filter_map(|v| v["asked"].as_i64()).max()).and_then(|t| jiff::Timestamp::from_second(t).ok()) { all = all.child(small(say("Looked at {}", &[&t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string()]))) }
            }
            else if coming { all = all.child(small(tr("Looking…").into())) }
            else { all = all.child(small(if hours { crate::lacking::Why::Again } else { crate::lacking::Why::NoHour }.words().into())) }
        }
        Some(card(look).flex().items_start().gap_2().child(all.flex_1().min_w_0()).child(info))
    }
    /// `TRIP_SCRIPT=how:<flight>`: how it is worked out, in drawings, down to the last one. It asks nothing.
    pub(super) fn play_how(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Item(one.into()) { self.go(Page::Item(one.into()), window, cx) }
        if t > 2. && t < 9. && self.modals.open.is_none() { self.open_modal(modal::About::Delay(one.into()), cx) }
        // `TRIP_POINT=x,y`: the pointer goes there, instead of down the page.
        if let Some((x, y)) = std::env::var("TRIP_POINT").ok().and_then(|p| { let (x, y) = p.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) }) {
            if t > 3. && !self.ignore_up { self.ignore_up = true; let at = point(px(x), px(y)); window.defer(cx, move |w, cx| { w.dispatch_event(gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent { position: at, pressed_button: None, modifiers: Default::default() }), cx); }) }
        }
        else if t > 5. { self.modals.scroll.set_offset(point(px(0.), -self.modals.scroll.max_offset().y)) }
        if t > 12. { cx.quit() }
    }
    /// `TRIP_SCRIPT=delay:<flight>`: its page, with what may delay it. It asks: only on a copy of the data.
    pub(super) fn play_delay(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Item(one.into()) { self.go(Page::Item(one.into()), window, cx); self.look_for_delays(window, cx) }
        if t > 25. { cx.quit() }
    }
}
