//! Who is on a trip, or on one thing in it: any number of people, ticked in a list, and new ones by name.
use super::*;

/// Before the name of someone who is not known yet.
const NEW: &str = "new:";

/// So many people are listed at once: the button to save must not be far away.
const SEEN: usize = 10;
/// The people of a long list who are folded away. Never one who is on it.
#[derive(Default)]
pub(super) struct Crowd { pub away: Vec<String>, open: bool }

impl App_ {
    /// `all`: the people as they are listed, and whether each is on it.
    pub(super) fn crowd(&mut self, all: Vec<(String, bool)>) { self.crowd = Crowd { away: all.into_iter().skip(SEEN).filter(|p| !p.1).map(|p| p.0).collect(), open: false } }
    /// For the scripts that show it.
    pub(super) fn show_crowd(&mut self, open: bool, cx: &mut Context<Self>) { if self.crowd.open != open { self.crowd.open = open; cx.notify() } }
    /// Those folded away, as `rows`, and the button that shows them: it grows open.
    pub(super) fn crowded(&mut self, rows: Div, look: Look, cx: &mut Context<Self>) -> Div {
        let (id, key, open, more) = (id_of(&"crowd"), id_of(&("tall", "crowd")), self.crowd.open, self.crowd.away.len());
        let part = self.springs.to(Kind::Selected, id, if open { 1. } else { 0. }).clamp(0., 1.);
        let moving = part != if open { 1. } else { 0. };
        if moving { self.smooth.inner.set(true) }
        let app = cx.entity();
        let measure = canvas(move |b, _, cx| { let now = f32::from(b.size.height); if app.read(cx).tall.get(&key).is_none_or(|t| (t - now).abs() > 0.5) { let app = app.clone(); cx.defer(move |cx| app.update(cx, |a, cx| { a.tall.insert(key, now); cx.notify() })) } }, |_, _, _, _| ()).absolute().size_full();
        let tall = self.tall.get(&key).copied().unwrap_or(0.);
        let rows = (open || moving).then(|| div().flex_none().when(moving, |e| e.h(px(tall * part)).overflow_hidden()).child(rows.relative().flex_none().child(measure)));
        let button = self.fold_button(id, more, open, part, look, |a, _| if a.crowd.open {
            // Who was ticked meanwhile stays in sight.
            let on: Vec<String> = match &a.editing { Some(e) if a.ask.is_none() => e.aboard(), _ => a.ticked.clone() };
            a.crowd.away.retain(|p| !on.contains(p)); a.crowd.open = false;
        } else { a.crowd.open = true }, cx);
        div().flex_none().flex().flex_col().children(rows).child(button)
    }
    /// Who is on it now is ticked when the question is asked.
    pub(super) fn begin_ticking(&mut self, id: &str) {
        self.ticked = self.data.as_ref().ok().and_then(|d| d.get(id)).map(|r| r.members("people").filter(|p| *p != UNNAMED).map(String::from).collect()).unwrap_or_default();
        let all = self.data.as_ref().map(|d| Self::listed(d, id)).unwrap_or_default().into_iter().map(|p| { let on = self.ticked.contains(&p.0); (p.0, on) }).collect();
        self.crowd(all);
    }
    /// Those on it first, and none changes place while one ticks.
    fn listed(d: &Data, id: &str) -> Vec<(String, String)> {
        let on: Vec<String> = d.get(id).map(|r| r.members("people").map(String::from).collect()).unwrap_or_default();
        let mut all: Vec<(String, String)> = d.people.iter().filter(|p| *p != UNNAMED).map(|p| (p.clone(), if p == ME { tr("You").into() } else { d.person(p) })).collect();
        all.sort_by_key(|p| !on.contains(&p.0));
        all
    }
    pub(super) fn aboard_pill(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        // One that is nobody's yet asks for it.
        let nobody = self.data.as_ref().is_ok_and(|d| d.trip(id).is_some_and(|t| t.owner == UNNAMED));
        let id = id.to_string();
        self.pill(Button::Whose, tr(if nobody { "Assign traveller" } else { "Travellers" }), nobody, look, move |a, w, cx| a.ask(Ask::Aboard(id.clone()), w, cx), cx)
    }
    pub(super) fn aboard_rows(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let mut all = Self::listed(d, id);
        all.extend(self.ticked.iter().filter_map(|t| Some((t.clone(), t.strip_prefix(NEW)?.to_string()))));
        let mut row = |this: &mut Self, (who, name): (String, String)| {
            let yes = this.ticked.contains(&who);
            let lit = this.springs.to(Kind::Selected, id_of(&("tick", &who)), if yes { 1. } else { 0. }).clamp(0., 1.);
            let mark = div().flex_none().size(px(24.)).rounded_full().border_1().border_color(mix_h(look.line, rgba(BLUE).into(), lit)).bg(rgba(BLUE).opacity(lit)).flex().items_center().justify_center().child(icon("check", 16., white().opacity(lit)));
            let inside = div().px_3().py_2().flex().items_center().gap_3().child(face(&who, &name, 28.)).child(div().flex_1().min_w_0().text_sm().font_weight(FontWeight::BOLD).truncate().child(name)).child(mark);
            this.press_row(0, id_of(&Button::Pick(who.clone())), look, inside, cx.listener(move |a, _, _, cx| { if yes { a.ticked.retain(|t| *t != who) } else { a.ticked.push(who.clone()) } cx.notify() }), cx)
        };
        let (away, seen): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| self.crowd.away.contains(&p.0));
        let mut out: Vec<AnyElement> = seen.into_iter().map(|p| row(self, p)).collect();
        if !away.is_empty() {
            let rows: Vec<_> = away.into_iter().map(|p| row(self, p)).collect();
            out.push(self.crowded(div().pb_2().flex().flex_col().gap_2().children(rows), look, cx).into_any_element());
        }
        out
    }
    /// The name that was typed joins the list. False if there was none.
    pub(super) fn tick_new(&mut self, cx: &mut Context<Self>) -> bool {
        let name = self.name.read(cx).text().trim().to_string();
        if name.is_empty() { return false }
        let same = |n: &str| n.to_lowercase() == name.to_lowercase();
        let known = self.data.as_ref().ok().and_then(|d| d.people.iter().find(|p| *p != UNNAMED && same(&d.person(p))).cloned());
        let who = known.or_else(|| self.ticked.iter().find(|t| t.strip_prefix(NEW).is_some_and(same)).cloned()).unwrap_or_else(|| format!("{NEW}{name}"));
        if !self.crowd.open { self.crowd.away.retain(|p| *p != who) }
        if !self.ticked.contains(&who) { self.ticked.push(who) }
        self.name.update(cx, |f, cx| f.set("", cx));
        cx.notify();
        true
    }
    pub(super) fn save_aboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Ask::Aboard(id)) = self.ask.clone() else { return };
        self.tick_new(cx);
        if self.ticked.is_empty() { return self.say_so(tr("Select at least one traveller."), cx) }
        let Ok(d) = &self.data else { return };
        match edit::aboard(d, &id, &self.ticked, NEW) {
            Ok(steps) if steps.is_empty() => self.leave_ask(window, cx),
            Ok(steps) => self.change(tr("Saved.").into(), steps, window, cx),
            Err(e) => self.say_so(&say("Something went wrong: {}", &[&format!("{e:#}")]), cx),
        }
    }
}
