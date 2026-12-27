//! The seats of the plane, seen from above, to choose one. What is where is in `seats/`, the drawing is ours.
use super::*;
use crate::seats::{self, Block, Cabin, Line};

const ROOM: u32 = 0x16a34aff;
/// How high a row is, a door, and what is no seat.
const ROW: f32 = 32.;
const DOOR: f32 = 26.;
const NOSE: f32 = 92.;
const TAIL: f32 = 74.;

/// The body from above, with its wings, `at` from its nose. Its sides are as far apart as the cabin is wide.
fn body(b: Bounds<Pixels>, wide: f32, wings: Option<(f32, f32)>, skin: Hsla, line: Hsla, wing: Hsla, window: &mut Window) {
    let (left, w, high) = (f32::from(b.size.width - px(wide)) / 2., f32::from(b.size.width), f32::from(b.size.height));
    let p = |x: f32, y: f32| b.origin + point(px(x), px(y));
    if let Some((from, to)) = wings {
        for flip in [false, true] {
            let x = |x: f32| if flip { w - x } else { x };
            let mut s = PathBuilder::fill();
            // Swept back, as far as there is room beside it.
            s.move_to(p(x(left + 2.), from)); s.line_to(p(x(0.), from + left * 0.5)); s.line_to(p(x(0.), to + left * 0.2)); s.line_to(p(x(left + 2.), to)); s.close();
            if let Ok(s) = s.build() { window.paint_path(s, wing) }
        }
    }
    let (r, m) = (left + wide, w / 2.);
    let outline = |s: &mut PathBuilder| {
        s.move_to(p(left, NOSE));
        s.cubic_bezier_to(p(m, 1.), p(left + 2., NOSE * 0.45), p(m - wide * 0.2, 1.)); s.cubic_bezier_to(p(r, NOSE), p(m + wide * 0.2, 1.), p(r - 2., NOSE * 0.45));
        s.line_to(p(r, high - TAIL));
        s.cubic_bezier_to(p(m, high - 1.), p(r - 2., high - TAIL * 0.4), p(m + wide * 0.16, high - 1.)); s.cubic_bezier_to(p(left, high - TAIL), p(m - wide * 0.16, high - 1.), p(left + 2., high - TAIL * 0.4));
        s.close();
    };
    for (mut s, colour) in [(PathBuilder::fill(), skin), (PathBuilder::stroke(px(1.5)), line)] { outline(&mut s); if let Ok(s) = s.build() { window.paint_path(s, colour) } }
}

impl App_ {
    /// The map of the plane of the flight that is being corrected.
    pub(super) fn seat_map(&mut self, f: &Entity<Field>, text: &str, look: Look, cx: &mut Context<Self>) -> Div {
        let now: Vec<String> = self.editing.iter().flat_map(|e| &e.all).filter(|x| x.0.key.ends_with("/seat")).filter_map(|x| Some(x.1.as_ref()?.read(cx).text().to_string())).collect();
        let cabin = match (&self.page, &self.data) { (Page::Edit(i), Ok(d)) => d.get(i).and_then(|r| d.cabin(r, &now)), _ => None };
        let note = |t: String| div().px_1().text_sm().text_color(look.soft).child(t);
        let (cabin, similar) = match cabin {
            Some(Ok(c)) => c,
            Some(Err((seat, None))) => return note(say("The map we have is not of this plane: {} is not on it. The seat you typed stays.", &[&seat])),
            Some(Err((seat, Some(day)))) => return note(say("The map we have is not of this plane: {} is not on it, and it was a seat on {}.", &[&seat, &date(day)])),
            None => return note(tr("There is no map of this plane yet: type the seat.").into()),
        };
        let (id, chosen) = (f.entity_id(), seats::typed(text));
        // The number of the row stands in the aisle. The widest cabins get smaller seats.
        let (across, aisles) = (cabin.groups.iter().sum::<usize>() as f32, cabin.groups.len().saturating_sub(1).max(1) as f32);
        let aisle = 30.;
        let side = ((PANEL - 110. - aisles * aisle) / across).min(30.);
        let wide = across * side + aisles * aisle + 18.;
        let tall = |l: &Line| if *l == Line::Exit { DOOR } else { ROW };
        let mut y = NOSE;
        let mut wing: Option<(f32, f32)> = None;
        for l in &cabin.lines {
            if let (Line::Row { n, .. }, Some((a, b))) = (l, cabin.wing) && (a..=b).contains(n) { wing = Some((wing.map_or(y, |w| w.0), y + ROW)) }
            y += tall(l);
        }
        let (skin, line, under) = (look.card, look.text.opacity(0.24), look.text.opacity(0.09));
        let shape = canvas(|_, _, _| (), move |b, _, window, _| body(b, wide, wing, skin, line, under, window)).absolute().inset_0();
        let mut rows = div().relative().flex().flex_col().items_center().pt(px(NOSE)).pb(px(TAIL));
        for l in &cabin.lines {
            let mut row = div().h(px(tall(l))).w(px(wide)).flex().items_center().justify_center();
            match l {
                Line::Exit => {
                    let sign = |s: &'static str| div().text_lg().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(s);
                    row = row.justify_between().child(sign("‹")).child(div().text_xs().text_color(look.soft).child(tr("Exit"))).child(sign("›"));
                }
                Line::Row { blocks, .. } | Line::Rooms(blocks) => for (i, block) in blocks.iter().enumerate() {
                    if i > 0 { row = row.child(div().w(px(aisle)).flex_none().text_center().text_xs().text_color(look.soft).children(match l { Line::Row { n, .. } => Some(n.to_string()), _ => None })) }
                    let room = cabin.groups[i] as f32 * side;
                    let group = div().w(px(room)).flex_none().flex().justify_center();
                    row = row.child(match (block, l) {
                        (Block::Seats(s), Line::Row { n, more, .. }) => {
                            let mut group = group;
                            for c in s.chars() {
                                if c == '-' { group = group.child(div().size(px(side))); continue }
                                let (seat, f) = (format!("{n}{c}"), f.clone());
                                let (lit, more) = (chosen.as_ref() == Some(&seat), more.contains(c));
                                let edge: Hsla = if more { rgba(ROOM).into() } else { line };
                                let one = self.cell(format!("{id} seat {seat}"), lit, look, c.to_string(), move |a, _, cx| { f.update(cx, |f, cx| f.set(&seat, cx)); a.fold_help(cx); }, cx);
                                group = group.child(div().size(px(side)).p(px(1.5)).child(one.size_full().rounded(px(7.)).border_1().border_color(edge).when(more && !lit, |e| e.bg(Hsla::from(rgba(ROOM)).opacity(0.14)))));
                            }
                            group
                        }
                        (Block::Toilet | Block::Galley, _) => group.child(div().w_full().mx(px(1.5)).h(px(ROW - 8.)).rounded(px(7.)).bg(look.text.opacity(0.07)).flex().items_center().justify_center().text_xs().text_color(look.soft).child(tr(if *block == Block::Toilet { "Toilet" } else { "Galley" }))),
                        _ => group,
                    });
                },
            }
            rows = rows.child(row);
        }
        let more = cabin.lines.iter().any(|l| matches!(l, Line::Row { more, .. } if !more.is_empty()));
        div().flex().flex_col().gap_2()
            .when(similar, |e| e.child(note(tr("This map is of a similar plane: rows may differ").into()).text_color(rgba(ORANGE))))
            .child(div().px_1().flex().items_center().justify_between().text_xs().text_color(look.soft).child(say("{} seats", &[&cabin.count().to_string()]))
                .when(more, |e| e.child(div().flex().items_center().gap_1().child(div().size(px(14.)).rounded(px(4.)).border_1().border_color(rgba(ROOM)).bg(Hsla::from(rgba(ROOM)).opacity(0.14))).child(tr("More legroom")))))
            .child(div().relative().child(shape).child(rows))
    }
}
