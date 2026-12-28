//! The page of an airport: what it is, the time and the weather there now, and the flights one had there.
use super::*;
use crate::{card, runways};
use crate::data::Line;

impl App_ {
    pub(super) fn airport_page(&mut self, place: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let starred = self.data.as_ref().is_ok_and(|d| d.favourites().iter().any(|p| p == place));
        // The star itself is the button: empty, or full of gold.
        let (id, on) = (place.to_string(), self.springs.to(Kind::Pin, id_of(&("star", place)), if starred { 1. } else { 0. }));
        let (full, big) = (on.clamp(0., 1.), 24. + 5. * on);
        let signs = div().relative().size(px(32.)).flex().items_center().justify_center()
            .child(div().absolute().inset_0().flex().items_center().justify_center().opacity(1. - full).child(icon("star-empty", 24., look.soft)))
            .child(div().absolute().inset_0().flex().items_center().justify_center().opacity(full).child(icon("star", big, rgba(0xf5b301ff).into())));
        let star = self.cell(format!("star {place}"), false, look, signs, move |a, w, cx| {
            if let Some(s) = &mut a.store { if let Err(e) = edit::apply(s, &[Step::Set(crate::data::FAVOURITES.into(), id.clone(), (!starred).into())]) { log::error!("{e:#}") } }
            a.reload(w, cx);
        }, cx).size(px(36.)).flex_none();
        let Ok(d) = &self.data else { return vec![] };
        let Some((code, a)) = d.airport(place).map(|a| (a.code.to_string(), a)) else { return vec![] };
        let now = jiff::Timestamp::now();
        let there = jiff::tz::TimeZone::get(d.get(place).and_then(|p| p.text("zone")).unwrap_or(a.zone)).ok().map(|z| z.to_datetime(now));
        let here = there.as_ref().map_or(self.today, |t| t.date());
        let sky = weather::on(d, place, here, now);
        let waits = sky.is_none() && weather::wanted(d);
        let gone = self.lacking(false, |d, h| crate::lacking::of_airport(d, place, a.country, here, h));
        let head = card(look).p_4().child(div().flex().items_center().gap_3().child(div().text_2xl().font_weight(FontWeight::BOLD).child(code.clone())).child(star).child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).child(a.name)).child(div().text_xs().text_color(look.soft).child(format!("{} {}", flag(a.country), country(a.country)))))
            .children(there.map(|t| div().flex_none().text_right().child(div().text_2xl().font_weight(FontWeight::BOLD).child(t.strftime("%H:%M").to_string())).child(div().text_xs().text_color(look.soft).child(day(t.date()))))))
            .children(sky.map(|w| div().pt_3().flex().items_center().gap_2().text_sm().child(icon(weather::called(w.code).1, 18., sky_colour(w.code, look))).child(format!("{} · {} / {}", tr(weather::called(w.code).0), warm(w.high), warm(w.low))).child(div().flex_1()).child(div().text_xs().text_color(look.soft).child(weather::CREDIT))))
            .when(waits, |e| e.child(div().pt_3().flex().items_center().gap_2().text_sm().text_color(look.soft).child(icon("cloud", 18., look.soft)).child(format!("{} · …", tr("Weather")))));
        let all = d.at_airport(place);
        // Nearest first, of those to come.
        let coming: Vec<String> = all.iter().filter(|r| d.begins(r).is_some_and(|m| m.order() > now)).map(|r| r.id.clone()).take(3).collect();
        let past: Vec<_> = all.iter().filter(|r| d.begins(r).is_some_and(|m| m.order() <= now)).collect();
        let (left, came) = (past.iter().filter(|r| r.text("from") == Some(place)).count(), past.iter().filter(|r| r.text("to") == Some(place)).count());
        let mut facts = vec![];
        let mut say_so = |name: &str, value: String| facts.push(Line { name: tr(name).into(), value, ..Default::default() });
        if left > 0 { say_so("Left from here", count(left, "flight")) }
        if came > 0 { say_so("Landed here", count(came, "flight")) }
        if let Some(m) = d.usually_late(place, true) { say_so("Usually leaves", late_words(m)) }
        if let Some(m) = d.usually_late(place, false) { say_so("Usually lands", late_words(m)) }
        if let (Some(a), Some(z)) = (past.first().and_then(|r| d.begins(r)), past.last().and_then(|r| d.begins(r))) { say_so("First time", date(a.local.date())); if past.len() > 1 { say_so("Last time", date(z.local.date())) } }
        let (town, ids) = (d.airport_town(place), past.iter().map(|r| r.id.clone()).collect::<Vec<_>>());
        let long: Vec<_> = coming.into_iter().map(|id| { let m = d.get(&id).and_then(|r| d.minutes(r)).map(|m| (length(m), look.soft)); (id, m) }).collect();
        let looked: Vec<String> = d.looked_at(place).iter().map(|r| r.id.clone()).collect();
        let id = place.to_string();
        let monies = money::now_of(d, &[a.country.to_string()], true, jiff::Timestamp::now());
        let gates = self.pill(Button::Stat("gates".into()), tr("Show the gates"), false, look, move |a, w, cx| a.show_gates(&id, None, w, cx), cx);
        let way = way_to(a);
        let there = self.pill(Button::Stat("take me there".into()), tr("Take me there"), false, look, move |_, _, cx| cx.open_url(&way), cx);
        let (mut about, mut ground) = (vec![], None);
        let mut out = vec![self.come(0, head), self.come(1, div().flex().flex_wrap().justify_center().gap_2().child(gates).child(there))];
        if let Some(b) = tripview_core::airports::about(&code) {
            let metres = |m: i64| if crate::words::miles() { format!("{} ft", thousands((m.max(0) as f64 / 0.3048).round() as u64)) } else { format!("{} m", if m < 0 { m.to_string() } else { thousands(m as u64) }) };
            let mut facts = vec![];
            let mut say_so = |name: &str, value: String| facts.push(Line { name: tr(name).into(), value, ..Default::default() });
            if !b.icao.is_empty() { say_so("Code for pilots", b.icao.into()) }
            if let Some(h) = b.height { say_so("Height above the sea", metres(h)) }
            ground = self.runways_drawn(&code, &b.runways, look, |m| metres(m.into()), cx);
            // The drawing says it all. Only one that is not in it is listed.
            for (i, r) in b.runways.iter().enumerate().filter(|(_, r)| ground.is_none() || b.runways.len() > 1 && r.ends.is_none()) {
                let ways = runways::heading(r).map(|h| format!(" · {} / {}", runways::degrees(h), runways::degrees(h + 180))).unwrap_or_default();
                say_so(if i == 0 { "Runways" } else { "" }, format!("{}{ways} · {}", r.name, metres(r.metres.into())));
            }
            about = facts;
        }
        self.board_part(place, &code, &mut out, look, cx);
        if let Some(m) = self.money_of(monies, look) { let n = out.len(); out.push(self.heading(n, tr("Money"), look)); out.push(self.come(n + 1, m)) }
        self.lacks(gone, &mut out, look, cx);
        if !long.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("Next flights"), look));
            for (id, m) in long { let n = out.len(); let inside = div().p_2().child(self.flight_line(&id, m, look)); out.push(self.row(n, Page::Item(id), look, inside, cx)) }
        }
        if !ids.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("Your flights"), look));
            let f = self.facts(facts, look, cx); out.push(self.come(n + 1, f));
            let inside = div().px_3().py_2().flex().items_center().justify_between().text_sm().child(tr("See them all").to_string()).child(icon("open", 16., look.soft));
            out.push(self.row(n + 2, Page::Flights(town, ids), look, inside, cx));
        }
        if !looked.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("Flights you looked at"), look));
            for id in looked { let n = out.len(); let inside = div().p_2().child(self.flight_line(&id, None, look)); out.push(self.row(n, Page::Item(id), look, inside, cx)) }
        }
        let months = self.looked_away(&code);
        if !months.is_empty() {
            let go = self.pill(Button::Stat("fetch looked".into()), tr("Fetch them"), false, look, move |a, w, cx| a.bring(months.clone(), w, cx), cx);
            let n = out.len(); out.push(self.come(n, card(look).p_3().flex().items_center().gap_3().text_sm().child(div().flex_1().min_w_0().child(tr("Flights you looked at in other months are on your server.").to_string())).child(go)))
        }
        if !about.is_empty() { let n = out.len(); out.push(self.heading(n, tr("About the airport"), look)); let f = card(look).py_1().children(ground.map(|g| div().pt_2().pb_1().child(g))).children(self.lines(about, look, cx)); out.push(self.come(n + 1, f)) }
        out
    }
    /// Drawn beside the rest, and kept while this airport is on show.
    fn runways_drawn(&mut self, code: &str, all: &[tripview_core::airports::Runway], look: Look, long: impl Fn(u32) -> String, cx: &mut Context<Self>) -> Option<Div> {
        let key = (code.to_string(), look.night > 0.5, crate::words::miles());
        if self.ground.as_ref().is_none_or(|g| g.0 != key) {
            let d = runways::draw(all, key.1, long)?;
            // By night and by day it has the same place: the one before stays until the other is there.
            let before = self.ground.take().filter(|g| g.0.0 == key.0).and_then(|g| g.2);
            self.ground = Some((key.clone(), d.high, before));
            let drawn = cx.background_spawn(async move { card::png(&d.svg) });
            cx.spawn(async move |this, cx| {
                let drawn = drawn.await;
                let _ = this.update(cx, |a, cx| {
                    if let Some(g) = a.ground.as_mut().filter(|g| g.0 == key) { match drawn { Ok(b) => g.2 = Some(Arc::new(Image::from_bytes(ImageFormat::Png, b))), Err(e) => log::error!("the runways: {e:#}") } }
                    cx.notify();
                });
            }).detach();
        }
        let (_, high, picture) = self.ground.as_ref()?;
        let (high, picture) = (high * (PANEL - 66.) / runways::WIDE, picture.clone());
        let t = self.springs.to(Kind::Sheet, id_of(&("ground", code)), if picture.is_some() { 1. } else { 0. }).clamp(0., 1.);
        Some(div().w_full().max_w(px(PANEL - 66.)).mx_auto().h(px(high)).opacity(t).children(picture.map(|p| img(p).size_full().object_fit(ObjectFit::Contain))))
    }
}

/// The address that the system's own navigation opens. It has the name too: the spot alone is the middle of the runways, where no road leads.
fn way_to(a: &tripview_core::airports::Airport) -> String {
    let name = if a.name.contains(a.city) { a.name.to_string() } else { format!("{} {}", a.name, a.city) };
    let name: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("geo:{},{}?q={name}", a.lat, a.lon)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_way_to_an_airport_has_its_spot_and_name() {
        let way = |c: &str| super::way_to(tripview_core::airports::airport(c).unwrap());
        assert!(way("LIN").starts_with("geo:45.4") && way("LIN").contains(",9.2") && way("LIN").contains("Linate%20Airport"), "{}", way("LIN"));
        for a in ["GRU", "CDG", "ZRH", "CPT"] { assert!(way(a).is_ascii() && !way(a).contains(' '), "{}", way(a)); println!("{}", way(a)) }
    }
}
