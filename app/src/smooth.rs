//! Whatever is on a page changes its height smoothly: what is in it grew or shrank, it is new, or it is gone.
use super::*;

/// Between two things on a page.
const GAP_: f32 = 8.;

#[derive(Default)]
pub(super) struct Smooth { page: Option<Page>, /** What was on it, from above, as it was drawn last. */ laid: Vec<usize>, wide: f32, /** Something moves by itself inside: it is followed, not smoothed once more. */ pub inner: std::cell::Cell<bool> }

/// What is what from one drawing to the next: rows by what they lead to, the rest by the heading above them and their place under it.
fn names(rows: &mut [AnyElement]) -> Vec<usize> {
    let (mut under, mut n, mut seen) = (0, 0, std::collections::HashMap::<usize, usize>::new());
    rows.iter_mut().map(|r| {
        let name = match r.downcast_mut::<Div>().and_then(|d| d.interactivity().element_id.clone()) {
            Some(ElementId::NamedInteger(kind, id)) if kind == "head" => { (under, n) = (id as usize, 0); id_of(&("smooth head", id)) }
            Some(ElementId::NamedInteger(_, id)) => id_of(&("smooth row", id)),
            _ => { n += 1; id_of(&("smooth", under, n)) }
        };
        // The same thing twice on a page.
        let times = seen.entry(name).or_default(); *times += 1;
        if *times == 1 { name } else { id_of(&(name, *times)) }
    }).collect()
}
/// All of now, and those that are gone where they were.
fn merged(before: &[usize], now: &[usize]) -> Vec<(usize, bool)> {
    let there: std::collections::HashMap<usize, usize> = now.iter().enumerate().map(|(i, k)| (*k, i + 1)).collect();
    let mut gone: Vec<Vec<usize>> = vec![vec![]; now.len() + 1];
    let mut at = 0;
    for k in before { match there.get(k) { Some(i) => at = *i, None => gone[at].push(*k) } }
    let mut out = vec![];
    for (i, g) in gone.into_iter().enumerate() {
        if i > 0 { out.push((now[i - 1], true)) }
        out.extend(g.into_iter().map(|k| (k, false)));
    }
    out
}

impl App_ {
    pub(super) fn smooth(&mut self, mut rows: Vec<AnyElement>, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let fresh = self.smooth.page.as_ref() != Some(&self.page);
        let before = std::mem::take(&mut self.smooth.laid);
        let wide = f32::from(window.viewport_size().width);
        let as_it_is = fresh || self.smooth.inner.get() || (wide - self.smooth.wide).abs() > 0.5;
        self.smooth.wide = wide;
        if fresh { for k in &before { self.tall.remove(k); self.springs.forget(Kind::Sheet, *k) } self.smooth.page = Some(self.page.clone()) }
        let now = names(&mut rows);
        let all = merged(if fresh { &[] } else { &before }, &now);
        let (mut rows, mut out, mut moving) = (rows.into_iter(), vec![], false);
        for (k, here) in all {
            let tall = self.tall.get(&k).copied();
            // Its share of the gap comes and goes with it.
            let gap = |at: f32, whole: f32| px(if whole > 0.5 { -GAP_ * (1. - (at / whole).clamp(0., 1.)) } else { 0. });
            if !here {
                let at = if as_it_is { 0. } else { self.springs.to(Kind::Sheet, k, 0.) };
                if at < 0.5 { self.tall.remove(&k); self.springs.forget(Kind::Sheet, k); continue }
                self.smooth.laid.push(k); moving = true;
                out.push(div().flex_none().h(px(at)).mt(gap(at, tall.unwrap_or(at))).into_any_element());
                continue
            }
            let Some(mut row) = rows.next() else { break };
            self.smooth.laid.push(k);
            let app = cx.entity();
            // As tall as it wants to be, whatever it is given.
            let measure = canvas(move |b, _, cx| {
                let now = f32::from(b.size.height);
                if app.read(cx).tall.get(&k).is_some_and(|t| (t - now).abs() < 0.5) { return }
                let app = app.clone();
                cx.defer(move |cx| app.update(cx, |a, cx| {
                    let first = a.tall.insert(k, now).is_none();
                    if as_it_is { a.springs.put(Kind::Sheet, k, now) } else { if first { a.springs.put(Kind::Sheet, k, 0.) } a.springs.to(Kind::Sheet, k, now); }
                    cx.notify();
                }));
            }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
            if as_it_is { out.push(div().flex_none().relative().flex().flex_col().child(row).child(measure).into_any_element()); continue }
            let at = tall.map_or(0., |t| self.springs.to(Kind::Sheet, k, t)).max(0.);
            let moves = tall.is_none_or(|t| (t - at).abs() > 0.01);
            moving |= moves;
            // While it moves, the card is as tall as it is now, with its corners and its shadow, and what is in it is cut there.
            let card = moves.then(|| row.downcast_mut::<Div>().and_then(|d| if d.style().background.is_some() { Some(d) } else { None })).flatten().map(|d| {
                let mut c = div().absolute().top_0().left_0().right_0().h(px(at));
                let (from, to) = (d.style(), c.style());
                (to.background, to.box_shadow, to.border_color, to.opacity) = (from.background.take(), from.box_shadow.take(), from.border_color, from.opacity);
                (to.border_widths, to.border_style, to.corner_radii) = (from.border_widths.clone(), from.border_style, from.corner_radii.clone());
                from.border_color = Some(gpui::transparent_black());
                c
            });
            let inside = div().absolute().top_0().left_0().right_0().flex().flex_col().child(row).child(measure);
            out.push(div().flex_none().relative().h(px(at)).when(moves, |e| e.mt(gap(at, tall.unwrap_or(1.)))).children(card)
                .child(div().absolute().top_0().left_0().right_0().h(px(at)).when(moves, |e| e.overflow_hidden()).child(inside)).into_any_element());
        }
        if moving { window.request_animation_frame() }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{names, merged};
    use gpui::{InteractiveElement, IntoElement, div};
    use std::collections::BTreeSet;
    #[test]
    fn what_is_gone_folds_up_where_it_was() {
        let of = |before: &[usize], now: &[usize]| merged(before, now).into_iter().map(|(k, here)| if here { k as i64 } else { -(k as i64) }).collect::<Vec<_>>();
        assert_eq!(of(&[1, 2, 3, 4], &[1, 4]), [1, -2, -3, 4]);
        assert_eq!(of(&[1, 2], &[2, 3]), [-1, 2, 3]);
        assert_eq!(of(&[1, 2, 3], &[]), [-1, -2, -3]);
        assert_eq!(of(&[], &[1, 2]), [1, 2]);
    }
    #[test]
    fn a_thing_keeps_its_name_when_others_come_before_it() {
        let row = |kind: &'static str, id: usize| { let mut d = div(); d.interactivity().element_id = Some((kind, id).into()); d.into_any_element() };
        let few = names(&mut [row("head", 1), div().into_any_element(), row("row", 7)]);
        let more = names(&mut [row("head", 9), div().into_any_element(), row("head", 1), div().into_any_element(), row("row", 7), row("row", 7)]);
        assert_eq!(few[..], more[2..5]);
        assert_eq!(more.iter().collect::<BTreeSet<_>>().len(), more.len());
    }
}
