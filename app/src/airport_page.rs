//! The page of an airport: what it is, the time and the weather there now, and the flights one had there.
use super::*;
use crate::data::Line;

impl App_ {
    pub(super) fn airport_page(&mut self, place: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some((code, a)) = d.airport(place).map(|a| (a.code.to_string(), a)) else { return vec![] };
        let now = jiff::Timestamp::now();
        let starred = d.favourites().iter().any(|p| p == place);
        let there = jiff::tz::TimeZone::get(d.get(place).and_then(|p| p.text("zone")).unwrap_or(a.zone)).ok().map(|z| z.to_datetime(now));
        let here = there.as_ref().map_or(self.today, |t| t.date());
        let sky = weather::on(d, place, here, now);
        let gone = self.lacking(false, |d, h| crate::lacking::of_airport(d, place, a.country, here, h));
        let head = card(look).p_4().child(div().flex().items_center().gap_3().child(div().text_2xl().font_weight(FontWeight::BOLD).child(code.clone())).child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).child(a.name)).child(div().text_xs().text_color(look.soft).child(format!("{} {}", flag(a.country), country(a.country)))))
            .children(there.map(|t| div().flex_none().text_right().child(div().text_2xl().font_weight(FontWeight::BOLD).child(t.strftime("%H:%M").to_string())).child(div().text_xs().text_color(look.soft).child(day(t.date()))))))
            .children(sky.map(|w| div().pt_3().flex().items_center().gap_2().text_sm().child(icon(weather::called(w.code).1, 18., sky_colour(w.code, look))).child(format!("{} · {} / {}", tr(weather::called(w.code).0), warm(w.high), warm(w.low))).child(div().flex_1()).child(div().text_xs().text_color(look.soft).child(weather::CREDIT))));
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
        let id = place.to_string();
        let star = self.pill(Button::Star, tr(if starred { "Take the star away" } else { "Give it a star" }), starred, look, move |a, w, cx| {
            if let Some(s) = &mut a.store { if let Err(e) = edit::apply(s, &[Step::Set(crate::data::FAVOURITES.into(), id.clone(), (!starred).into())]) { log::error!("{e:#}") } }
            a.reload(w, cx);
        }, cx);
        let id = place.to_string();
        let gates = self.pill(Button::Stat("gates".into()), tr("Show the gates"), false, look, move |a, w, cx| a.show_gates(&id, None, w, cx), cx);
        let mut about = vec![];
        let mut out = vec![self.come(0, head), self.come(1, div().flex().flex_wrap().justify_center().gap_2().child(star).child(gates))];
        if let Some(b) = tripview_core::airports::about(&code) {
            let metres = |m: i64| if crate::words::miles() { format!("{} ft", thousands((m.max(0) as f64 / 0.3048).round() as u64)) } else { format!("{} m", if m < 0 { m.to_string() } else { thousands(m as u64) }) };
            let mut facts = vec![];
            let mut say_so = |name: &str, value: String| facts.push(Line { name: tr(name).into(), value, ..Default::default() });
            if !b.icao.is_empty() { say_so("Code for pilots", b.icao.into()) }
            if let Some(h) = b.height { say_so("Height above the sea", metres(h)) }
            for (i, (n, m)) in b.runways.iter().enumerate() { say_so(if i == 0 { "Runways" } else { "" }, format!("{n} · {}", metres((*m).into()))) }
            about = facts;
        }
        if let Some(m) = self.money_of(&[a.country], look) { out.push(self.heading(2, tr("Money"), look)); out.push(self.come(3, m)) }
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
        if !about.is_empty() { let n = out.len(); out.push(self.heading(n, tr("About the airport"), look)); let f = self.facts(about, look, cx); out.push(self.come(n + 1, f)) }
        out
    }
}
