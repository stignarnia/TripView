//! The whole way of a flight that lands in between: its legs, with the one that is open lit. The others open at a press, those nobody looked at yet for a question or two to SkyLink.
use super::{*, board_page::zoned_of};
use crate::{legs, routes};

impl App_ {
    /// Looks up the way of one flight, in a list that is free and that nobody counts. What it said is kept for all devices.
    pub(super) fn look_for_ways(&mut self, window: &Window, cx: &mut Context<Self>) {
        const REST: &str = "ways";
        if self.shown.ways || self.script.is_some() && std::env::var_os("TRIP_WAYS").is_none() || self.shown.rest.get(REST).is_some_and(|t| *t > Instant::now()) { return }
        let (Ok(d), Some(folder)) = (&self.data, self.cache.as_ref().and_then(|c| Some(c.parent()?.join("routes")))) else { return };
        let now = jiff::Timestamp::now();
        let Some(r) = d.lacks_its_way(match &self.page { Page::Item(i) => Some(i), _ => None }, now) else { return };
        let port = |k: &str| r.text(k).and_then(|p| d.airport(p)).map(|a| a.code);
        let (Some(from), Some(to), Some(number)) = (port("from"), port("to"), d.number(r)) else { return };
        let (id, number) = (r.id.clone(), number.chars().filter(char::is_ascii_alphanumeric).collect::<String>());
        self.shown.ways = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(async move { routes::whole(&folder, &number, from, to).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.ways = false;
                let got_stops = got.as_ref().is_ok_and(|w| !w.is_empty());
                let kept = got.and_then(|way| a.store.as_mut().ok_or_else(|| "no data".to_string())?.edit(|e| e.set(&legs::id(&id), "answer", serde_json::json!({ "asked": now.to_string(), "route": way }))).map_err(|e| format!("{e:#}")));
                match kept { Ok(_) => { a.reload(window, cx); if got_stops && a.page == Page::Item(id.clone()) { a.chart_map(window, cx) } a.look_for_ways(window, cx) } Err(e) => { log::warn!("the way of a flight: {e}"); a.shown.rest.insert(REST.into(), Instant::now() + Duration::from_secs(1800)); } }
            });
        }).detach();
    }
    /// The legs of it, each a line. Empty for a flight without a stop.
    pub(super) fn legs_rows(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let route = d.route_of(r);
        let at = |k: &str| r.text(k).and_then(|p| d.airport(p)).and_then(|a| route.iter().position(|x| x.code == a.code));
        let (Some(from), Some(to)) = (at("from"), at("to")) else { return vec![] };
        let lines: Vec<_> = route.windows(2).enumerate().map(|(n, w)| {
            let leg = d.leg_between(r, w[0].code, w[1].code);
            let hour = |m: Option<tripview_core::Moment>| m.filter(|m| !m.day_only).map(|m| time(&m));
            let whole = (from..to).contains(&n);
            // On a ticket from end to end only the first and the last hour are known.
            let ends = leg.map(|l| (hour(d.begins(l)), hour(d.ends(l)))).or_else(|| whole.then(|| (hour(d.begins(r).filter(|_| n == from)), hour(d.ends(r).filter(|_| n + 1 == to)))));
            let hours = ends.and_then(|e| match e { (None, None) => None, (a, z) => Some(format!("{} – {}", a.unwrap_or("…".into()), z.unwrap_or("…".into()))) });
            (n, w[0], w[1], leg.map(|l| l.id.clone()), hours, whole, [w[0], w[1]].map(|a| d.airport_town(&format!("place:{}", a.code))))
        }).collect();
        let ink = mix(BLUE, 0x8db4ffff, look.night);
        let busy = self.boards_busy();
        let mut out = vec![];
        for (n, a, b, known, hours, here, [x, y]) in lines {
            let colour = if here { ink } else { look.soft };
            let inside = div().px_3().py_2().flex().items_center().gap_3().child(icon("flight", 18., colour).with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2))))
                .child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).text_color(if here { ink } else { look.text }).child(format!("{} → {}", a.code, b.code))).child(div().text_xs().text_color(look.soft).truncate().child(format!("{x} → {y}"))))
                .child(div().flex_none().text_xs().text_color(look.soft).child(if here { hours.unwrap_or_else(|| tr("This flight").into()) } else { hours.unwrap_or_else(|| if busy { "…".into() } else { tr("Open this leg").to_string() }) }));
            if here { out.push(card(look).p_0().border_color(ink).child(inside).into_any_element()); continue }
            // Only the leg before and the one after can be found from here.
            let near = if n + 1 == from { Some(true) } else if n == to { Some(false) } else { None };
            let item = item.to_string();
            out.push(self.press_row(n, id_of(&("leg", &item, n)), look, inside, cx.listener(move |a, _, w, cx| match (&known, near) {
                (Some(k), _) => a.go(Page::Item(k.clone()), w, cx),
                (None, Some(before)) => a.open_leg(&item, before, w, cx),
                _ => {}
            }), cx));
        }
        out
    }
    /// Opens the leg before this one or the one after it: from the boards at hand, else SkyLink is asked for that of the stop.
    pub(super) fn open_leg(&mut self, item: &str, before: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let Some(r) = d.get(item) else { return };
        let (Some(place), Some(number)) = (r.text(if before { "from" } else { "to" }).map(String::from), d.number(r)) else { return };
        let item = item.to_string();
        let Some(stop) = d.airport(&place) else { return };
        let now = jiff::Timestamp::now();
        let number: String = number.chars().filter(char::is_ascii_alphanumeric).collect();
        // It goes on after this one lands, and came before this one leaves. The board of departures does not say when it lands: then it is soon after it left.
        let Some(moment) = (if before { d.begins(r) } else { d.ends(r).or_else(|| d.begins(r)) }).and_then(|m| m.instant()) else { return };
        let from = if before { moment - jiff::SignedDuration::from_hours(5) } else { moment };
        let fits = |row: &crate::board::Row| (row.number == number || row.also.contains(&number)) && zoned_of(row.plan, stop).is_some_and(|t| (0..=20 * 3600).contains(&if before { moment.duration_since(t).as_secs() } else { t.duration_since(moment).as_secs() }));
        let at_hand = self.board_lines().find(|(c, arrivals, row)| *c == stop.code && *arrivals == before && fits(row)).map(|l| l.2.clone());
        if let Some(row) = at_hand { self.open_from_board(&row, &place, before, window, cx); return self.same_way(&item, window, cx) }
        if from.duration_since(now).as_hours() >= 24 { return self.say_so(tr("The boards of the airports go one day ahead: this leg can be opened then."), cx) }
        let Some(key) = self.sky_key() else { return self.go(Page::Settings, window, cx) };
        if self.boards_busy() { return }
        if let Some(why) = self.spared(key.shop()) { return self.say_so(&why, cx) }
        self.boards.asking = Some(item.clone()); cx.notify();
        let (runtime, code, page) = (self.runtime.clone(), stop.code, self.page.clone());
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(async move { legs::seek(&key, code, before, &number, from, now).await }).await.unwrap_or_else(|e| Err(live::Trouble::Other(e.to_string())));
            let _ = this.update_in(cx, |a, window, cx| {
                a.boards.asking = None; cx.notify();
                match got {
                    Ok((row, asked)) => { a.asked_sky(asked); match row { Some(row) if a.page == page => { a.open_from_board(&row, &place, before, window, cx); a.same_way(&item, window, cx) } Some(_) => {} None => a.say_so(tr("This leg is not on the board of the airport."), cx) } }
                    Err(e) => { a.asked_sky(1); log::warn!("a leg: {e:?}"); a.say_so(tr("The service did not say more of this flight."), cx) }
                }
            });
        }).detach();
    }
    /// The leg that was just opened is on the same way: it need not be looked up.
    fn same_way(&mut self, other: &str, window: &Window, cx: &mut Context<Self>) {
        let (Page::Item(id), Ok(d), Some(s)) = (self.page.clone(), &self.data, &mut self.store) else { return };
        let Some(way) = d.get(&legs::id(other)).and_then(|a| a.get("answer")).cloned().filter(|_| id != other && d.get(&legs::id(&id)).is_none()) else { return };
        if let Err(e) = s.edit(|e| e.set(&legs::id(&id), "answer", way)) { return log::error!("legs: {e:#}") }
        self.reload(window, cx); self.chart_map(window, cx)
    }
    /// The hours of the stop are known: the flight becomes its legs. It can be undone, and then stays as the user wants it.
    pub(super) fn cut_flight(&mut self, flight: &str, hours: &[legs::Hours], window: &mut Window, cx: &mut Context<Self>) {
        let (Ok(d), Some(s)) = (&self.data, &mut self.store) else { return };
        let Some(raw) = s.get(flight).ok().flatten() else { return };
        let via = d.to_cut(&raw);
        if via.is_empty() || via.len() != hours.len() { return }
        let mut answer = d.get(&legs::id(flight)).and_then(|a| a.get("answer")).cloned().unwrap_or_default();
        answer["cut"] = true.into();
        let steps = legs::cut(d, &raw, &via, hours);
        let text = say("{} lands in {} on the way: it is shown leg by leg now.", &[&d.called_by(&raw), &via.iter().map(|a| d.airport_town(&format!("place:{}", a.code))).collect::<Vec<_>>().join(", ")]);
        if let Err(e) = s.edit(|e| e.set(&legs::id(flight), "answer", answer)) { return log::error!("legs: {e:#}") }
        self.change(text, steps, window, cx)
    }
}
