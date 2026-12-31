//! What an airline may owe, on the page of a flight and of connecting ones: a line for each law, in the user's own money. The (i) opens the rules of every law, out of the same table that the sums are worked out with.
use super::{*, stats_page::distance_words};
use crate::owed::{self, LAWS, Law, NEVER, On, Owed, Row, Sum};

fn land_name(code: &'static str) -> &'static str { if code == "EU" { tr("European Union") } else { country(code) } }
/// None where nothing is owed. `why`: the (i) that opens the rules.
pub(super) fn owed_card(d: &Data, all: &[Owed], missed: bool, look: Look, why: AnyElement) -> Option<Div> {
    // What the traveller may be owed is their own business.
    if crate::guest::is() { return None }
    if all.is_empty() { return None }
    let c = late_colour(5, look);
    // Whose it is: the user's own, that of friends, or of people nobody here knows.
    let riders: Vec<_> = all.iter().filter_map(|o| d.get(&o.flight)).flat_map(|r| d.riders(r)).collect();
    let mut friends: Vec<_> = riders.iter().filter(|p| p.id != ME && p.id != tripview_core::kinds::UNNAMED).map(|p| p.name.clone()).collect();
    friends.sort(); friends.dedup();
    let head = if riders.iter().any(|p| p.id == ME) { tr(if missed { "Missed connection: you may be entitled to compensation from the airline, unless the cause was outside its control" } else { "You may be entitled to compensation from the airline, unless the cause was outside its control" }).to_string() }
        else if friends.is_empty() { tr(if missed { "Missed connection: passengers may be entitled to compensation, unless the cause was outside the airline's control" } else { "Passengers may be entitled to compensation, unless the cause was outside the airline's control" }).into() }
        else { let names = crate::words::and(&friends); say(if missed { "Missed connection: {} may be entitled to compensation from the airline, unless the cause was outside its control" } else { "{} may be entitled to compensation from the airline, unless the cause was outside its control" }, &[&names]) };
    let rows = owed::best(d, all).into_iter().map(|o| {
        let said = owed::shown(d, &o);
        let mut notes = vec![];
        if let Sum::Part(p) = o.sum { let p = format!("{p}%"); notes.push(if d.get(&o.flight).and_then(|r| d.share(r)).is_some() { say("{} of the price of this flight", &[&p]) } else { tr("Of the ticket price (not in your booking)").to_string() }) }
        if let Some((_, Some(small))) = &said { notes.push(say("{} if the airline carries fewer than 2 million passengers a year", &[small])) }
        div().child(div().flex().items_start().justify_between().gap_3().child(div().flex_1().min_w_0().child(div().child(land_name(o.land))).child(div().text_xs().text_color(look.soft).child(o.law.name)))
            .child(div().flex_none().font_weight(FontWeight::BOLD).child(said.map_or("…".into(), |s| s.0))))
            .children(notes.into_iter().map(|n| div().text_xs().text_color(look.soft).child(n)))
    });
    Some(card(look).flex().flex_col().gap_2().text_sm().child(div().flex().items_start().gap_2().text_color(c).child(div().flex_none().pt(px(2.)).child(icon("clock", 16., c))).child(div().flex_1().min_w_0().child(head)).child(why))
        .children(rows))
}
/// "More than 5 h late in leaving, or cancelled"
fn when(law: &Law, r: &Row) -> String {
    if r.after == NEVER { return tr("Cancelled flight").into() }
    let h = format!("{} h", r.after / 60);
    let late = say(match (r.after % 60 == 0, law.on) {
        (true, On::Coming) => "From {} late on arrival", (true, On::Leaving) => "From {} late in leaving", (true, On::Either) => "From {} late in leaving or on arrival",
        (false, On::Coming) => "More than {} late on arrival", (false, On::Leaving) => "More than {} late in leaving", (false, On::Either) => "More than {} late in leaving or on arrival",
    }, &[&h]);
    if r.off { say("{}, or cancelled", &[&late]) } else { late }
}

impl App_ {
    /// The laws of the country it leaves from and of the one it goes to, those that count first, and the sum that counts lit. One of another country is there only where it counts too, such as Britain's for its airlines.
    pub(super) fn how_owed(&self, flight: &str, way: bool, look: Look, cx: &mut Context<Self>) -> Option<Vec<AnyElement>> {
        let d = self.data.as_ref().ok()?;
        let r = d.get(flight)?;
        let day = d.begins(r)?.local.date();
        let legs = if way { d.way(flight) } else { vec![r] };
        let owed = if way { d.owed_on_the_way(&legs) } else { d.owed(r) };
        let ends: Vec<_> = [legs.first()?.text("from"), legs.last()?.text("to")].into_iter().flatten().filter_map(|p| d.airport(p)).collect();
        let of = |l: &Law| owed.iter().find(|o| o.law.name == l.name);
        let best = owed::best(d, &owed);
        let (first, rest): (Vec<&Law>, Vec<&Law>) = LAWS.iter().filter(|l| of(l).is_some() || ends.iter().any(|a| l.is_of(a, day))).partition(|l| of(l).is_some());
        let intro = div().text_sm().text_color(look.soft).child(tr("Rules vary by country. No compensation is due if the cause was outside the airline's control. Amounts are per passenger, in your currency at the exchange rate on the day of the flight."));
        let mut out = vec![intro.into_any_element()];
        let wins = |l: &Law| best.iter().any(|o| o.law.name == l.name);
        let (won, less): (Vec<&Law>, Vec<&Law>) = first.into_iter().partition(|l| wins(l));
        out.extend(won.into_iter().chain(less).chain(rest).map(|l| Self::law(d, l, of(l), wins(l), day, look, cx)));
        Some(out)
    }
    fn law(d: &Data, law: &'static Law, owed: Option<&Owed>, wins: bool, day: Date, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let lit = if wins { late_colour(5, look) } else { look.text };
        let name = owed.map_or_else(|| law.lands.iter().map(|l| land_name(l)).collect::<Vec<_>>().join(", "), |o| land_name(o.land).into());
        let right = match owed {
            Some(o) => div().flex_none().font_weight(FontWeight::BOLD).text_color(lit).child(owed::shown(d, o).map_or("…".into(), |s| s.0)),
            None => div().flex_none().text_xs().text_color(look.soft).child(tr("not applicable")),
        };
        let host = law.site.split('/').nth(2).unwrap_or_default().trim_start_matches("www.");
        let source = div().id(law.name).cursor_pointer().flex().items_center().gap_1().text_xs().text_color(look.soft).hover(|s| s.text_color(rgba(ORANGE)))
            .child(div().min_w_0().child(say("{} · checked on {} at {}", &[law.name, &date(law.read), host]))).child(icon("open", 12., look.soft)).on_click(cx.listener(|_, _, _, cx| cx.open_url(law.site)));
        let rows = law.rows.iter().enumerate().map(|(n, r)| {
            let place = r.inside.map(|i| tr(match (law.lands[0], i) { ("EU", true) => "Between these countries", (_, true) => "Domestic", _ => "International" }));
            let words = [place.map(Into::into), Some(when(law, r))].into_iter().flatten().collect::<Vec<String>>().join(" · ");
            let boxes = r.sums.iter().enumerate().map(|(k, (km, sum))| {
                let on = owed.is_some_and(|o| o.at == (n, k));
                let text = if r.money == "%" { say("{} of the price", &[&format!("{sum}%")]) } else { owed::worth(d, law, *sum, r.money, day).unwrap_or("…".into()) };
                // From how far, where the last one has no end.
                let far = if km.is_finite() { say("up to {}", &[&distance_words(*km)]) } else if let Some(before) = k.checked_sub(1).map(|b| r.sums[b].0) { say("over {}", &[&distance_words(before)]) } else { String::new() };
                div().flex_1().min_w_0().rounded(px(8.)).px_1().py_1().border_1().border_color(if on { lit } else { look.line }).when(on && wins, |e| e.bg(lit.opacity(0.14))).flex().flex_col().items_center()
                    .child(div().text_sm().font_weight(FontWeight::BOLD).when(on, |e| e.text_color(lit)).child(text)).when(!far.is_empty(), |e| e.child(div().text_xs().text_color(look.soft).child(far)))
            });
            div().pt_2().child(div().pb_1().text_xs().text_color(look.soft).child(words)).child(div().flex().gap_1().children(boxes))
                .children(r.small.map(|s| div().pt_1().text_xs().text_color(look.soft).child(say("{} if the airline carries fewer than 2 million passengers a year", &[&owed::worth(d, law, s, r.money, day).unwrap_or("…".into())]))))
        });
        let since = if law.late_since > law.since { say("Applies to flights from {} and delays from {}", &[&date(law.since), &date(law.late_since)]) } else { say("Applies to flights from {}", &[&date(law.since)]) };
        div().mt_4().pt_3().border_t_1().border_color(look.line).flex().flex_col()
            .child(div().flex().items_center().justify_between().gap_2().child(div().flex_1().min_w_0().font_weight(FontWeight::BOLD).child(name)).child(right))
            .child(source).when(owed.is_some() && !wins, |e| e.child(div().pt_1().text_sm().child(tr("Also applies, but pays less. You can only claim once.")))).child(div().pt_1().text_sm().child(tr(law.who))).children(rows)
            .child(div().pt_2().text_xs().text_color(look.soft).child(since))
            .when(law.indexed, |e| e.child(div().text_xs().text_color(look.soft).child(say("Amounts are adjusted for inflation every January. Shown: {}", &[&day.year().to_string()]))))
            .into_any_element()
    }
    /// `TRIP_SCRIPT=owed:<flight>`: the rules of every law, down to the last one. It asks nothing.
    pub(super) fn play_owed(&mut self, one: &str, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Item(one.into()) { self.go(Page::Item(one.into()), window, cx) }
        if t > 2. && t < 11. && self.modals.open.is_none() { self.open_modal(modal::About::Owed(one.into(), false), cx) }
        if t > 5. { let most = self.modals.scroll.max_offset().y; self.modals.scroll.set_offset(point(px(0.), -most * ((t - 5.) / 5.).min(1.))) }
        if t > 12. { cx.quit() }
    }
}
