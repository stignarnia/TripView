//! A window over everything: the panel, the map and the title bar. One at a time. To add one: a line in `About`, and what is in it in `modal_of`. `info` is the (i) that opens it.
//! Questions to the user are another thing: they come over the panel alone (`asked` in `ui_pages.rs`).
use super::*;

/// What can be opened.
#[derive(Clone, PartialEq, Hash)]
pub(super) enum About { /** How the delay of this flight is worked out. */ Delay(String) }
/// `shown` stays until it has faded away.
#[derive(Default)]
pub(super) struct Modals { pub open: Option<About>, shown: Option<About>, pub scroll: ScrollHandle }

/// The widest it gets.
const WIDE: f32 = 580.;

impl App_ {
    /// Its title and what is in it. None: there is nothing to say.
    fn modal_of(&self, about: &About, look: Look) -> Option<(String, Vec<AnyElement>)> {
        match about { About::Delay(flight) => Some((tr("What may delay it").into(), self.how_late(flight, look)?)) }
    }
    pub(super) fn open_modal(&mut self, about: About, cx: &mut Context<Self>) {
        self.springs.put(Kind::Sheet, id_of(&"modal"), 0.);
        self.modals = Modals { open: Some(about), ..Default::default() };
        cx.notify();
    }
    /// True if one was open.
    pub(super) fn close_modal(&mut self, cx: &mut Context<Self>) -> bool { let open = self.modals.open.take().is_some(); if open { cx.notify() } open }
    /// The (i) that opens it.
    pub(super) fn info(&mut self, about: About, look: Look, cx: &mut Context<Self>) -> AnyElement { self.small_round("info", id_of(&("info", &about)), look, move |a, cx| a.open_modal(about.clone(), cx), cx) }
    fn small_round(&mut self, sign: &'static str, id: usize, look: Look, on: impl Fn(&mut Self, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let level = self.level(id);
        div().id(id).relative().flex_none().size(px(30.)).rounded_full().flex().items_center().justify_center().cursor_pointer()
            .child(touchable(id, cx.entity(), 15., look.wave)).child(icon(sign, 20. + 2. * level.max(0.), mix_h(look.soft, rgba(ORANGE).into(), level.max(0.))))
            .on_click(cx.listener(move |a, _, _, cx| on(a, cx))).into_any_element()
    }
    /// The one that is open, to be laid over the whole window.
    pub(super) fn modal(&mut self, look: Look, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = if self.modals.open.is_some() { 1. } else { 0. };
        let come = self.springs.to(Kind::Sheet, id_of(&"modal"), open);
        if come != open { window.request_animation_frame() }
        if self.modals.open.is_some() { self.modals.shown = self.modals.open.clone() } else if come < 0.02 { self.modals.shown = None }
        let (title, body) = self.modal_of(self.modals.shown.as_ref()?, look)?;
        let seen = come.clamp(0., 1.);
        let close = self.small_round("close", id_of(&"modal close"), look, |a, cx| { a.close_modal(cx); }, cx);
        Some(div().absolute().inset_0().occlude().flex().items_center().justify_center().p_4()
            .child(div().id("around").absolute().inset_0().bg(gpui::black().opacity(0.55 * seen)).on_click(cx.listener(|a, _, _, cx| { a.close_modal(cx); })))
            .child(card(look).p_0().relative().top(px(28. * (1. - come))).opacity(seen).occlude().w_full().max_w(px(WIDE)).max_h_full().rounded(px(20.)).shadow(shade(1.5, look.night)).overflow_hidden().flex().flex_col()
                .child(div().flex_none().pl_5().pr_3().pt_3().pb_2().flex().items_center().gap_3().child(div().flex_1().min_w_0().text_lg().font_weight(FontWeight::BOLD).truncate().child(title)).child(close))
                .child(div().id("modal body").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&self.modals.scroll).px_5().pb_5().flex().flex_col().children(body)))
            .into_any_element())
    }
}
