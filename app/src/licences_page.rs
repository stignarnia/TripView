//! The pages with the licences: what is not a library, then the libraries by their letter, then the text of one.
use super::*;
use crate::licences::{self, LETTERS, LOGOS, OURS, THANKS};

/// A long text, each paragraph of its own, so that it is not one block to lay out.
fn words(text: &str, look: Look) -> Div { card(look).text_xs().text_color(look.soft).children(licences::lines(text).into_iter().map(|l| if l.is_empty() { div().h(px(8.)) } else { div().child(l) })) }

impl App_ {
    pub(super) fn licences_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![self.heading(0, tr("TripView"), look), self.come(1, words(OURS, look)), self.heading(2, tr("Data and content"), look)];
        for (what, whose, from) in THANKS {
            let n = out.len();
            let inside = div().p_3().flex().items_center().gap_3().child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).child(tr(what).to_string())).child(div().text_xs().text_color(look.soft).child(tr(whose).to_string()))).child(icon("open", 16., look.soft));
            out.push(self.press_row(n, id_of(&Button::Link(from.to_string())), look, inside, move |_, _, cx| cx.open_url(from), cx));
        }
        let n = out.len(); out.push(self.heading(n, tr("Fonts"), look)); out.push(self.come(n + 1, words(LETTERS, look)));
        let n = out.len(); out.push(self.heading(n, tr("Logos"), look)); out.push(self.come(n + 1, words(LOGOS, look)));
        let n = out.len(); out.push(self.heading(n, tr("Open source libraries"), look));
        for (letter, many) in licences::letters() {
            let n = out.len();
            let inside = div().px_3().py_2().flex().items_center().justify_between().child(div().font_weight(FontWeight::BOLD).child(letter.to_string())).child(div().text_sm().text_color(look.soft).child(count(many, "library")));
            out.push(self.row(n, Page::Libraries(letter), look, inside, cx));
        }
        out
    }
    pub(super) fn libraries_page(&mut self, letter: char, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![];
        for (i, l) in licences::libraries().iter().enumerate().filter(|(_, l)| licences::letter(l) == letter) {
            let n = out.len();
            let inside = div().px_3().py_2().child(div().text_sm().font_weight(FontWeight::BOLD).child(format!("{} {}", l.name, l.version))).child(div().text_xs().text_color(look.soft).child(l.licence));
            out.push(self.row(n, Page::Licence(i), look, inside, cx));
        }
        out
    }
    pub(super) fn licence_page(&mut self, i: usize, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(l) = licences::libraries().get(i) else { return vec![] };
        let from = l.from;
        let inside = div().p_3().flex().items_center().gap_3().child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).child(l.licence)).child(div().text_xs().text_color(look.soft).truncate().child(from))).child(icon("open", 16., look.soft));
        let mut out = vec![self.press_row(0, id_of(&Button::Link(from.into())), look, inside, move |_, _, cx| cx.open_url(from), cx)];
        for t in l.texts() { let n = out.len(); out.push(self.come(n, words(t, look))) }
        out
    }
}
