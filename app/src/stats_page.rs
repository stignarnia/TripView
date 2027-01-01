//! The page of statistics: what is counted is in `stats.rs`. Every number leads to its flights.
use super::*;
use crate::{card::{self, Card}, stats::{CONTINENTS, COUNTRIES, Column, Ends, Group, Peak, Sieve, Stats, continent, length_of, sovereign}, words::{weekday_name, whole_month}};
use jiff::ToSpan;

const MOON: f64 = 384_400.;
const EARTH: f64 = 40_075.;
/// Rows seen before the rest is asked for, and how tall each is.
const FIRST: usize = 5;
const ROW: f32 = 42.;

/// What is chosen on the page. It stays while the app is open.
pub struct Chosen {
    pub sieve: Sieve,
    counted: Option<(String, Arc<Stats>)>,
    /// When the numbers last changed: columns grow and numbers run from then on.
    pub grown: Instant,
    pub(super) unfolded: BTreeSet<usize>,
    pub sifting: bool,
    /// The day being chosen: the first or the last one, and the month on show.
    pub picking: Option<(bool, Date)>,
    /// The planes: by model, by who made them, or each by its tail number.
    planes: usize, far: bool,
    /// The card to share: both its sides once drawn, and whether it lies on its face.
    card: Option<[Arc<Image>; 2]>, drawing: bool, pub turned: bool,
    /// Counts the changes, so that a card drawn for other flights is thrown away.
    turn: usize,
}
impl Default for Chosen { fn default() -> Self { Self { sieve: Sieve::default(), counted: None, grown: Instant::now(), unfolded: BTreeSet::new(), sifting: false, picking: None, planes: 0, far: false, card: None, drawing: false, turned: false, turn: 0 } } }
impl Chosen {
    /// For the script `planes`.
    pub fn planes_by(&mut self, by: usize) { self.planes = by }
    /// For the tour: every list open, or none.
    pub fn unfold(&mut self, all: bool) { if !all { self.unfolded.clear() } else { self.unfolded.extend(["country", "airport", "route", "airline", "operator", "alliance", "model"].map(|k| id_of(&("fold", k)))) } }
    pub fn forget(&mut self) { (self.counted, self.grown, self.card, self.drawing) = (None, Instant::now(), None, false); self.turn += 1 }
}

/// Lines for a chart: how far apart, and how many above the ground. At most four.
fn scale(most: usize) -> (usize, usize) {
    let step = (0..).flat_map(|p| [1, 2, 5].map(|k| k * 10usize.pow(p))).find(|s| most.div_ceil(*s) <= 4).unwrap();
    (step, most.div_ceil(step).max(1))
}
/// "7.9", or "7,9" in Italian.
pub(super) fn decimal(n: f64) -> String { let s = format!("{n:.1}"); if language() == Language::Italian { s.replace('.', ",") } else { s } }
fn percent(n: usize, of: usize) -> String { let p = n as f64 * 100. / of.max(1) as f64; if p > 0. && p < 1. { "<1 %".into() } else { format!("{p:.0} %") } }
/// "20 d 5 h"
fn days(minutes: u64) -> String { match (minutes / 1440, minutes % 1440 / 60) { (0, _) => length(minutes), (d, h) => format!("{d} {} {h} h", tr("d")) } }
/// The list of these flights, or the flight itself when it is alone.
fn lead(title: &str, flights: &[String]) -> Option<Page> { match flights { [] => None, [one] => Some(Page::Item(one.clone())), all => Some(Page::Flights(title.into(), all.to_vec())) } }

impl App_ {
    pub(super) fn tally(&mut self, person: &str) -> Option<Arc<Stats>> {
        if let Some((_, s)) = self.chosen.counted.as_ref().filter(|c| c.0 == person) { return Some(s.clone()) }
        let s = Arc::new(self.data.as_ref().ok()?.stats(person, self.today, &self.chosen.sieve));
        self.chosen.counted = Some((person.into(), s.clone()));
        Some(s)
    }
    /// Counts again with another choice of flights, and shows them on the map.
    pub(super) fn sift(&mut self, change: impl FnOnce(&mut Sieve), window: &Window, cx: &mut Context<Self>) {
        let before = self.chosen.sieve.clone();
        change(&mut self.chosen.sieve);
        if before == self.chosen.sieve { return cx.notify() }
        self.chosen.forget();
        self.chart_map(window, cx);
    }
    fn grown(&self) -> f32 { ease_out(self.chosen.grown.elapsed().as_secs_f32() / 0.9) }
    fn running(&self, n: f64) -> f64 { n * self.grown() as f64 }

    /// A number with what it counts below it. Pointed at it grows, pressed it shows its flights.
    fn figure(&mut self, value: String, what: &str, title: &str, flights: &[String], look: Look, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&("figure", what, title));
        let go = lead(title, flights);
        let level = if go.is_some() { self.level(id).max(-0.5) } else { 0. };
        // As wide as its words need, so that long ones go to the next line and never into each other.
        let room = (value.chars().count() as f32 * 14.5).max((what.chars().count() as f32 * 6.8).min(170.)).max(88.) + 16.;
        div().id(id).relative().flex_1().min_w(px(room)).px_2().py_1().rounded(px(10.)).bg(look.wave.opacity(0.7 * look.wave.a * level.max(0.)))
            .when_some(go, |e, go| e.child(touchable(id, cx.entity(), 10., look.wave)).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))))
            .child(div().relative().h(px(32.)).flex().items_end().text_size(px(23. + 2. * level)).line_height(px(30.)).whitespace_nowrap().font_weight(FontWeight::BOLD).child(value))
            .child(div().relative().text_xs().text_color(look.soft).child(what.to_string())).into_any_element()
    }
    fn figures(all: Vec<AnyElement>) -> Div { div().flex().flex_wrap().gap_1().children(all) }

    /// Columns over a few lines, all inside the card however many there are.
    fn columns(&mut self, key: &str, columns: &[Column], look: Look, cx: &mut Context<Self>) -> Div {
        let (n, high, grown) = (columns.len(), 104., self.grown());
        let most = columns.iter().map(|c| c.flights.len()).max().unwrap_or(0);
        let (step, lines) = scale(most.max(1));
        let feet = n.div_ceil(12).max(1);
        let at = |i: usize| (relative(i as f32 / n as f32), relative(1. / n as f32));
        // Wider than its column and in the middle of it, so that no name is ever cut or broken.
        let over = |text: String| div().absolute().left(relative(0.5)).ml(px(-24.)).w(px(48.)).flex().justify_center().whitespace_nowrap().text_size(px(11.)).line_height(px(14.)).child(text);
        let mut plot = div().relative().ml(px(24.)).h(px(high + 16.));
        for i in 0..=lines {
            let y = 16. + high * (1. - i as f32 / lines as f32);
            plot = plot.child(div().absolute().left_0().right_0().top(px(y)).h(px(1.)).bg(look.line))
                .child(div().absolute().left(px(-26.)).w(px(20.)).top(px(y - 7.)).flex().justify_end().text_size(px(11.)).line_height(px(14.)).text_color(look.soft).child((i * step).to_string()));
        }
        for (i, c) in columns.iter().enumerate() {
            if c.flights.is_empty() { continue }
            let id = id_of(&("column", key, i)); let level = self.level(id).max(0.);
            let (k, (left, wide)) = (c.flights.len(), at(i));
            let tall = high * k as f32 / (step * lines) as f32 * grown;
            let colour: Hsla = if k == most { rgba(ORANGE).into() } else { mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), 0.6 * level) };
            let title = if key == "weekday" || key == "month" { cap(&c.name) } else { c.name.clone() };
            let go = lead(&title, &c.flights).unwrap();
            plot = plot.child(div().id(id).absolute().top_0().bottom_0().left(left).w(wide).flex().items_end().justify_center().child(touchable(id, cx.entity(), 4., look.wave))
                .child(div().relative().w(relative(0.62 + 0.3 * level)).max_w(px(24. + 4. * level)).h(px(tall.max(2.))).rounded_t(px(4.)).bg(colour))
                .when(n <= 12 || k == most || level > 0.05, |e| e.child(over(k.to_string()).bottom(px(tall + 2.)).font_weight(FontWeight::BOLD)))
                .on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))));
        }
        let names = div().relative().ml(px(24.)).mt_1().h(px(14.)).children(columns.iter().enumerate().filter(|(i, _)| (n - 1 - i) % feet == 0).map(|(i, c)| { let (left, wide) = at(i); div().absolute().top_0().h_full().left(left).w(wide).child(over(c.foot.clone()).text_color(look.soft)) }));
        div().px_1().pt_2().child(plot).child(names)
    }

    /// A list that shows its first rows, and all of them once asked: it grows open.
    fn fold(&mut self, key: &str, rows: Vec<AnyElement>, look: Look, cx: &mut Context<Self>) -> Div {
        let more = rows.len().saturating_sub(FIRST);
        if more == 0 { return div().flex().flex_col().children(rows) }
        let id = id_of(&("fold", key));
        let open = self.chosen.unfolded.contains(&id);
        let part = self.springs.to(Kind::Selected, id, if open { 1. } else { 0. }).clamp(0., 1.);
        if part != if open { 1. } else { 0. } { self.smooth.inner.set(true) }
        let tall = ROW * (FIRST as f32 + more as f32 * part);
        let seen = (tall / ROW).ceil() as usize;
        let button = self.fold_button(id, more, open, part, look, move |a, _| if !a.chosen.unfolded.remove(&id) { a.chosen.unfolded.insert(id); }, cx);
        div().child(div().h(px(tall)).overflow_hidden().flex().flex_col().children(rows.into_iter().take(seen))).child(button)
    }
    /// Below a list that does not show all: how many more there are, or back to fewer.
    pub(super) fn fold_button(&mut self, id: usize, more: usize, open: bool, part: f32, look: Look, on: impl Fn(&mut Self, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> Div {
        let level = self.level(id);
        let grow = 3. * level.max(0.);
        div().h(px(38.)).pt_1().child(div().id(id).relative().mx(px(3. - grow)).h(px(32. + grow)).rounded(px(16.)).flex().items_center().justify_center().gap_2().text_size(px(13. + 1.5 * level.max(0.))).font_weight(FontWeight::BOLD)
                .text_color(mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level.max(0.))).bg(mix_h(mix(0x2563eb1c, 0x6b9bff30, look.night), mix(0xff8a0030, 0xff8a0044, look.night), level.max(0.)))
                .child(touchable(id, cx.entity(), 16., look.wave)).child(div().relative().child(if open { tr("Show fewer").to_string() } else { say("and {} more", &[&more.to_string()]) }))
                .child(icon("more", 16., mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level.max(0.))).with_transformation(Transformation::rotate(radians(part * std::f32::consts::PI))))
                .on_click(cx.listener(move |a, _, _, cx| { on(a, cx); cx.notify() })))
    }

    /// One of a kind: its sign, its name, how many flights, over a band as long as its part.
    fn line(&mut self, key: &str, g: &Group, sign: AnyElement, most: usize, right: String, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&("line", key, &g.key)); let level = self.level(id).max(0.);
        let (go, grown) = (lead(&g.name, &g.flights), self.grown());
        div().id(id).relative().flex_none().h(px(ROW)).py(px(2.)).when_some(go, |e, go| e.on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))))
            .child(div().relative().size_full().rounded(px(10.)).overflow_hidden().child(touchable(id, cx.entity(), 10., look.wave))
                .child(div().absolute().top_0().bottom_0().left_0().w(relative(g.flights.len() as f32 / most.max(1) as f32 * grown)).rounded(px(10.)).bg(mix_h(mix(0x2563eb18, 0x6b9bff28, look.night), mix(0xff8a0030, 0xff8a0044, look.night), level)))
                .child(div().relative().size_full().pl(px(6. + 4. * level)).pr_2().flex().items_center().gap_2().child(div().w(px(30.)).flex_none().flex().justify_center().child(sign))
                    .child(div().flex_1().min_w_0().text_sm().line_height(px(17.)).child(div().truncate().font_weight(if g.below.is_empty() { FontWeight::NORMAL } else { FontWeight::BOLD }).child(g.name.clone())).when(!g.below.is_empty(), |e| e.child(div().truncate().text_xs().line_height(px(15.)).text_color(look.soft).child(g.below.clone()))))
                    .child(div().flex_none().text_size(px(14. + 2. * level)).font_weight(FontWeight::BOLD).child(right)))).into_any_element()
    }
    /// The logo of the airline of a flight, small.
    fn small_logo(&self, flight: &str, flew: bool, look: Look) -> AnyElement {
        let logo = self.data.as_ref().ok().and_then(|d| { let r = d.get(flight)?; match d.operated_by(r).filter(|_| flew) { Some(o) => o.1, None => d.logo(r) } });
        match logo {
            Some(p) => div().size(px(28.)).rounded(px(8.)).bg(white()).flex().items_center().justify_center().overflow_hidden().child(crisp(p, 24.).size(px(24.)).object_fit(ObjectFit::Contain)).into_any_element(),
            None => icon("flight", 18., mix(BLUE, 0x8db4ffff, look.night)).into_any_element(),
        }
    }
    /// A flight in one line: where, when, on what, and what it is shown for.
    pub(super) fn flight_line(&self, flight: &str, right: Option<(String, Hsla)>, look: Look) -> Div {
        let (title, below) = self.data.as_ref().ok().and_then(|d| { let r = d.get(flight)?;
            let words = [d.begins(r).map(|m| date(m.local.date())), d.number(r).or_else(|| d.airline(r).map(|a| a.name.into())), r.text("aircraft").map(|a| a.split(" (").next().unwrap_or(a).into())];
            Some((d.title(r), words.into_iter().flatten().collect::<Vec<_>>().join(" · "))) }).unwrap_or_default();
        div().flex().items_center().gap_3().child(self.mark(flight, look))
            .child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).child(title)).child(div().text_xs().text_color(look.soft).truncate().child(below)))
            .children(right.map(|(t, c)| div().flex_none().font_weight(FontWeight::BOLD).text_color(c).child(t)))
    }
    fn peak(&mut self, key: &str, name: &str, p: &Peak, much: String, colour: Hsla, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&("peak", key, name)); let level = self.level(id).max(0.); let go = Page::Item(p.flight.clone());
        div().id(id).relative().mt_2().mx(px(-2. * level)).p_2().rounded(px(11.)).border_1().border_color(mix_h(look.line, rgba(ORANGE).into(), 0.7 * level)).child(touchable(id, cx.entity(), 10., look.wave))
            .child(div().relative().child(div().pb_1().text_xs().text_color(look.soft).child(tr(name).to_string())).child(self.flight_line(&p.flight, Some((much, colour)), look)))
            .on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))).into_any_element()
    }
    fn ends(&mut self, key: &str, ends: &Ends, far_: bool, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some((most, least)) = ends.clone() else { return vec![] };
        let much = |p: &Peak| if far_ { distance_words(p.much) } else { length(p.much as u64) };
        let mut out = vec![self.peak(key, "Longest", &most, much(&most), look.text, look, cx)];
        if most.flight != least.flight { out.push(self.peak(key, "Shortest", &least, much(&least), look.text, look, cx)) }
        out
    }
    /// Parts of a whole in one band, with their names below.
    fn shares(&mut self, key: &str, parts: Vec<(String, &[String], Hsla)>, look: Look, cx: &mut Context<Self>) -> Div {
        let (whole, grown) = (parts.iter().map(|p| p.1.len()).sum::<usize>().max(1), self.grown());
        let band = div().h(px(12.)).w(relative(grown.max(0.01))).flex().gap(px(2.)).rounded(px(6.)).overflow_hidden().children({
            let seen: Vec<_> = parts.iter().filter(|p| !p.1.is_empty()).collect(); let last = seen.len().saturating_sub(1);
            seen.into_iter().enumerate().map(move |(i, p)| div().h_full().w(relative(p.1.len() as f32 / whole as f32)).bg(p.2).when(i == 0, |e| e.rounded_l(px(6.))).when(i == last, |e| e.rounded_r(px(6.)))).collect::<Vec<_>>()
        });
        let mut names = div().pt_1().flex().flex_wrap().gap_x_1();
        for (name, flights, colour) in parts {
            if flights.is_empty() { continue }
            let id = id_of(&("share", key, &name)); let go = lead(&name, flights); let level = if go.is_some() { self.level(id).max(0.) } else { 0. };
            names = names.child(div().id(id).relative().px_2().py_1().rounded(px(9.)).flex().items_center().gap_1().text_size(px(12.5 + level)).bg(look.wave.opacity(look.wave.a * 0.7 * level))
                .when_some(go, |e, go| e.child(touchable(id, cx.entity(), 9., look.wave)).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))))
                .child(div().relative().size(px(8. + 2. * level)).rounded_full().bg(colour)).child(div().relative().child(name)).child(div().relative().font_weight(FontWeight::BOLD).child(flights.len().to_string())).child(div().relative().text_color(look.soft).child(percent(flights.len(), whole))));
        }
        div().px_1().child(band).child(names)
    }

    /// All, or one of these years.
    pub(super) fn year_row(&mut self, years: &[i16], chosen: Option<i16>, look: Look, on: fn(&mut Self, Option<i16>, &mut Window, &mut Context<Self>), cx: &mut Context<Self>) -> Div {
        let mut chips = vec![(None, tr("All").to_string())]; chips.extend(years.iter().map(|y| (Some(*y), y.to_string())));
        let mut row = div().id("years").flex().gap_1().overflow_x_scroll();
        // A finger that goes up or down there is for the page. The wheel of a mouse knows only up and down.
        if cfg!(target_os = "android") { row = row.restrict_scroll_to_axis() }
        for (year, name) in chips {
            let id = id_of(&("year", year)); let level = self.level(id); let lies = chosen == year;
            let lit = self.springs.to(Kind::Selected, id, if lies { 1. } else { 0. }).clamp(0., 1.);
            row = row.child(div().id(id).relative().flex_none().h(px(32.)).px_3().rounded(px(16.)).flex().items_center().text_sm().font_weight(FontWeight::BOLD)
                .bg(mix_h(mix_h(look.card, rgba(BLUE).into(), lit), rgba(ORANGE).into(), 0.18 * level.max(0.))).text_color(mix_h(look.text, white(), lit))
                .child(touchable(id, cx.entity(), 16., look.wave)).child(div().relative().child(name)).on_click(cx.listener(move |a, _, w, cx| on(a, year, w, cx))));
        }
        div().child(row)
    }
    /// Which flights: a year or all of them, and below it the finer choices.
    fn sieve(&mut self, person: &str, s: &Stats, look: Look, cx: &mut Context<Self>) -> Vec<Div> {
        let v = self.chosen.sieve.clone();
        let years = self.year_row(&s.all_years, v.year, look, |a, y, w, cx| a.sift(|s| s.year = y, w, cx), cx);
        let finer = v.from.is_some() || v.to.is_some() || v.purpose.is_some();
        let mut said = vec![];
        if let Some(p) = v.purpose { said.push(tr(&cap(p)).to_string()) }
        if v.from.is_some() || v.to.is_some() { said.push(match (v.from, v.to) { (Some(a), Some(b)) => span(Some(a), Some(b)), (Some(a), _) => say("from {}", &[&date(a)]), (_, Some(b)) => say("until {}", &[&date(b)]), _ => String::new() }) }
        let words = if finer { said.join(" · ") } else { tr("Filters").into() };
        let mut row = vec![self.press_pill(Button::Stat("filters".into()), &words, finer, look, |a, _, cx| { a.chosen.sifting = !a.chosen.sifting; a.chosen.picking = None; cx.notify() }, cx)];
        let whose = person.to_string();
        if !crate::guest::is() { row.push(self.pill(Button::Stat("card".into()), tr("Card to share"), false, look, move |a, w, cx| a.go(Page::Card(whose.clone()), w, cx), cx)); }
        if !v.open() { row.push(self.press_pill(Button::Stat("reset".into()), tr("Reset all"), false, look, |a, w, cx| { a.chosen.picking = None; a.sift(|s| *s = Sieve::default(), w, cx) }, cx)) }
        let mut share = (person == ME && !crate::guest::is()).then(|| self.share_statistics(false, look, cx)).flatten();
        // Two rows of two, or one that is whole.
        let first = if (row.len() + usize::from(share.is_some())) % 2 == 1 { share.take() } else { None };
        row.extend(share);
        let mut out = vec![years, rows_for_all(None, row)];
        if let Some(f) = first { out.push(button_rows(Some(f), vec![])) }
        if self.chosen.sifting {
            let why = self.choice(vec![("Every purpose", v.purpose.is_none()), ("Leisure", v.purpose == Some("leisure")), ("Business", v.purpose == Some("business")), ("Other", v.purpose == Some("other"))], look, |a, i, w, cx| a.sift(|s| s.purpose = [None, Some("leisure"), Some("business"), Some("other")][i], w, cx), cx);
            let mut ends = vec![];
            for (first, name, day) in [(true, "From", v.from), (false, "To", v.to)] {
                let on = self.chosen.picking.is_some_and(|p| p.0 == first);
                let month = day.or(if first { s.all_years.last().map(|y| Date::constant(*y, 1, 1)) } else { None }).unwrap_or(self.today).first_of_month();
                ends.push(div().flex_1().child(div().px_1().pb_1().text_xs().text_color(look.soft).child(tr(name).to_string())).child(self.press_pill(Button::Stat(name.into()), &day.map_or(tr("Any day").into(), date), on, look, move |a, _, cx| { a.chosen.picking = if on { None } else { Some((first, month)) }; cx.notify() }, cx)));
            }
            let mut box_ = card(look).flex().flex_col().gap_3().child(why).child(div().flex().gap_2().children(ends));
            if let Some((first, month)) = self.chosen.picking { box_ = box_.child(self.picker(first, month, if first { v.from } else { v.to }, look, cx)) }
            out.push(box_);
        }
        out
    }
    /// A month to choose a day from. Back and forth by month and by year.
    fn picker(&mut self, first: bool, month: Date, now: Option<Date>, look: Look, cx: &mut Context<Self>) -> Div {
        let mut head = div().flex().items_center().gap_1();
        for (sign, by) in [("«", -12), ("‹", -1), ("", 0), ("›", 1), ("»", 12)] {
            if by == 0 { head = head.child(div().flex_1().flex().justify_center().font_weight(FontWeight::BOLD).child(format!("{} {}", cap(&whole_month(month.month() as usize - 1)), month.year()))); continue }
            let id = id_of(&("month", by)); let level = self.level(id);
            head = head.child(div().id(id).relative().size(px(30.)).rounded_full().flex().items_center().justify_center().text_size(px(18. + 3. * level)).child(touchable(id, cx.entity(), 15., look.wave)).child(div().relative().child(sign))
                .on_click(cx.listener(move |a, _, _, cx| { if let Ok(m) = month.checked_add(by.months()) { a.chosen.picking = Some((first, m)) } cx.notify() })));
        }
        let cell = || div().w(relative(0.141)).h(px(30.)).flex().items_center().justify_center().text_sm();
        let mut grid = div().flex().flex_wrap().children((0..7).map(|i| cell().text_xs().text_color(look.soft).child(weekday_name(i)))).children((0..month.weekday().to_monday_zero_offset()).map(|_| cell()));
        for n in 1..=length_of(month.year(), month.month()) {
            let day = Date::constant(month.year(), month.month(), n);
            let id = id_of(&("day", n)); let level = self.level(id).max(0.); let on = now == Some(day);
            grid = grid.child(cell().child(div().id(id).relative().size(px(28. + 2. * level)).rounded_full().flex().items_center().justify_center().when(on, |e| e.bg(rgba(BLUE)).text_color(white())).when(day > self.today, |e| e.text_color(look.soft))
                .child(touchable(id, cx.entity(), 14., look.wave)).child(div().relative().child(n.to_string()))
                // The same day again takes it away.
                .on_click(cx.listener(move |a, _, w, cx| { a.chosen.picking = None; a.sift(|s| { let day = if on { None } else { Some(day) }; if first { s.from = day; if s.to < day && s.to.is_some() { s.to = None } } else { s.to = day; if day.is_some() && s.from > day { s.from = None } } }, w, cx) }))));
        }
        div().child(head).child(grid)
    }

    /// All the days flown: of one year day by day, of more by month.
    fn calendar(&mut self, s: &Stats, look: Look, cx: &mut Context<Self>) -> Div {
        let mut by: BTreeMap<(i16, i8), Vec<(Date, &Vec<String>)>> = BTreeMap::new();
        for (d, f) in &s.days { by.entry((d.year(), d.month())).or_default().push((*d, f)) }
        let (Some(a), Some(z)) = (s.days.keys().next().map(|d| d.year()), s.days.keys().next_back().map(|d| d.year())) else { return div() };
        let blank = mix(0x0000000c, 0xffffff12, look.night);
        let grown = self.grown();
        let mut out = div().flex().flex_col().gap(px(2.));
        if a == z {
            for m in 1..=12 {
                let mut row = div().flex().items_center().gap(px(2.)).child(div().w(px(28.)).flex_none().text_size(px(11.)).text_color(look.soft).child(month_name(m as usize - 1)));
                for n in 1..=31 {
                    let cell = div().flex_1().h(px(12.)).flex().items_center().justify_center();
                    if n > length_of(a, m) { row = row.child(cell); continue }
                    let day = Date::constant(a, m, n);
                    row = row.child(match s.days.get(&day) {
                        None => cell.child(div().size(px(8.)).rounded_full().bg(blank)).into_any_element(),
                        Some(f) => {
                            let id = id_of(&("flown", day)); let level = self.level(id).max(0.); let go = lead(&date(day), f).unwrap();
                            cell.id(id).relative().child(div().relative().flex_none().size(px((9. + if f.len() > 1 { 2. } else { 0. }) * grown + 4. * level)).rounded_full().bg(rgba(ORANGE))).child(touchable(id, cx.entity(), 5., look.wave)).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))).into_any_element()
                        }
                    });
                }
                out = out.child(row);
            }
            return out;
        }
        let most = by.values().map(|d| d.iter().map(|x| x.1.len()).sum::<usize>()).max().unwrap_or(1) as f32;
        out = out.child(div().flex().gap(px(2.)).child(div().w(px(34.)).flex_none()).children((0..12).map(|m| div().flex_1().flex().justify_center().text_size(px(11.)).text_color(look.soft).child(s.months[m].foot.clone()))));
        for y in (a..=z).rev() {
            let mut row = div().flex().items_center().gap(px(2.)).child(div().w(px(34.)).flex_none().text_size(px(11.)).text_color(look.soft).child(y.to_string()));
            for m in 1..=12 {
                let cell = div().flex_1().h(px(17.)).rounded(px(5.)).flex().items_center().justify_center().text_size(px(11.)).line_height(px(14.));
                row = row.child(match by.get(&(y, m)) {
                    None => cell.bg(blank).into_any_element(),
                    Some(d) => {
                        let f: Vec<String> = d.iter().flat_map(|x| x.1.iter().cloned()).collect();
                        let id = id_of(&("flown", y, m)); let level = self.level(id).max(0.); let k = f.len();
                        let go = lead(&format!("{} {y}", cap(&whole_month(m as usize - 1))), &f).unwrap();
                        let deep = (0.3 + 0.7 * k as f32 / most) * grown;
                        cell.id(id).relative().bg(Hsla::from(rgba(ORANGE)).opacity((deep + 0.3 * level).min(1.))).font_weight(FontWeight::BOLD).text_color(if deep > 0.6 { white() } else { look.text }).child(touchable(id, cx.entity(), 5., look.wave)).child(div().relative().child(k.to_string())).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))).into_any_element()
                    }
                });
            }
            out = out.child(row);
        }
        out
    }

    /// From the Earth to the Moon, as far as all the flights together would reach.
    fn to_the_moon(&self, km: f64, look: Look) -> Div {
        let trips = km / MOON;
        let part = (if trips >= 1. { trips.fract() } else { trips }) as f32 * self.grown();
        let blue = mix(BLUE, 0x8db4ffff, look.night);
        div().px_2().pt_2().child(div().relative().h(px(30.))
            .child(div().absolute().left(px(12.)).right(px(8.)).top(px(14.)).h(px(2.)).rounded_full().bg(look.line))
            .child(div().absolute().left_0().right(px(16.)).top_0().h_full().child(div().absolute().left_0().top(px(14.)).h(px(2.)).w(relative(part)).bg(rgba(ORANGE)))
                .child(div().absolute().left(relative(part)).ml(px(-2.)).top(px(5.)).child(icon("flight", 20., rgba(ORANGE).into()).with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2))))))
            .child(div().absolute().left(px(-4.)).top(px(7.)).size(px(16.)).rounded_full().bg(blue))
            .child(div().absolute().right_0().top(px(9.)).size(px(12.)).rounded_full().bg(mix(0x94a3b8ff, 0xe2e8f0ff, look.night))))
            .child(div().text_xs().text_color(look.soft).child(if trips >= 1. { say("{} times as far as the Moon", &[&decimal(trips)]) } else { say("{} of the way to the Moon", &[&percent((trips * 1000.) as usize, 1000)]) }))
    }

    pub(super) fn stats_page(&mut self, person: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(s) = self.tally(person) else { return vec![] };
        if s.all_years.is_empty() { if let Some(y) = self.years_away(look, cx) { return vec![self.come(0, y)] } return vec![self.come(0, card(look).text_color(look.soft).child(tr("No flights yet.")))] }
        let mut out = vec![];
        if let Some(y) = self.years_away(look, cx) { out.push(self.come(0, y)) }
        if crate::guest::is() && let Some(c) = self.guest_card(tr("Compare in TripView"), look, cx) { out.push(self.come(7, c)) }
        for (i, e) in self.sieve(person, &s, look, cx).into_iter().enumerate() { out.push(self.come(i, e)) }
        if person == ME && let Some(c) = self.statistics_link(look, cx) { out.push(self.come(2, c)) }
        if s.flights.is_empty() {
            let reset = self.press_pill(Button::Stat("again".into()), tr("Reset all"), true, look, |a, w, cx| a.sift(|s| *s = Sieve::default(), w, cx), cx);
            out.push(self.come(3, card(look).p_4().flex().flex_col().items_center().gap_3().child(div().text_color(look.soft).child(tr("No flight fits these filters."))).child(reset)));
            return out;
        }
        let blue = mix(BLUE, 0x8db4ffff, look.night); let orange: Hsla = rgba(ORANGE).into();
        let mut block = |a: &Self, title: String, inside: Div| {
            let n = out.len();
            // The planes are one section, however they are listed.
            let name = title.split(" · ").next().unwrap_or_default(); let name = if [tr("Tail numbers"), tr("Manufacturers")].contains(&name) { tr("Planes") } else { name }.to_string();
            out.push(a.heading_as(n, &name, title, look)); out.push(a.come(n + 1, card(look).p_2().child(inside)))
        };
        let flights = tr("flights").to_string();

        // Flights: how many, at home and abroad, when.
        let total = self.running(s.flights.len() as f64).round();
        let head = Self::figures(vec![self.figure(thousands(total as u64), &flights, tr("Flights"), &s.flights, look, cx)]);
        let where_ = self.shares("home", vec![(tr("Domestic").into(), &s.home, orange), (tr("International").into(), &s.abroad, blue)], look, cx);
        let chart = self.columns(if s.years.len() > 1 { "year" } else { "month" }, &s.columns, look, cx);
        block(self, tr("Flights").into(), div().child(head).child(where_).child(chart));

        let habit = if s.flights.len() < 5 { div().p_2().text_sm().text_color(look.soft).child(tr("Available after five flights.")) } else {
            let top = |c: &[Column]| c.iter().max_by_key(|c| c.flights.len()).cloned().unwrap();
            let mut all = vec![];
            let mut add = |a: &mut Self, name: &str, c: Column, cx: &mut Context<Self>| { let t = cap(&c.name); all.push(a.figure(t.clone(), &format!("{} · {}", tr(name), count(c.flights.len(), "flight")), &t, &c.flights, look, cx)) };
            add(self, "Top month", top(&s.months), cx); add(self, "Top day", top(&s.weekdays), cx);
            if s.years.len() > 1 {
                add(self, "Busiest year", top(&s.years), cx);
                if let Some(c) = s.years.iter().filter(|c| !c.flights.is_empty()).min_by_key(|c| c.flights.len()) { add(self, "Quietest year", c.clone(), cx) }
            }
            let whole = s.flights.len();
            let season = (0..4).max_by_key(|i| s.seasons[*i].len()).unwrap(); let hour = (0..3).max_by_key(|i| s.hours[*i].len()).unwrap();
            // Out of the flights whose hour is known.
            let timed: usize = s.hours.iter().map(Vec::len).sum();
            // Only a habit if it stands out: otherwise there is none, and that is said.
            let (season, some) = if s.seasons[season].len() * 100 >= whole * 35 { (["Mostly in winter", "Mostly in spring", "Mostly in summer", "Mostly in autumn"][season], s.seasons[season].clone()) } else { ("All year round", vec![]) };
            let (hour, then) = if s.hours[hour].len() * 100 >= timed.max(1) * 45 { (["Mostly in the morning", "Mostly in the afternoon", "Mostly in the evening and at night"][hour], s.hours[hour].clone()) } else { ("At any hour", vec![]) };
            let habits = [(season, some), (hour, then)].map(|(w, f)| Group { key: w.into(), name: tr(w).into(), below: String::new(), flights: f });
            let mut lines = vec![];
            for ((g, sign), whole) in habits.iter().zip(["leisure", "clock"]).zip([whole, timed]) { lines.push(self.line("habit", g, icon(sign, 18., orange).into_any_element(), whole, if g.flights.is_empty() { String::new() } else { percent(g.flights.len(), whole) }, look, cx)) }
            let week = self.columns("weekday", &s.weekdays, look, cx);
            Self::figures(all).child(div().w_full().children(lines)).child(div().w_full().child(week))
        };
        block(self, tr("When you fly").into(), habit);
        let calendar = self.calendar(&s, look, cx);
        block(self, tr("Calendar").into(), div().p_1().child(calendar));

        // Time and distance.
        let mut time_ = vec![self.figure(days(self.running(s.minutes as f64) as u64), tr("in the air"), tr("Flights"), &s.flights, look, cx)];
        if s.timed > 0 { time_.push(self.figure(length((self.running(s.minutes as f64 / s.timed as f64)) as u64), tr("average flight"), "", &[], look, cx)) }
        let ends = self.ends("time", &s.by_time, false, look, cx);
        block(self, tr("Flight time").into(), Self::figures(time_).child(div().w_full().children(ends)));

        let km = self.running(s.km);
        let mut way = vec![self.figure(distance_words(km), tr("distance"), tr("Flights"), &s.flights, look, cx), self.figure(decimal(km / EARTH), tr("times around the Earth"), "", &[], look, cx)];
        if s.measured > 0 { way.push(self.figure(distance_words(km / s.measured as f64), tr("average distance"), "", &[], look, cx)) }
        let moon = self.to_the_moon(s.km, look);
        block(self, tr("Distance").into(), div().child(Self::figures(way)).child(moon));

        // Countries, by continent, then one by one.
        if !s.countries.is_empty() {
            let own = s.countries.iter().filter(|c| sovereign(&c.key)).count();
            let head = vec![self.figure((self.running(s.countries.len() as f64).round()).to_string(), tr("countries"), "", &[], look, cx), self.figure(percent(own, COUNTRIES), tr("of all countries"), "", &[], look, cx)];
            let mut lands = div().flex().flex_wrap().px_2().pb_2().gap_x_4().gap_y_2();
            for (name, all, _) in CONTINENTS {
                let here: Vec<&Group> = s.countries.iter().filter(|c| continent(&c.key) == Some(name)).collect();
                if here.is_empty() { continue }
                let (k, of) = (here.iter().filter(|c| sovereign(&c.key)).count(), all.split(' ').count());
                lands = lands.child(div().w(px(160.)).flex_grow(1.).child(div().flex().justify_between().text_xs().child(tr(name).to_string()).child(div().text_color(look.soft).child(say("{} of {}", &[&k.to_string(), &of.to_string()]))))
                    .child(div().mt_1().h(px(5.)).rounded_full().bg(look.line).child(div().h_full().rounded_full().w(relative(k as f32 / of as f32 * self.grown())).bg(orange))));
            }
            let most = s.countries[0].flights.len(); let mut rows = vec![];
            for g in &s.countries { let g = Group { name: country(&g.key).into(), ..g.clone() }; rows.push(self.line("country", &g, div().text_xl().child(flag(&g.key)).into_any_element(), most, g.flights.len().to_string(), look, cx)) }
            let rows = self.fold("country", rows, look, cx);
            block(self, tr("Countries").into(), div().child(Self::figures(head)).child(lands).child(rows));
        }
        for (key, title, all) in [("airport", "Airports", &s.airports), ("route", "Routes", &s.routes), ("airline", "Airlines", &s.airlines), ("operator", "Operated by", &s.operators), ("alliance", "Alliances", &s.alliances)] {
            if all.is_empty() { continue }
            let most = all[0].flights.len(); let mut rows = vec![];
            for g in all {
                let sign = match key {
                    "airport" => div().text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(blue).child(g.below.clone()).into_any_element(),
                    "airline" | "operator" => self.small_logo(&g.flights[0], key == "operator", look),
                    k => icon(if k == "route" { "flight" } else { "star" }, 17., blue).into_any_element(),
                };
                let g = if key == "airport" { let land = self.data.as_ref().ok().and_then(|d| tripview_core::airports::airport(d.code(&g.key)?)).map(|a| format!("{} {}", flag(a.country), a.name)); Group { below: land.unwrap_or_default(), ..g.clone() } } else { g.clone() };
                let right = if key == "route" { format!("{} · {}", g.flights.len(), percent(g.flights.len(), s.flights.len())) } else { g.flights.len().to_string() };
                rows.push(self.line(key, &g, sign, most, right, look, cx));
            }
            let rows = self.fold(key, rows, look, cx);
            block(self, format!("{} · {}", tr(title), all.len()), rows);
        }

        // Planes: by model, by maker or each by its own number, and the ends by time or distance.
        if !s.models.is_empty() || !s.tails.is_empty() {
            // Each: its name, what its first is called, what it is folded as, and the planes.
            let ways = [("Models", "Top model", "model", &s.models), ("Manufacturers", "Top manufacturer", "maker", &s.makers), ("Tail numbers", "Top plane", "tail", &s.tails)];
            let way = if ways[self.chosen.planes].3.is_empty() { ways.iter().position(|w| !w.3.is_empty()).unwrap_or(0) } else { self.chosen.planes };
            let (name, top, fold, all) = ways[way]; let tails = way == 2;
            let which = self.choice(ways.iter().enumerate().map(|(i, w)| (w.0, i == way)).collect(), look, |a, i, _, cx| { a.chosen.planes = i; cx.notify() }, cx);
            // A model or a maker is of no airline: without a livery. A tail number is that very plane.
            let picture = self.data.as_ref().ok().and_then(|d| all[0].flights.iter().rev().find_map(|f| { let r = d.get(f)?; if tails { d.plane(r)?.picture } else { d.bare(r) } })).map(|p| div().px_2().pt_2().flex().justify_center().child(drawing(p.path, 350., (p.high / p.wide * 350.).round())));
            let title = all[0].name.clone();
            let top = self.figure(title.clone(), &format!("{} · {}", tr(top), count(all[0].flights.len(), "flight")), &title, &all[0].flights, look, cx);
            let most = all[0].flights.len(); let mut rows = vec![];
            for g in all { rows.push(self.line("plane", g, icon("flight", 17., blue).into_any_element(), most, g.flights.len().to_string(), look, cx)) }
            let rows = self.fold(fold, rows, look, cx);
            let far_ = self.chosen.far;
            let by = self.choice(vec![("By time", !far_), ("By distance", far_)], look, |a, i, _, cx| { a.chosen.far = i == 1; cx.notify() }, cx);
            let ages = s.by_age.clone().map(|(old, new)| {
                let mean = self.figure(years(s.age / s.aged.len() as f64), tr("Average aircraft age at the time of flight"), tr("Average aircraft age at the time of flight"), &s.aged, look, cx);
                let mut out = div().pt_3().child(div().flex().child(mean)).child(self.peak("age", "Oldest plane", &old, years(old.much), look.text, look, cx));
                if new.flight != old.flight { out = out.child(self.peak("age", "Newest plane", &new, years(new.much), look.text, look, cx)) }
                out
            });
            let ends = self.ends("plane", if far_ { &s.by_distance } else { &s.by_time }, far_, look, cx);
            block(self, format!("{} · {}", tr(if way == 0 { "Planes" } else { name }), all.len()), div().child(which).children(picture).child(div().flex().pt_1().child(top)).child(rows).child(div().pt_3().child(by)).children(ends).children(ages));
        }

        // Seats, classes and why.
        let colours = [blue, orange, mix(0x10b981ff, 0x34d399ff, look.night), mix(0x8b5cf6ff, 0xa78bfaff, look.night), mix(0x94a3b8ff, 0x64748bff, look.night)];
        let mut sat = div();
        for (name, all) in [("Seat", &s.seats), ("Class", &s.cabins), ("Purpose", &s.purposes)] {
            if all.is_empty() { continue }
            let parts = all.iter().enumerate().map(|(i, g)| (if name == "Purpose" { tr(&cap(&g.name)).to_string() } else { cap(tr(&g.name)) }, g.flights.as_slice(), colours[i.min(4)])).collect();
            let known: usize = all.iter().map(|g| g.flights.len()).sum();
            sat = sat.child(div().px_1().pt_2().pb_1().flex().justify_between().text_xs().text_color(look.soft).child(tr(name).to_string()).when(known < s.flights.len(), |e| e.child(say("data for {} of {} flights", &[&known.to_string(), &s.flights.len().to_string()])))).child(self.shares(name, parts, look, cx));
        }
        // One seat can be several of these: no shares of a whole.
        if !s.special.is_empty() {
            sat = sat.child(div().px_1().pt_3().pb_1().flex().justify_between().text_xs().text_color(look.soft).child(tr("Special seats")).when(s.mapped.len() < s.flights.len(), |e| e.child(say("data for {} of {} flights", &[&s.mapped.len().to_string(), &s.flights.len().to_string()]))));
            for g in &s.special { let g = Group { name: tr(&g.name).into(), ..g.clone() }; let right = g.flights.len().to_string(); sat = sat.child(self.line("special", &g, icon("seat", 18., orange).into_any_element(), s.mapped.len(), right, look, cx)) }
        }
        if s.seats.len() + s.special.len() + s.cabins.len() + s.purposes.len() > 0 { block(self, tr("Seat, class and purpose").into(), sat) }

        let known = s.early.len() + s.on_time.len() + s.late.len();
        if known + s.cancelled.len() > 0 {
            let head = vec![self.figure(percent(s.late.len(), known), tr("delayed flights"), tr("Late flights"), &s.late, look, cx), self.figure(length(self.running(s.lost as f64) as u64), tr("spent in delays"), tr("Late flights"), &s.late, look, cx)];
            let grey = colours[4];
            let parts = self.shares("late", vec![(tr("Early").into(), &s.early, blue), (tr("On time").into(), &s.on_time, late_colour(0, look)), (tr("Late").into(), &s.late, late_colour(99, look)), (tr("Cancelled").into(), &s.cancelled, grey)], look, cx);
            let worst = s.worst.as_ref().map(|w| self.peak("late", "The worst delay", w, length(w.much as u64), late_colour(99, look), look, cx));
            block(self, tr("Delays").into(), div().child(Self::figures(head)).child(parts).children(worst).child(div().px_1().pt_2().text_xs().text_color(look.soft).child(say("Arrivals 15+ minutes late. Data for {} of {} flights.", &[&known.to_string(), &s.flights.len().to_string()]))));
        }
        if let Some(t) = crate::guest::updated() { let n = out.len(); out.push(self.come(n, div().pt_2().px_1().text_xs().text_color(look.soft).child(say("Updated {}.", &[&crate::words::by_the_clock(t)])))) }
        out
    }

    fn card_of(&self, person: &str, s: &Stats) -> Card {
        let v = &self.chosen.sieve;
        let first = s.days.keys().next().map_or(0, |d| d.year());
        let period = match (v.year, v.from.or(v.to).is_some()) { (Some(y), false) => y.to_string(), (_, true) => span(s.days.keys().next().copied(), s.days.keys().next_back().copied()), _ => say("flying since {}", &[&first.to_string()]) };
        let top = |c: &[Column]| c.iter().max_by_key(|c| c.flights.len()).map(|c| cap(&c.name)).unwrap_or_default();
        let last = s.days.keys().next_back().map_or(0, |d| d.year());
        let on = |a: Date, z: Date| s.days.range(a..=z).map(|d| d.1.len()).sum::<usize>() as f32;
        let rows = if first == last {
            (1..=12).map(|m| (month_name(m as usize - 1), (1..=31).map(|n| (n <= length_of(first, m)).then(|| { let d = Date::constant(first, m, n); on(d, d).min(1.) })).collect())).collect()
        } else {
            let most = (first..=last).flat_map(|y| (1..=12).map(move |m| (y, m))).map(|(y, m)| on(Date::constant(y, m, 1), Date::constant(y, m, length_of(y, m)))).fold(1., f32::max);
            (first..=last).rev().map(|y| (y.to_string(), (1..=12).map(|m| Some(on(Date::constant(y, m, 1), Date::constant(y, m, length_of(y, m))) / most)).collect())).collect()
        };
        let mut ways = BTreeMap::new();
        if let Ok(d) = &self.data { for r in s.flights.iter().filter_map(|f| d.get(f)) { let (a, b) = (r.text("from"), r.text("to")); if let (Some(p), Some(q)) = d.ends_at(r) { ways.entry((a.min(b), a.max(b))).or_insert((p, q)); } } }
        Card {
            name: self.data.as_ref().map(|d| d.person(person)).unwrap_or_default(), period, made: date(self.today), flights: thousands(s.flights.len() as u64), distance: distance_words(s.km), time: days(s.minutes),
            airports: s.airports.len().to_string(), airlines: s.airlines.len().to_string(), countries: s.countries.iter().map(|c| c.key.clone()).collect(), world: percent(s.countries.iter().filter(|c| sovereign(&c.key)).count(), COUNTRIES),
            month: top(&s.months), day: top(&s.weekdays), ways: ways.into_values().collect(), rows,
        }
    }
    /// The card, which turns when pressed, and is saved or copied as it lies.
    pub(super) fn card_page(&mut self, person: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(s) = self.tally(person) else { return vec![] };
        if s.flights.is_empty() { return vec![self.come(0, card(look).text_color(look.soft).child(tr("No flight fits these filters.")))] }
        if self.chosen.card.is_none() && !self.chosen.drawing {
            self.chosen.drawing = true;
            let (card, turn) = (self.card_of(person, &s), self.chosen.turn);
            let drawn = cx.background_spawn(async move { anyhow::Ok([card::png(&card.front())?, card::png(&card.back())?]) });
            cx.spawn(async move |this, cx| {
                let drawn = drawn.await;
                let _ = this.update(cx, |a, cx| {
                    if a.chosen.turn != turn { return }
                    match drawn { Ok(sides) => a.chosen.card = Some(sides.map(|b| Arc::new(Image::from_bytes(ImageFormat::Png, b)))), Err(e) => log::error!("the card: {e:#}") }
                    cx.notify();
                });
            }).detach();
        }
        let id = id_of(&"the card"); let level = self.level(id).max(-0.5);
        let part = self.springs.to(Kind::Selected, id, if self.chosen.turned { 1. } else { 0. }).clamp(0., 1.);
        let (wide, side) = (PANEL - 44., usize::from(part > 0.5));
        let high = wide * card::HIGH / card::WIDE;
        // Seen from the edge half way round.
        let seen = wide * (part * std::f32::consts::PI).cos().abs().max(0.02);
        let face = match &self.chosen.card { Some(c) => div().size_full().child(img(c[side].clone()).size_full().object_fit(ObjectFit::Fill)), None => div().size_full().rounded(px(22.)).bg(look.card).flex().items_center().justify_center().text_color(look.soft).child(tr("Creating image…")) };
        let shown = div().h(px(high + 14.)).flex().items_center().justify_center().child(div().id(id).relative().top(px(-3. * level)).w(px(seen)).h(px(high)).rounded(px(22.)).shadow(shade(0.6 + level, look.night)).child(face).child(touchable(id, cx.entity(), 22., look.wave))
            .on_click(cx.listener(|a, _, _, cx| { a.chosen.turned = !a.chosen.turned; cx.notify() })));
        let mut out = vec![self.come(0, shown), self.come(1, div().flex().justify_center().text_xs().text_color(look.soft).child(tr("Tap the card to flip it")))];
        if self.chosen.card.is_some() {
            let pills = self.picture_pills(|a| Some((a.chosen.card.as_ref()?[usize::from(a.chosen.turned)].clone(), if a.chosen.turned { "tripview-calendar.png" } else { "tripview.png" })), look, cx);
            out.push(self.come(2, pills));
        }
        out
    }
    /// The flights behind a number, the newest first.
    pub(super) fn flights_page(&mut self, flights: &[String], look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let mut all: Vec<_> = flights.iter().filter_map(|f| { let r = d.get(f)?; Some((d.begins(r)?.local, f.clone(), d.minutes(r).map(length))) }).collect::<BTreeSet<_>>().into_iter().rev().collect();
        all.dedup_by(|a, b| a.1 == b.1);
        // Flights, or trains. Not counted together when they are of several kinds.
        let kinds: BTreeSet<_> = all.iter().filter_map(|f| f.1.split(':').next()).collect();
        let noun = (kinds.len() == 1).then(|| kinds.first().unwrap().to_string());
        let mut out = vec![self.come(0, div().px_1().text_sm().text_color(look.soft).child(noun.map(|n| count(all.len(), &n)).unwrap_or_default()))];
        let mut year = None;
        for (at, id, long) in all {
            if year != Some(at.year()) { year = Some(at.year()); let n = out.len(); out.push(self.heading(n, at.year().to_string(), look)) }
            let inside = div().p_2().child(self.flight_line(&id, long.map(|l| (l, look.soft)), look));
            let n = out.len(); out.push(self.row(n, Page::Item(id), look, inside, cx));
        }
        out
    }
}
pub(super) fn distance_words(km: f64) -> String { format!("{} {}", thousands(far(km).round() as u64), if miles() { "mi" } else { "km" }) }

#[cfg(test)]
mod tests {
    use super::{Page, days, lead, percent, scale};
    #[test]
    fn a_chart_has_few_lines_and_holds_its_highest_column() {
        for most in 1..2000 { let (step, lines) = scale(most); assert!(lines <= 4 && step * lines >= most, "{most}") }
        assert_eq!((scale(3), scale(23), scale(40)), ((1, 3), (10, 3), (10, 4)));
    }
    #[test]
    fn a_number_leads_to_its_flights() {
        // Another test changes the language for a while.
        let f = |n: usize| (0..n).map(|i| format!("flight:{i}")).collect::<Vec<_>>();
        assert!(lead("x", &f(0)).is_none()); assert_eq!(lead("x", &f(1)), Some(Page::Item("flight:0".into()))); assert_eq!(lead("x", &f(2)), Some(Page::Flights("x".into(), f(2))));
        assert_eq!((percent(1, 195), percent(1, 3), days(29 * 60)), ("<1 %".into(), "33 %".into(), "1 d 5 h".into()));
    }
}
