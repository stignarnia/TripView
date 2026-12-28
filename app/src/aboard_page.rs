//! Who is on a trip, or on one thing in it: any number of people, ticked in a list, and new ones by name.
use super::*;

/// Before the name of someone who is not known yet.
const NEW: &str = "new:";

impl App_ {
    /// Who is on it now is ticked when the question is asked.
    pub(super) fn begin_ticking(&mut self, id: &str) {
        self.ticked = self.data.as_ref().ok().and_then(|d| d.get(id)).map(|r| r.members("people").filter(|p| *p != UNNAMED).map(String::from).collect()).unwrap_or_default();
    }
    pub(super) fn aboard_pill(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        // One that is nobody's yet asks for it.
        let nobody = self.data.as_ref().is_ok_and(|d| d.trip(id).is_some_and(|t| t.owner == UNNAMED));
        let id = id.to_string();
        self.pill(Button::Whose, tr(if nobody { "Whose?" } else { "Travellers" }), nobody, look, move |a, w, cx| a.ask(Ask::Aboard(id.clone()), w, cx), cx)
    }
    pub(super) fn aboard_rows(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let on: Vec<String> = d.get(id).map(|r| r.members("people").map(String::from).collect()).unwrap_or_default();
        // Those on it first, and none changes place while one ticks.
        let mut all: Vec<(String, String)> = d.people.iter().filter(|p| *p != UNNAMED).map(|p| (p.clone(), if p == ME { tr("You").into() } else { d.person(p) })).collect();
        all.sort_by_key(|p| !on.contains(&p.0));
        all.extend(self.ticked.iter().filter_map(|t| Some((t.clone(), t.strip_prefix(NEW)?.to_string()))));
        all.into_iter().map(|(who, name)| {
            let yes = self.ticked.contains(&who);
            let lit = self.springs.to(Kind::Selected, id_of(&("tick", &who)), if yes { 1. } else { 0. }).clamp(0., 1.);
            let mark = div().flex_none().size(px(24.)).rounded_full().border_1().border_color(mix_h(look.line, rgba(BLUE).into(), lit)).bg(rgba(BLUE).opacity(lit)).flex().items_center().justify_center().child(icon("check", 16., white().opacity(lit)));
            let inside = div().px_3().py_2().flex().items_center().gap_3().child(face(&who, &name, 28.)).child(div().flex_1().min_w_0().text_sm().font_weight(FontWeight::BOLD).truncate().child(name)).child(mark);
            self.press_row(0, id_of(&Button::Pick(who.clone())), look, inside, cx.listener(move |a, _, _, cx| { if yes { a.ticked.retain(|t| *t != who) } else { a.ticked.push(who.clone()) } cx.notify() }), cx)
        }).collect()
    }
    /// The name that was typed joins the list. False if there was none.
    pub(super) fn tick_new(&mut self, cx: &mut Context<Self>) -> bool {
        let name = self.name.read(cx).text().trim().to_string();
        if name.is_empty() { return false }
        let same = |n: &str| n.to_lowercase() == name.to_lowercase();
        let known = self.data.as_ref().ok().and_then(|d| d.people.iter().find(|p| *p != UNNAMED && same(&d.person(p))).cloned());
        let who = known.or_else(|| self.ticked.iter().find(|t| t.strip_prefix(NEW).is_some_and(same)).cloned()).unwrap_or_else(|| format!("{NEW}{name}"));
        if !self.ticked.contains(&who) { self.ticked.push(who) }
        self.name.update(cx, |f, cx| f.set("", cx));
        cx.notify();
        true
    }
    pub(super) fn save_aboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Ask::Aboard(id)) = self.ask.clone() else { return };
        self.tick_new(cx);
        if self.ticked.is_empty() { return self.say_so(tr("Somebody has to be on it."), cx) }
        let Ok(d) = &self.data else { return };
        match edit::aboard(d, &id, &self.ticked, NEW) {
            Ok(steps) if steps.is_empty() => self.leave_ask(window, cx),
            Ok(steps) => self.change(tr("Saved.").into(), steps, window, cx),
            Err(e) => self.say_so(&say("That did not work: {}", &[&format!("{e:#}")]), cx),
        }
    }
}
