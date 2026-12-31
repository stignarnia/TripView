//! Comparing oneself with a friend: the window that shows what is shared before the link is made, the one that asks whose the totals behind a link are, the page with both side by side, and the one that others see in a browser. What is counted, written and let in is in `compare.rs`.
use super::{*, stats_page::distance_words};
use crate::{compare::{self, MINE, Named, THEIRS, Totals, Year}, follow, links};
use serde_json::{Value, json};

/// A day: they change with each flight, and not more often.
const EVERY: u64 = 86400;

fn figures(y: &Year) -> [(&'static str, String, f64); 6] {
    [("Flights", thousands(y.flights), y.flights as f64), ("Distance", distance_words(y.km()), y.km()), ("Time in the air", length_in_hours(y.minutes), y.minutes as f64),
        ("Countries", y.countries.len().to_string(), y.countries.len() as f64), ("Airports", y.airports.len().to_string(), y.airports.len() as f64), ("Airlines", y.airlines.len().to_string(), y.airlines.len() as f64)]
}
/// The routes on the map: the user's, the friend's, and those of both.
const ONE: [f32; 3] = [0.15, 0.39, 0.92];
const OTHER: [f32; 3] = [1., 0.54, 0.];
const BOTH: [f32; 3] = [0.66, 0.33, 0.78];
fn length_in_hours(minutes: u64) -> String { format!("{} h", thousands((minutes + 30) / 60)) }
fn lands(codes: &[String]) -> Div {
    let mut all: Vec<_> = codes.iter().map(|c| (crate::words::country(c), c)).collect(); all.sort();
    div().flex().flex_wrap().gap_x_3().gap_y_1().text_sm().children(all.into_iter().map(|(n, c)| div().flex().items_center().gap_1().child(crate::words::flag(c)).child(n.to_string())))
}

impl App_ {
    fn mine(&self) -> Option<(Totals, bool)> { Some(compare::own(self.data.as_ref().ok()?, self.today)) }
    /// The airports and routes on the map: of the one whose link was opened, or of both, each in their colour.
    pub(super) fn compared(&self) -> (Vec<Pin>, Vec<Route>) {
        let (year, theirs) = match &self.page { Page::Compare(p) => (self.follow.year, self.data.as_ref().ok().and_then(|d| compare::of_friend(d.get(THEIRS), p)).map(|t| t.1)), _ => (None, None) };
        let Some(first) = (if self.page == Page::Totals { crate::guest::totals() } else { self.mine().map(|m| m.0) }) else { return (vec![], vec![]) };
        let year = year.filter(|y| first.years.contains_key(y) || theirs.as_ref().is_some_and(|t| t.years.contains_key(y)));
        let (a, b) = (first.of(year), theirs.as_ref().map(|t| t.of(year)));
        let at = |c: &str| tripview_core::airports::airport(c).map(|a| (a.lon, a.lat));
        // A guest has no page to go to.
        let go = |c: &str| if crate::guest::is() { self.page.clone() } else { Page::Airport(format!("place:{c}")) };
        let none = Default::default();
        let (ports, ways) = b.as_ref().map_or((&none, None), |b| (&b.airports, Some(&b.routes)));
        let codes: BTreeSet<&String> = a.airports.keys().chain(ports.keys()).collect();
        let pins = codes.into_iter().filter_map(|c| Some(Pin { at: at(c)?, name: c.clone(), go: go(c), chosen: false })).collect();
        let mut routes: Vec<Route> = a.routes.keys().chain(ways.into_iter().flat_map(|w| w.keys()).filter(|w| !a.routes.contains_key(*w))).filter_map(|w| {
            let tint = ways.map(|o| match (a.routes.contains_key(w), o.contains_key(w)) { (true, true) => BOTH, (true, false) => ONE, _ => OTHER });
            Some(Route { from: at(&w.0)?, to: at(&w.1)?, air: true, times: a.routes.get(w).map_or(1, |n| *n as usize), tint })
        }).collect();
        // Those of both on top.
        routes.sort_by_key(|r| (r.tint == Some(BOTH), r.times));
        (pins, routes)
    }
    fn my_link(&self) -> Option<String> { let r = self.data.as_ref().ok()?.get(MINE); r.and_then(|r| r.get("share")).filter(|v| v["over"] != true)?; links::told(r, "share", "link").map(Into::into) }
    /// All the totals of somebody, for the window before they are shared, and for whoever opens the link.
    fn totals_card(&self, t: &Totals, look: Look) -> Div {
        let all = t.of(None);
        let mut grid = div().flex().flex_wrap().gap_y_3();
        for (name, value, _) in figures(&all) { grid = grid.child(div().w(relative(1. / 3.)).flex().flex_col().items_center().child(div().text_lg().font_weight(FontWeight::BOLD).child(value)).child(div().text_xs().text_color(look.soft).child(tr(name).to_string()))) }
        card(look).p_4().child(grid)
    }
    /// The names in it, for the same two.
    fn names_in(&self, t: &Totals, look: Look) -> Vec<Div> {
        let all = t.of(None);
        let words = |n: &Named| n.values().cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
        let soft = |t: String| div().text_sm().text_color(look.soft).child(t);
        [("Countries", lands(&all.countries.keys().cloned().collect::<Vec<_>>())), ("Airports", soft(words(&all.airports))), ("Airlines", soft(words(&all.airlines)))].into_iter()
            .map(|(name, inside)| div().pt_3().child(div().pb_1().text_sm().font_weight(FontWeight::BOLD).child(tr(name).to_string())).child(inside)).collect()
    }

    /// On the user's own statistics, and where they are compared: the button, until there is a link.
    pub(super) fn share_statistics(&mut self, strong: bool, look: Look, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.data.as_ref().ok()?.get(MINE).is_some_and(|r| r.get("share").is_some()) { return None }
        Some(self.pill(Button::Stat("share statistics".into()), tr("Share my statistics"), strong, look, |a, _, cx| {
            if a.cloud_now().is_none() { return a.say_so(tr("Sharing with a link requires Cloudreve. Set it up in Settings."), cx) }
            a.open_shared_statistics(cx)
        }, cx))
    }
    fn open_shared_statistics(&mut self, cx: &mut Context<Self>) {
        let name = self.mine().map(|m| m.0.name).unwrap_or_default();
        self.name.update(cx, |f, cx| f.set(&name, cx));
        self.open_modal(modal::About::Statistics, cx)
    }
    /// All that will be in the file, before anybody can read it.
    pub(super) fn statistics_window(&mut self, look: Look, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let (t, whole) = self.mine()?;
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        if !whole { return Some(vec![soft(tr("Some past years are only on your server. Download them from your statistics first.")).into_any_element()]) }
        let mut out = vec![soft(tr("Anyone with the link can see your totals for each year and the names below, and your routes on a map. Dates, flight numbers, trips and people are not included.")).into_any_element(),
            self.input(tr("Your name, as friends will see it"), &self.name, look).into_any_element(), div().pt_3().child(self.totals_card(&t, look)).into_any_element()];
        out.extend(self.names_in(&t, look).into_iter().map(IntoElement::into_any_element));
        let make = self.pill(Button::Stat("make statistics link".into()), tr("Create link"), true, look, |a, w, cx| {
            let name = a.name.read(cx).text().trim().to_string();
            if name.is_empty() { return a.say_so(tr("Enter your name."), cx) }
            let Ok(file) = links::secret_name() else { return };
            a.wish(MINE, vec![("name".into(), json!(name)), ("share".into(), json!({ "file": file }))], w, cx);
            a.close_modal(cx); a.tend(w, cx)
        }, cx);
        out.push(div().pt_4().child(button_rows(Some(make), vec![])).into_any_element());
        Some(out)
    }
    pub(super) fn statistics_link(&mut self, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        self.link_card(MINE, "share", tr("Your statistics are shared"), tr("Anyone with this link can see your totals for each year. They update after your flights."), tr("My flight statistics").into(), look, cx)
    }

    /// Whose the totals behind a link are: in the window of a link (`follow_page.rs`).
    pub(super) fn whose_totals(&mut self, link: &str, t: &Totals, look: Look, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let mut out = vec![div().text_xl().font_weight(FontWeight::BOLD).child(if t.name.is_empty() { tr("Statistics").to_string() } else { t.name.clone() }).into_any_element(), div().py_3().child(self.totals_card(t, look)).into_any_element()];
        if self.my_link().as_deref() == Some(link) { out.push(soft(tr("These are your own statistics.")).into_any_element()); return Some(out) }
        out.push(soft(tr("Whose statistics are these? They update automatically until one of you stops.")).into_any_element());
        let d = self.data.as_ref().ok()?;
        let same = |n: &str| n.to_lowercase() == t.name.to_lowercase();
        let mut people: Vec<(String, String)> = d.people.iter().filter(|p| *p != ME && *p != UNNAMED).map(|p| (p.clone(), d.person(p))).collect();
        // The one of that name first, then as they are listed elsewhere.
        people.sort_by_key(|p| !same(&p.1));
        let known = people.first().is_some_and(|p| same(&p.1));
        let new = (!known && !t.name.is_empty()).then(|| { let name = t.name.clone(); self.pill(Button::Stat("totals of new".into()), &say("New person: {}", &[&name]), true, look, move |a, w, cx| a.add_totals(None, w, cx), cx) });
        let pills = people.into_iter().enumerate().map(|(i, (id, name))| self.pill(Button::Stat(format!("totals of {id}")), &name, known && i == 0, look, move |a, w, cx| a.add_totals(Some(id.clone()), w, cx), cx)).collect();
        out.push(div().pt_3().child(button_rows(new, pills)).into_any_element());
        Some(out)
    }
    /// `who`: None is somebody new, by the name they gave.
    pub(super) fn add_totals(&mut self, who: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some((link, t)) = self.asked_totals() else { return };
        let mut steps = vec![];
        let who = match who { Some(w) => w, None => { let Ok(p) = tripview_core::new_id("person") else { return }; steps.extend([Step::Create(p.clone()), Step::Set(p.clone(), "name".into(), json!(t.name))]); p } };
        steps.push(Step::Set(THEIRS.into(), who.clone(), compare::keep(&t, &link)));
        self.close_modal(cx);
        self.change(tr("Statistics added.").into(), steps, window, cx);
        self.follow.next.insert(who.clone(), Instant::now() + Duration::from_secs(EVERY));
        self.go(Page::People, window, cx); self.go(Page::Person(who.clone()), window, cx); self.go(Page::Compare(who), window, cx)
    }
    /// A friend's totals that are to be looked at again: when the app starts, once a day, and with the sync button.
    pub(super) fn totals_due(&self) -> Option<(String, String)> { compare::friends(self.data.as_ref().ok()?.get(THEIRS)).into_iter().find(|(p, _)| self.follow.next.get(p).is_none_or(|n| *n <= Instant::now())) }
    pub(super) fn keep_comparing(&mut self, person: String, link: String, window: &Window, cx: &mut Context<Self>) {
        self.follow.next.insert(person.clone(), Instant::now() + Duration::from_secs(EVERY));
        // Whoever it was is not among the friends any more.
        if self.data.as_ref().is_ok_and(|d| d.get(&person).is_none()) { return self.wish(THEIRS, vec![(person, Value::Null)], window, cx) }
        self.follow.busy = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let l = link.clone();
            let found = runtime.spawn(follow::fetch(l)).await.map_err(anyhow::Error::from).and_then(|r| r);
            let _ = this.update_in(cx, |a, w, cx| {
                a.follow.busy = false;
                // Ended meanwhile, or taken up anew under another link.
                if !a.data.as_ref().is_ok_and(|d| compare::friends(d.get(THEIRS)).contains(&(person.clone(), link.clone()))) { return }
                match found.and_then(|b| b.map(|b| compare::read(&b)).transpose()) {
                    Ok(Some(t)) => { a.unshared(&person, false); let v = compare::keep(&t, &link); if a.data.as_ref().is_ok_and(|d| d.get(THEIRS).and_then(|r| r.get(&person)) != Some(&v)) { a.wish(THEIRS, vec![(person, v)], w, cx) } }
                    Ok(None) => if a.unshared(&person, true) {
                        let name = a.data.as_ref().map(|d| d.person(&person)).unwrap_or_default();
                        a.wish(THEIRS, vec![(person, Value::Null)], w, cx);
                        let text = tr("Statistics are no longer shared with you and have been removed."); a.say_so(&format!("{name}\n{text}"), cx); tell(name, text.into());
                    } else { a.follow.next.insert(person, Instant::now() + Duration::from_secs(follow::SURE as u64)); }
                    Err(e) => { log::warn!("a friend's statistics: {e:#}"); a.follow.next.insert(person, Instant::now() + Duration::from_secs(3600)); a.trouble(tr("Shared statistics: could not reach the server.").into()) }
                }
                cx.notify();
            });
        }).detach();
    }

    /// Both side by side.
    pub(super) fn compare_page(&mut self, person: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let (name, theirs) = (d.person(person), compare::of_friend(d.get(THEIRS), person));
        let soft = |t: &str| div().text_sm().text_color(look.soft).child(t.to_string());
        let Some((_, theirs)) = theirs else {
            let mut inside = card(look).p_4().flex().flex_col().gap_3().child(div().font_weight(FontWeight::BOLD).child(say("Compare with {}", &[&name])))
                .child(soft(&say("Ask {} to share their statistics from TripView, then open the link or paste it under +. You can send your own link too.", &[&name])));
            if let Some(b) = self.share_statistics(true, look, cx) { inside = inside.child(button_rows(Some(b), vec![])) }
            let mut out = vec![self.come(0, inside)];
            if let Some(c) = self.statistics_link(look, cx) { out.push(self.come(1, c)) }
            return out
        };
        let Some((mine, whole)) = self.mine() else { return vec![] };
        let years: Vec<i16> = mine.years.keys().chain(theirs.years.keys()).copied().collect::<BTreeSet<_>>().into_iter().rev().collect();
        let year = self.follow.year.filter(|y| years.contains(y));
        let mut out = vec![];
        if !whole && let Some(y) = self.years_away(look, cx) { out.push(self.come(0, y)) }
        let row = self.year_row(&years, year, look, |a, y, w, cx| { a.follow.year = y; a.chart_map(w, cx); cx.notify() }, cx);
        out.push(self.come(0, row));
        let (a, b) = (mine.of(year), theirs.of(year));
        let (blue, orange): (Hsla, Hsla) = (mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into());
        let head = |id: &str, name: &str, shown: &str, right: bool| { let f = face(id, name, 34.); let n = div().min_w_0().truncate().font_weight(FontWeight::BOLD).child(shown.to_string()); let e = div().flex_1().min_w_0().flex().items_center().gap_2(); if right { e.justify_end().child(n).child(f) } else { e.child(f).child(n) } };
        let mut both = card(look).p_4().flex().flex_col().gap_4().child(div().flex().items_center().gap_3().child(head(ME, &d_name(self), tr("You"), false)).child(head(person, &name, &name, true)));
        for ((what, x, m), (_, y, t)) in figures(&a).into_iter().zip(figures(&b)) {
            let part = if m + t > 0. { m / (m + t) } else { 0.5 };
            let at = self.springs.to(Kind::Sheet, id_of(&("compared", what)), part as f32).clamp(0., 1.);
            if (at - part as f32).abs() > 0.001 { self.smooth.inner.set(true) }
            let value = |v: String, c: Hsla, wins: bool| div().flex_1().text_lg().font_weight(if wins { FontWeight::BOLD } else { FontWeight::NORMAL }).text_color(c).child(v);
            both = both.child(div().child(div().flex().items_end().child(value(x, blue, m >= t)).child(div().flex_none().text_xs().text_color(look.soft).child(tr(what).to_string())).child(value(y, orange, t >= m).text_right()))
                .child(div().mt_1().h(px(6.)).flex().gap(px(2.)).child(div().h_full().rounded_full().w(relative(at)).bg(blue)).child(div().h_full().flex_1().rounded_full().bg(orange))));
        }
        out.push(self.come(1, both));
        if !(a.routes.is_empty() && b.routes.is_empty()) {
            let both = a.routes.keys().filter(|w| b.routes.contains_key(*w)).count();
            let mark = |c: [f32; 3], name: String, n: usize| div().flex().items_center().gap_2().child(div().w(px(16.)).h(px(4.)).rounded_full().bg(gpui::Rgba { r: c[0], g: c[1], b: c[2], a: 1. })).child(div().text_sm().child(name)).child(div().text_sm().text_color(look.soft).child(n.to_string()));
            let rows = [(ONE, tr("Only you").to_string(), a.routes.len() - both), (OTHER, say("Only {}", &[&name]), b.routes.len() - both), (BOTH, tr("Both of you").into(), both)].into_iter().filter(|r| r.2 > 0).map(|(c, t, n)| mark(c, t, n));
            out.push(self.heading(5, tr("Routes"), look)); out.push(self.come(6, card(look).p_4().flex().flex_wrap().gap_x_4().gap_y_2().children(rows)));
        }
        let n = [a.untimed, b.untimed];
        if n != [0, 0] { out.push(self.come(2, div().px_1().child(soft(&say("Flights without a known duration are not in the hours: {} of yours, {} of {}.", &[&n[0].to_string(), &n[1].to_string(), &name])).text_xs()))) }
        let [common, me, them] = compare::apart(&a.countries, &b.countries);
        if !(common.is_empty() && me.is_empty() && them.is_empty()) {
            out.push(self.heading(3, tr("Countries"), look));
            let mut inside = card(look).p_4().flex().flex_col().gap_4();
            for (title, all) in [(tr("Both of you").to_string(), common), (tr("Only you").into(), me), (say("Only {}", &[&name]), them)] { if !all.is_empty() { inside = inside.child(div().child(div().pb_1().flex().justify_between().text_sm().child(div().font_weight(FontWeight::BOLD).child(title)).child(div().text_color(look.soft).child(all.len().to_string()))).child(lands(&all))) } }
            out.push(self.come(4, inside));
        }
        let shared = [("Airports in common", &a.airports, &b.airports), ("Airlines in common", &a.airlines, &b.airlines)].map(|(t, x, y)| (t, compare::apart(x, y)[0].iter().map(|k| x[k].clone()).collect::<BTreeSet<_>>()));
        for (title, names) in shared {
            if names.is_empty() { continue }
            let n = out.len(); out.push(self.heading(n, format!("{} · {}", tr(title), names.len()), look));
            out.push(self.come(n + 1, card(look).p_4().child(soft(&names.into_iter().collect::<Vec<_>>().join(", ")))));
        }
        let who = person.to_string();
        let stop = self.pill(Button::Stat("stop comparing".into()), tr("Stop comparing"), false, look, move |a, w, cx| a.change(tr("Statistics removed.").into(), vec![Step::Set(THEIRS.into(), who.clone(), Value::Null)], w, cx), cx);
        let share = self.share_statistics(true, look, cx);
        let mut last = div().pt_2().flex().flex_col().gap_2();
        if let Some(t) = theirs.updated { last = last.child(div().px_1().text_xs().text_color(look.soft).child(say("Updated {}.", &[&crate::words::by_the_clock(t)]))) }
        let n = out.len(); out.push(self.come(n, last.child(button_rows(None, share.into_iter().chain([stop]).collect()))));
        out
    }

    /// What others see who open the link in a browser.
    pub(super) fn totals_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(t) = crate::guest::totals() else { return vec![] };
        let mut out = vec![self.come(0, self.totals_card(&t, look))];
        if let Some(c) = self.guest_card(tr("Compare in TripView"), look, cx) { out.push(self.come(1, c)) }
        let names = self.names_in(&t, look);
        out.push(self.come(2, card(look).p_4().pt_1().children(names)));
        for (y, one) in t.years.iter().rev() {
            let line = [count(one.flights as usize, "flight"), distance_words(one.km()), length_in_hours(one.minutes)].join(" · ");
            let n = out.len(); out.push(self.come(n, card(look).px_4().py_3().flex().items_center().justify_between().child(div().font_weight(FontWeight::BOLD).child(y.to_string())).child(div().text_sm().text_color(look.soft).child(line))));
        }
        if let Some(t) = t.updated { let n = out.len(); out.push(self.come(n, div().pt_2().px_1().text_xs().text_color(look.soft).child(say("Updated {}.", &[&crate::words::by_the_clock(t)])))) }
        out
    }

    /// `TRIP_SCRIPT=compare` with `TRIP_FOLLOW=<link to statistics>`: adds them as somebody new in the fourth second, shows both, and one year of it from the tenth, looks for news every five seconds, and ends after `TRIP_LONG` seconds. `TRIP_SCRIPT=statistics` opens the window before they are shared, without sharing them. Only on a copy of the data.
    pub(super) fn play_compare(&mut self, what: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if what == "statistics" { if self.page != Page::Stats(ME.into()) { self.go(Page::Stats(ME.into()), window, cx) } if t > 6. && self.modals.open.is_none() { self.open_shared_statistics(cx) } }
        else if t > 4. && self.asked_totals().is_some() { self.add_totals(None, window, cx) }
        else if t > 10. { self.look_often(window, cx); if self.follow.year.is_none() { self.follow.year = self.mine().and_then(|m| m.0.years.keys().next_back().copied()); self.chart_map(window, cx); cx.notify() } }
        if t > std::env::var("TRIP_LONG").ok().and_then(|l| l.parse().ok()).unwrap_or(14.) { cx.quit() }
    }
}
/// The user's own name, for the initials.
fn d_name(a: &App_) -> String { a.data.as_ref().map(|d| d.person(ME)).unwrap_or_default() }
