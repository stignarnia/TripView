//! The page that corrects a thing: all its fields, as they are, to be typed over.
use super::*;
use crate::{correct::{self, Entry, Part}, pick, words::t};

/// What is being corrected. It is made anew each time the page is opened.
pub struct Editing { id: String, pub(super) all: Vec<(Entry, Option<Entity<Field>>)>, bad: Option<String>, _listening: Vec<Subscription> }
impl Editing {
    /// The fields that are typed in, one after the other.
    pub fn fields(&self) -> impl Iterator<Item = &Entity<Field>> { self.all.iter().filter_map(|e| e.1.as_ref()) }
    /// The people who are ticked now.
    pub fn aboard(&self) -> Vec<String> { self.people().into_iter().filter(|p| p.1).map(|p| p.0).collect() }
    fn people(&self) -> Vec<(String, bool)> { self.all.iter().filter(|e| e.0.part == Part::Yes).filter_map(|e| Some((e.0.key.strip_prefix("people/")?.to_string(), !e.0.text.is_empty()))).collect() }
}

impl App_ {
    pub(super) fn begin_editing(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let Some(r) = d.get(id) else { return };
        let mut listening = vec![];
        let all = correct::entries(d, r).into_iter().map(|e| {
            let typed = !matches!(e.part, Part::Yes | Part::Pick(_));
            let field = typed.then(|| { let (text, long) = (e.text.clone(), e.part == Part::Long); cx.new(|cx| if long { Field::tall(&text.replace(correct::LINE, "\n"), cx) } else { Field::new(&text, "", false, cx) }) });
            if let Some(f) = &field { listening.push(Self::listen(f, window, cx)) }
            (e, field)
        }).collect();
        let e = Editing { id: id.into(), all, bad: None, _listening: listening };
        self.crowd(e.people());
        self.editing = Some(e);
    }
    fn listen(f: &Entity<Field>, window: &Window, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe_in(f, window, |a, f, e: &Said, w, cx| match e { Said::Changed => { a.picked_typing(f.entity_id()); if let Some(e) = &mut a.editing { e.bad = None; cx.notify() } a.one_more(w, cx) } Said::Here => a.pick_at(f.entity_id(), cx), Said::Enter => a.save_edits(w, cx), Said::Escape => if !a.fold_help(cx) { a.back(w, cx) } })
    }
    /// Below a new traveller there is room for another, as soon as a name is begun.
    fn one_more(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(e) = &self.editing else { return };
        let Some(last) = e.all.iter().rposition(|x| x.0.part == Part::Someone) else { return };
        if !e.all[last].1.as_ref().is_some_and(|f| !f.read(cx).text().trim().is_empty()) { return }
        let mut new = e.all[last].0.clone(); new.text = String::new();
        let field = cx.new(|cx| Field::new("", "", false, cx));
        let heard = Self::listen(&field, window, cx);
        if let Some(e) = &mut self.editing { e.all.insert(last + 1, (new, Some(field))); e._listening.push(heard) }
        cx.notify();
    }
    /// For the script that shows this page.
    pub(super) fn type_hour(&mut self, hour: &str, cx: &mut Context<Self>) { if let Some(f) = self.editing.iter().flat_map(|e| &e.all).find(|e| e.0.part == Part::Hour && !e.0.was.is_empty() && e.0.key == "departs").and_then(|e| e.1.clone()) { f.update(cx, |f, cx| f.set(hour, cx)) } }
    /// And two new names, for the same script.
    pub(super) fn type_names(&mut self, cx: &mut Context<Self>) {
        let boxes: Vec<_> = self.editing.iter().flat_map(|e| &e.all).filter(|e| e.0.part == Part::Someone).filter_map(|e| e.1.clone()).collect();
        if let Some(f) = boxes.last().filter(|_| boxes.len() < 3) { f.update(cx, |f, cx| f.set(["Cleo Reed", "Dan Reed"][boxes.len() - 1], cx)) }
    }
    pub(super) fn save_edits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(e), Ok(d), Some(s)) = (&mut self.editing, &self.data, &self.store) else { return };
        for (x, f) in &mut e.all { if let Some(f) = f { x.text = f.read(cx).text().replace('\n', &correct::LINE.to_string()) } }
        let all: Vec<Entry> = e.all.iter().map(|x| x.0.clone()).collect();
        let made = s.record(&e.id).and_then(|own| match own { Some(own) => correct::steps(d, &own, &all, self.today), None => Ok(Err("This item no longer exists.")) });
        match made {
            Err(x) => e.bad = Some(say("Something went wrong: {}", &[&format!("{x:#}")])),
            Ok(Err(no)) => e.bad = Some(tr(no).into()),
            Ok(Ok(steps)) => { self.back(window, cx); self.change(tr("Saved.").into(), steps, window, cx) }
        }
        cx.notify();
    }
    pub(super) fn edit_page(&mut self, id: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(e) = self.editing.as_ref().filter(|e| e.id == id) else { return vec![] };
        let (all, bad): (Vec<_>, _) = (e.all.iter().map(|(e, f)| (e.clone(), f.clone())).collect(), e.bad.clone());
        for (x, f) in &all { if let Some(f) = f { let hint = match x.part { Part::Day | Part::Date => tr("1 March 2030"), Part::Hour => "9:05", Part::Port => "LIN", Part::Money => "120 EUR", _ => "" }; f.update(cx, |f, _| { f.ink = look.text; f.hint(hint) }) } }
        let on_trip = self.data.as_ref().ok().and_then(|d| d.get(id)?.text("trip").map(|_| d.trips.len() > 1)).unwrap_or(false);
        let buttons = |a: &mut Self, n: usize, cx: &mut Context<Self>| {
            let save = a.pill(Button::Pick(format!("save {n}")), tr("Save"), true, look, |a, w, cx| a.save_edits(w, cx), cx);
            let leave = a.pill(Button::Pick(format!("leave {n}")), tr("Cancel"), false, look, |a, w, cx| a.back(w, cx), cx);
            div().flex().flex_col().gap_2().children(bad.clone().map(|b| div().text_sm().text_color(rgb(0xe11d48)).child(b))).child(div().flex().gap_2().child(save).child(leave))
        };
        let kind = id.split(':').next().unwrap_or_default().to_string();
        let first = buttons(self, 0, cx);
        let mut out = vec![self.come(0, first)];
        let mut i = 0;
        while i < all.len() {
            let section = all[i].0.section.clone();
            let end = all[i..].iter().position(|e| e.0.section != section).map_or(all.len(), |n| i + n);
            let mut inside = card(look).pt_1().on_key_down(cx.listener(|a, k: &KeyDownEvent, w, cx| if k.keystroke.key == "tab" {
                let fields: Vec<_> = a.editing.iter().flat_map(|e| e.fields()).map(|f| (f.read(cx).focus.clone(), f.entity_id())).collect();
                if let Some(i) = fields.iter().position(|f| f.0.is_focused(w)) { let n = fields.len(); let to = &fields[if k.keystroke.modifiers.shift { (i + n - 1) % n } else { (i + 1) % n }]; w.focus(&to.0, cx); a.pick_at(to.1, cx); cx.stop_propagation() }
            }));
            // The seats of one who is not on board are of no use.
            let (mut absent, mut half, mut under): (Option<String>, Option<Div>, Option<Div>) = (None, None, None);
            // Those folded away are gathered apart, and stand below the others.
            let (mut apart, mut tucked, mut crowd) = (div().flex().flex_col(), false, section == t("Travellers") && !self.crowd.away.is_empty());
            for k in i..end {
                let (x, f) = &all[k];
                if absent.as_ref().is_some_and(|p| x.key.starts_with(p.as_str())) { continue }
                if x.key.starts_with("people/") && x.part == Part::Yes || x.part == Part::Someone {
                    if let Some(h) = half.take() { inside = inside.child(h).children(under.take()) }
                    let away = x.key.strip_prefix("people/").is_some_and(|p| self.crowd.away.iter().any(|a| a == p));
                    if away != tucked { std::mem::swap(&mut inside, &mut apart); tucked = away }
                    if x.part == Part::Someone && std::mem::take(&mut crowd) { let rows = std::mem::replace(&mut apart, div()); inside = inside.child(self.crowded(rows, look, cx).pt_3()) }
                }
                match (x.part, f) {
                    (Part::Yes, _) => {
                        if let Some(h) = half.take() { inside = inside.child(h).children(under.take()) }
                        let yes = !x.text.is_empty();
                        let person = x.key.starts_with("people/");
                        if person { absent = (!yes).then(|| format!("{}/", x.key)) }
                        let pill = self.pill(Button::Pick(format!("yes {}", x.key)), tr(if yes { "Yes" } else { "No" }), yes, look, move |a, _, cx| if let Some(e) = &mut a.editing { e.all[k].0.text = if yes { String::new() } else { "yes".into() }; e.bad = None; cx.notify() }, cx);
                        let who = person.then(|| face(&x.key[7..], &x.name, 26.));
                        inside = inside.child(div().pt_3().flex().items_center().gap_2().children(who).child(div().flex_1().min_w_0().text_sm().font_weight(if person { FontWeight::BOLD } else { FontWeight::NORMAL }).child(x.name.clone())).child(pill));
                    }
                    (Part::Pick(words), _) => {
                        if let Some(h) = half.take() { inside = inside.child(h).children(under.take()) }
                        // One that is kept but not among them is offered too.
                        let mut picks: Vec<String> = words.iter().map(|w| w.to_string()).collect();
                        if !x.was.is_empty() && !picks.contains(&x.was) { picks.push(x.was.clone()) }
                        let picks: Vec<_> = picks.into_iter().map(|w| { let on = x.text == w; let name = if x.key == "purpose" { t(&cap(&w)).to_string() } else { cap(t(&w)) }; self.pill(Button::Pick(format!("{} {w}", x.key)), &name, on, look, move |a, _, cx| if let Some(e) = &mut a.editing { e.all[k].0.text = if on { String::new() } else { w.clone() }; cx.notify() }, cx) }).collect();
                        inside = inside.child(div().pt_2().child(div().text_xs().text_color(look.soft).pb_1().child(x.name.clone())).child(div().flex().flex_wrap().gap_2().children(picks)));
                    }
                    (_, Some(f)) => {
                        // Two short ones stand beside each other: a day and its hour, or a gate and a terminal.
                        let long = matches!(x.part, Part::Company | Part::Place | Part::Someone | Part::Long) || x.key.starts_with('@') || ["note", "about", "summary", "website", "name", "aircraft", "codeshare", "policies", "address"].contains(&x.key.as_str()) || x.was.chars().count() > 22;
                        let (one, help) = self.rich(&x.name, f, pick::of(x.part, &x.key, &kind), look, cx);
                        let one = one.flex_1().min_w_0();
                        let hour = x.part == Part::Hour;
                        half = match half.take() {
                            Some(h) if hour || !long && x.part != Part::Day => { inside = inside.child(h.child(one)); None }
                            Some(h) => { inside = inside.child(h).children(under.take()); if long { inside = inside.child(one); None } else { Some(div().flex().gap_3().child(one)) } }
                            None if long => { inside = inside.child(one); None }
                            None => Some(div().flex().gap_3().child(one)),
                        };
                        // The help comes below the whole line.
                        under = under.or(help);
                        if half.is_none() { inside = inside.children(under.take()) }
                    }
                    _ => {}
                }
            }
            if let Some(h) = half { inside = inside.child(h).children(under) }
            let n = out.len();
            out.push(self.heading(n, section, look)); out.push(self.come(n + 1, inside));
            i = end;
        }
        let last = buttons(self, 1, cx);
        let n = out.len(); out.push(self.come(n, last.pt_2()));
        // A person stays, for their trips would be nobody's.
        if ["person:", "booking:"].iter().any(|k| id.starts_with(k)) { return out }
        let mut more = vec![];
        if on_trip { let id = id.to_string(); more.push(self.pill(Button::Pick("move".into()), tr("To another trip"), false, look, move |a, w, cx| a.ask(Ask::Move(id.clone()), w, cx), cx)) }
        let gone = id.to_string();
        more.push(self.pill(Button::Pick("delete".into()), tr("Delete"), false, look, move |a, w, cx| a.ask(Ask::Delete(gone.clone()), w, cx), cx));
        out.push(self.come(n + 1, div().pt_3().flex().flex_wrap().gap_2().children(more)));
        out
    }
}
