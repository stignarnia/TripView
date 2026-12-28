//! From a flight that leaves within a day to the one its plane is on now, with its way: a button, and one question to adsb.lol.
use super::*;
use crate::{airlines, board, edit::Step, track::Flown};
use serde_json::json;

/// "AZ1765" for "ITY1765". Many fly under letters that say nothing to others: then those.
fn number(callsign: &str) -> (String, Option<&'static str>) {
    let Some(code) = airlines::sold_as(callsign) else { return (callsign.into(), None) };
    let rest = callsign[3..].trim_start_matches('0');
    (if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) { format!("{code}{rest}") } else { callsign.into() }, Some(code))
}
/// The flight as it is saved: only what the plane itself said.
fn steps(d: &Data, f: &Flown) -> Option<(String, Vec<Step>)> {
    let up = jiff::Timestamp::from_second(f.up as i64).ok()?;
    let tz = jiff::tz::TimeZone::get(f.from.zone).ok()?;
    let (number, code) = number(f.callsign.as_deref().unwrap_or(&f.tail));
    let from = format!("place:{}", f.from.code);
    // One that is there already, the user's own too.
    let there = d.near_in_time(&from, up).find(|r| r.text("registration").is_some_and(|t| plain(t) == plain(&f.tail)) || r.text("number").map(plain) == Some(plain(&number))).map(|r| r.id.clone());
    let id = there.clone().unwrap_or_else(|| board::name(&number, up.to_zoned_datetime(tz.clone()).date(), f.from.code));
    if d.get(&id).is_some_and(|r| r.text("trip").is_some()) { return Some((id, vec![])) }
    let mut out = vec![];
    crate::add::port(d, f.from, &mut out);
    if let Some(a) = f.to { crate::add::port(d, a, &mut out); }
    let spot = |a: &tripview_core::airports::Airport| (a.lon, a.lat);
    let leg = track::Leg { tail: f.tail.clone(), from: spot(f.from), to: f.to.map_or(spot(f.from), spot), leaves: f.up, lands: f.up };
    let mut says = f.track.times(&leg, [Some(f.from.zone), f.to.map(|a| a.zone)]);
    if says["took_off"].is_null() { says["took_off"] = json!({ "local": up.to_zoned_datetime(tz).strftime("%Y-%m-%dT%H:%M:00").to_string(), "zone": f.from.zone }) }
    says["number"] = number.into(); says["from"] = from.into(); says["registration"] = f.tail.as_str().into(); says["aircraft"] = live::named(&f.kind);
    if let Some(c) = code { says["airline"] = format!("company:{c}").into() }
    if let Some(a) = f.to { says["to"] = format!("place:{}", a.code).into() }
    let known = d.get(&id);
    out.extend(says.as_object()?.iter().filter(|(k, v)| !v.is_null() && known.is_none_or(|r| r.get(k).is_none())).map(|(k, v)| Step::Set(id.clone(), k.clone(), v.clone())));
    Some((id, out))
}
fn plain(t: &str) -> String { t.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase() }

impl App_ {
    pub(super) fn where_pill(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let (id, busy) = (item.to_string(), self.live.following.as_deref() == Some(item));
        self.pill(Button::Stat("where".into()), tr(if busy { "Looking for the plane…" } else { "Where the plane is" }), true, look, move |a, w, cx| a.follow_the_plane(&id, w, cx), cx).into_any_element()
    }
    /// `TRIP_SCRIPT=where:<flight>`: its page, then the button. Only on a copy of the data.
    pub(super) fn play_where(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if t < 5. { if self.page != Page::Item(one.into()) { self.go(Page::Item(one.into()), window, cx) } } else if t < 5.2 && self.page == Page::Item(one.into()) && self.toast.is_none() { self.follow_the_plane(one, window, cx) }
        if t > 25. { cx.quit() }
    }
    fn follow_the_plane(&mut self, item: &str, window: &Window, cx: &mut Context<Self>) {
        if self.live.following.is_some() { return }
        let Some(d) = self.data.as_ref().ok() else { return };
        let Some(tail) = d.get(item).and_then(|r| r.text("registration")).map(String::from) else { return self.say_so(tr("Nobody has said yet which plane will fly it."), cx) };
        let hex = live::SERVICES.iter().find_map(|s| d.get(&live::answer_id(item, s))?.get("answer")?["hex"].as_str().map(str::to_lowercase)).filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
        let (item, runtime) = (item.to_string(), self.runtime.clone());
        self.live.following = Some(item.clone()); cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(async move { track::now_on(&tail, hex).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.live.following = None; cx.notify();
                // Meanwhile the user went elsewhere.
                if a.page != Page::Item(item) { return }
                match got {
                    Ok(Some(f)) => a.open_flown(f, window, cx),
                    Ok(None) => a.say_so(tr("adsb.lol has not heard this plane fly in the last day."), cx),
                    Err(e) => { log::warn!("the plane of a flight: {e}"); a.say_so(tr("Where the plane is: the service did not answer."), cx) }
                }
            });
        }).detach();
    }
    fn open_flown(&mut self, f: Flown, window: &mut Window, cx: &mut Context<Self>) {
        let Some((id, steps)) = self.data.as_ref().ok().and_then(|d| steps(d, &f)) else { return };
        if !steps.is_empty() && !self.keep_steps(&steps, window, cx) { return }
        self.go(Page::Item(id.clone()), window, cx);
        self.open_track();
        // It is at hand already.
        if self.shown.track.is_none() {
            if let Some(p) = f.track.points.last().filter(|p| !p.ground) { self.live.aloft = Some((id, live::Aloft { lon: p.lon, lat: p.lat, track: p.way, height: p.feet.map(|f| f * 0.3048), km_h: p.knots.map(|k| k * 1.852), old: 0., callsign: String::new() })) }
            (self.shown.track, self.shown.whole, self.shown.at) = (Some(f.track), Some(Instant::now()), None);
        }
        self.chart_map(window, cx);
    }
    /// A plane does not say where it goes. Once it is on the ground, that is known.
    pub(super) fn where_it_landed(&mut self, flight: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.shown.track.as_ref().and_then(|t| t.points.last()).filter(|p| p.ground) else { return };
        let Some(d) = self.data.as_ref().ok().filter(|d| d.get(flight).is_some_and(|r| r.text("to").is_none())) else { return };
        let Some(a) = tripview_core::airports::nearest([p.lon, p.lat], 8.) else { return };
        let Some(at) = self.shown.track.as_ref().and_then(|t| t.points.iter().rfind(|p| !p.ground)).and_then(|p| Some(jiff::Timestamp::from_second(p.at as i64).ok()?.to_zoned_datetime(jiff::tz::TimeZone::get(a.zone).ok()?))) else { return };
        let mut steps = vec![];
        let to = crate::add::port(d, a, &mut steps);
        steps.extend([("to", json!(to)), ("landed", json!({ "local": at.strftime("%Y-%m-%dT%H:%M:00").to_string(), "zone": a.zone }))].map(|(k, v)| Step::Set(flight.into(), k.into(), v)));
        self.keep_steps(&steps, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::number;
    #[test]
    fn a_callsign_becomes_a_number_only_where_it_is_one() {
        assert_eq!((number("ITY1765"), number("RYR12FA"), number("RYR821"), number("QQQ1")), (("AZ1765".into(), Some("AZ")), ("RYR12FA".into(), Some("FR")), ("FR821".into(), Some("FR")), ("QQQ1".into(), None)));
    }
}
