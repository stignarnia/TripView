//! A window over everything: the panel, the map and the title bar. One at a time. To add one: a line in `About`, and what is in it in `modal_of`. `info` is the (i) that opens it.
//! Questions to the user are another thing: they come over the panel alone (`asked` in `ui_pages.rs`).
use super::*;

/// What can be opened.
#[derive(Clone, PartialEq, Hash)]
pub(super) enum About { /** How the delay of this flight is worked out. */ Delay(String), /** What may be owed for this flight, or for the connecting ones that begin with it, and by which laws. */ Owed(String, bool), /** The secret for a new device. */ Invite, /** Where it is scanned or pasted. */ Join, /** A trip or statistics that somebody shares, before they are added. */ Follow, /** The user's own statistics, before they are shared. */ Statistics }
/// `shown` stays until it has faded away.
#[derive(Default)]
pub(super) struct Modals { pub open: Option<About>, shown: Option<About>, pub scroll: ScrollHandle, /** The sign that is explained now, and how far that has come; and the last one, until it has faded. */ hint: Option<usize>, hinted: Option<usize>, hint_at: f32, /** What it needs was asked for. */ asked: bool }

/// The widest it gets.
const WIDE: f32 = 580.;

impl App_ {
    /// Its title and what is in it. None: there is nothing to say.
    fn modal_of(&mut self, about: &About, look: Look, cx: &mut Context<Self>) -> Option<(String, Vec<AnyElement>)> {
        match about { About::Delay(flight) => Some((tr("Possible delays").into(), self.how_late(flight, look, cx)?)),
            About::Owed(flight, way) => Some((tr("Compensation").into(), self.how_owed(flight, *way, look, cx)?)),
            About::Invite => Some((tr("Connect a new device").into(), self.invite_window(look, cx))),
            About::Join => Some((tr("Connect to another device").into(), self.join_window(look, cx))),
            About::Follow => Some((tr(self.found_is()).into(), self.follow_window(look, cx)?)),
            About::Statistics => Some((tr("Share my statistics").into(), self.statistics_window(look, cx)?)) }
    }
    pub(super) fn open_modal(&mut self, about: About, cx: &mut Context<Self>) {
        self.springs.put(Kind::Sheet, id_of(&"modal"), 0.);
        self.close_eye();
        self.modals = Modals { open: Some(about), ..Default::default() };
        cx.notify();
    }
    /// True if one was open.
    pub(super) fn close_modal(&mut self, cx: &mut Context<Self>) -> bool { let open = self.modals.open.take().is_some(); if open { self.modals.hint = None; self.close_eye(); cx.notify() } open }
    /// A sign with a small (i), which says in a few words what it is while it is pointed at, or once it is tapped. `name`: which one it is.
    pub(super) fn hint(&self, name: &str, sign: &'static str, text: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&("hint", name));
        let set = move |a: &mut Self, on: bool, cx: &mut Context<Self>| {
            let want = if on { Some(id) } else if a.modals.hint == Some(id) { None } else { a.modals.hint };
            if want != a.modals.hint { a.modals.hint = want; cx.notify() }
        };
        let ink = if self.modals.hint == Some(id) { rgba(ORANGE).into() } else { look.soft };
        let at = self.modals.hint_at.clamp(0., 1.);
        let said = (self.modals.hinted == Some(id) && at > 0.01).then(|| deferred(div().absolute().left_0().top(px(28. + 6. * (1. - at))).child(gpui::anchored().snap_to_window_with_margin(px(12.))
            .child(div().w(px(250.)).p_3().rounded(px(12.)).bg(look.card).border_1().border_color(look.line).shadow(shade(1., look.night)).opacity(at).text_sm().text_color(look.text).child(text.to_string())))).with_priority(1));
        div().id(id).relative().w(px(26.)).h(px(24.)).flex().items_center().cursor_pointer()
            .child(icon(sign, 17., ink)).child(div().absolute().left(px(15.)).top(px(-1.)).child(icon("info", 11., ink)))
            .on_hover(cx.listener(move |a, over: &bool, _, cx| set(a, *over, cx))).on_click(cx.listener(move |a, _, _, cx| set(a, true, cx)))
            .on_mouse_down_out(cx.listener(move |a, _, _, cx| set(a, false, cx))).children(said).into_any_element()
    }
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
        if matches!(self.modals.open, Some(About::Owed(..))) && !std::mem::replace(&mut self.modals.asked, true) { self.look_at_money(window, cx) }
        let come = self.springs.to(Kind::Sheet, id_of(&"modal"), open);
        if come != open { window.request_animation_frame() }
        if self.modals.open.is_some() { self.modals.shown = self.modals.open.clone() } else if come < 0.02 { self.modals.shown = None }
        let goal = if self.modals.hint.is_some() { 1. } else { 0. };
        self.modals.hint_at = self.springs.to(Kind::Sheet, id_of(&"hint"), goal);
        if self.modals.hint_at != goal { window.request_animation_frame() }
        if self.modals.hint.is_some() { self.modals.hinted = self.modals.hint } else if self.modals.hint_at < 0.02 { self.modals.hinted = None }
        let about = self.modals.shown.clone()?;
        let (title, body) = self.modal_of(&about, look, cx)?;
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
