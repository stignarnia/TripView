//! The two buttons for what satellites see: the ground, and the clouds.
use super::*;
use crate::above::{self, Above, Clouds, Times};

#[derive(Default)]
pub(super) struct Seen { pub photo: bool, pub clouds: bool, now: Option<Arc<Clouds>>, photos: Option<Arc<dyn gpui_maps::tile_source::TileSource>>, /** One watch at a time. */ turn: usize }

impl App_ {
    /// The map as it is to be drawn: over photos of the ground only its names and borders.
    pub(super) fn basemap(&self) -> basemaps::LoadedBasemap {
        let mut b = load(self.dark || self.seen.photo, &self.cache);
        if self.seen.photo || self.seen.clouds { b.style.layers.retain(|l| l.kind() != "raster") }
        if self.seen.photo {
            use gpui_maps::style::{Rgba, StyleLayer, ZoomValue};
            let (white, dark) = (Rgba { r: 1., g: 1., b: 1., a: 1. }, Rgba { r: 0.06, g: 0.08, b: 0.11, a: 0.85 });
            b.style.layers.retain(|l| l.kind() == "symbol" || l.kind() == "line" && l.id().contains("bound"));
            // White on dark, for a photo has every colour.
            for l in &mut b.style.layers { match l {
                StyleLayer::Symbol { text_color, text_halo_color, .. } => { *text_color = ZoomValue::constant(white); *text_halo_color = ZoomValue::constant(dark) }
                StyleLayer::Line { color, opacity, .. } => { *color = ZoomValue::constant(white); *opacity = ZoomValue::constant(0.5) }
                _ => {}
            } }
        }
        b
    }
    /// What was on when the app was closed is on again.
    pub(super) fn see_as_before(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.round_only { return }
        let given = std::env::var("TRIP_ABOVE").ok();
        let on = |k: &str| given.as_ref().map_or_else(|| self.store.as_ref().and_then(|s| s.here(k).ok()?).as_deref() == Some("yes"), |g| g.split(',').any(|x| x == k));
        let (photo, clouds) = (on("photo"), on("clouds"));
        if photo { self.see(0, window, cx) }
        if clouds { self.see(1, window, cx) }
    }
    fn see(&mut self, which: usize, window: &Window, cx: &mut Context<Self>) {
        let (name, on) = if which == 0 { self.seen.photo = !self.seen.photo; ("photo", self.seen.photo) } else { self.seen.clouds = !self.seen.clouds; ("clouds", self.seen.clouds) };
        if std::env::var_os("TRIP_ABOVE").is_none() && let Some(s) = &self.store && let Err(e) = s.set_here(name, if on { "yes" } else { "no" }) { log::error!("{e:#}") }
        if which == 1 { self.seen.turn += 1; if on { self.watch_the_clouds(window, cx) } }
        self.load_style(cx);
        cx.notify();
    }
    /// Lays the pictures on the map. What is there stays until the new is.
    pub(super) fn lay(&mut self, cx: &mut Context<Self>) {
        let photos = self.seen.photo.then(|| self.seen.photos.get_or_insert_with(|| above::photos(self.cache.as_ref().and_then(|c| Some(c.parent()?.join("ground"))))).clone());
        let clouds = self.seen.now.clone().filter(|_| self.seen.clouds);
        // White clouds cannot be seen over a white map.
        let colour = if self.dark || self.seen.photo { [255; 3] } else { [112, 126, 150] };
        let under = photos.is_some();
        self.map.update(cx, |m, cx| {
            m.set_raster_above_basemap(!under);
            if photos.is_none() && clouds.is_none() { m.clear_raster_source() } else { m.replace_raster_source(Arc::new(Above::new(photos, clouds, colour)), above::EDGE) }
            cx.notify();
        });
    }
    /// Asks every few minutes whether there is a newer picture, as long as they are shown.
    fn watch_the_clouds(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (turn, runtime) = (self.seen.turn, self.runtime.clone());
        cx.spawn_in(window, async move |this, cx| {
            let mut told = false;
            loop {
                let got = runtime.spawn(above::times()).await.unwrap_or_else(|e| Err(e.to_string()));
                let bad = got.is_err();
                let on = this.update_in(cx, |a, _, cx| {
                    if a.seen.turn != turn { return false }
                    match got {
                        Ok(t) => if a.seen.now.as_ref().is_none_or(|c| c.times != t) { a.seen.now = Some(Arc::new(Clouds::new(t))); a.lay(cx); cx.notify() },
                        Err(e) => { log::warn!("clouds: {e}"); if !told { told = true; a.say_so(tr("The pictures of the clouds cannot be had now. They are asked for again by themselves."), cx) } }
                    }
                    true
                });
                if !on.unwrap_or(false) { return }
                cx.background_executor().timer(Duration::from_secs(if bad { 60 } else { 300 })).await;
                if !this.update(cx, |a, _| a.seen.turn == turn).unwrap_or(false) { return }
            }
        }).detach();
    }
    /// The hour of the pictures, in the corner of the map.
    pub(super) fn cloud_hour(&self, look: Look) -> Option<Div> {
        let Times { near, far } = &self.seen.now.as_ref().filter(|_| self.seen.clouds)?.times;
        let hour = |t: &String| t.parse::<jiff::Timestamp>().ok().map(|t| jiff::tz::TimeZone::system().to_datetime(t).strftime("%H:%M").to_string());
        let text = say("Clouds at {} · {} beyond Europe and Africa", &[&hour(near)?, &hour(far)?]);
        Some(div().px_3().py_1().rounded_full().bg(look.card).border_1().border_color(look.line).text_xs().text_color(look.text).child(text))
    }
    pub(super) fn see_buttons(&mut self, look: Look, cx: &mut Context<Self>) -> Div {
        let app = cx.entity();
        let mut both = div().relative().w(px(42.)).h(px(84.)).rounded(px(21.)).bg(look.card).border_1().border_color(look.line).shadow(shade(0.4, look.night)).occlude();
        for (i, (name, on)) in [("satellite", self.seen.photo), ("cloud", self.seen.clouds)].into_iter().enumerate() {
            let id = id_of(&Button::Choice(name)); let level = self.level(id).max(0.);
            let lit = self.springs.to(Kind::Selected, id, if on { 1. } else { 0. }).clamp(0., 1.);
            both = both.child(div().id(id).absolute().left(px(-1.)).top(px(42. * i as f32 - 1.)).size(px(42.)).rounded_full().cursor_pointer().flex().items_center().justify_center()
                .child(div().absolute().size(px(34.)).rounded_full().bg(rgba(BLUE)).opacity(lit)).child(touchable(id, app.clone(), 21., look.wave))
                .child(icon(name, 20. + 3. * level, mix_h(mix_h(look.soft, rgba(ORANGE).into(), level), white(), lit)))
                .on_click(cx.listener(move |a, _, w, cx| a.see(i, w, cx))));
        }
        both
    }
}
