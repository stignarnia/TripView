//! Below a field, when it is touched: a calendar, a clock, a list of what may be meant. `pick.rs` knows what is in them.
use super::*;
use crate::pick::{self, Rich};

/// The field whose help is unfolded, the month it shows, and whether nothing was typed since.
#[derive(Clone)]
pub struct Picking { id: EntityId, month: Option<Date>, fresh: bool }

impl App_ {
    pub(super) fn pick_at(&mut self, field: EntityId, cx: &mut Context<Self>) {
        if self.picking.as_ref().is_some_and(|p| p.id == field) { return }
        // The one before folds up while this one unfolds.
        self.folding = self.picking.replace(Picking { id: field, month: None, fresh: true });
        cx.notify();
    }
    /// Something was typed: now what fits it is on offer.
    pub(super) fn picked_typing(&mut self, field: EntityId) { if let Some(p) = self.picking.as_mut().filter(|p| p.id == field) { (p.fresh, p.month) = (false, None) } }
    /// Folds it up. False if nothing was open.
    pub(super) fn fold_help(&mut self, cx: &mut Context<Self>) -> bool { let Some(p) = self.picking.take() else { return false }; self.folding = Some(p); cx.notify(); true }
    /// What is known of the help of a field, while it folds up too.
    fn help_of(&self, field: EntityId) -> Option<&Picking> { self.picking.iter().chain(&self.folding).find(|p| p.id == field) }

    /// A thing to press inside: a day, an hour, a sign.
    pub(super) fn cell(&mut self, key: String, lit: bool, look: Look, inside: impl IntoElement, on: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = id_of(&Button::Pick(key));
        let (level, on_) = (self.level(id).clamp(0., 1.), self.springs.to(Kind::Selected, id, if lit { 1. } else { 0. }).clamp(0., 1.));
        div().id(id).relative().top(px(-1.5 * level)).h(px(34.)).min_w_0().rounded(px(10.)).flex().items_center().justify_center().cursor_pointer().text_sm().text_color(mix_h(look.text, white(), on_))
            .bg(mix_h(mix_h(Hsla::from(rgba(BLUE)).opacity(0.), look.text.opacity(0.09), level), rgba(BLUE).into(), on_)).when(lit, |e| e.font_weight(FontWeight::BOLD))
            .child(touchable(id, cx.entity(), 10., look.wave)).child(div().relative().child(inside)).on_click(cx.listener(move |a, _, w, cx| on(a, w, cx)))
    }
    /// A field with its name above it and, where there is help to fill it in, a sign that unfolds it. The help goes below the whole line.
    pub(super) fn rich(&mut self, name: &str, f: &Entity<Field>, what: Option<Rich>, look: Look, cx: &mut Context<Self>) -> (Div, Option<Div>) {
        let Some(what) = what else { return (self.input(name, f, look), None) };
        let (id, text) = (f.entity_id(), f.read(cx).text().to_string());
        let open = self.picking.as_ref().is_some_and(|p| p.id == id);
        let t = self.springs.to(Kind::Sheet, id_of(&("help", id)), if open { 1. } else { 0. });
        if t != if open { 1. } else { 0. } { self.smooth.inner.set(true) }
        let mut line = div().flex().items_center().gap_1().child(div().flex_1().min_w_0().child(f.clone()));
        match what {
            Rich::Count => for (sign, by) in [("−", -1i64), ("+", 1)] {
                let f = f.clone();
                line = line.child(self.cell(format!("{id} {sign}"), false, look, sign, move |_, _, cx| f.update(cx, |f, cx| { let n = f.text().trim().parse::<i64>().unwrap_or(0) + by; f.set(&if n > 0 { n.to_string() } else { String::new() }, cx) }), cx).size(px(26.)).flex_none());
            },
            Rich::Stars => for n in 1..=5 {
                let (f, on) = (f.clone(), text.trim().replace(',', ".").parse::<f64>().is_ok_and(|x| x >= n as f64));
                let one = text.trim() == n.to_string();
                let glow = self.springs.to(Kind::Pin, id_of(&("star", id, n)), if on { 1. } else { 0. });
                line = line.child(self.cell(format!("{id} star {n}"), false, look, icon("star", 15. + 3. * glow, mix_h(look.soft.opacity(0.4), rgba(ORANGE).into(), glow.clamp(0., 1.))), move |_, _, cx| f.update(cx, |f, cx| f.set(&if one { String::new() } else { n.to_string() }, cx)), cx).size(px(24.)).flex_none());
            },
            _ => {
                let sign = match what { Rich::Day => "calendar", Rich::Hour => "clock", Rich::Seat => "seat", _ => "more" };
                line = line.child(self.cell(format!("{id} open"), false, look, icon(sign, 18., mix_h(look.soft, rgba(ORANGE).into(), t.clamp(0., 1.))).when(sign == "more", |e| e.with_transformation(Transformation::rotate(radians(std::f32::consts::PI * t)))), move |a, _, cx| if open { a.fold_help(cx); } else { a.pick_at(id, cx) }, cx).size(px(26.)).flex_none());
            }
        }
        let edge = mix_h(look.line, rgba(ORANGE).into(), t.clamp(0., 1.));
        let field = div().pt_2().child(div().text_xs().text_color(look.soft).pb_1().child(name.to_string())).child(div().pl_3().pr_1().h(px(40.)).flex().flex_col().justify_center().rounded(px(10.)).border_1().border_color(edge).bg(look.back).text_sm().child(line));
        let help = (open || t > 0.01).then(|| match what { Rich::Day => Some(self.month_page(f, &text, look, cx)), Rich::Hour => Some(self.clock_face(f, &text, look, cx)), Rich::Money => Some(self.monies(f, &text, look, cx)), Rich::Count | Rich::Stars => None, Rich::Seat => Some(self.seat_map(f, &text, look, cx)), _ => self.offered(f, what, &text, look, cx) }).flatten().map(|inside| {
            // It pushes what is below away as it unfolds, and is as high as what is in it, which also changes softly.
            let (tall, app) = (id_of(&("help tall", id)), cx.entity());
            let measure = canvas(move |b, _, cx| {
                let now = f32::from(b.size.height);
                if app.read(cx).tall.get(&tall).is_some_and(|t| (t - now).abs() < 0.5) { return }
                let app = app.clone();
                cx.defer(move |cx| app.update(cx, |a, cx| { if a.tall.insert(tall, now).is_none() { a.springs.put(Kind::Sheet, tall, now) } else { a.springs.to(Kind::Sheet, tall, now); } cx.notify() }));
            }, |_, _, _, _| ()).absolute().inset_0();
            let high = self.tall.get(&tall).copied().map_or(0., |h| { let at = self.springs.to(Kind::Sheet, tall, h); if at != h { self.smooth.inner.set(true) } at });
            let inside = div().p_2().rounded(px(12.)).border_1().border_color(look.line).bg(look.back).child(inside);
            div().relative().h(px((high * t).max(0.))).opacity(t.clamp(0., 1.)).when(t < 0.99 || self.springs.to(Kind::Sheet, tall, self.tall.get(&tall).copied().unwrap_or(0.)) < self.tall.get(&tall).copied().unwrap_or(0.) - 0.5, |e| e.overflow_hidden())
                .child(div().absolute().top_0().left_0().right_0().pt_2().child(inside).child(measure))
        });
        (field, help)
    }

    fn month_page(&mut self, f: &Entity<Field>, text: &str, look: Look, cx: &mut Context<Self>) -> Div {
        let (today, chosen) = (self.today, pick::day_typed(text, self.today));
        // An empty one begins where the trip does.
        let trip = match (&self.page, &self.data) { (Page::Edit(i), Ok(d)) => d.get(i).and_then(|r| d.trip(r.text("trip").unwrap_or(i))).and_then(|t| t.start.zip(t.end)), _ => None };
        let id = f.entity_id();
        let month = self.help_of(id).and_then(|p| p.month).unwrap_or(chosen.or(trip.map(|t| t.0)).unwrap_or(today)).first_of_month();
        let mut head = div().flex().items_center();
        for (sign, by) in [("«", -12), ("‹", -1), ("", 0), ("›", 1), ("»", 12)] {
            head = if by == 0 { head.child(div().flex_1().text_center().text_sm().font_weight(FontWeight::BOLD).child(format!("{} {}", crate::words::whole_month(month.month() as usize - 1), month.year()))) }
                else { head.child(self.cell(format!("{id} month {by}"), false, look, div().text_lg().child(sign), move |a, _, cx| if let Some(p) = a.picking.as_mut().filter(|p| p.id == id) { p.month = Some(pick::months_on(month, by)); a.springs.put(Kind::Sheet, id_of(&("month", id)), if by > 0 { 1. } else { -1. }); cx.notify() }, cx).w(px(34.)).flex_none()) };
        }
        let slide = self.springs.to(Kind::Sheet, id_of(&("month", id)), 0.);
        let mut grid = div().relative().left(px(46. * slide)).opacity(1. - slide.abs().min(1.));
        let mut out = div().child(head).child(div().flex().text_xs().text_color(look.soft).children((0..7).map(|d| div().flex_1().text_center().child(crate::words::weekday_name(d)))));
        for (n, week) in pick::weeks(month).chunks(7).enumerate() {
            // A sixth week only where the month has one.
            if n > 3 && week[0].first_of_month() != month { continue }
            let mut row = div().flex().gap(px(2.)).pt(px(2.));
            for day in week.iter().copied() {
                let (lit, f) = (chosen == Some(day), f.clone());
                let c = self.cell(format!("{id} day {day}"), lit, look, day.day().to_string(), move |a, _, cx| { f.update(cx, |f, cx| f.set(&date(day), cx)); a.fold_help(cx); }, cx).flex_1();
                let away = trip.is_some_and(|t| t.0 <= day && day <= t.1);
                row = row.child(c.when(day.first_of_month() != month && !lit, |e| e.text_color(look.soft.opacity(0.5))).when(away && !lit, |e| e.bg(rgba(BLUE).opacity(0.13))).when(day == today, |e| e.border_1().border_color(rgba(ORANGE))));
            }
            grid = grid.child(row);
        }
        out = out.child(div().overflow_hidden().child(grid));
        let (a, b) = (f.clone(), f.clone());
        let now = self.pill(Button::Pick(format!("{id} today")), tr("Today"), false, look, move |x, _, cx| { let t = x.today; a.update(cx, |f, cx| f.set(&date(t), cx)); x.fold_help(cx); }, cx);
        let none = self.pill(Button::Pick(format!("{id} no day")), tr("Empty"), false, look, move |x, _, cx| { b.update(cx, |f, cx| f.set("", cx)); x.fold_help(cx); }, cx);
        out.child(div().pt_2().flex().gap_2().child(now).child(none))
    }
    fn clock_face(&mut self, f: &Entity<Field>, text: &str, look: Look, cx: &mut Context<Self>) -> Div {
        let (at, id) = (pick::hour_typed(text), f.entity_id());
        let name = |t: &str| div().text_xs().text_color(look.soft).py_1().child(tr(t).to_string());
        let mut out = div().child(name("Hour"));
        for row in (0..24i8).collect::<Vec<_>>().chunks(6) {
            let mut line = div().flex().gap(px(2.));
            for h in row.iter().copied() { let f = f.clone(); line = line.child(self.cell(format!("{id} hour {h}"), at.is_some_and(|a| a.0 == h), look, format!("{h:02}"), move |_, _, cx| f.update(cx, |f, cx| f.set(&format!("{h:02}:{:02}", at.map_or(0, |a| a.1)), cx)), cx).flex_1()) }
            out = out.child(line);
        }
        out = out.child(name("Minutes"));
        for row in (0..12i8).map(|m| m * 5).collect::<Vec<_>>().chunks(6) {
            let mut line = div().flex().gap(px(2.));
            // The last thing one chooses: then it folds up.
            for m in row.iter().copied() { let f = f.clone(); line = line.child(self.cell(format!("{id} minute {m}"), at.is_some_and(|a| a.1 == m), look, format!("{m:02}"), move |a, _, cx| { f.update(cx, |f, cx| f.set(&format!("{:02}:{m:02}", at.map_or(12, |a| a.0)), cx)); a.fold_help(cx); }, cx).flex_1()) }
            out = out.child(line);
        }
        let mut more = div().pt_2().flex().gap_2();
        for (sign, by) in [("−1", -1), ("+1", 1)] { let f = f.clone(); more = more.child(self.pill(Button::Pick(format!("{id} minutes {by}")), sign, false, look, move |_, _, cx| f.update(cx, |f, cx| { let t = pick::minutes_on(f.text(), by); f.set(&t, cx) }), cx)) }
        let f = f.clone();
        out.child(more.child(self.pill(Button::Pick(format!("{id} no hour")), tr("Empty"), false, look, move |a, _, cx| { f.update(cx, |f, cx| f.set("", cx)); a.fold_help(cx); }, cx)))
    }
    fn monies(&mut self, f: &Entity<Field>, text: &str, look: Look, cx: &mut Context<Self>) -> Div {
        let id = f.entity_id();
        let (all, now) = (self.data.as_ref().map(pick::currencies).unwrap_or_default(), pick::currency_typed(text));
        let mut out = div().flex().flex_wrap().gap(px(2.));
        for c in all { let (f, lit) = (f.clone(), c == now); out = out.child(self.cell(format!("{id} money {c}"), lit, look, c.clone(), move |a, _, cx| { f.update(cx, |f, cx| { let t = pick::with_currency(f.text(), &c); f.set(&t, cx) }); a.fold_help(cx); }, cx).w(px(52.))) }
        out
    }
    /// What may be meant. None: nothing fits, and what is typed stays.
    fn offered(&mut self, f: &Entity<Field>, what: Rich, text: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let id = f.entity_id();
        let fresh = self.help_of(id).is_some_and(|p| p.fresh);
        let all = pick::offers(self.data.as_ref().ok()?, what, if fresh { "" } else { text });
        if all.is_empty() { return fresh.then(|| div().px_1().text_sm().text_color(look.soft).child(tr("Nothing to suggest yet: type it."))) }
        let mut out = div().flex().flex_col();
        for o in all {
            let lit = o.text == text.trim();
            let tile = div().flex_none().size(px(28.)).rounded(px(7.)).flex().items_center().justify_center().overflow_hidden();
            let tile = match o.logo.clone() { Some(p) => Some(tile.bg(white()).child(crisp(p, 24.).size(px(24.)).object_fit(ObjectFit::Contain))), None if !o.flag.is_empty() => Some(tile.text_lg().child(o.flag.clone())), None => None };
            let inside = div().w_full().flex().items_center().gap_3().children(tile).child(div().flex_1().min_w_0().child(div().truncate().child(o.name.clone())).when(!o.about.is_empty() && o.about != o.name, |e| e.child(div().text_xs().text_color(look.soft).truncate().child(o.about.clone())))).when(lit, |e| e.child(icon("check", 16., rgba(BLUE).into())));
            let id = id_of(&Button::Pick(format!("{id} offer {}", o.name)));
            let level = self.level(id).clamp(0., 1.);
            let f = f.clone();
            out = out.child(div().id(id).relative().px_2().py(px(6.)).rounded(px(9.)).cursor_pointer().text_sm().bg(mix_h(look.text.opacity(0.), look.text.opacity(0.09), level)).child(touchable(id, cx.entity(), 9., look.wave)).child(div().relative().child(inside))
                .on_click(cx.listener(move |a, _, _, cx| { let t = o.text.clone(); f.update(cx, |f, cx| f.set(&t, cx)); a.fold_help(cx); })));
        }
        Some(out)
    }
}
