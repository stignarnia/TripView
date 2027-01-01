use super::*;

impl App_ {
    pub(super) fn mark(&self, item: &str, look: Look) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        d.get(item).map_or_else(|| div().into_any_element(), |r| mark(d, r, look))
    }

    pub(super) fn trip_row(&mut self, n: usize, trip: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let Some(t) = d.trip(trip) else { return div().into_any_element() };
        let with: Vec<_> = t.people.iter().filter(|p| *p != ME && *p != UNNAMED).map(|p| d.person(p).split(' ').next().unwrap_or_default().to_string()).collect();
        let first = t.items.first().cloned().unwrap_or_default();
        let sub = [if t.away.is_some() { tr("On the server").into() } else { d.contents(t) }, if with.is_empty() { String::new() } else { say("with {}", &[&with.join(", ")]) }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let inside = div().p_3().flex().items_center().gap_3().child(match &t.picture { Some(p) => img(p.clone()).flex_none().size(px(38.)).rounded(px(10.)).object_fit(ObjectFit::Cover).into_any_element(), None => self.mark(&first, look) })
            .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(t.name.clone())).child(div().text_xs().text_color(look.soft).truncate().child(sub)))
            .children(d.followed(trip).map(|_| follow_page::live_sign())).child(div().flex_none().text_xs().text_color(look.soft).child(short(t)));
        let go = Page::Trip(t.id.clone());
        self.row(n, go, look, inside, cx)
    }

    pub(super) fn trips_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let mut mine: Vec<(String, Option<Date>, Option<Date>)> = d.trips_of(ME).iter().map(|t| (t.id.clone(), t.start, t.end)).collect();
        let look_glass = icon("search", 18., look.soft);
        let mut out = vec![card(look).py_2().flex().items_center().gap_2().child(look_glass).child(div().flex_1().min_w_0().child(self.search.clone())).into_any_element()];
        if let Some(f) = &self.found {
            mine = d.trips.iter().filter(|t| f.contains(&t.id)).map(|t| (t.id.clone(), t.start, t.end)).collect();
            let ports: Vec<_> = tripview_core::airports::search(self.search.read(cx).text(), 5).into_iter().map(|a| format!("place:{}", a.code)).map(|p| (d.airport_town(&p), p)).collect();
            // What is in a year that is not here cannot be found: only the names of its trips are known.
            if let Some(y) = self.years_away(look, cx) { let n = out.len(); out.push(self.come(n, y)) }
            let flights = self.flights_found(look, cx);
            if mine.is_empty() && ports.is_empty() && flights.is_empty() { out.push(div().p_6().text_color(look.soft).child(tr("Nothing found.")).into_any_element()); return out }
            out.extend(flights);
            if !ports.is_empty() { let n = out.len(); out.push(self.heading(n, tr("Airports"), look)) }
            for (town, p) in ports {
                let n = out.len();
                let inside = div().px_3().py_2().flex().items_center().gap_3().child(div().w(px(44.)).font_weight(FontWeight::BOLD).child(p[6..].to_string())).child(div().flex_1().min_w_0().text_sm().truncate().child(town));
                out.push(self.row(n, Page::Airport(p), look, inside, cx));
            }
        }
        let Ok(d) = &self.data else { return out };
        if mine.is_empty() && self.found.is_none() { let add = self.pill(Button::AddFlights, tr("Add a flight"), true, look, |a, w, cx| a.go_add(w, cx), cx); return vec![div().p_6().flex().flex_col().gap_3().text_color(look.soft).child(tr("No trips yet.")).child(add).into_any_element()] }
        let next = mine.iter().rev().filter(|_| self.found.is_none()).find(|t| t.2.or(t.1).is_some_and(|e| e >= self.today)).map(|t| t.0.clone());
        if let Some(t) = next.as_ref().and_then(|t| d.trip(t)) {
            let start = t.items.iter().find_map(|i| { let r = d.get(i)?; Some([time(&d.begins(r)?), d.title(r)].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ")) }).unwrap_or_default();
            let (tag, name, dates, pic) = (when(t, self.today).unwrap_or_default(), t.name.clone(), span(t.start, t.end), t.picture.clone());
            let inside = div().relative().h(px(170.)).rounded(px(13.)).bg(linear_gradient(135., linear_color_stop(rgb(0x1e40af), 0.), linear_color_stop(rgb(0x0ea5e9), 1.)))
                .children(pic.map(|p| img(p).absolute().size_full().rounded(px(13.)).object_fit(ObjectFit::Cover)))
                .child(div().absolute().size_full().rounded(px(13.)).bg(linear_gradient(180., linear_color_stop(hsla(0., 0., 0., 0.), 0.2), linear_color_stop(hsla(0., 0., 0., 0.55), 1.))))
                .child(div().absolute().top_3().left_3().px_3().py_1().rounded_full().bg(rgba(ORANGE)).text_color(white()).text_xs().font_weight(FontWeight::BOLD).child(tag))
                .child(div().absolute().bottom_3().left_4().right_4().text_color(white()).child(div().text_2xl().font_weight(FontWeight::BOLD).truncate().child(name)).child(div().text_sm().child(dates)).child(div().text_sm().truncate().child(start)));
            out.push(self.row(0, Page::Trip(next.clone().unwrap()), look, inside, cx));
        }
        if let Some(c) = self.counts.get(ME).filter(|_| self.found.is_none()) { let inside = numbers(c, look); out.push(self.row(1, Page::Stats(ME.into()), look, inside, cx)) }
        let stars: Vec<_> = self.data.as_ref().ok().filter(|_| self.found.is_none()).map(|d| d.favourites().into_iter().map(|p| (d.airport_town(&p), p)).collect()).unwrap_or_default();
        if !stars.is_empty() {
            let chips: Vec<_> = stars.into_iter().map(|(town, p)| self.pill(Button::Airport(p.clone()), &format!("{} · {town}", &p[6..]), false, look, move |a, w, cx| a.go(Page::Airport(p.clone()), w, cx), cx)).collect();
            let n = out.len(); out.push(self.heading(n, tr("Your airports"), look)); out.push(self.come(n + 1, button_rows(None, chips)));
        }
        let mut year = None;
        for (id, start, _) in mine {
            if Some(&id) == next.as_ref() { continue }
            let n = out.len();
            let y = start.map(|s| s.year());
            if y != year { year = y; out.push(self.heading(n, y.map_or(tr("No date").into(), |y| y.to_string()), look)) }
            out.push(self.trip_row(n, &id, look, cx));
        }
        out
    }

    pub(super) fn trip_page(&mut self, trip: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(t) = d.trip(trip) else { return vec![] };
        if let Some(y) = t.away.clone() { let dates = span(t.start, t.end); return self.away_trip(&y, dates, look, cx) }
        let people = t.people.iter().map(|p| if p == ME { tr("You").into() } else { d.person(p) }).collect::<Vec<_>>().join(", ");
        let mut days: Vec<(Option<Date>, Vec<usize>)> = vec![];
        for (n, w) in t.ways.iter().enumerate() {
            let day = d.get(&w[0]).and_then(|r| d.begins(r)).map(|m| m.local.date());
            match days.last_mut() { Some(l) if l.0 == day => l.1.push(n), _ => days.push((day, vec![n])) }
        }
        let (picture, dates, start, ways) = (t.picture.clone(), span(t.start, t.end), t.start, t.ways.clone());
        let purpose = d.get(trip).and_then(|r| r.text("purpose")).map(|p| (match p { "business" => "business", "leisure" => "leisure", _ => "more" }, tr(&cap(p)).to_string()));
        let (rest, papers) = d.get(trip).map(|r| (d.rest(r), d.papers(r))).unwrap_or_default();
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 150.)))
            .child(div().px_1().text_color(look.soft).text_sm().child(dates).when(!crate::guest::is(), |e| e.child(div().flex().items_center().gap_1().child(icon("person", 14., look.soft)).child(people)))
            .children(purpose.map(|(i, w)| div().flex().items_center().gap_1().child(icon(i, 14., look.soft)).child(w)))))];
        let (mut first, mut buttons) = (None, vec![]);
        let id = trip.to_string();
        // One that is nobody's yet: that comes first.
        let nobody = self.data.as_ref().is_ok_and(|d| d.trip(trip).is_some_and(|t| t.owner == UNNAMED));
        let who = self.aboard_pill(&id, look, cx); if nobody { first = Some(who) } else { buttons.push(who) }
        buttons.push(self.edit_pills(&id, look, cx).0);
        buttons.push(self.pill(Button::Rename, tr("Rename"), false, look, { let id = id.clone(); move |a, w, cx| a.ask(Ask::Name(id.clone()), w, cx) }, cx));
        buttons.push(self.pill(Button::Merge, tr("Merge"), false, look, move |a, w, cx| a.ask(Ask::Merge(id.clone()), w, cx), cx));
        buttons.extend(self.share_pill(trip, look, cx));
        if ways.len() > 1 { let on = self.splitting; buttons.push(self.pill(Button::Split, if on { tr("Cancel") } else { tr("Split") }, on, look, |a, _, cx| { a.splitting = !a.splitting; a.springs.to(Kind::Sheet, id_of(&"splitting"), if a.splitting { 1. } else { 0. }); cx.notify() }, cx)) }
        if let Some(folder) = kept_maps(&self.cache) {
            let going = self.shown.map.as_ref().map(|(t, done, of)| (t == trip, done.load(std::sync::atomic::Ordering::Relaxed) * 100 / (*of).max(1)));
            let words = match going { Some((true, n)) => say("Downloading map… {}%", &[&n.to_string()]), _ if maps::is_kept(&folder, trip) => tr("Remove offline map").into(), _ => tr("Download offline map").to_string() };
            let id = trip.to_string();
            buttons.push(self.pill(Button::KeepMap, &words, going.is_some_and(|g| g.0), look, move |a, w, cx| a.keep_map(&id, w, cx), cx));
        }
        out.push(self.come(1, button_rows(first, buttons)));
        if crate::guest::is() && let Some(c) = self.guest_card(tr("Add to my Friends and family"), look, cx) { out.push(self.come(1, c)) }
        if let Some(c) = self.live_card(trip, look, cx) { out.push(self.come(1, c)) }
        if let Some(c) = self.shared_card(trip, look, cx) { out.push(self.come(1, c)) }
        if let Some(f) = self.forecast(trip, look) { out.push(self.heading(2, tr("Weather"), look)); out.push(self.come(3, f)) }
        let monies = self.data.as_ref().ok().filter(|_| !crate::guest::is()).map(|d| money::of_trip(d, trip, jiff::Timestamp::now(), self.today)).unwrap_or_default();
        if let Some(m) = self.money_of(monies, look) { out.push(self.heading(4, tr("Money"), look)); out.push(self.come(5, m)) }
        let gone = self.lacking(false, |d, h| crate::lacking::of_trip(d, trip, h));
        self.lacks(gone, &mut out, look, cx);
        let cut = self.springs.to(Kind::Sheet, id_of(&"splitting"), if self.splitting { 1. } else { 0. });
        if cut != if self.splitting { 1. } else { 0. } { self.smooth.inner.set(true) }
        for (day, rows) in days {
            let n = out.len();
            let title = day.map_or(tr("No date").to_string(), |x| match start.and_then(|s| x.since(s).ok()) { Some(s) if s.get_days() >= 0 => say("{} · day {}", &[&long_day(x), &(s.get_days() + 1).to_string()]), _ => long_day(x) });
            out.push(self.heading(n, title, look));
            for w in rows {
                if cut > 0.01 && w > 0 {
                    let id = trip.to_string();
                    let open = cut.clamp(0., 1.);
                    let cut = self.pill(Button::SplitAt(w), tr("Split here"), true, look, move |a, win, cx| if let Ok(d) = &a.data { match edit::split(d, &id, w) { Ok((steps, _)) => a.change(tr("Trip split.").into(), steps, win, cx), Err(e) => log::error!("{e:#}") } }, cx);
                    let dash = || div().flex_1().h(px(2.)).border_t_1().border_dashed().border_color(rgba(ORANGE));
                    // It unfolds, and takes the gap between the rows with it.
                    out.push(div().h(px(38. * open)).mt(px(-8. * (1. - open))).opacity(open).overflow_hidden().flex().items_center().gap_2().child(dash()).child(cut).child(dash()).into_any_element());
                }
                // From a flight to a train and the like: two journeys, with the change between them.
                let over = self.data.as_ref().ok().filter(|_| w > 0).and_then(|d| { let (a, b) = (d.get(ways[w - 1].last()?)?, d.get(ways[w].first()?)?); d.changes_over(a, b).then(|| layover(d, a, b, look)) });
                if let Some(c) = over { out.push(self.come(n + 1, c)) }
                out.push(self.way_row(n + 1, &ways[w], look, cx));
            }
        }
        self.papers(trip, papers, &mut out, look, cx);
        self.all(rest, &mut out, look, cx);
        if let Some(t) = crate::guest::updated() { let n = out.len(); out.push(self.come(n, div().pt_3().px_1().text_xs().text_color(look.soft).child(say("Updated {}. Local times.", &[&crate::words::by_the_clock(t)])))) }
        out
    }

    /// One thing on the timeline. Connecting flights are one, with their changes inside.
    pub(super) fn way_row(&mut self, n: usize, way: &[String], look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let legs: Vec<&Record> = way.iter().filter_map(|i| d.get(i)).collect();
        let Some(first) = legs.first() else { return div().into_any_element() };
        let last = legs[legs.len() - 1];
        let several = legs.len() > 1;
        let mut inside = if d.shape(first) == Shape::Journey { div().p_3().child(self.ticket(&legs, look, None)) } else {
            div().p_3().child(div().flex().items_center().gap_3().child(self.mark(&way[0], look))
                .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(d.title(first))).child(div().text_xs().text_color(look.soft).truncate().child(d.subtitle(first))))
                .child(div().flex_none().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(d.begins(first).map(|m| time(&m)).unwrap_or_default())))
        };
        if several {
            // A line of stops: where, when in, how long there, when out.
            let place = |r: &Record, f: &str| r.text(f).map(|p| d.code(p).map(String::from).unwrap_or(d.town(p))).unwrap_or_default();
            let at = |m: Option<tripview_core::Moment>| m.map(|m| time(&m)).unwrap_or_default();
            let ink = mix(BLUE, 0x8db4ffff, look.night);
            let stop = |colour: Hsla, bold: bool, left: String, right: String| div().flex().items_center().gap_3().h(px(18.)).child(div().w(px(38.)).flex_none().flex().justify_center().child(div().size(px(9.)).rounded_full().border_2().border_color(colour).bg(if bold { colour } else { look.card })))
                .child(div().w(px(42.)).flex_none().child(left)).child(div().flex_1().min_w_0().truncate().when(bold, |e| e.font_weight(FontWeight::BOLD)).child(right));
            let line = |colour: Hsla, text: String| div().flex().items_center().gap_3().h(px(20.)).child(div().w(px(38.)).h_full().flex_none().flex().justify_center().child(div().w(px(2.)).h_full().bg(colour))).child(div().w(px(42.)).flex_none()).child(div().flex_1().min_w_0().truncate().text_color(look.soft).child(text));
            let mut list = div().pt_2().text_xs().flex().flex_col();
            for (i, r) in legs.iter().enumerate() {
                if i == 0 { list = list.child(stop(ink, true, at(d.begins(r)), place(r, "from"))) }
                let words = [d.number(r).unwrap_or_default(), d.minutes(r).map(length).unwrap_or_default()].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ");
                list = list.child(line(ink, words));
                match legs.get(i + 1) {
                    Some(next) => { let wait = d.wait(r, next).map(length).unwrap_or_default(); list = list.child(stop(rgba(ORANGE).into(), false, at(d.ends(r)), format!("{} · {}", place(r, "to"), wait))) }
                    None => list = list.child(stop(ink, true, at(d.ends(last)), place(r, "to"))),
                }
            }
            inside = inside.child(list);
        }
        let go = Page::of(way);
        self.row(n, go, look, inside, cx)
    }

    /// Connecting flights: the whole of it above, then each with the change between.
    pub(super) fn way_page(&mut self, first: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let numbers = self.numbers(first, true, look, cx);
        let why = self.info(modal::About::Owed(first.into(), true), look, cx);
        let Ok(d) = &self.data else { return vec![] };
        let legs = d.way(first);
        let Some(a) = legs.first() else { return vec![] };
        let head = card(look).p_4().child(self.ticket(&legs, look, numbers));
        let title = match a.kind() { "flight" => tr("Flights"), "train" => tr("Trains"), _ => tr("Rides") };
        let rows: Vec<(String, Div, Option<Div>)> = legs.iter().enumerate().map(|(i, r)| (r.id.clone(), div().p_3().child(self.ticket(&[r], look, None)), legs.get(i + 1).map(|n| layover(d, r, n, look)))).collect();
        let owed = owed_card(d, &d.owed_on_the_way(&legs), d.missed(&legs).is_some(), look, why);
        let mut out = vec![self.come(0, head)];
        if let Some(o) = owed { out.push(self.come(1, o)) }
        let n = out.len(); out.push(self.heading(n, title, look));
        for (id, inside, change) in rows {
            let n = out.len();
            out.push(self.row(n, Page::Item(id), look, inside, cx));
            if let Some(c) = change { out.push(self.come(n + 1, c)) }
        }
        out
    }

    /// The numbers and companies above a ticket: a press on a number copies it.
    fn numbers(&mut self, item: &str, whole: bool, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let d = self.data.as_ref().ok()?;
        let legs = if whole { d.way(item) } else { vec![d.get(item)?] };
        let mut all: Vec<_> = legs.iter().map(|r| (d.number(r), d.called_by(r))).filter(|n| !n.1.is_empty()).collect();
        // One flight with a stop has one number.
        all.dedup();
        let mut out = div().flex().flex_wrap().items_center();
        let last = all.len().max(1) - 1;
        for (i, (number, called)) in all.into_iter().enumerate() {
            let end = if i < last { ", " } else { "" };
            match number.and_then(|n| Some((called.split_once(n.as_str()).map(|(a, z)| (a.to_string(), z.to_string()))?, n))) {
                Some(((before, after), n)) => {
                    let press = self.copyable(&format!("number {item} {i}"), n.clone(), look, div().child(n), cx);
                    out = out.child(before).child(press).child(format!("{}{end}", after.replacen(' ', "\u{a0}", 1)).replace(", ", ",\u{a0}"));
                }
                None => out = out.child(format!("{called}{end}")),
            }
        }
        Some(out)
    }

    /// A journey as on a ticket: who flies, from where to where, and how the times went.
    pub(super) fn ticket(&self, legs: &[&Record], look: Look, numbers: Option<Div>) -> Div {
        let large = numbers.is_some();
        let (Ok(d), Some(a), Some(z)) = (&self.data, legs.first(), legs.last()) else { return div() };
        let (from, to) = (d.end(a, true), d.end(z, false));
        let state = d.state(legs, jiff::Timestamp::now());
        let (word, colour) = match state {
            State::Cancelled => (tr("Cancelled"), late_colour(99, look)), State::Planned => (tr("Planned"), rgba(ORANGE).into()),
            State::Moving => (tr(if a.kind() == "flight" { "In the air" } else { "On the way" }), mix(BLUE, 0x8db4ffff, look.night)),
            State::Done => (tr("Arrived"), to.late.map_or(look.soft, |m| late_colour(m, look))),
        };
        let chip = div().flex_none().px_2().py(px(2.)).rounded(px(7.)).border_1().border_dashed().border_color(colour).text_color(colour).text_xs().font_weight(FontWeight::BOLD).child(word.to_uppercase());
        let mut names: Vec<_> = legs.iter().map(|r| d.called_by(r)).filter(|n| !n.is_empty()).collect();
        names.dedup();
        let names = names.join(", ");
        // Who flew it, where another one sold it.
        let mut others: Vec<_> = vec![];
        for o in legs.iter().filter_map(|r| d.operated_by(r)) { if !others.contains(&o) { others.push(o) } }
        let flew = (!others.is_empty()).then(|| div().pt_2().flex().flex_wrap().items_center().gap_2().text_xs().text_color(look.soft).child(tr("Operated by").to_string()).children(others.into_iter().map(|(name, logo)| {
            div().flex().items_center().gap_1().children(logo.map(|p| {
                // Square pictures of wide logos: the empty part above and below is left out. Four are too high for that.
                let wide = if p.file_stem().is_some_and(|n| ["AT", "EY", "JL", "LO"].iter().any(|t| *t == n)) { 24. } else { 60. };
                div().flex_none().w(px(wide + 8.)).h(px(26.)).rounded(px(7.)).bg(white()).flex().items_center().justify_center().overflow_hidden().child(crisp(p, wide).flex_none().size(px(wide)).object_fit(ObjectFit::Contain))
            })).child(div().font_weight(FontWeight::BOLD).text_color(look.text).child(name))
        })));
        let took = if legs.len() > 1 { d.way_minutes(legs) } else { d.minutes(a) };
        let via = legs.iter().map(|r| d.via(r).len()).sum::<usize>() + legs.len() - 1;
        let stops = (via > 0).then(|| count(via, if a.kind() == "flight" { "stop" } else { "change" }));
        let done = match state { State::Done => 1., State::Moving => 0.5, _ => 0. };
        let ink = mix(BLUE, 0x8db4ffff, look.night);
        // The way between: walked so far in blue, the sign of its kind on it.
        let track = div().relative().w_full().h(px(20.)).flex().items_center()
            .child(div().flex_1().h(px(0.)).border_t_2().border_dashed().border_color(if done > 0. { ink } else { look.line })).child(div().px_1().child(div().when(a.kind() == "flight", |e| e.child(icon("flight", 18., ink).with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2))))).when(a.kind() != "flight", |e| e.child(icon(icons::of(a.kind()), 18., ink)))))
            .child(div().flex_1().h(px(0.)).border_t_2().border_dashed().border_color(if done == 1. { ink } else { look.line }));
        div().child(div().flex().items_center().gap_3().child(self.mark(&a.id, look)).child(div().flex_1().min_w_0().text_sm().font_weight(FontWeight::BOLD).map(|e| match numbers { Some(n) => e.child(n), None => e.truncate().child(names) })).child(chip))
            .children(flew)
            .child(div().pt_3().flex().items_start().gap_3().child(corner(&from, false, large, look))
                .child(div().w(px(92.)).flex_none().pt_1().flex().flex_col().items_center().text_xs().text_color(look.soft).child(took.map(length).unwrap_or_default()).child(track).children(stops))
                .child(corner(&to, true, large, look)))
    }

    /// The page of a flight, a train, a bus or a car.
    pub(super) fn journey_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let numbers = self.numbers(item, false, look, cx);
        let info = self.info(modal::About::Delay(item.into()), look, cx);
        let why = self.info(modal::About::Owed(item.into(), false), look, cx);
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let code = r.text("booking").and_then(|b| d.get(b)).and_then(|b| b.text("code").or(b.text("reference"))).map(String::from);
        let filling = d.is_filling(r, jiff::Timestamp::now());
        let (mut from, mut to, riders, rest, papers, clock) = (d.end(r, true), d.end(r, false), d.riders(r), d.rest(r), d.papers(r), d.clock_change(r));
        let (coach, picture) = (r.text("coach").map(String::from), r.text("picture").and_then(|p| d.path(p)));
        let (flight, soon) = (r.kind() == "flight", d.is_soon(r, jiff::Timestamp::now()));
        let (head, purpose) = (self.ticket(&[r], look, numbers), d.purpose(r).map(|p| tr(&cap(p)).to_string()));
        let (looked, asking) = (crate::board::looked_at(r), self.asking_more(item));
        let owed = owed_card(d, &d.owed(r), false, look, why);
        let sky_there = weather::on_arrival(d, r, jiff::Timestamp::now()).map(|w| (w, r.moment("arrives_expected").or_else(|| d.ends(r)).is_some_and(|m| m.order() < jiff::Timestamp::now())));
        let hindered = self.delay_card(d, item, look, info);
        let seen = self.shown.digging.as_deref() == Some(item) || self.shown.flight == item && self.shown.track.is_some() || self.live.aloft.as_ref().is_some_and(|a| a.0 == item);
        let gone = self.lacking(seen, |d, h| crate::lacking::of_item(d, r, h));
        let left = matches!(d.state(&[r], jiff::Timestamp::now()), State::Moving | State::Done);
        // Of every flight that has left, however little is known of it: what is missing is said.
        let phases = (flight && left && !(crate::guest::is() && d.phases(r).iter().any(|p| p.1.is_none())) && r.get("cancelled") != Some(&serde_json::Value::Bool(true))).then(|| d.phases(r));
        let untimed = self.lacking(seen, |d, h| crate::lacking::untimed(d, r, h).into_iter().collect()).pop().map(|l| say("Missing: {}. {}", &[&l.name, l.why.words()]))
            .or_else(|| (d.state(&[r], jiff::Timestamp::now()) == State::Done && phases.as_ref().is_some_and(|p| p.iter().any(|p| p.1.is_none()))).then(|| tr("Conflicting times received").into()));
        if filling {
            for (end, keys) in [(&mut from, [("from_terminal", "Terminal"), ("from_gate", "Gate"), ("", "")]), (&mut to, [("to_terminal", "Terminal"), ("to_gate", "Gate"), ("belt", "Baggage belt")])] {
                for (k, n) in keys.into_iter().filter(|k| !k.0.is_empty()) { if !end.signs.iter().any(|s| s.0 == k) { end.signs.push((k, tr(n).into(), "–".into())) } }
                end.signs.sort_by_key(|s| ["check_in", "from_terminal", "to_terminal", "from_gate", "to_gate"].iter().position(|k| *k == s.0).unwrap_or(9));
            }
        }
        let sky_waits = sky_there.is_none() && gone.iter().any(|l| l.sign == "cloud" && l.why == crate::lacking::Why::Again);
        let next = d.next(r, jiff::Timestamp::now()).map(|(w, m)| say(w, &[&if m < 2880 { length(m as u64) } else { count(m as usize / 1440, "day") }]));
        self.counting = next.is_some();
        let page = d.site_to_check_in(r, jiff::Timestamp::now());
        // Only for a flight still to come: what the rules were for an old one is not known.
        let bags = d.airline(r).filter(|_| !crate::guest::is() && d.state(&[r], jiff::Timestamp::now()) == State::Planned).and_then(|f| bags::of(d, f.brand.code).or_else(|| (!bags::has_come(d)).then(|| bags::Cabin { under: Default::default(), above: Default::default(), page: bags::SITE.into(), checked: None })));
        let page = page.map(|u| div().mt_2().flex().justify_center().child(self.pill(Button::CheckIn, tr("Airline website"), true, look, move |_, _, cx| cx.open_url(&u), cx)));
        let sky = self.sky(item, look, cx);
        // Like the stub of a ticket: what one shows or looks for.
        let mut stub = vec![];
        for (key, name, value) in from.signs.iter().cloned() { stub.push(self.sign(&format!("stub {key}"), name, value, look, cx)) }
        let mine = riders.iter().find(|p| p.id == ME);
        if let Some(s) = mine.and_then(|m| m.seat.clone()) { stub.push(self.sign("seat", tr("Seat").into(), s, look, cx)) }
        if let Some(c) = coach.or(mine.and_then(|m| m.facts.iter().find(|l| l.of.iter().any(|o| o.1.ends_with("/coach"))).map(|l| l.value.clone()))) { stub.push(self.sign("coach", tr("Coach").into(), c, look, cx)) }
        if let Some(c) = code { stub.push(self.sign("code", tr("Booking code").into(), c, look, cx)) }
        if let Some(p) = purpose { stub.push(self.sign("purpose", tr("Purpose").into(), p, look, cx)) }
        let next = next.map(|n| div().mt_3().flex().justify_center().text_lg().font_weight(FontWeight::BOLD).text_color(mix(BLUE, 0x8db4ffff, look.night)).child(n));
        let head = card(look).p_4().child(head).children(next).children(page).when(!stub.is_empty(), |e| e.child(div().mt_4().pt_3().border_t_1().border_dashed().border_color(look.line).flex().flex_wrap().gap_2().children(stub)));
        let (shared, share) = (item.to_string(), tr("Ticket to share"));
        let (change, booked) = self.edit_pills(item, look, cx);
        let aboard = self.data.as_ref().is_ok_and(|d| d.get(item).is_some_and(|r| r.text("trip").is_some())).then(|| self.aboard_pill(item, look, cx));
        let where_ = soon.then(|| self.where_pill(item, look, cx));
        let share = self.pill(Button::Stat("pass".into()), share, false, look, move |a, w, cx| a.go(Page::Pass(shared.clone()), w, cx), cx);
        let mut out: Vec<AnyElement> = [sky, picture.map(|p| photo(p, 170.).mb_1()), Some(head)].into_iter().flatten().map(|e| self.come(0, e)).collect();
        out.push(self.come(1, div().child({ let (first, change) = if looked { (Some(change), where_) } else { (where_, Some(change)) }; button_rows(first, change.into_iter().chain(aboard).chain(booked).chain([share]).collect()) }).when(looked, |e| e.child(div().pt_2().child(div().w_full().text_center().text_sm().text_color(look.soft).child(tr(if asking { "Loading gate…" } else { "Not in your trips" }).to_string()))))));

        // On the page of its trip it says more; one that was moved into another trip says it here.
        let live = self.data.as_ref().ok().and_then(|d| Some((d.followed(item)?, d.get(item)?.text("trip")?.to_string())));
        if let Some((from, trip)) = live { let c = if from == trip { Some(div().flex().justify_center().child(follow_page::live_sign())) } else { self.live_card(item, look, cx) }; if let Some(c) = c { out.push(self.come(1, c)) } }
        let legs = self.legs_rows(item, look, cx);
        if !legs.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("The whole flight"), look));
            out.extend(legs);
            let n = out.len(); out.push(self.come(n, div().px_1().text_xs().text_color(look.soft).child(tr("This flight has a stopover. Source: Virtual Radar Server"))));
        }
        let turned = from.late.zip(to.late).map(|(a, z)| z - a);
        for (end, sign, title) in [(from, if flight { "takeoff" } else { icons::of(item.split(':').next().unwrap()) }, tr("Departure")), (to, if flight { "landing" } else { icons::of(item.split(':').next().unwrap()) }, tr("Arrival"))] {
            let leaving = title == tr("Departure");
            let n = out.len(); out.push(self.heading(n, title, look));
            let c = self.end_card(end, sign, leaving, look, cx); out.push(self.come(n + 1, c));
        }
        if let Some(all) = phases {
            let n = out.len(); out.push(self.heading(n, tr("Gate to gate"), look));
            let whole = all.iter().filter_map(|p| p.1).sum::<i64>().max(1) as f32;
            let ink = |up: bool| if up { mix(BLUE, 0x8db4ffff, look.night) } else { Hsla::from(rgba(ORANGE)) };
            // As long as they took, but never too short to be seen.
            let bar = div().flex().gap_1().h(px(8.)).children(all.map(|(_, m, up)| { let mut e = div().h_full().min_w(px(6.)).rounded_full().bg(if m.is_some() { ink(up) } else { look.line }); e.style().flex_grow = Some(m.map_or(0.34, |m| m as f32 / whole)); e.style().flex_basis = Some(px(0.).into()); e }));
            let words = div().pt_2().flex().justify_between().gap_2().children(all.into_iter().enumerate().map(|(i, (name, m, _))| div().when(i == 1, |e| e.text_center()).when(i == 2, |e| e.text_right())
                .child(div().text_sm().font_weight(FontWeight::BOLD).child(m.map_or("–".into(), |m| length(m as u64)))).child(div().text_xs().text_color(look.soft).child(tr(name).to_string()))));
            out.push(self.come(n + 1, card(look).child(bar).child(words).children(untimed.map(|s| div().pt_2().text_sm().text_color(look.soft).child(s)))));
        }
        let mut notes = vec![];
        if let Some(((code, c), past)) = sky_there { let (word, sign) = weather::called(code); notes.push((sign, sky_colour(code, look), say(if past { "{}, {} when you arrived" } else { "{}, {} when you arrive" }, &[tr(word), &warm(c)]))) }
        if sky_waits { notes.push(("cloud", look.soft, tr("Weather on arrival: …").into())) }
        if let Some(m) = turned.filter(|m| m.abs() >= 5) { notes.push(("clock", late_colour(if m < 0 { 0 } else { m }, look), say(if m < 0 { "{} recovered in flight" } else { "{} lost in flight" }, &[&length(m.unsigned_abs())]))) }
        if let Some(m) = clock.filter(|_| flight) { notes.push(("clock", look.soft, if m == 0 { tr("Same time zone").into() } else { say(if m > 0 { "Clocks go forward {}" } else { "Clocks go back {}" }, &[&length(m.unsigned_abs())]) })) }
        if self.shown.digging.as_deref() == Some(item) { notes.push(("flight", look.soft, tr("Loading flight track…").into())) }
        if !notes.is_empty() { let n = out.len(); out.push(self.come(n, card(look).flex().flex_col().gap_2().children(notes.into_iter().map(|(i, c, t)| div().flex().items_start().gap_2().text_sm().text_color(c).child(div().flex_none().pt(px(2.)).child(icon(i, 16., c))).child(div().flex_1().min_w_0().child(t)))))) }
        if let Some(o) = owed { let n = out.len(); out.push(self.come(n, o)) }
        if let Some(hindered) = hindered {
            let n = out.len(); out.push(self.heading(n, tr("Possible delays"), look));
            out.push(self.come(n + 1, hindered));
        }
        self.last_days(item, &mut out, look, cx);
        self.lacks(gone, &mut out, look, cx);
        if !riders.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("On board"), look));
            for p in riders { let n = out.len(); let c = self.rider(item, p, flight, look, cx); out.push(self.come(n, c)) }
        }
        if let Some(b) = bags {
            let n = out.len(); out.push(self.heading(n, tr("Hand baggage"), look));
            let line = |name: &str, bag: &bags::Bag| { let about = bag.every.map(|e| tr(if e { "Included" } else { "Depends on the ticket" }).to_string());
                div().flex().items_start().justify_between().gap_3().child(div().flex_none().child(div().text_sm().font_weight(FontWeight::BOLD).child(tr(name).to_string())).children(about.map(|a| div().text_xs().text_color(look.soft).child(a)))).child(div().min_w_0().text_sm().text_right().child(bag.words())) };
            let from = b.checked.map_or("CarrySizer".into(), |c| say("Economy allowance. Source: CarrySizer, {}. Check with the airline.", &[&date(c)]));
            let inside = div().p_3().flex().flex_col().gap_3().child(line("Under the seat", &b.under)).child(line("Overhead bin", &b.above))
                .child(div().flex().items_center().justify_between().text_xs().text_color(look.soft).child(div().flex_1().min_w_0().child(from)).child(icon("open", 14., look.soft)));
            let page = b.page; out.push(self.press_row(n + 1, id_of(&Button::Link(page.clone())), look, inside, move |_, _, cx| cx.open_url(&page), cx));
        }
        self.papers(item, papers, &mut out, look, cx);
        self.all(rest, &mut out, look, cx);
        out
    }

    /// Planned and real, large and in colour, then all else that is known of this end.
    pub(super) fn end_card(&mut self, end: End, sign: &'static str, leaving: bool, look: Look, cx: &mut Context<Self>) -> Div {
        let colour = end.late.map_or(look.text, |m| late_colour(m, look));
        let moved = end.real.is_some() && end.real != end.planned;
        let shown = end.real.clone().or(end.planned.clone()).unwrap_or_default();
        let place = end.code.as_ref().map_or(end.town.clone(), |c| format!("{} · {c}", end.town));
        let tile = div().flex_none().size(px(38.)).rounded(px(12.)).flex().items_center().justify_center().bg(colour.opacity(0.13)).child(icon(sign, 20., colour));
        let place = self.copyable(&format!("{leaving} place"), place.clone(), look, div().text_sm().font_weight(FontWeight::BOLD).truncate().child(place), cx);
        let place = div().flex().items_center().gap_1().child(div().min_w_0().child(place)).children(end.airport.clone().filter(|_| !crate::guest::is()).map(|p| {
            let id = id_of(&(leaving, "airport")); let level = self.level(id).max(0.);
            div().id(id).relative().flex_none().size(px(24.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 12., look.wave)).child(icon("open", 14. + 2. * level, mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level))).on_click(cx.listener(move |a, _, w, cx| a.go(Page::Airport(p.clone()), w, cx)))
        }));
        let day = self.copyable(&format!("{leaving} date"), end.date.clone(), look, div().text_xs().text_color(look.soft).child(end.date), cx);
        let clock = self.copyable(&format!("{leaving} time"), shown.clone(), look, div().flex().items_baseline().justify_end().gap_2()
            .when(moved, |e| e.child(div().text_sm().text_color(look.soft).line_through().child(end.planned.unwrap_or_default()))).child(div().text_2xl().font_weight(FontWeight::BOLD).text_color(colour).child(shown)), cx);
        let mut out = card(look).child(div().flex().items_center().gap_3().child(tile).child(div().flex_1().min_w_0().child(place).child(day))
            .child(div().flex_none().text_right().child(clock).children(end.late.map(|m| div().flex().justify_end().child(late_chip(m, look))))));
        for (name, value, late) in end.steps {
            let c = late.map_or(look.text, |m| late_colour(m, look));
            out = out.child(self.copyable(&format!("{leaving} {name}"), value.clone(), look, div().pt_2().flex().text_sm().child(div().flex_1().text_color(look.soft).child(name)).child(div().font_weight(FontWeight::BOLD).text_color(c).child(value)), cx));
        }
        let gate = end.signs.iter().find(|s| s.0.ends_with("_gate") && s.2 != "–").map(|s| s.2.clone()).zip(end.airport);
        if !end.signs.is_empty() { let signs: Vec<_> = end.signs.into_iter().map(|(k, n, v)| self.sign(k, n, v, look, cx)).collect(); out = out.child(div().pt_3().flex().flex_wrap().gap_2().children(signs)) }
        if let Some((g, p)) = gate { let go = self.pill(Button::Stat(format!("gate {leaving}")), tr("Show on map"), false, look, move |a, w, cx| a.show_gates(&p, Some(g.clone()), w, cx), cx); out = out.child(div().pt_3().flex().child(go)) }
        out
    }

    /// A small sign as in an airport: gates are yellow.
    pub(super) fn sign(&mut self, key: &str, name: String, value: String, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let gate = key.ends_with("gate") || key.ends_with("platform");
        let (back, ink, soft): (Hsla, Hsla, Hsla) = if gate { (rgb(0xffd21f).into(), rgb(0x1f1a00).into(), rgb(0x6b5a00).into()) } else { (mix(0x2563eb14, 0x6b9bff26, look.night), look.text, look.soft) };
        self.copyable(&format!("sign {key}"), value.clone(), look, div().px_3().py_1().rounded(px(10.)).bg(back).child(div().text_xs().text_color(soft).child(name)).child(div().font_weight(FontWeight::BOLD).text_color(ink).child(value)), cx)
    }

    /// Someone on board, with their seat drawn.
    pub(super) fn rider(&mut self, item: &str, p: Rider, flight: bool, look: Look, cx: &mut Context<Self>) -> Div {
        let id = format!("{item} {}", p.id);
        let level = self.level(id_of(&Button::Copy(format!("{id} seat")))).max(0.);
        let name = self.copyable(&format!("{id} name"), p.name.clone(), look, div().font_weight(FontWeight::BOLD).truncate().child(p.name.clone()), cx);
        let class = p.cabin.map(|c| {
            let ink: Hsla = match c.to_lowercase().as_str() { "economy" => mix(0x0d9488ff, 0x5eead4ff, look.night), "business" | "first" => mix(0xb7791fff, 0xfcd34dff, look.night), _ => mix(0x7c3aedff, 0xc4b5fdff, look.night) };
            let word = cap(tr(&c));
            self.copyable(&format!("{id} class"), word.clone(), look, div().flex().child(div().flex().items_center().gap_1().pl_1().pr_2().py(px(2.)).rounded(px(10.)).bg(ink.opacity(0.14)).text_xs().font_weight(FontWeight::BOLD).text_color(ink).child(icon("seat", 14., ink)).child(word)), cx)
        });
        let kind = p.seat_type.clone().filter(|k| flight && ["window", "middle", "aisle"].contains(&k.as_str()));
        let words = p.seat_type.map(|k| tr(&k).to_string());
        let seat = (p.seat.is_some() || words.is_some()).then(|| {
            let copied = [p.seat.clone(), words.clone()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            self.copyable(&format!("{id} seat"), p.seat.clone().unwrap_or(copied), look, div().flex().items_center().gap_3().children(kind.map(|k| cabin_row(&k, level, look)))
                .child(div().text_right().children(p.seat.map(|s| div().text_xl().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(s))).children(words.map(|w| div().text_xs().text_color(look.soft).child(w)))), cx)
        });
        let facts = (!p.facts.is_empty()).then(|| div().pt_1().children(self.lines(p.facts, look, cx)));
        card(look).child(div().flex().items_center().gap_3().child(face(&p.id, &p.name, 38.)).child(div().flex_1().min_w_0().flex().flex_col().gap_1().child(name).children(class)).children(seat.map(|s| div().flex_none().child(s)))).children(facts)
    }

    pub(super) fn settings_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let spoken = LANGUAGES.iter().position(|l| l.0 == language()).unwrap_or(0);
        let tongue = self.dropdown("Language", LANGUAGES.iter().map(|l| l.2).collect(), spoken, look, |a, i, w, cx| a.set_language(LANGUAGES[i].0, w, cx), cx);
        let units = self.choice(vec![("Kilometres", !miles()), ("Miles", miles())], look, |a, i, w, cx| a.set_miles(i == 1, w, cx), cx);
        let dark = self.dark;
        let shade_of = self.choice(vec![("Light", !dark), ("Dark", dark)], look, |a, i, _, cx| if a.dark != (i == 1) { a.switch_style(cx); a.keep_style() }, cx);
        let sync = self.syncing(look, cx);
        let shops = self.dropdown("Service", live::SHOPS.iter().map(|s| s.name).collect(), self.live.shop, look, |a, i, _, cx| if a.live.shop != i { a.live.shop = i; a.live.tried = Server::Unasked; a.show_key(cx) }, cx);
        let trying = matches!(self.live.tried, Server::Asking);
        let mut keys = vec![self.pill(Button::KeyCheck, if trying { tr("Checking…") } else { tr("Check and save") }, true, look, |a, w, cx| a.check_key(w, cx), cx)];
        let shop = self.live.shop;
        let mine = self.live.keys.iter().any(|k| k.shop == shop);
        if mine { keys.push(self.pill(Button::KeyForget, tr("Remove key"), false, look, move |a, w, cx| { a.keep_key(&live::SHOPS[shop], None, w, cx); a.live.tried = Server::Good("Removed."); a.show_key(cx) }, cx)) }
        let tried = match &self.live.tried { Server::Good(s) => Some((tr(s).to_string(), rgb(0x16a34a))), Server::Bad(s) => Some((s.clone(), rgb(0xe11d48))), _ => None };
        // Of each that has a key, and only in its own words: what the app counts misses what was asked elsewhere.
        let when = |t: jiff::Timestamp| t.to_zoned_datetime(jiff::tz::TimeZone::system());
        let limits: Vec<_> = self.live.keys.iter().map(|k| k.shop()).map(|s| {
            let said = match self.data.as_ref().ok().and_then(|d| d.told(s, jiff::Timestamp::now())) {
                Some((left, of, until, asked)) => {
                    let all = match until { Some(u) => say("{} of {} left until {}", &[&left.to_string(), &of.to_string(), &crate::words::day(when(u).date())]), None => say("{} of {} left this month", &[&left.to_string(), &of.to_string()]) };
                    format!("{all} · {}", say("updated {} at {}", &[&crate::words::day(when(asked).date()), &when(asked).strftime("%H:%M").to_string()]))
                }
                None => tr("Remaining requests unknown.").to_string(),
            };
            let name = if s.name == s.service_name() { s.name.to_string() } else { format!("{} · {}", s.service_name(), s.name) };
            div().pt_2().text_xs().text_color(look.soft).child(div().font_weight(FontWeight::BOLD).text_color(look.text).child(name)).child(said)
        }).collect();
        // Of the service with several shops: how they are chosen, and what is kept, of all of them together.
        let boxes = self.live.keys.iter().filter(|k| !k.shop().today).count();
        let how = (boxes > 1).then(|| div().pt_1().text_xs().text_color(look.soft).child(tr("With several AeroDataBox keys, TripView uses the one that renews first, then the next.").to_string()));
        let kept = (boxes > 0).then(|| div().pt_1().text_xs().text_color(look.soft).child(tr("One third of your AeroDataBox requests is reserved for upcoming flights. Past flights and aircraft age wait for the next renewal.").to_string()));
        let flights = div().text_sm().child(div().text_color(look.soft).child(tr("Add API keys to get gates, delays, baggage belts and aircraft for upcoming flights. Free plans are enough, and keys sync to all your devices. Add more than one to spread requests across services. Everything else works without keys.")))
            .child(div().pt_3().child(shops)).child(self.input(tr("Key"), &self.key, look)).child(div().pt_3().flex().flex_col().gap_2().children(keys))
            .children(tried.map(|(s, c)| div().pt_2().text_color(c).child(s))).children(limits).children(how).children(kept);
        let (sync, flights) = (self.growing("sync", true, sync, look, cx), self.growing("flights", self.open != Some("Service"), flights, look, cx));
        let finds = self.data.as_ref().is_ok_and(|d| places::service(d).is_some());
        let own = self.place_service.read(cx).text().trim().to_string();
        let lookup = self.choice(vec![("On", finds), ("Off", !finds)], look, |a, i, w, cx| { let to = if i == 1 { places::OFF.to_string() } else { a.place_service.read(cx).text().trim().to_string() }; a.set_places(&to, w, cx) }, cx);
        let mut lookup = div().text_sm().child(div().pb_3().text_color(look.soft).child(tr("To place new stations and hotels on the map, their name and address are sent to OpenStreetMap. No personal data or dates are sent."))).child(lookup);
        if finds {
            let bad = !own.is_empty() && !own.starts_with("https://");
            lookup = lookup.child(self.input(tr("Custom Nominatim server (optional)"), &self.place_service, look))
                .when(bad, |e| e.child(div().pt_2().text_color(rgba(ORANGE)).child(tr("The address must start with https://"))))
                .child(div().pt_3().flex().flex_col().child(self.pill(Button::PlaceService, tr("Save"), false, look, |a, w, cx| { let t = a.place_service.read(cx).text().trim().to_string(); if t.is_empty() || t.starts_with("https://") { a.set_places(&t, w, cx) } }, cx)))
                .child(div().pt_2().text_xs().text_color(look.soft).child("© OpenStreetMap contributors, ODbL"));
        }
        let lookup = self.growing("places", true, lookup, look, cx);
        let shows = self.data.as_ref().is_ok_and(weather::wanted);
        let skies = self.choice(vec![("Show weather", shows), ("Hide weather", !shows)], look, |a, i, w, cx| { a.keep_setting(weather::SETTING, if i == 0 { "on" } else { "off" }, w, cx); a.look_at_the_sky(w, cx) }, cx);
        let degrees = self.choice(vec![("Celsius", !fahrenheit()), ("Fahrenheit", fahrenheit())], look, |a, i, w, cx| { use_fahrenheit(i == 1); a.keep_setting(weather::DEGREES, if i == 1 { "F" } else { "C" }, w, cx) }, cx);
        let skies = div().text_sm().child(div().pb_3().text_color(look.soft).child(tr("Show a 16-day forecast for your destinations and save past weather. Approximate locations (within about 10 km) are sent to Open-Meteo, plus dates for trips older than three months. No personal data is sent."))).child(skies)
            .when(shows, |e| e.child(div().pt_3().child(degrees)).child(div().pt_2().text_xs().text_color(look.soft).child(weather::CREDIT)));
        let skies = self.growing("weather", true, skies, look, cx);
        let monies = self.home_money(look, cx);
        let here = self.data.as_ref().map(|d| { let n = |k: &str| d.trips.iter().flat_map(|t| &t.items).filter(|i| i.starts_with(k)).count(); say("{} on this device", &[&[count(d.trips.len(), "trip"), count(n("flight:"), "flight"), count(n("stay:"), "stay")].join(" · ")]) }).unwrap_or_default();
        // Counted once, for it looks at every file.
        let room = kept_maps(&self.cache).map(|f| *self.shown.maps.get_or_insert_with(|| maps::size(&f))).filter(|n| *n > 0).map(|n| {
            let away = self.pill(Button::ForgetMaps, tr("Delete"), false, look, |a, _, cx| if let (Some(f), None) = (kept_maps(&a.cache), &a.shown.map) { if let Err(e) = maps::forget(&f) { log::error!("the maps: {e}") } a.shown.maps = None; cx.notify() }, cx);
            div().pt_3().flex().items_center().justify_between().gap_2().child(div().flex_1().min_w_0().child(say("Offline maps: {} MB", &[&(n >> 20).max(1).to_string()]))).child(away)
        });
        #[cfg(target_os = "android")]
        let notices = {
            let words = if crate::notify::allowed() { "You get reminders and changes to your trips even when TripView is closed." } else { "Notifications are off. Turn them on to get reminders and changes to your trips." };
            let all = div().text_sm().child(div().pb_3().text_color(look.soft).child(tr(words))).child(div().flex().flex_col().child(self.pill(Button::Notices, tr("Notification settings"), false, look, |_, _, _| crate::notify::open(false), cx)));
            vec![self.heading(15, tr("Notifications").to_string(), look), { let all = self.growing("notices", true, all, look, cx); self.come(16, all) }]
        };
        #[cfg(not(target_os = "android"))]
        let notices: Vec<AnyElement> = vec![];
        let moving = self.moving_card(look, cx); let moving = self.growing("moving", true, moving.text_sm(), look, cx);
        let licences = self.row(20, Page::Licences, look, div().px_3().py_2().flex().items_center().justify_between().text_sm().child(tr("Open source licences").to_string()).child(icon("open", 16., look.soft)), cx);
        let mut all = vec![self.heading(0, tr("Language").to_string(), look), self.come(1, tongue), self.heading(2, tr("Appearance").to_string(), look), self.come(3, shade_of), self.heading(4, tr("Distances").to_string(), look), self.come(5, units), self.heading(6, tr("Your currency").to_string(), look), self.come(7, monies), self.heading(8, tr("Sync").to_string(), look), self.come(9, sync), self.heading(10, tr("Flights to come").to_string(), look), self.come(11, flights), self.heading(12, tr("Place lookup").to_string(), look), self.come(13, lookup), self.heading(14, tr("Weather").to_string(), look), self.come(15, skies)];
        all.extend(notices);
        all.extend([self.heading(16, tr("Your data").to_string(), look), self.come(17, card(look).text_sm().child(here).children(room)), self.heading(18, tr("Export and import").to_string(), look), self.come(19, moving), licences]);
        all
    }

    /// What is being asked, over the panel.
    pub(super) fn asked(&mut self, look: Look, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = if self.ask.is_some() { 1. } else { 0. };
        let (come, down) = (self.springs.to(Kind::Sheet, id_of(&"asked"), open), if self.ask_held.is_some() { self.ask_down } else { self.springs.to(Kind::Sheet, id_of(&"pulled"), 0.) });
        if come != open || self.ask_held.is_none() && down != 0. { window.request_animation_frame() }
        if self.ask.is_some() { self.asked = self.ask.clone() } else if come < 0.02 { if self.asked.take().is_some() { self.drawn.picks = ScrollHandle::new() } }
        let ask = self.asked.clone()?;
        let Ok(d) = &self.data else { return None };
        let mut picks: Vec<(String, String, String)> = vec![]; // id, name, below it
        let taking = self.import_words();
        // What it is about, where there is only yes or no.
        let mut with: Option<String> = None;
        let (title, note, typed) = match &ask {
            Ask::Import => { let (what, note) = taking.as_ref()?; with = Some(what.clone()); (tr("Import this file?"), Some(note.as_str()), None) }
            Ask::Name(r) => (tr("Rename"), None, Some(if r.starts_with("person:") { tr("Name of the person") } else { tr("Name of the trip") })),
            Ask::Merge(trip) => {
                let this = d.trip(trip)?;
                let far = |t: &Trip| match (t.start, this.start) { (Some(a), Some(b)) => a.since(b).map_or(i32::MAX, |s| s.get_days().abs()), _ => i32::MAX };
                let mut near: Vec<_> = d.trips.iter().filter(|t| t.away.is_none() && t.id != *trip && t.owner == this.owner).collect();
                near.sort_by_key(|t| far(t));
                picks.extend(near.into_iter().take(12).map(|t| (t.id.clone(), t.name.clone(), format!("{} · {}", span(t.start, t.end), d.contents(t)))));
                (tr("Merge with which trip?"), Some(tr("Its contents will be moved here.")), None)
            }
            Ask::Paper(_, file) | Ask::Other(_, file) => {
                let is = d.get(file).and_then(|f| f.text("sort"));
                picks.extend(SORTS.iter().map(|(id, name)| (id.to_string(), tr(name).to_string(), if is == Some(id) { tr("Keep current").to_string() } else { String::new() })));
                picks.push(("away".into(), tr("Remove").into(), String::new()));
                (tr("Document type"), None, None)
            }
            Ask::Move(item) | Ask::Add(item) => {
                let (this, from) = (d.get(item)?, d.begins(d.get(item)?).map(|m| m.local.date()));
                // The days from it to the nearest day of the trip.
                let far = |t: &Trip| match (t.start.or(t.end), t.end.or(t.start), from) { (Some(a), Some(z), Some(on)) => on.since(on.clamp(a, z.max(a))).map_or(i32::MAX, |s| s.get_days().abs()), _ => i32::MAX };
                let mut near: Vec<_> = d.trips.iter().filter(|t| t.away.is_none() && Some(t.id.as_str()) != this.text("trip")).collect();
                near.sort_by_key(|t| far(t));
                let these = near.iter().take_while(|t| far(t) <= 1).count().min(12);
                picks.extend(near.into_iter().take(12).map(|t| (t.id.clone(), t.name.clone(), format!("{} · {}", span(t.start, t.end), d.contents(t)))));
                // Below the trips of those days, above all others.
                if matches!(ask, Ask::Add(_)) { picks.insert(these, ("new".into(), tr("A new trip").into(), this.text("to").map(|p| d.city(p)).unwrap_or_default())) }
                (tr("Into which trip?"), None, None)
            }
            Ask::Delete(id) => {
                let all = d.trip(id).map_or(0, |t| t.items.len());
                if all > 0 { with = Some(say("Including its contents: {}", &[&d.contents(d.trip(id)?)])) }
                (tr("Delete?"), Some(tr("It will be deleted from all your devices. You can undo right after.")), None)
            }
            Ask::Aboard(id) => (tr("Travellers"), Some(tr(if id.starts_with("trip:") { "Applies to the whole trip." } else { "Only this item. New travellers are also added to the trip." })), Some(tr("New person"))),
        };
        let mut list = if let Ask::Aboard(id) = &ask { self.aboard_rows(id, look, cx) } else { vec![] };
        for (id, name, sub) in picks {
            let person = id.starts_with("person:");
            let inside = div().px_3().py_2().flex().items_center().gap_3().when(person, |e| e.child(face(&id, &name, 28.))).child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).truncate().child(name.clone())).when(!sub.is_empty(), |e| e.child(div().text_xs().text_color(look.soft).truncate().child(sub))));
            // What else it is, is typed in the very row.
            if id == "other" && matches!(ask, Ask::Other(..)) {
                let inside = div().child(div().text_sm().font_weight(FontWeight::BOLD).child(name)).child(self.input(tr("Description (optional)"), &self.name, look));
                list.push(self.growing("else", true, inside, look, cx).flex_none().into_any_element()); continue
            }
            let ask = ask.clone();
            list.push(self.press_row(0, id_of(&Button::Pick(id.clone())), look, inside, cx.listener(move |a, _, w, cx| a.answer(&ask, &id, w, cx)), cx));
        }
        let save = (typed.is_some() || matches!(ask, Ask::Other(..))).then(|| self.pill(Button::Save, tr("Save"), true, look, |a, w, cx| if matches!(a.ask, Some(Ask::Aboard(_))) { a.save_aboard(w, cx) } else { a.save_name(w, cx) }, cx));
        let cancel = self.pill(Button::Cancel, tr("Cancel"), false, look, |a, w, cx| a.leave_ask(w, cx), cx);
        // Yes or no: two buttons beside each other, and red where something goes.
        let sure = match ask { Ask::Delete(_) => Some((tr("Delete"), RED)), Ask::Import => Some((tr("Import"), BLUE)), _ => None };
        let buttons = match sure {
            Some((name, colour)) => { let ask = ask.clone(); let yes = self.filled_pill(Button::Pick("sure".into()), name, Some(colour), look, move |a, w, cx| a.answer(&ask, "yes", w, cx), cx); button_rows(None, vec![cancel, yes]) }
            None => button_rows(None, [cancel].into_iter().chain(save).collect()),
        };
        let one_more = matches!(ask, Ask::Aboard(_)).then(|| self.pill(Button::Pick("one more".into()), tr("Add"), false, look, |a, _, cx| { a.tick_new(cx); }, cx));
        let field = typed.map(|t| div().flex().items_end().gap_2().child(self.input(t, &self.name, look).flex_1().min_w_0()).children(one_more));
        let high = self.tall.get(&id_of(&("tall", "asked"))).copied().unwrap_or(700.);
        let app = cx.entity();
        let measure = canvas({ let app = app.clone(); move |b, _, cx| app.update(cx, |a, _| { a.tall.insert(id_of(&("tall", "asked")), b.size.height.into()); }) }, |_, _, _, _| ()).absolute().size_full();
        Some(div().absolute().inset_0().occlude().flex().flex_col().justify_end().p_3()
            .child(div().id("beside").absolute().inset_0().bg(look.back.opacity(0.75 * come.clamp(0., 1.))).on_click(cx.listener(|a, _, w, cx| a.leave_ask(w, cx))))
            .child(card(look).relative().top(px((1. - come) * (high + 24.) + down)).occlude().p_4().pt_0().rounded(px(18.)).shadow(shade(1., look.night)).max_h(relative(0.9)).flex().flex_col().gap_2()
                .child(measure).child(drawn(app.clone(), true)).child(grip(app, look, true))
                .child(div().text_lg().font_weight(FontWeight::BOLD).child(title.to_string())).children(with.map(|n| div().text_sm().font_weight(FontWeight::BOLD).child(n))).children(note.map(|n| div().text_sm().text_color(look.soft).child(n.to_string())))
                .when(!list.is_empty(), |e| e.child(div().id("picks").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&self.drawn.picks).p_1().flex().flex_col().gap_2().children(list)))
                .children(field).child(div().pt_1().child(buttons))).into_any_element())
    }
    /// Does what was asked about: with the one chosen, or "yes".
    fn answer(&mut self, ask: &Ask, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if *ask == Ask::Import { return self.import_now(window, cx) }
        if let Ask::Paper(from, file) = ask && id == "other" {
            // It grows from the height of a row.
            let tall = id_of(&("tall", "else")); self.tall.insert(tall, 44.); self.springs.put(Kind::Sheet, tall, 44.);
            return self.ask(Ask::Other(from.clone(), file.clone()), window, cx)
        }
        let Ok(d) = &self.data else { return };
        let (text, steps) = match ask {
            Ask::Merge(t) => (tr("Trips merged."), edit::merge(d, t, id)),
            Ask::Paper(from, file) | Ask::Other(from, file) => if id == "away" { (tr("Document removed."), edit::drop_paper(d, from, file)) } else { (tr("Document type changed."), edit::sort_paper(d, file, id, "")) },
            Ask::Move(item) => (tr("Moved."), crate::correct::hand_over(d, item, id)),
            Ask::Add(item) => match crate::correct::take_in(d, item, Some(id).filter(|t| *t != "new"), self.today) { Ok(steps) => (tr("Flight added."), steps), Err(e) => return self.say_so(&say("Something went wrong: {}", &[&format!("{e:#}")]), cx) },
            Ask::Delete(id) => (tr("Deleted."), crate::correct::delete(d, id)),
            Ask::Name(_) | Ask::Aboard(_) | Ask::Import => return,
        };
        // The page of what was edited is over.
        if matches!(ask, Ask::Move(_) | Ask::Delete(_)) && matches!(self.page, Page::Edit(_)) { self.back(window, cx) }
        self.change(text.into(), steps, window, cx)
    }

    /// To correct a thing, and its booking if it has one. A flight that was only looked at is nobody's: it is added to a trip first.
    pub(super) fn edit_pills(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> (AnyElement, Option<AnyElement>) {
        let booking = self.data.as_ref().ok().and_then(|d| Some(d.get(d.get(item)?.text("booking")?)?.id.clone()));
        let id = item.to_string();
        let looked = self.data.as_ref().is_ok_and(|d| d.get(item).is_some_and(crate::board::looked_at));
        let change = if looked { self.pill(Button::Edit(id.clone()), tr("Add"), true, look, move |a, w, cx| a.ask(Ask::Add(id.clone()), w, cx), cx) }
            else { self.pill(Button::Edit(id.clone()), tr("Edit"), false, look, move |a, w, cx| a.go(Page::Edit(id.clone()), w, cx), cx) };
        (change, booking.map(|b| self.pill(Button::Edit(b.clone()), tr("Booking"), false, look, move |a, w, cx| a.go(Page::Edit(b.clone()), w, cx), cx)))
    }
    pub(super) fn item_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let booking = r.text("booking").and_then(|b| d.get(b));
        if d.shape(r) == Shape::Journey { return self.journey_page(item, look, cx) }
        let chips: Vec<(&str, &str, String)> = [("room", tr("Room"), r.text("room")), ("door", tr("Door code"), r.text("door")), ("code", tr("Booking code"), booking.and_then(|b| b.text("code").or(b.text("reference"))))].into_iter().filter_map(|(k, n, v)| Some((k, n, v?.to_string()))).collect();
        let picture = r.text("picture").and_then(|p| d.path(p));
        let address = r.text("place").and_then(|p| d.get(p)).and_then(|p| p.text("address")).map(String::from);
        let ends = div().flex().items_start().gap_2().child(side(d.begins(r), tr("Check-in"), look)).child(div().flex_none().pt_2().child(icon(icons::of(r.kind()), 24., rgba(BLUE).into()))).child(side(d.ends(r), tr("Check-out"), look).text_right());
        let (sections, papers) = (d.about(r), d.papers(r));
        let address = address.map(|a| div().pt_2().child(self.copyable("address", a.clone(), look, div().text_sm().child(a), cx)));
        let chips: Vec<_> = chips.into_iter().map(|(k, n, v)| self.sign(k, n.into(), v, look, cx)).collect();
        let head = card(look).child(ends).children(address).when(!chips.is_empty(), |e| e.child(div().pt_3().flex().flex_wrap().gap_2().children(chips)));
        let (change, booked) = self.edit_pills(item, look, cx);
        let aboard = self.data.as_ref().is_ok_and(|d| d.get(item).is_some_and(|r| r.text("trip").is_some())).then(|| self.aboard_pill(item, look, cx));
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 170.))).child(head)), self.come(1, button_rows(None, [change].into_iter().chain(aboard).chain(booked).collect()))];
        self.papers(item, papers, &mut out, look, cx);
        self.all(sections, &mut out, look, cx);
        out
    }

    /// Emails and papers: a press opens them.
    pub(super) fn papers(&mut self, of: &str, papers: Vec<Paper>, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        if crate::guest::is() { return }
        out.push(self.heading(out.len(), tr("Documents"), look));
        for p in papers {
            let (n, id) = (out.len(), p.id);
            let (whose, sorted) = (of.to_string(), id.clone());
            let away = self.data.as_ref().is_ok_and(|d| !d.is_here(&id)).then(|| div().flex_none().text_xs().text_color(look.soft).child(tr(if self.is_coming(&id) { "Fetching…" } else { "On the server" }).to_string()));
            let sign = match p.picture { Some(p) => div().size(px(36.)).flex_none().rounded(px(6.)).bg(white()).child(crisp(p, 36.).size_full().object_fit(ObjectFit::Contain)), None => div().w(px(36.)).flex_none().flex().justify_center().child(icon("file", 18., rgba(BLUE).into())) };
            let inside = div().px_3().py_2().flex().items_center().gap_3().child(sign).child(div().flex_1().min_w_0().child(div().text_sm().child(p.name)).child(div().text_xs().text_color(look.soft).child(p.about))).children(away);
            // Two emails may bring the same picture, so the place in the list is part of the name.
            let row = self.press_row(n, id_of(&Button::Paper(format!("{n} {id}"))), look, inside, cx.listener(move |a, _, w, cx| a.open_paper(&id, w, cx)), cx);
            out.push(if p.attached { div().pl_6().child(row).into_any_element() } else {
                let id = id_of(&Button::SortPaper(sorted.clone())); let level = self.level(id).max(0.);
                let sort = div().id(id).relative().flex_none().size(px(32.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 16., look.wave))
                    .child(icon("more", 20. + 2. * level, mix_h(look.soft, rgba(ORANGE).into(), level))).on_click(cx.listener(move |a, _, w, cx| a.ask(Ask::Paper(whose.clone(), sorted.clone()), w, cx)));
                div().flex().items_center().gap_1().child(div().flex_1().min_w_0().child(row)).child(sort).into_any_element()
            });
        }
        let to = of.to_string();
        let add = self.pill(Button::AddPaper, tr("Add a document"), false, look, move |a, w, cx| a.pick_papers(to.clone(), w, cx), cx);
        out.push(self.come(out.len(), div().flex().child(add)));
    }
    pub(super) fn pick_papers(&mut self, to: String, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            let paths = match picked.await { Ok(Ok(Some(p))) => p, Ok(Err(e)) => { log::error!("choosing a document: {e:#}"); return } _ => return };
            let _ = this.update_in(cx, |a, w, cx| a.add_papers(&to, &paths, w, cx));
        }).detach();
    }
    /// Copies them into the data. The place they came from is no longer needed.
    pub(super) fn add_papers(&mut self, to: &str, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        const MOST: u64 = 50 << 20;
        let Ok(d) = &self.data else { return };
        let (mut steps, mut added, mut bad) = (vec![], vec![], None);
        for p in paths {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let done = std::fs::metadata(p).map_err(anyhow::Error::from).and_then(|m| { anyhow::ensure!(m.is_file() && m.len() <= MOST, "{}", tr("Maximum file size: 50 MB.")); let b = std::fs::read(p)?; Ok((d.keep(&b)?, b)) });
            match done { Ok((id, b)) => { if !added.contains(&id) { steps.extend(edit::add_paper(d, to, &id, &name, &b)); if let Some(r) = d.get(to) { steps.extend(crate::add::boarding_of(d, r, &b, self.today)) } added.push(id) } } Err(e) => bad = Some(format!("{name}: {e:#}")) }
        }
        let text = if added.len() == 1 { tr("Document added.").to_string() } else { say("{} documents added.", &[&added.len().to_string()]) };
        self.change(text, steps, window, cx);
        if let Some(b) = bad { self.say_so(&b, cx) }
        // A single one is sorted at once.
        else if let [one] = added.as_slice() { self.ask(Ask::Paper(to.into(), one.clone()), window, cx) }
    }
    /// Says what is due, each thing once on each device.

    pub(super) fn all(&mut self, sections: Vec<Section>, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        for s in sections { let n = out.len(); out.push(self.heading(n, s.name, look)); let c = self.facts(s.lines, look, cx); out.push(self.come(n, c)) }
    }

    pub(super) fn facts(&mut self, lines: Vec<crate::data::Line>, look: Look, cx: &mut Context<Self>) -> Div { card(look).py_1().children(self.lines(lines, look, cx)) }
    /// Fields, one to a line. A press copies; what leads somewhere has a sign beside it that goes there.
    pub(super) fn lines(&mut self, lines: Vec<crate::data::Line>, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        lines.into_iter().enumerate().map(|(i, l)| {
            let long = l.value.chars().count() > 46;
            let key = l.of.first().map(|o| format!("{} {}", o.0, o.1)).unwrap_or(l.name.clone());
            let mut value = div().min_w_0().text_sm().child(l.value.clone());
            if !long { value = value.flex_1().text_right() }
            if l.link.is_some() { value = value.text_color(mix(BLUE, 0x8db4ffff, look.night)) }
            let row = div().py_2().flex().gap_3().when(long, |e| e.flex_col().gap_1()).child(div().flex_none().max_w(px(170.)).text_sm().text_color(look.soft).child(l.name)).child(value)
                .children(l.picture.map(|p| div().h(px(32.)).w(px(72.)).flex_none().rounded(px(6.)).bg(white()).child(crisp(p, 72.).size_full().object_fit(ObjectFit::Contain))));
            // A web page is copied whole, not as the word that stands for it.
            let copy = l.link.clone().filter(|u| u.starts_with("http")).unwrap_or(l.value);
            let row = self.copyable(&key, copy, look, row, cx);
            let go = l.link.map(|u| {
                let id = id_of(&Button::Link(u.clone())); let level = self.level(id).max(0.);
                div().id(id).relative().flex_none().size(px(28.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 14., look.wave)).child(icon("open", 15. + 2. * level, mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level))).on_click(move |_, _, cx| cx.open_url(&u))
            });
            div().when(i > 0, |e| e.border_t_1().border_color(look.line)).flex().items_center().gap_1().child(div().flex_1().min_w_0().child(row)).children(go).into_any_element()
        }).collect()
    }

    pub(super) fn people_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let others = |t: &&Trip| t.people.iter().any(|p| p != ME) || t.owner != ME;
        let soon: Vec<String> = d.trips.iter().rev().filter(others).filter(|t| t.end.or(t.start).is_some_and(|e| e >= self.today)).take(5).map(|t| t.id.clone()).collect();
        let people: Vec<_> = d.people.iter().filter(|p| *p != ME).map(|p| {
            let trips = d.trips_of(p); let both = trips.iter().filter(|t| t.owner == ME || t.people.iter().any(|x| x == ME)).count();
            (p.clone(), d.person(p), [Some(count(trips.len(), "trip")), (both > 0).then(|| say("{} together", &[&both.to_string()]))].into_iter().flatten().collect::<Vec<_>>().join(" · "))
        }).collect();
        let mut out = vec![self.heading(0, tr("Travelling now and next"), look)];
        if soon.is_empty() { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child(tr("No upcoming trips.")))) }
        for t in soon { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        out.push(self.heading(2, tr("People"), look));
        for (id, name, sub) in people {
            let n = out.len();
            let inside = div().p_3().flex().items_center().gap_3().child(face(&id, &name, 38.)).child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(name)).child(div().text_xs().text_color(look.soft).child(sub)));
            out.push(self.row(n, Page::Person(id), look, inside, cx));
        }
        out
    }

    pub(super) fn person_page(&mut self, person: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let (together, alone): (Vec<_>, Vec<_>) = d.trips_of(person).into_iter().partition(|t| t.owner == ME || t.people.iter().any(|p| p == ME));
        let (together, alone): (Vec<_>, Vec<_>) = (together.iter().map(|t| t.id.clone()).collect(), alone.iter().map(|t| t.id.clone()).collect());
        let (sections, papers) = d.get(person).map(|r| (d.about(r), d.papers(r))).unwrap_or_default();
        let mut out = vec![self.come(0, div().flex().justify_center().py_2().child(face(person, &d.person(person), 72.)))];
        if person != UNNAMED { let id = person.to_string(); let b = self.pill(Button::Rename, tr("Rename"), false, look, move |a, w, cx| a.ask(Ask::Name(id.clone()), w, cx), cx); let (change, _) = self.edit_pills(person, look, cx); let who = person.to_string(); let c = self.pill(Button::Stat("compare".into()), tr("Compare statistics"), false, look, move |a, w, cx| a.go(Page::Compare(who.clone()), w, cx), cx); out.push(self.come(1, button_rows(None, vec![change, b, c]))) }
        if person == UNNAMED { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child(tr("Flights of an unnamed friend. Open a trip to assign it.")))) }
        if let Some(c) = self.counts.get(person) { let inside = numbers(c, look); out.push(self.row(1, Page::Stats(person.into()), look, inside, cx)) }
        for (title, trips) in [(tr("Together"), together), (if person == UNNAMED { tr("Their trips") } else { tr("Without you") }, alone)] {
            if trips.is_empty() { continue }
            let n = out.len(); out.push(self.heading(n, title, look));
            for t in trips { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        }
        self.papers(person, papers, &mut out, look, cx);
        self.all(sections, &mut out, look, cx);
        out
    }
}
