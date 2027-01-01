//! The page with a journey as a ticket to share, and what is done with any picture: copied or shared, and saved.
use super::*;
use crate::{card, pass::{Pass, Side}};

impl App_ {
    fn pass_of(&self, item: &str) -> Option<Pass> {
        let d = self.data.as_ref().ok()?; let r = d.get(item)?;
        let side = |leaving: bool| { let e = d.end(r, leaving); Side { code: e.code.unwrap_or_default(), town: e.town, date: e.date.split(" · ").next().unwrap_or_default().into(), time: e.real.or(e.planned).unwrap_or_default() } };
        let (air, way) = (r.kind() == "flight", match d.ends_at(r) { (Some(a), Some(b)) if a != b => Some((a, b)), _ => None });
        // For anything on the ground the straight line is not the way.
        let far = way.filter(|_| air).map(|(a, b)| stats_page::distance_words(tripview_core::airports::distance([a.0, a.1], [b.0, b.1]))).unwrap_or_default();
        Some(Pass { name: d.called_by(r), number: d.numbered(r), logo: d.logo(r), from: side(true), to: side(false), took: d.minutes(r).map(length).unwrap_or_default(), far, plane: d.plane(r).and_then(|p| p.model).unwrap_or_default(), made: date(self.today), way, air })
    }
    pub(super) fn share_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(pass) = self.pass_of(item) else { return vec![] };
        if self.pass.as_ref().is_none_or(|p| p.0 != pass) {
            self.pass = Some((pass.clone(), None));
            let asked = pass.clone();
            let drawn = cx.background_spawn(async move { let logo = match &pass.logo { Some(l) => crate::system::picture(l).await.map_err(|e| log::warn!("{}: {e:#}", l.display())).ok(), None => None }; card::png(&pass.drawing(logo.as_deref())) });
            cx.spawn(async move |this, cx| {
                let drawn = drawn.await;
                let _ = this.update(cx, |a, cx| {
                    // Unless another one was asked for in the meantime.
                    if let Some(p) = a.pass.as_mut().filter(|p| p.0 == asked) { match drawn { Ok(b) => p.1 = Some(Arc::new(Image::from_bytes(ImageFormat::Png, b))), Err(e) => log::error!("the ticket: {e:#}") } }
                    cx.notify();
                });
            }).detach();
        }
        let wide = PANEL - 44.; let high = wide * card::HIGH / card::WIDE;
        let picture = self.pass.as_ref().and_then(|p| p.1.clone());
        let ready = picture.is_some();
        let face = match picture { Some(p) => div().size_full().child(img(p).size_full().object_fit(ObjectFit::Fill)), None => div().size_full().bg(look.card).flex().items_center().justify_center().text_color(look.soft).child(tr("Creating image…")) };
        let shown = div().h(px(high + 14.)).flex().items_center().justify_center().child(div().relative().w(px(wide)).h(px(high)).rounded(px(22.)).shadow(under(0., look.night)).child(face));
        let mut out = vec![self.come(0, shown), self.come(1, div().text_center().text_xs().text_color(look.soft).child(tr("Your name, seat and booking code are not included")))];
        if ready {
            let pills = self.picture_pills(|a| Some((a.pass.as_ref()?.1.clone()?, "tripview-ticket.png")), look, cx);
            out.push(self.come(2, pills));
            let words = self.pill(Button::Stat("copy words".into()), tr("Copy as text"), false, look, |a, _, cx| if let Some(p) = &a.pass { cx.write_to_clipboard(ClipboardItem::new_string(p.0.words())); a.say_so(tr("Text copied."), cx) }, cx);
            out.push(self.come(3, div().flex().justify_center().child(words)));
        }
        out
    }

    /// What can be done with a picture. `which` gives the one on show, and what its file is called.
    pub(super) fn picture_pills(&mut self, which: fn(&Self) -> Option<(Arc<Image>, &'static str)>, look: Look, cx: &mut Context<Self>) -> Div {
        // A phone shares it with another app. Android's clipboard takes no pictures from here.
        #[cfg(target_os = "android")]
        let first = self.pill(Button::Stat("copy card".into()), tr("Share picture"), true, look, move |a, _, cx| if let Some((p, name)) = which(a) { a.hand_picture(&p, name, true, cx) }, cx);
        #[cfg(not(target_os = "android"))]
        let first = self.pill(Button::Stat("copy card".into()), tr("Copy picture"), true, look, move |a, _, cx| if let Some((p, _)) = which(a) { cx.write_to_clipboard(ClipboardItem::new_image(&p)); a.say_so(tr("Picture copied."), cx) }, cx);
        let save = self.pill(Button::Stat("save card".into()), tr("Save picture"), false, look, move |a, _, cx| if let Some((p, name)) = which(a) { a.save_picture(&p, name, cx) }, cx);
        div().pt_2().child(button_rows(None, vec![first, save]))
    }
    #[cfg(target_os = "android")]
    fn hand_picture(&mut self, picture: &Image, name: &str, share: bool, cx: &mut Context<Self>) {
        // Outside the user's files: it is not a document of a trip. The next one takes its place.
        let to = self.folder.join(name);
        let done = std::fs::write(&to, picture.bytes()).map_err(|e| e.to_string()).and_then(|()| crate::picture(&to, share));
        match done { Ok(()) if share => (), Ok(()) => self.say_so(tr("Picture saved."), cx), Err(e) => self.say_so(&say("Something went wrong: {}", &[&e]), cx) }
    }
    #[cfg(target_os = "android")]
    fn save_picture(&mut self, picture: &Image, name: &str, cx: &mut Context<Self>) { self.hand_picture(picture, name, false, cx) }
    #[cfg(not(target_os = "android"))]
    fn save_picture(&mut self, picture: &Image, name: &str, cx: &mut Context<Self>) {
        let bytes = picture.bytes().to_vec();
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let to = cx.prompt_for_new_path(&home, Some(name));
        cx.spawn(async move |this, cx| {
            let said = match to.await { Ok(Ok(Some(p))) => std::fs::write(&p, bytes).map(|_| tr("Picture saved.").to_string()).map_err(|e| e.to_string()), Ok(Err(e)) => Err(format!("{e:#}")), _ => return };
            let _ = this.update(cx, |a, cx| a.say_so(&said.unwrap_or_else(|e| say("Something went wrong: {}", &[&e])), cx));
        }).detach();
    }
}
