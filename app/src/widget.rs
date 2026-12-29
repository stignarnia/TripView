//! `tripview widget`: what comes next, as a small card on the desktop, under the windows. A program of its own, that only reads the trips.
//! Made for Wayland desktops that let programs lie on them (KDE, Sway, Hyprland, COSMIC; not GNOME).
use super::*;
use gpui::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
use tripview_core::Store;

const WIDE: f32 = 320.;
const HIGH: f32 = 240.;

pub struct Widget { folder: PathBuf, data: Result<Data, String>, dark: bool, seen: Option<std::time::SystemTime>, over: bool, /** The last round, while the app is closed. */ round: Option<Instant> }

/// Which corner of the screen: `top-left` and so on, the upper right one if nothing is said.
fn corner_named(name: &str) -> Anchor {
    (if name.starts_with("bottom") { Anchor::BOTTOM } else { Anchor::TOP }) | if name.ends_with("left") { Anchor::LEFT } else { Anchor::RIGHT }
}

pub fn open(folder: PathBuf, place: &str, cx: &mut App) {
    if let Err(e) = cx.text_system().add_fonts(crate::FONTS.map(std::borrow::Cow::Borrowed).to_vec()) { log::error!("the fonts: {e:#}") }
    let options = WindowOptions {
        titlebar: None, focus: false, app_id: Some("tripview-widget".into()), window_background: WindowBackgroundAppearance::Transparent,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(Point::default(), size(px(WIDE), px(HIGH))))),
        kind: WindowKind::LayerShell(LayerShellOptions { namespace: "tripview".into(), layer: Layer::Bottom, anchor: corner_named(place), margin: Some((px(16.), px(16.), px(16.), px(16.))), keyboard_interactivity: KeyboardInteractivity::None, ..Default::default() }),
        ..Default::default()
    };
    let opened = cx.open_window(options, |window, cx| cx.new(|cx| {
        cx.spawn_in(window, async move |this, cx| loop {
            // At the turn of each minute, and whenever the trips were changed.
            let rest = 60 - jiff::ZonedDateTime::now().second() as u64;
            for _ in 0..rest.div_ceil(5) {
                cx.background_executor().timer(Duration::from_secs(5.min(rest))).await;
                if this.update(cx, |w: &mut Widget, cx| if w.read_again() { cx.notify() }).is_err() { return }
            }
            if this.update(cx, |w, cx| { w.look_after(); cx.notify() }).is_err() { return }
        }).detach();
        let mut w = Widget { folder, data: Err(String::new()), dark: false, seen: None, over: false, round: None };
        w.read_again(); w.look_after();
        w
    }));
    cx.spawn(async move |cx| if let Err(e) = opened.await { eprintln!("{}: {e:#}", tr("This desktop does not let programs lie on it")); cx.update(|cx| cx.quit()) }).detach();
}

impl Widget {
    /// While the app is closed, somebody has to ask whether the gate has changed, and say that check-in is open.
    fn look_after(&mut self) {
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let ahead = d.ahead(now).and_then(|r| d.begins(r)).map(|m| m.order().duration_since(now).as_secs() / 60);
        // A little less, so that it is every fifth minute and not every sixth.
        if self.round.is_some_and(|t| t.elapsed().as_secs() + 10 < crate::alone::every(ahead) * 60) || crate::alone::is_open(&self.folder) { return }
        self.round = Some(Instant::now());
        let Ok(app) = std::env::current_exe() else { return };
        match std::process::Command::new(app).arg("round").env("TRIPVIEW_DATA", &self.folder).spawn() { Ok(mut c) => { std::thread::spawn(move || c.wait()); } Err(e) => log::error!("a round: {e}") }
    }
    /// Reads the trips, if they changed since. The newest changes lie beside the file until it takes them in.
    fn read_again(&mut self) -> bool {
        let of = |n: &str| std::fs::metadata(self.folder.join(n)).and_then(|m| m.modified()).ok();
        let now = of("tripview.db").max(of("tripview.db-wal"));
        if now.is_some() && now == self.seen { return false }
        self.seen = now;
        self.dark = Store::look(&self.folder.join("tripview.db")).ok().and_then(|s| s.here("dark").ok().flatten()).as_deref() == Some("yes");
        self.data = crate::mcp::open(&self.folder);
        true
    }
}

/// `tripview round`: what the app does by itself, once, without a window to be seen: meets the server, asks the services whose turn it is, and tells what is due.
pub fn round(folder: PathBuf, cache: Option<PathBuf>, cx: &mut App) {
    if crate::alone::is_open(&folder) { return cx.quit() }
    let runtime = crate::runtime();
    let options = WindowOptions {
        titlebar: None, focus: false, app_id: Some("tripview-round".into()), window_background: WindowBackgroundAppearance::Transparent,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(Point::default(), size(px(1.), px(1.))))),
        kind: WindowKind::LayerShell(LayerShellOptions { namespace: "tripview".into(), layer: Layer::Background, anchor: Anchor::BOTTOM | Anchor::RIGHT, keyboard_interactivity: KeyboardInteractivity::None, ..Default::default() }),
        ..Default::default()
    };
    let begun = Instant::now();
    let opened = cx.open_window(options, move |window, cx| cx.new(|cx| {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let done = this.update(cx, |a: &mut App_, _| {
                let busy = a.sync.busy || a.sync.dirty && a.sync.server.is_some() && a.sync.bad.is_none() || a.live.busy || a.live.seeking || a.shown.busy || a.shown.finding || a.shown.sky || a.shown.money || a.shown.bags || a.delays.busy;
                // The app was opened: it goes on by itself.
                crate::alone::is_open(&a.folder) || begun.elapsed() > Duration::from_secs(if busy { 100 } else { 12 })
            });
            if done.unwrap_or(true) { cx.update(|cx| cx.quit()); return }
        }).detach();
        let mut a = App_::new(folder, cache, runtime, window, cx);
        a.round_only = true;
        a
    }));
    cx.spawn(async move |cx| if let Err(e) = opened.await { eprintln!("{e:#}"); cx.update(|cx| cx.quit()) }).detach();
}

/// The card: what to show at that moment.
fn body(d: &Data, now: jiff::Timestamp, look: Look) -> (Option<String>, Div) {
    let Some(r) = d.ahead(now) else { return (None, div().py_6().text_center().text_sm().text_color(look.soft).child(tr("No trip ahead").to_string())) };
    let trip = r.text("trip").and_then(|t| d.trip(t)).map(|t| t.name.clone()).unwrap_or_default();
    let named = if d.shape(r) == Shape::Journey { d.number(r).unwrap_or_else(|| d.title(r)) } else { d.title(r) };
    let head = div().flex().items_center().gap_2().child(mark(d, r, look)).child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).truncate().child(named)).child(div().text_xs().text_color(look.soft).truncate().child(trip)));
    let blue = mix(BLUE, 0x8db4ffff, look.night);
    let left = |m: i64| if m < 2880 { length(m.max(0) as u64) } else { count(m as usize / 1440, "day") };
    let next = d.next(r, now).map(|(w, m)| say(w, &[&left(m)]));
    let next = next.or_else(|| { let m = d.begins(r)?; let ahead = m.order().duration_since(now).as_secs() / 60; Some(if ahead > 0 { if m.day_only { day(m.local.date()) } else { say("In {}", &[&left(ahead)]) } } else { say("Until {}", &[&day(d.ends(r)?.local.date())]) }) });
    let next = next.map(|n| div().pt_2().text_center().font_weight(FontWeight::BOLD).text_color(blue).child(n));
    if d.shape(r) != Shape::Journey { return (Some(r.id.clone()), div().child(head).children(next)) }
    let (from, to) = (d.end(r, true), d.end(r, false));
    // What one looks for on the way: never the booking code, for anyone can see the screen.
    let coming = d.state(&[r], now) == State::Planned;
    let mut signs: Vec<String> = if coming { &from } else { &to }.signs.iter().filter(|s| s.0 != "check_in").map(|s| format!("{} {}", s.1, s.2)).collect();
    if let Some(s) = d.riders(r).into_iter().find(|p| p.id == ME).and_then(|p| p.seat).filter(|_| coming) { signs.push(format!("{} {s}", tr("Seat"))) }
    (Some(r.id.clone()), div().child(head).child(div().pt_2().flex().items_start().gap_2().child(corner(&from, false, false, look)).child(div().pt_1().child(icon(icons::of(r.kind()), 18., blue).when(r.kind() == "flight", |i| i.with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2)))))).child(corner(&to, true, false, look)))
        .children(next).when(!signs.is_empty(), |e| e.child(div().text_center().text_xs().text_color(look.soft).truncate().child(signs.join(" · ")))))
}

impl Render for Widget {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = Look::of(if self.dark { 1. } else { 0. });
        let (page, inside) = match &self.data { Ok(d) => body(d, jiff::Timestamp::now(), look), Err(e) => (None, div().text_xs().text_color(look.soft).child(e.clone())) };
        let folder = self.folder.clone();
        div().size_full().font_family("Inter").text_color(look.text).child(card(look).m(px(2.)).id("widget").cursor_pointer().when(self.over, |e| e.border_color(rgba(ORANGE)))
            // Lit only once the pointer really moves here: at the start it is not known where it is.
            .on_mouse_move(cx.listener(|w, _, _, cx| if !w.over { w.over = true; cx.notify() }))
            .on_hover(cx.listener(|w, over: &bool, _, cx| if !*over && w.over { w.over = false; cx.notify() }))
            // The app itself, at that very page.
            .on_click(move |_, _, _| {
                let Ok(app) = std::env::current_exe() else { return };
                let mut c = std::process::Command::new(app); c.env("TRIPVIEW_DATA", &folder); if let Some(p) = &page { c.env("TRIP_PAGE", p); }
                match c.spawn() { Ok(mut c) => { std::thread::spawn(move || c.wait()); } Err(e) => log::error!("opening the app: {e}") }
            }).child(inside))
    }
}
