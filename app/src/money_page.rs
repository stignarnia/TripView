//! What foreign money is worth, on the page of a trip and of an airport, and the user's own, in the settings.
use super::*;

impl App_ {
    /// A line for each money, with what it is worth if that is known.
    pub(super) fn money_of(&self, all: Vec<money::Line>, look: Look) -> Option<Div> {
        let day_of = all.iter().find_map(|l| l.worth.as_ref().ok().map(|w| (w.day, w.by.clone())));
        (!all.is_empty()).then(|| card(look).flex().flex_col().gap_1().text_sm().children(all.into_iter().map(|l| div().flex().justify_between().gap_3()
            .child(div().min_w_0().truncate().child(format!("{} ({})", l.money.name(), l.money.code))).children(match l.worth { Ok(w) => Some(div().flex_none().font_weight(FontWeight::BOLD).child(w.text)), Err(crate::lacking::Why::Again) => Some(div().flex_none().text_color(look.soft).child("…")), Err(_) => None })))
            .children(day_of.map(|(t, by)| div().pt_1().text_xs().text_color(look.soft).child(say("Worked out from the rates of {}, {}", &[&by, &date(t)])))))
    }
    /// In which money the user counts.
    pub(super) fn home_money(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let now = self.data.as_ref().map(|d| money::home(d).to_string()).unwrap_or_default();
        let first: Vec<&str> = ["EUR", "USD", "GBP", "CHF"].into_iter().chain(money::USUAL.split(' ').filter(|c| !["USD", "GBP", "CHF"].contains(c))).collect();
        let more: Vec<&str> = money::all().filter(|c| !first.contains(c)).collect();
        let n = more.len();
        let id = id_of(&"all the money");
        let open = self.chosen.unfolded.contains(&id);
        let part = self.springs.to(Kind::Selected, id, if open { 1. } else { 0. }).clamp(0., 1.);
        let mut all = div().flex().flex_wrap().gap(px(2.));
        for c in if open { [first, more].concat() } else { first } {
            all = all.child(self.cell(format!("home money {c}"), c == now, look, c, move |a, w, cx| { a.keep_setting(money::HOME, c, w, cx); a.look_at_money(w, cx) }, cx).w(px(52.)));
        }
        let button = self.fold_button(id, n, open, part, look, move |a, _| if !a.chosen.unfolded.remove(&id) { a.chosen.unfolded.insert(id); }, cx);
        let name = money::called(&now).map(|m| format!("{} ({})", m.name(), m.code)).unwrap_or_default();
        let inside = div().text_sm().child(div().font_weight(FontWeight::BOLD).child(name)).child(div().pt_1().pb_2().text_color(look.soft).child(tr("What the money of other countries is worth is told in this one."))).child(all).child(button);
        self.growing("money", true, inside, look, cx)
    }
}
