//! What an airline may owe, on the page of a flight and of connecting ones: a line for each law, in the user's own money.
use super::*;
use crate::owed::{self, Owed, Sum};

/// None where nothing is owed.
pub(super) fn owed_card(d: &Data, all: &[Owed], missed: bool, look: Look) -> Option<Div> {
    if all.is_empty() { return None }
    let c = late_colour(5, look);
    let head = tr(if missed { "A connection was missed: you may be owed compensation. Ask the airline, unless the cause was out of its control" } else { "You may be owed compensation: ask the airline, unless the cause was out of its control" });
    let rows = all.iter().map(|o| {
        let land = if o.land == "EU" { tr("European Union").to_string() } else { country(o.land).to_string() };
        let said = owed::shown(d, o);
        let mut notes = vec![];
        if let Sum::Part(p) = o.sum { let p = format!("{p}%"); notes.push(if d.get(&o.flight).and_then(|r| d.share(r)).is_some() { say("{} of the price of this flight", &[&p]) } else { tr("Of the price of this flight, which is not in the booking").to_string() }) }
        if let Some((_, Some(small))) = &said { notes.push(say("{} if it carries fewer than two million passengers a year", &[small])) }
        if let Some(y) = o.year { notes.push(say("By the sums of {}: they change every year", &[&y.to_string()])) }
        div().child(div().flex().items_start().justify_between().gap_3().child(div().flex_1().min_w_0().child(div().child(land)).child(div().text_xs().text_color(look.soft).child(o.law)))
            .child(div().flex_none().font_weight(FontWeight::BOLD).child(said.map_or("…".into(), |s| s.0))))
            .children(notes.into_iter().map(|n| div().text_xs().text_color(look.soft).child(n)))
    });
    Some(card(look).flex().flex_col().gap_2().text_sm().child(div().flex().items_start().gap_2().text_color(c).child(div().flex_none().pt(px(2.)).child(icon("clock", 16., c))).child(div().flex_1().min_w_0().child(head)))
        .children(rows))
}
