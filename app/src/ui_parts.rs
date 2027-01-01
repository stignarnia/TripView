use super::*;


pub(super) fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let part = |s: u32| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); (x + (y - x) * t.clamp(0., 1.)).round() as u32 };
    rgba(part(24) << 24 | part(16) << 16 | part(8) << 8 | part(0)).into()
}
pub(super) fn mix_h(a: Hsla, b: Hsla, t: f32) -> Hsla { if t <= 0. { a } else { let (a, b): (Rgba, Rgba) = (a.into(), b.into()); let m = |x: f32, y: f32| x + (y - x) * t.min(1.); Rgba { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) }.into() } }
/// In a browser a picture comes when it is shown.
#[cfg(target_family = "wasm")]
struct Small;
#[cfg(target_family = "wasm")]
impl Asset for Small {
    type Source = (PathBuf, u32);
    type Output = Result<Arc<RenderImage>, ImageCacheError>;
    fn load((path, most): Self::Source, _: &mut App) -> impl Future<Output = Self::Output> + 'static {
        async move { made_small(crate::system::picture(&path).await, most).map_err(|e| { log::warn!("{}: {e:#}", path.display()); Arc::new(e).into() }) }
    }
}
#[cfg(target_family = "wasm")]
fn made_small(bytes: anyhow::Result<Vec<u8>>, most: u32) -> anyhow::Result<Arc<RenderImage>> {
    let mut small = image::load_from_memory(&bytes?)?.resize(most, most, image::imageops::FilterType::Lanczos3).into_rgba8();
    for p in small.pixels_mut() { p.0.swap(0, 2) }
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(small)])))
}
#[cfg(target_family = "wasm")]
pub(super) fn crisp(path: PathBuf, side: f32) -> Img { let most = (side * 2.).round() as u32; img(move |window: &mut Window, cx: &mut App| window.use_asset::<Small>(&(path.clone(), most), cx)) }
/// A logo at the size it is shown, made smaller with care: the graphics device only looks at some points of a large picture, and lines break. Twice the size, for sharp screens.
#[cfg(not(target_family = "wasm"))]
pub(super) fn crisp(path: PathBuf, side: f32) -> Img {
    thread_local! { static MADE: std::cell::RefCell<std::collections::HashMap<(PathBuf, u32), Option<Arc<RenderImage>>>> = Default::default(); }
    let most = (side * 2.).round() as u32;
    let made = MADE.with_borrow_mut(|all| all.entry((path.clone(), most)).or_insert_with(|| {
        let whole = image::open(&path).ok()?;
        if whole.width().max(whole.height()) <= most { return None }
        let mut small = whole.resize(most, most, image::imageops::FilterType::Lanczos3).into_rgba8();
        // As GPUI wants it: blue first.
        for p in small.pixels_mut() { p.0.swap(0, 2) }
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(small)])))
    }).clone());
    match made { Some(i) => img(i), None => img(path) }
}
/// A drawing (SVG) made in the very points of the screen it is shown on. GPUI makes one in its own size, and the graphics device then skips points where it shrinks it: thin lines break, most of all on screens that are not sharp.
struct Drawn;
impl Asset for Drawn {
    type Source = (PathBuf, u32, u32);
    type Output = Result<Arc<RenderImage>, ImageCacheError>;
    fn load((path, wide, high): Self::Source, _: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        async move { crate::system::picture(&path).await.and_then(|b| draw_svg(&b, wide, high)).map(|p| Arc::new(RenderImage::new(vec![image::Frame::new(p)]))).map_err(|e| { log::warn!("{}: {e:#}", path.display()); Arc::new(e).into() }) }
    }
}
/// Its points, blue first, as GPUI wants them.
pub(super) fn draw_svg(bytes: &[u8], wide: u32, high: u32) -> anyhow::Result<image::RgbaImage> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut points = tiny_skia::Pixmap::new(wide, high).ok_or_else(|| anyhow::anyhow!("no room for the picture"))?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(wide as f32 / tree.size().width(), high as f32 / tree.size().height()), &mut points.as_mut());
    let bytes = points.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.blue(), c.green(), c.red(), c.alpha()] }).collect();
    image::RgbaImage::from_raw(wide, high, bytes).ok_or_else(|| anyhow::anyhow!("not all points are there"))
}
/// A plane, so many points wide and high.
pub(super) fn drawing(path: PathBuf, wide: f32, high: f32) -> Img {
    let made = move |window: &mut Window, cx: &mut App| { let s = window.scale_factor(); window.use_asset::<Drawn>(&(path.clone(), (wide * s).round() as u32, (high * s).round() as u32), cx) };
    img(made).flex_none().w(px(wide)).h(px(high))
}
/// A picture as wide as the panel. It keeps to its height, whatever its own shape.
pub(super) fn photo(path: PathBuf, height: f32) -> Div { div().relative().w_full().h(px(height)).mb_3().child(img(path).absolute().size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)) }
pub(super) fn card(look: Look) -> Div { div().p_3().rounded(px(14.)).border_1().border_color(look.line).bg(look.card) }
pub(super) fn short(t: &Trip) -> String { match (t.start, t.end) { (Some(a), Some(b)) if a != b => if a.month() == b.month() { format!("{} – {}", a.day(), day(b)) } else { format!("{} – {}", day(a), day(b)) }, (Some(a), _) => day(a), _ => String::new() } }
/// "Oslo → Tokyo", for all of it.
pub(super) fn whole_title(d: &Data, legs: &[&Record]) -> String { let town = |r: &Record, f: &str| r.text(f).map(|p| d.town(p)).unwrap_or_default(); format!("{} → {}", town(legs[0], "from"), town(legs[legs.len() - 1], "to")) }

pub(super) fn shade(level: f32, dark: f32) -> Vec<BoxShadow> {
    let up = level.clamp(-1., 1.5);
    vec![
        BoxShadow::new(px(0.), px(3. + 7. * up.max(-0.3)), hsla(0.6, 0.4, 0.05, 0.16 + 0.10 * up + 0.2 * dark)).blur_radius(px(10. + 14. * up.max(-0.4))),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.10)).blur_radius(px(2.)),
    ]
}
/// Below a picture that is the first thing on its page: nearly nothing of it is above, where the list ends and would cut it off in a line.
pub(super) fn under(level: f32, dark: f32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(11. + 3. * level), hsla(0.6, 0.4, 0.05, 0.20 + 0.06 * level + 0.2 * dark)).blur_radius(px(11. + 3. * level)).spread_radius(px(-9.)),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.10)).blur_radius(px(2.)),
    ]
}

pub fn dot(window: &mut Window, at: Point<Pixels>, radius: f32, colour: Hsla) {
    if radius <= 0. { return }
    let r = px(radius);
    window.paint_quad(fill(Bounds::new(at - point(r, r), size(r * 2., r * 2.)), colour).corner_radii(r));
}

pub(super) fn icon(name: &'static str, size: f32, colour: Hsla) -> Svg { svg().path(name).flex_none().size(px(size)).text_color(colour) }

/// The widest part of the panel, and whether it stands beside the map or under it.
pub(super) fn wide(window: &Window) -> bool { f32::from(window.viewport_size().width) >= 820. }


pub(super) fn when(trip: &Trip, today: Date) -> Option<String> {
    let (a, b) = (trip.start?, trip.end.or(trip.start)?);
    if a <= today && today <= b { return Some(tr("Now").into()) }
    match a.since(today).ok()?.get_days() { d if d < 0 => None, 1 => Some(tr("Tomorrow").into()), d => Some(say("In {} days", &[&d.to_string()])) }
}


impl App_ {
    /// Plays a fixed tour, to measure and photograph it.
    pub(super) fn play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(start), Ok(d)) = (self.script, &self.data) else { return };
        window.request_animation_frame();
        let t = start.elapsed().as_secs_f32();
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "stats") { return self.play_stats(t, window, cx) }
        if let Some(s) = std::env::var("TRIP_SCRIPT").ok().filter(|s| s == "compare" || s == "statistics") { return self.play_compare(&s, t, window, cx) }
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "follow") { return self.play_follow(t, window, cx) }
        // A finger drawn across the statistics from its fourth second on, or with `swipe:here` across whatever is open.
        // `TRIP_SWIPE=x,y,x,y`, through any number of points; the last one twice: it rests there first. After a `;` comes the next finger, three seconds later.
        if let Some(s) = std::env::var("TRIP_SCRIPT").ok().filter(|s| s.starts_with("swipe")) {
            if s == "swipe" && self.page != Page::Stats(ME.into()) { self.go(Page::Stats(ME.into()), window, cx) }
            let all = std::env::var("TRIP_SWIPE").unwrap_or_default();
            let ways: Vec<Vec<f32>> = all.split(';').map(|w| w.split(',').filter_map(|n| n.trim().parse().ok()).collect()).collect();
            if t > 4. && !self.ignore_up {
                self.ignore_up = true;
                let ways = ways.clone();
                cx.spawn_in(window, async move |_, cx| for way in ways {
                    let spots: Vec<Point<Pixels>> = way.chunks_exact(2).map(|p| point(px(p[0]), px(p[1]))).collect();
                    let last = spots.len().saturating_sub(1) * 20;
                    for i in 0..=last {
                        let (from, k) = (spots[(i / 20).min(spots.len().saturating_sub(2))], if i == last { 1. } else { (i % 20) as f32 / 20. });
                        let to = spots[(i / 20 + 1).min(spots.len() - 1)];
                        let (at, phase) = (from + (to - from) * k, if i == 0 { gpui::TouchPhase::Started } else if i == last { gpui::TouchPhase::Ended } else { gpui::TouchPhase::Moved });
                        let _ = cx.update(|w, cx| w.dispatch_event(gpui::PlatformInput::Touch(gpui::TouchEvent { id: gpui::TouchId(1), phase, position: at, predicted_position: None, force: None }), cx));
                        cx.background_executor().timer(Duration::from_millis(16)).await;
                    }
                    cx.background_executor().timer(Duration::from_millis(3000 - (last as u64 * 16).min(2000))).await;
                }).detach();
            }
            if t > 12. + 3. * (ways.len() - 1) as f32 { cx.quit() }
            return
        }
        // The licences: what is not a library, the letters, one letter, one text.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "licences") {
            let want = if t < 6. { Page::Licences } else if t < 9. { Page::Libraries('G') } else { Page::Licence(crate::licences::libraries().iter().position(|l| l.name == "gpui").unwrap_or(0)) };
            if self.page != want { self.go(want, window, cx) }
            if (3. ..6.).contains(&t) { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y)) }
            if t > 12. { cx.quit() }
            return
        }
        if let Some((what, file)) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.split_once(':').filter(|w| w.0 == "export" || w.0 == "import").map(|w| (w.0.to_string(), w.1.to_string()))) { return self.play_moving(&what, &file, t, window, cx) }
        // `TRIP_SCRIPT=planes`: the planes in the statistics, `TRIP_DOWN=<points>` down, by model, from the fourth second on by maker and from the seventh by tail number.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "planes") {
            if self.page != Page::Stats(ME.into()) { self.go(Page::Stats(ME.into()), window, cx) }
            if t > 4. { self.chosen.planes_by(if t > 7. { 2 } else { 1 }) }
            self.scroll.set_offset(point(px(0.), -px(std::env::var("TRIP_DOWN").ok().and_then(|d| d.parse().ok()).unwrap_or(2000.)).min(self.scroll.max_offset().y)));
            if t > 12. { cx.quit() }
            return
        }
        // The settings, with each list unfolded.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "settings") {
            if self.page != Page::Settings { self.go(Page::Settings, window, cx) }
            self.open = if t < 3. { None } else if t < 6. { Some("Language") } else if t < 9. { None } else { Some("Service") };
            if t > 6. { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y)) }
            if t > 12. { cx.quit() }
            return
        }
        // A flight typed, then a confirmation with two, kept: only ever on a copy of the data.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "add") {
            if self.page != Page::Add && t < 6. { self.go_add(window, cx) }
            let given = std::env::var("TRIP_TEXT").ok();
            let want = if t < 2. { "" } else if let Some(g) = &given { g } else if t < 4. { "AZ1234 1 march 2030 LIN-LIS 10:00 12:10" } else { "Booking code: AB12CD. AZ1234 1 March 2030 Milan (LIN) 10:00 Lisbon (LIS) 12:10. AZ1235 5 March 2030 Lisbon (LIS) 18:00 Milan (LIN) 21:45" };
            if t < 6. && self.adding.text.read(cx).text() != want { self.adding.text.update(cx, |f, cx| f.set(want, cx)) }
            // `TRIP_FILE=…`: instead of the confirmation, a file.
            if let Some(f) = std::env::var_os("TRIP_FILE").filter(|_| (6. ..9.).contains(&t) && self.adding.text.read(cx).text().contains("AB12CD")) { self.read_files(vec![f.into()], window, cx); return }
            if t > if std::env::var_os("TRIP_FILE").is_some() { 9. } else { 6. } && self.page == Page::Add { self.add_flights(window, cx) }
            // `TRIP_UNDO=1`: and taken back.
            if t > 9.5 && std::env::var_os("TRIP_UNDO").is_some() && self.toast.as_ref().is_some_and(|t| !t.undo.is_empty()) { self.undo(window, cx) }
            if t > 12. { cx.quit() }
            return
        }
        // Everything that is asked, on the first trip that can be split.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "asks") {
            let Some(trip) = d.trips.iter().find(|t| t.ways.len() > 1).map(|t| t.id.clone()) else { return cx.quit() };
            let want = match t { t if t < 3. => None, t if t < 5. => Some(Ask::Name(trip.clone())), t if t < 7. => None, t if t < 9. => Some(Ask::Merge(trip.clone())), _ => None };
            if self.page != Page::Trip(trip.clone()) { self.go(Page::Trip(trip), window, cx) }
            if want != self.ask { match want { Some(w) => self.ask(w, window, cx), None => self.leave_ask(window, cx) } }
            self.splitting = (11. ..13.).contains(&t);
            if t > 14. { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y)) }
            if t > 17. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=keep:<id of a trip>`: its map is kept, really.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("keep:").map(String::from)) {
            if self.page != Page::Trip(one.clone()) { self.go(Page::Trip(one), window, cx) } else if t > 2. && self.shown.map.is_none() && self.toast.is_none() && !kept_maps(&self.cache).is_some_and(|f| maps::is_kept(&f, &one)) { self.keep_map(&one, window, cx) }
            if t > 45. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=pick:<id>#<number of a field>`: it is being corrected, with the help of that field unfolded from its third second to its seventh. With `TRIP_DOWN=<points>` it stays unfolded, that far down, and on a narrow window the panel is pulled up.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("pick:").map(String::from)) {
            let (id, n) = one.split_once('#').unwrap_or((&one, "0"));
            if self.page != Page::Edit(id.into()) { self.go(Page::Edit(id.into()), window, cx) }
            let f = self.editing.iter().flat_map(|e| e.fields()).nth(n.parse().unwrap_or(0)).map(|f| f.entity_id());
            let down = std::env::var("TRIP_DOWN").ok().and_then(|d| d.parse::<f32>().ok());
            if let Some(down) = down && t > 4. { self.sheet = 0; self.scroll.set_offset(point(px(0.), -px(down).min(self.scroll.max_offset().y))) }
            if t > 7. && down.is_none() { self.fold_help(cx); } else if t > 3. && self.picking.is_none() && let Some(f) = f { self.pick_at(f, cx) }
            if t > 60. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=find:<number>`: types it into the search and presses enter, which may ask SkyLink. Only on a copy of the data.
        if let Some(number) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("find:").map(String::from)) {
            if t < 3. { if self.page != Page::Trips { self.go(Page::Trips, window, cx) } }
            else if self.page == Page::Trips && self.search.read(cx).text() != number { self.search.update(cx, |f, cx| f.set(&number, cx)); self.look_for(cx) }
            else if t > 8. && t < 8.3 && self.page == Page::Trips && !self.boards_busy() { self.enter_the_number(window, cx) }
            if t > 40. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=search:<words>`: the first page, and what is found for them after five seconds.
        if let Some(words) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("search:").map(String::from)) {
            if self.page != Page::Trips { self.go(Page::Trips, window, cx) }
            if t > 5. && self.search.read(cx).text() != words { self.search.update(cx, |f, cx| f.set(&words, cx)); self.look_for(cx) }
            if t > 12. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=edit:<id>`: its page to correct, up and down; then its hour is typed over and saved, only ever on a copy of the data.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("edit:").map(String::from)) {
            if t < 9. { if self.page != Page::Edit(one.clone()) { if self.page != Page::Item(one.clone()) { self.go(Page::Item(one.clone()), window, cx) } self.go(Page::Edit(one), window, cx) } }
            else if let Page::Edit(_) = self.page { self.type_hour("09:30", cx); self.save_edits(window, cx) }
            if t > 2. && t < 9. { self.type_names(cx) }
            self.show_crowd(t > 6.5 && t < 9., cx);
            if (3. ..9.).contains(&t) { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y * ((t - 3.) / 3.).min(1.))) }
            if t > 12. && self.ask.is_none() && self.toast.is_some() { self.toast = None; self.ask(Ask::Delete(std::env::var("TRIP_SCRIPT").unwrap_or_default()[5..].into()), window, cx) }
            if t > 17. { cx.quit() }
            if t > 12. { return }
            if t > 14. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=aboard:<id>`: who is on it, with two new names ticked, which are not saved.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("aboard:").map(String::from)) {
            let want = if one.starts_with("trip:") { Page::Trip(one.clone()) } else { Page::Item(one.clone()) };
            if self.page != want { self.go(want, window, cx) }
            if t > 4. && self.ask.is_none() { self.ask(Ask::Aboard(one), window, cx); for n in ["Cleo Reed", "Dan Reed"] { self.name.update(cx, |f, cx| f.set(n, cx)); self.tick_new(cx); } }
            // All the people from the seventh second to the eleventh.
            self.show_crowd((7. ..11.).contains(&t), cx);
            if t > 14. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=keep:<trip>` presses the button that keeps its map. `kept:<trip>` then goes to each of its airports, ten seconds each and down to the streets, to one far from them, and back, and leaves the window to the user: to be started without internet.
        if let Some((what, trip)) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.split_once(':').filter(|w| w.0 == "keep" || w.0 == "kept").map(|w| (w.0.to_string(), w.1.to_string()))) {
            let mut stops: Vec<String> = vec![];
            for r in d.trip(&trip).into_iter().flat_map(|x| &x.items).filter_map(|i| d.get(i)) { for p in ["from", "to"].iter().filter_map(|k| r.text(k)) { if d.airport(p).is_some() && !stops.iter().any(|s| s == p) { stops.push(p.into()) } } }
            stops.push("place:LHR".into());
            let n = (t / 10.) as usize;
            let want = if what == "kept" && (1..=stops.len()).contains(&n) { Page::Airport(stops[n - 1].clone()) } else { Page::Trip(trip.clone()) };
            if n <= stops.len() + 1 && self.page != want { self.go(want, window, cx) }
            // Down to the streets, once it has got there.
            if what == "kept" && (3. ..3.3).contains(&(t % 10.)) && (1..=stops.len()).contains(&n) && let Some(at) = self.data.as_ref().ok().and_then(|d| d.airport(&stops[n - 1])).map(|a| (a.lon, a.lat)) { self.fly(Pose { lon: at.0, lat: at.1, zoom: 13.2, pitch: 0., bearing: 0. }, window, cx) }
            if what == "keep" && (3. ..3.5).contains(&t) && self.shown.map.is_none() && !kept_maps(&self.cache).is_some_and(|f| maps::is_kept(&f, &trip)) { self.keep_map(&trip, window, cx) }
            return
        }
        // `TRIP_SCRIPT=pass:<id of an item>`: its ticket to share.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("pass:").map(String::from)) {
            let want = if t < 5. { Page::Item(one) } else { Page::Pass(one) };
            if self.page != want { self.go(want, window, cx) }
            if t > 10. { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y)) }
            if t > 14. { cx.quit() }
            return
        }
        // Presses the button that leads to where the plane is: it asks adsb.lol.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("owed:").map(String::from)) { return self.play_owed(&one, t, window, cx) }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("how:").map(String::from)) { return self.play_how(&one, t, window, cx) }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("delay:").map(String::from)) { return self.play_delay(&one, t, window, cx) }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("where:").map(String::from)) { return self.play_where(&one, t, window, cx) }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("board:").map(String::from)) { return self.play_board(&one, t, window, cx) }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("days:").map(String::from)) { return self.play_days(&one, t, window, cx) }
        // `TRIP_SCRIPT=leg:<flight>`: its page, and after eight seconds the leg that comes after it is pressed: that asks SkyLink. With `TRIP_WAYS=1` its way is looked up. Only on a copy of the data.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("leg:").map(String::from)) {
            if t < 8. { if self.page != Page::Item(one.clone()) { self.go(Page::Item(one), window, cx) } } else if t < 8.3 && !self.boards_busy() && self.page == Page::Item(one.clone()) { self.open_leg(&one, false, window, cx) }
            if t > 24. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=way:<first flight>`: the page of connecting ones.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("way:").map(String::from)) {
            if self.page != Page::Way(one.clone()) { self.go(Page::Way(one), window, cx) }
            if t > 12. { cx.quit() }
            return
        }
        // One item by its id, by day and in the dark.
        // `TRIP_SCRIPT=inside:<code>`, or `inside:<code>@13`: the first page, and the map flies close to that airport.
        if let Some(code) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("inside:").map(String::from)) {
            let (code, zoom) = code.split_once('@').map_or((code.clone(), 15.2), |(c, z)| (c.to_string(), z.parse().unwrap_or(15.2)));
            if t > 3. && t < 3.2 && let Some(a) = tripview_core::airports::airport(&code) && self.flight.is_none() { self.fly(Pose { lon: a.lon, lat: a.lat, zoom, pitch: 0., bearing: 0. }, window, cx) }
            // And out again.
            if t > 20. && t < 20.2 && self.flight.is_none() { let p = self.pose(cx); self.fly(Pose { zoom: 11.2, ..p }, window, cx) }
            if t > 60. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=fill:<flight>`: its page, on which a plane and what is on board come after 4 seconds, and go after 7: only on a copy of the data.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("fill:").map(String::from)) {
            let full = d.get(&one).is_some_and(|r| r.text("registration").is_some());
            if self.page != Page::Item(one.clone()) { self.go(Page::Item(one), window, cx) }
            else if full != (4. ..7.).contains(&t) {
                let Some(s) = &mut self.store else { return };
                let said = s.edit(|e| { for (k, v) in [("registration", "EI-TEE"), ("aircraft", "Airbus A220-300 (BCS3)"), ("people/person:me/seat", "4A"), ("people/person:me", "yes")] { if full { e.set(&one, k, serde_json::Value::Null)? } else { e.set(&one, k, v)? } } Ok(()) });
                if let Err(e) = said { log::error!("{e:#}") }
                self.reload(window, cx)
            }
            if t > 10. { cx.quit() }
            return
        }
        // `TRIP_SCRIPT=gates:<place>`, or `gates:<place>#A1`: its gates with the lift, and after half a minute the floor below.
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().and_then(|s| s.strip_prefix("gates:").map(String::from)) {
            let (one, gate) = one.split_once('#').map_or((one.clone(), None), |(p, g)| (p.to_string(), Some(g.to_string())));
            if self.page != Page::Airport(one.clone()) { self.go(Page::Airport(one), window, cx) } else if t > 2. && self.at_gate.is_none() {
                self.at_gate = Some((Page::Trips, Pin { at: (0., 0.), name: String::new(), go: Page::Trips, chosen: false }));
                self.show_gates(&one, gate, window, cx);
            }
            if t > 30. && let Some(f) = &mut self.floors && f.1.first() == Some(f.2) && let Some(l) = f.1.levels.iter().find(|l| **l < f.2) { f.2 = *l; self.draw_floors(cx) }
            if t > 45. { cx.quit() }
            return
        }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().filter(|s| s.starts_with("place:") && d.airport(s).is_some()) {
            if self.page != Page::Airport(one.clone()) { self.go(Page::Airport(one), window, cx) }
            if t > 10. { cx.quit() }
            return
        }
        if let Some(one) = std::env::var("TRIP_SCRIPT").ok().filter(|s| d.get(s).is_some()) {
            let page = if d.trip(&one).is_some() { Page::Trip(one) } else { Page::Item(one) };
            if self.page != page { self.go(page, window, cx) }
            if t > 8. { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y * ((t - 8.) / 3.).min(1.))) }
            // Along its track, as if pointed at.
            if let Some(k) = &self.shown.track && t > 3. {
                let p = &k.points[((t - 3.) / 9. * k.points.len() as f32) as usize % k.points.len()];
                self.shown.at = self.map.read(cx).screen_projector().project(p.lon, p.lat).and_then(|(x, y)| self.track_near(self.area.origin + point(px(x), px(y + 6.)), 16., cx));
            }
            if (t > 6.) != self.dark { self.switch_style(cx) }
            if t > 12. { cx.quit() }
            return
        }
        let Some(trip) = d.trips_of(ME).into_iter().max_by_key(|t| t.items.len()) else { return };
        let (id, way) = (trip.id.clone(), trip.ways.iter().find(|w| w.len() > 1).map(|w| w[0].clone()).unwrap_or_default());
        let friend = d.trips_of(UNNAMED).first().map(|t| t.id.clone()).unwrap_or_default();
        let tour = [(0., Page::Trips), (4., Page::Trip(id.clone())), (8., Page::Way(way)), (12., Page::Settings), (16., Page::Trip(id.clone())), (20., Page::Trip(friend.clone())), (24., Page::People), (27., Page::Trips)];
        let want = tour.into_iter().rfind(|w| w.0 <= t).unwrap().1;
        if (t > 27.) != self.dark { self.switch_style(cx) }
        self.go(want, window, cx);
        self.splitting = (16. ..18.).contains(&t);
        // Only shown: the tour changes nothing.
        let ask = if (18. ..20.).contains(&t) { Some(Ask::Merge(id)) } else if (21. ..24.).contains(&t) { Some(Ask::Aboard(friend)) } else { None };
        if ask != self.ask { self.ask = ask }
        if t > 32. { cx.quit() }
    }

    /// The statistics from top to bottom, unfolded, filtered, and in the dark.
    pub(super) fn play_stats(&mut self, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        let owed = self.data.as_ref().ok().and_then(|d| d.flown(ME, self.today).find(|r| !d.owed(r).is_empty()).map(|r| r.id.clone()));
        let page = if t > 62. { Page::Trips } else if let Some(o) = owed.filter(|_| t > 59.) { Page::Item(o) } else if t > 52. { Page::Card(ME.into()) } else if (46. ..48.).contains(&t) { Page::Flights("2019".into(), self.tally(ME).map(|s| s.flights.clone()).unwrap_or_default()) } else { Page::Stats(ME.into()) };
        if self.page != page { self.go(page, window, cx) }
        if (t > 22.) != self.dark { self.switch_style(cx) }
        self.chosen.unfold(t > 24.);
        let year = (40. ..46.).contains(&t).then_some(2019);
        if self.chosen.sieve.year != year { self.sift(|s| s.year = year, window, cx) }
        self.chosen.sifting = t > 48.;
        self.chosen.picking = (t > 48.).then_some((true, Date::constant(2019, 3, 1)));
        let step = if t < 22. { (t / 2.).floor() } else if t < 40. { ((t - 24.).max(0.) / 2.).floor() } else if t < 46. { ((t - 40.) / 2.).floor() } else { 0. };
        self.scroll.set_offset(point(px(0.), px(-step * if t > 24. && t < 40. { 900. } else { 640. })));
        self.chosen.turned = t > 55.;
        if (59. ..62.).contains(&t) { self.scroll.set_offset(point(px(0.), px(-560.))) }
        if (t > 67.) != self.rails { self.rails = t > 67.; self.chart_map(window, cx) }
        if t > 72. { cx.quit() }
    }

    // The panel.

    /// Something that can be pressed. The `n`-th on the page comes in after the ones above it.
    pub(super) fn row(&mut self, n: usize, go: Page, look: Look, inside: impl IntoElement, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&go);
        self.press_row(n, id, look, inside, cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx)), cx)
    }
    pub(super) fn press_row(&mut self, n: usize, id: usize, look: Look, inside: impl IntoElement, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let level = self.level(id);
        let grow = 2. * level;
        // Only the card behind grows. What is pressed and what is read stay where they are: else the row slips from under the pointer at its edge, or its words break elsewhere, over and over.
        let behind = div().absolute().top(px(-grow)).bottom(px(-grow)).left(px(-grow)).right(px(-grow)).rounded(px(14.)).border_1().border_color(mix_h(look.line, rgba(ORANGE).into(), 0.7 * level.max(0.))).bg(look.card).shadow(shade(level - 0.6, look.night));
        let mut row = div(); row.interactivity().element_id = Some(("row", id).into());
        self.come(n, row.relative().child(behind).child(div().id(id).relative().rounded(px(14.)).overflow_hidden()
            .child(touchable(id, cx.entity(), 13., look.wave)).child(div().relative().p(px(1.)).child(inside)).on_click(on)))
    }
    pub(super) fn come(&self, n: usize, what: Div) -> AnyElement {
        let t = ease_out((self.entered.elapsed().as_secs_f32() - n.min(16) as f32 * 0.03) / 0.34);
        what.relative().top(px(18. * (1. - t))).opacity(t).into_any_element()
    }
    /// The heading of a part of the page. There are four sizes, each plainly smaller than the one above: the title of the page (`ui.rs`), this, `minor` for what is inside such a part, and `inner` inside a card.
    pub(super) fn heading(&self, n: usize, text: impl Into<SharedString>, look: Look) -> AnyElement {
        let text = text.into();
        // Without the number behind it: what is under it stays the same thing when that changes.
        let name = text.split(" · ").next().unwrap_or_default().to_string();
        self.heading_as(n, &name, text, look)
    }
    /// One whose words change while what is under it is still the same: `name` stays.
    pub(super) fn heading_as(&self, n: usize, name: &str, text: impl Into<SharedString>, look: Look) -> AnyElement {
        let text = text.into();
        let mut head = div(); head.interactivity().element_id = Some(("head", id_of(&name)).into());
        // What stands behind the name, such as how many there are, is less than the name.
        let (name, more) = match text.split_once(" · ") { Some((a, b)) => (a.to_string(), Some(b.to_string())), None => (text.to_string(), None) };
        self.come(n, head.pt(px(20.)).px_1().flex().flex_wrap().items_baseline().gap_x_2().text_size(px(18.)).line_height(px(23.)).font_weight(FontWeight::BOLD).text_color(look.text).child(div().max_w_full().child(name))
            .children(more.map(|m| div().text_sm().font_weight(FontWeight::NORMAL).text_color(look.soft).child(m))))
    }
    /// A heading below another one, such as a day among the departures.
    pub(super) fn minor(&self, n: usize, text: impl Into<SharedString>, look: Look) -> AnyElement {
        let text = text.into(); let mut head = div(); head.interactivity().element_id = Some(("head", id_of(&text.to_string())).into());
        self.come(n, head.pt_2().px_1().text_sm().font_weight(FontWeight::BOLD).text_color(look.soft).child(text))
    }

    /// The plane one flew on, over the sky of that hour. Without its picture, only what is known of it in words.
    pub(super) fn sky(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let d = self.data.as_ref().ok()?; let r = d.get(item)?;
        // Until it is known which plane it is, its place is kept.
        if d.plane(r).is_none() && d.is_filling(r, jiff::Timestamp::now()) { return Some(div().mb_1().h(px(190.)).w_full().rounded(px(14.)).border_1().border_dashed().border_color(look.line).flex().flex_col().items_center().justify_center().gap_2().text_sm().text_color(look.soft).child(icon("flight", 28., look.line)).child(tr("Aircraft not known yet").to_string())) }
        let (plane, hour) = (d.plane(r)?, d.begins(r).filter(|m| !m.day_only).map_or(12, |m| m.local.hour()));
        let come = ease_out(self.entered.elapsed().as_secs_f32() / 1.1);
        let id = id_of(&Button::Copy("the plane".into())); let level = self.level(id);
        let near = plane.picture.as_ref().and_then(|p| match p.near { Match::Same => None, Match::Then(d) => Some(say("This aircraft, as of {}", &[&date(d)])), Match::Similar => Some(tr("Similar aircraft shown").into()), Match::Blank => Some(tr("Livery not available").to_string()) });
        let scene = plane.picture.map(|p| {
            let (top, low) = match hour { 5..=8 => (0x6f8fd6, 0xffd9b8), 9..=16 => (0x3f8fe8, 0xcfe4fb), 17..=20 => (0x7a639f, 0xffc9a6), _ => (0x0d1738, 0x34467f) };
            let wide = PANEL - 56.; let k = wide / p.wide;
            let tail = plane.registration.clone().unwrap_or_default();
            // The tail number, painted where this airline paints it.
            let marks = p.marks.iter().filter(|_| !tail.is_empty()).map(|m| {
                let text: String = if m.short { tail.chars().skip(tail.chars().count().saturating_sub(2)).collect() } else { tail.clone() };
                let (size, room) = (m.size * k, 60.);
                div().absolute().left(px(m.x * k - room * m.anchor)).top(px(m.y * k - size)).w(px(room)).flex().map(|e| if m.anchor == 1. { e.justify_end() } else if m.anchor == 0.5 { e.justify_center() } else { e })
                    .text_size(px(size)).line_height(px(size * 1.2)).font_weight(FontWeight::BOLD).text_color(rgb(m.colour)).child(text)
            }).collect::<Vec<_>>();
            // Whole points, or its edges fall between two.
            let high = (p.high * k).round();
            div().id(id).relative().h(px(high + 64.)).w_full().overflow_hidden().rounded(px(14.)).bg(linear_gradient(180., linear_color_stop(rgb(top), 0.), linear_color_stop(rgb(low), 1.)))
                .children((!(5..=20).contains(&hour)).then(|| div().absolute().inset_0().children(stars(wide + 20., (high + 64.) / 2.))))
                .child(div().absolute().top(px(34. - 4. * level + 10. * (1. - come))).left(px(8. + wide * 1.05 * (1. - come))).w(px(wide)).h(px(high)).child(drawing(p.path, wide, high)).children(marks))
                .child(touchable(id, cx.entity(), 14., look.wave))
        });
        let model = plane.model.clone().map(|m| self.copyable("plane model", m.clone(), look, div().text_sm().font_weight(FontWeight::BOLD).child(m), cx));
        let tail = plane.registration.map(|n| self.sign("tail", tr("Tail number").into(), n, look, cx));
        let old = plane.age.map(|a| div().text_xs().text_color(look.soft).child(say("{} old at the time", &[&years(a)])));
        let again = (plane.flown > 0).then(|| div().text_xs().text_color(rgba(ORANGE)).child(tr("You have flown on this aircraft before")));
        Some(div().mb_1().children(scene).child(div().pt_2().px_1().flex().items_center().gap_3().child(div().flex_1().min_w_0().children(model).children(old).children(near.map(|n| div().text_xs().text_color(look.soft).child(n))).children(again)).children(tail)))
    }

    /// Asks about the flight that is due, one at a time, and writes down the answer.

    /// Anything with a value: a press copies it, and it says so.
    pub(super) fn copyable(&mut self, key: &str, value: String, look: Look, inside: Div, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&Button::Copy(key.into()));
        let level = self.level(id);
        let fresh = self.copied.is_some_and(|c| c.0 == id);
        let told = self.springs.to(Kind::Selected, id, if fresh { 1. } else { 0. }).clamp(0., 1.);
        let green: Hsla = rgb(0x16a34a).into();
        div().id(id).relative().rounded(px(10.)).cursor_pointer().top(px(-level.max(0.))).child(touchable(id, cx.entity(), 10., look.wave)).child(inside.relative().opacity(1. - 0.85 * told))
            .when(told > 0.02, |e| e.child(div().absolute().inset_0().flex().items_center().justify_end().opacity(told).child(div().flex().items_center().gap_1().px_2().py(px(2.)).rounded(px(10.)).bg(green).text_xs().font_weight(FontWeight::BOLD).text_color(white()).child(icon("check", 13., white())).child(tr("Copied")))))
            .on_click(cx.listener(move |a, _, _, cx| {
                cx.stop_propagation();
                cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                let now = Instant::now(); a.copied = Some((id, now)); cx.notify();
                cx.spawn(async move |this, cx| { cx.background_executor().timer(Duration::from_millis(1100)).await; let _ = this.update(cx, |a, cx| if a.copied == Some((id, now)) { a.copied = None; cx.notify() }); }).detach();
            })).into_any_element()
    }

    /// A small button with a word on it.
    pub(super) fn pill(&mut self, what: Button, text: &str, strong: bool, look: Look, on: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        // Whoever was sent a trip only looks at it: a button changes something or asks somebody. One that is for them too is no pill.
        if crate::guest::is() { return Empty.into_any_element() }
        self.press_pill(what, text, strong, look, on, cx)
    }
    /// The same, for guests too.
    pub(super) fn press_pill(&mut self, what: Button, text: &str, strong: bool, look: Look, on: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        self.filled_pill(what, text, strong.then_some(BLUE), look, on, cx)
    }
    /// `fill`: the colour of one that stands out. Red is for what deletes.
    pub(super) fn filled_pill(&mut self, what: Button, text: &str, fill: Option<u32>, look: Look, on: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&what);
        let level = self.level(id);
        let ink = if fill.is_some() { white() } else { look.text };
        div().id(id).relative().top(px(-1.5 * level.max(0.))).h(px(32.)).px_4().rounded(px(16.)).flex().flex_none().items_center().justify_center().text_sm().whitespace_nowrap().font_weight(FontWeight::BOLD).text_color(ink)
            .bg(if let Some(c) = fill { mix_h(rgba(c).into(), rgba(ORANGE).into(), 0.25 * level.max(0.)) } else { look.card }).border_1().border_color(if fill.is_some() { transparent_black() } else { mix_h(look.line, rgba(ORANGE).into(), 0.7 * level.max(0.)) }).shadow(shade(level - 0.7, look.night))
            .child(touchable(id, cx.entity(), 16., look.wave)).child(div().relative().min_w_0().truncate().child(text.to_string())).on_click(cx.listener(move |a, _, w, cx| on(a, w, cx))).into_any_element()
    }

    /// A card that grows and shrinks smoothly when what is in it does. `clip`: nothing unfolds out of it right now.
    pub(super) fn growing(&mut self, name: &'static str, clip: bool, inside: Div, look: Look, cx: &mut Context<Self>) -> Div {
        let (id, app) = (id_of(&("tall", name)), cx.entity());
        let tall = self.tall.get(&id).copied();
        let measure = canvas(move |b, _, cx| {
            let now = f32::from(b.size.height);
            if app.read(cx).tall.get(&id).is_some_and(|t| (t - now).abs() < 0.5) { return }
            let app = app.clone();
            cx.defer(move |cx| app.update(cx, |a, cx| {
                if a.tall.insert(id, now).is_none() { a.springs.put(Kind::Sheet, id, now) } else { a.springs.to(Kind::Sheet, id, now); }
                cx.notify();
            }));
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full();
        let inside = div().relative().w_full().p_3().child(inside).child(measure);
        let shell = card(look).p_0().relative();
        match tall { None => shell.child(inside), Some(t) => { let at = self.springs.to(Kind::Sheet, id, t); if at != t { self.smooth.inner.set(true) } shell.h(px(at + 2.)).when(clip, |e| e.overflow_hidden()).child(div().absolute().top_0().left_0().right_0().child(inside)) } }
    }

    /// Two or more, of which one is on.
    pub(super) fn choice(&mut self, options: Vec<(&'static str, bool)>, look: Look, on: impl Fn(&mut Self, usize, &mut Window, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> Div {
        let mut out = div().p_1().rounded(px(20.)).bg(mix(0x0000000d, 0xffffff14, look.night)).flex().gap_1();
        for (i, (name, lit)) in options.into_iter().enumerate() {
            let id = id_of(&Button::Choice(name));
            let (lit, level, on) = (self.springs.to(Kind::Selected, id, if lit { 1. } else { 0. }), self.level(id), on.clone());
            out = out.child(div().id(id).relative().flex_1().h(px(32.)).rounded(px(16.)).flex().items_center().justify_center().text_sm().font_weight(FontWeight::BOLD)
                .bg(mix_h(look.card.opacity(0.), look.card, (lit + 0.4 * level.max(0.)).min(1.))).text_color(mix_h(look.soft, look.text, lit))
                .child(touchable(id, cx.entity(), 16., look.wave)).child(div().relative().child(tr(name).to_string())).on_click(cx.listener(move |a, _, w, cx| on(a, i, w, cx))));
        }
        out
    }

    /// One of several, from a list that unfolds over the page.
    pub(super) fn dropdown(&mut self, name: &'static str, options: Vec<&'static str>, chosen: usize, look: Look, on: impl Fn(&mut Self, usize, &mut Window, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> Div {
        let id = id_of(&Button::Drop(name));
        let level = self.level(id);
        let open = self.springs.to(Kind::Selected, id, if self.open == Some(name) { 1. } else { 0. }).clamp(0., 1.);
        let edge = mix_h(look.line, rgba(ORANGE).into(), 0.7 * level.max(0.).max(open));
        let shown = div().id(id).relative().h(px(40.)).px_3().rounded(px(12.)).border_1().border_color(edge).bg(look.card).flex().items_center().text_sm().font_weight(FontWeight::BOLD)
            .child(touchable(id, cx.entity(), 12., look.wave)).child(div().relative().flex_1().child(tr(options[chosen]).to_string())).child(div().relative().top(px(2. * open)).child(icon("more", 18., look.soft)))
            .on_click(cx.listener(move |a, _, _, cx| { a.open = Some(name); cx.notify() }));
        let mut out = div().relative().child(shown);
        if self.open == Some(name) {
            let mut list = div().relative().occlude().p_1().rounded(px(12.)).border_1().border_color(look.line).bg(look.card).shadow(shade(1., look.night)).opacity(open).flex().flex_col();
            for (i, option) in options.into_iter().enumerate() {
                let id = id_of(&Button::Choice(option));
                let (level, on) = (self.level(id), on.clone());
                list = list.child(div().id(id).relative().h(px(36.)).px_2().rounded(px(9.)).flex().items_center().text_sm().when(i == chosen, |e| e.font_weight(FontWeight::BOLD)).bg(mix_h(look.back.opacity(0.), look.back, level.clamp(0., 1.)))
                    .child(touchable(id, cx.entity(), 9., look.wave)).child(div().relative().flex_1().child(tr(option).to_string())).when(i == chosen, |e| e.child(icon("check", 16., rgba(BLUE).into())))
                    .on_click(cx.listener(move |a, _, w, cx| { a.open = None; on(a, i, w, cx); cx.notify() })));
            }
            // A press anywhere else, or scrolling, folds it up.
            let around = div().absolute().left(px(-5000.)).top(px(-5000.)).size(px(10000.)).occlude()
                .on_mouse_down(MouseButton::Left, cx.listener(|a, _, _, cx| { a.open = None; cx.notify() })).on_scroll(cx.listener(|a, _, _, cx| { a.open = None; cx.notify() }));
            out = out.child(deferred(div().absolute().left_0().w_full().top(px(44.)).child(around).child(list)));
        }
        out
    }

    /// A field with its name above it.
    pub(super) fn input(&self, name: &str, field: &Entity<Field>, look: Look) -> Div {
        div().pt_2().child(div().text_xs().text_color(look.soft).pb_1().child(name.to_string())).child(div().px_3().py_2().rounded(px(10.)).border_1().border_color(look.line).bg(look.back).text_sm().child(field.clone()))
    }

}

pub(super) fn side(t: Option<tripview_core::Moment>, name: &str, look: Look) -> Div {
    div().flex_1().min_w_0().child(div().text_xs().text_color(look.soft).child(name.to_string())).child(div().text_2xl().font_weight(FontWeight::BOLD).child(t.as_ref().map(time).unwrap_or_default())).children(t.map(|t| div().text_xs().text_color(look.soft).child(date(t.local.date()))))
}
/// Green on time or early, amber from 5 minutes, red from 15, where airlines too begin to count.
/// Warm for the sun, blue for what falls, grey for clouds.
pub(super) fn sky_colour(code: u64, look: Look) -> Hsla { match weather::called(code).1 { "sun" => rgba(ORANGE).into(), "cloud" => look.soft, "bolt" => mix(0x7c3aedff, 0xc4b5fdff, look.night), _ => mix(BLUE, 0x8db4ffff, look.night) } }
/// Why a service did not answer: it says itself if that was once too often.
pub(super) fn refused(e: &str, text: &str) -> String { if e.ends_with("429") { format!("{}: {}", text.split(':').next().unwrap_or(text), tr("Too many requests. Try again later.")) } else { text.into() } }
pub(super) fn late_colour(m: i64, look: Look) -> Hsla { match m { ..5 => mix(0x16a34aff, 0x4ade80ff, look.night), 5..15 => mix(0xd97706ff, 0xfbbf24ff, look.night), _ => mix(0xe11d48ff, 0xfb7185ff, look.night) } }
pub(super) fn cap(w: &str) -> String { let mut l = w.chars(); l.next().map(|f| f.to_uppercase().collect::<String>() + l.as_str()).unwrap_or_default() }
pub(super) fn late_words(m: i64) -> String { match m { -4..5 => tr("On time").into(), ..-4 => say("{} early", &[&length(m.unsigned_abs())]), _ => say("{} late", &[&length(m as u64)]) } }
/// Stars for flights by night: always the same ones, some larger and brighter.
pub(super) fn stars(wide: f32, high: f32) -> Vec<Div> {
    let mut n = 0x9e37_79b9u32;
    let mut some = || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n >> 8) as f32 / 16_777_216. };
    (0..46).map(|_| {
        let (x, y, k) = (some(), some(), some().powi(3));
        let size = 0.9 + 1.5 * k;
        // Fewer and fainter towards the horizon.
        div().absolute().left(px(x * wide)).top(px(4. + y * y * (high - 8.))).size(px(size)).rounded_full().bg(white().opacity((0.35 + 0.6 * k) * (1. - 0.6 * y)))
    }).collect()
}
/// The heading of a part inside a card, with a line above it.
pub(super) fn inner(text: &str, look: Look) -> Div { div().mt_5().pt_4().pb_1().border_t_1().border_color(look.line).text_size(px(15.5)).font_weight(FontWeight::BOLD).text_color(look.text).child(text.to_string()) }
pub(super) fn late_chip(m: i64, look: Look) -> Div { let c = late_colour(m, look); div().flex().items_center().gap_1().px_2().rounded(px(8.)).bg(c.opacity(0.13)).text_xs().font_weight(FontWeight::BOLD).text_color(c).child(div().size(px(5.)).rounded_full().bg(c)).child(late_words(m)) }
/// An end on the ticket: the code large, the town, and the time in the colour of how it went.
/// The logo of who runs it, or the sign of its kind.
pub(super) fn mark(d: &Data, r: &Record, look: Look) -> AnyElement {
    let tile = div().flex_none().size(px(38.)).rounded(px(10.)).flex().items_center().justify_center().overflow_hidden();
    match d.logo(r) {
        Some(p) => tile.bg(white()).child(crisp(p, 32.).size(px(32.)).object_fit(ObjectFit::Contain)).into_any_element(),
        None => tile.bg(mix(0x2563eb18, 0x6b9bff2c, look.night)).child(icon(icons::of(r.kind()), 20., mix(BLUE, 0x8db4ffff, look.night))).into_any_element(),
    }
}
pub(super) fn corner(e: &End, right: bool, large: bool, look: Look) -> Div {
    let colour = e.late.map_or(look.text, |m| late_colour(m, look));
    let moved = e.real.is_some() && e.real != e.planned;
    let name = match &e.code { Some(c) => div().child(div().when(large, |d| d.text_3xl()).when(!large, |d| d.text_2xl()).font_weight(FontWeight::BOLD).child(c.clone())).child(div().text_xs().text_color(look.soft).truncate().child(e.town.clone())), None => div().child(div().when(large, |d| d.text_lg()).font_weight(FontWeight::BOLD).child(e.town.clone())) };
    div().flex_1().min_w_0().when(right, |d| d.text_right()).child(name)
        .child(div().pt_1().flex().items_baseline().gap_1().when(right, |d| d.justify_end()).when(moved, |d| d.child(div().text_xs().text_color(look.soft).line_through().child(e.planned.clone().unwrap_or_default())))
            .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(colour).child(e.real.clone().or(e.planned.clone()).unwrap_or_default())))
        .children(e.late.map(|m| div().text_xs().text_color(colour).truncate().child(late_words(m)))).when(large, |d| d.child(div().text_xs().text_color(look.soft).child(e.date.clone())))
}
/// Changing: how long, whether that is enough, and from which gate to which.
pub(super) fn layover(d: &Data, a: &Record, b: &Record, look: Look) -> Div {
    let Some((m, went)) = d.change(a, b) else { return div() };
    let town = a.text("to").map(|p| d.town(p)).unwrap_or_default();
    let moved = d.moved(a, b);
    // Of the time to another airport or station nothing is known: so it is never called enough.
    let away = moved.as_ref().is_some_and(|m| !m.0.starts_with("Another terminal"));
    let (colour, words): (Hsla, _) = match m { ..60 => (late_colour(99, look), "Tight connection"), _ if away => (late_colour(5, look), "Includes transfer time"), 60..240 => (late_colour(0, look), "Good connection"), _ => (late_colour(5, look), "Long layover") };
    let gates = [d.end(a, false), d.end(b, true)].map(|e| e.signs.iter().filter(|s| s.0 != "belt" && s.0 != "check_in").map(|s| format!("{} {}", s.1, s.2)).collect::<Vec<_>>().join(" · "));
    if d.same_flight(a, b) {
        return card(look).mx_4().border_dashed().child(div().flex().flex_wrap().items_center().gap_x_2().text_sm().child(div().font_weight(FontWeight::BOLD).child(say("{} in {}, same flight", &[&length(m.max(0) as u64), &town]))).when(went, |e| e.child(div().text_xs().text_color(look.soft).child(tr("Actual duration")))))
            .when(gates.iter().any(|g| !g.is_empty()), |e| e.child(div().pt_1().flex().justify_between().text_xs().text_color(look.soft).child(gates[0].clone()).child(gates[1].clone())))
    }
    card(look).mx_4().border_dashed().border_color(colour).child(div().flex().flex_wrap().items_center().gap_x_2().gap_y_1().child(div().max_w_full().min_w_0().px_2().rounded(px(7.)).bg(colour).text_xs().font_weight(FontWeight::BOLD).text_color(if look.night > 0.5 { black() } else { white() }).truncate().child(if away { say("{} layover", &[&length(m.max(0) as u64)]) } else { say("{} layover in {}", &[&length(m.max(0) as u64), &town]) })).when(went, |e| e.child(div().flex_shrink_0().text_xs().text_color(look.soft).child(tr("Actual duration")))))
        .children(moved.map(|(w, x, y)| div().pt_1().text_sm().font_weight(FontWeight::BOLD).text_color(late_colour(if away { 99 } else { 5 }, look)).child(say(w, &[&x, &y]))))
        .child(div().pt_1().text_xs().text_color(colour).child(tr(words))).when(gates.iter().any(|g| !g.is_empty()), |e| e.child(div().pt_1().flex().justify_between().text_xs().text_color(look.soft).child(gates[0].clone()).child(gates[1].clone())))
}
/// Half a row of seats beside the window, with one's own lit. Pointed at, it hops.
pub(super) fn cabin_row(kind: &str, level: f32, look: Look) -> Div {
    let own = match kind { "window" => 0, "middle" => 1, _ => 2 };
    let sky = |a: u32, b: u32| linear_gradient(180., linear_color_stop(rgb(a), 0.), linear_color_stop(rgb(b), 1.));
    let window = div().relative().w(px(15.)).h(px(22.)).mr(px(3.)).rounded(px(8.)).border_2().border_color(mix(0xcbd5e1ff, 0x64748bff, look.night)).overflow_hidden().bg(if look.night > 0.5 { sky(0x1e3a8a, 0x6366f1) } else { sky(0x38bdf8, 0xe0f2fe) })
        .child(if look.night > 0.5 { div().absolute().top(px(3.)).left(px(5.)).size(px(3.)).rounded_full().bg(rgb(0xfef9c3)) } else { div().absolute().bottom(px(3.)).left(px(1.)).w(px(8.)).h(px(4.)).rounded_full().bg(white()) });
    let seat = |lit: bool| {
        let c: Hsla = if lit { rgba(ORANGE).into() } else { mix(0xcbd5e1ff, 0x475569ff, look.night) };
        div().relative().top(px(if lit { -3. * level } else { 0. })).flex().flex_col().items_center().child(div().w(px(7.)).h(px(4.)).rounded(px(2.)).bg(c)).child(div().mt(px(1.)).w(px(12.)).h(px(12.)).rounded_t(px(4.)).bg(c)).child(div().mt(px(1.)).w(px(15.)).h(px(5.)).rounded(px(2.5)).bg(c))
    };
    let aisle = div().ml(px(3.)).h(px(24.)).border_l_2().border_dashed().border_color(if own == 2 { rgba(ORANGE).into() } else { look.line });
    div().flex().items_end().gap(px(2.)).child(window).children((0..3).map(|i| seat(i == own))).child(aisle)
}
pub(super) use crate::words::thousands;
pub(super) fn numbers(c: &Count, look: Look) -> Div {
    let one = |n: String, what: &'static str| div().flex_1().flex().flex_col().items_center().child(div().font_weight(FontWeight::BOLD).child(n)).child(div().text_xs().text_color(look.soft).child(what));
    div().p_3().flex().child(one(c.trips.to_string(), tr("trips"))).child(one(c.flights.to_string(), tr("flights"))).child(one(thousands(far(c.km).round() as u64), tr(if miles() { "miles flown" } else { "km flown" }))).child(one(c.airports.to_string(), tr("airports"))).child(one(c.airlines.to_string(), tr("airlines")))
}
/// Buttons that belong together, as a block with straight edges: two beside each other, all equally wide. `first` has a row of its own, and so has the last if it would be alone. Whoever adds a row of buttons takes this.
pub(super) fn button_rows(first: Option<AnyElement>, rest: Vec<AnyElement>) -> Div {
    // What is for the user alone is not there for a guest (`pill`), and no gap in its place.
    if crate::guest::is() { div() } else { rows_for_all(first, rest) }
}
/// The same, of buttons that are for guests too (`press_pill`).
pub(super) fn rows_for_all(first: Option<AnyElement>, rest: Vec<AnyElement>) -> Div {
    let mut all = div().w_full().flex().flex_col().gap_2();
    let cell = |b: AnyElement| div().flex_1().min_w_0().flex().flex_col().child(b);
    if let Some(b) = first { all = all.child(div().flex().child(cell(b))) }
    let mut rest = rest.into_iter();
    while let Some(b) = rest.next() { all = all.child(div().flex().gap_2().child(cell(b)).children(rest.next().map(cell))) }
    all
}
/// A coloured disc with the initials.
pub(super) fn face(id: &str, name: &str, size: f32) -> Div {
    let hue = (id_of(&id.to_string()) % 360) as f32 / 360.;
    let letters: String = if id == UNNAMED { "?".into() } else { name.split(' ').filter_map(|w| w.chars().next()).take(2).collect() };
    div().flex_none().size(px(size)).rounded_full().bg(hsla(hue, 0.55, 0.45, 1.)).flex().items_center().justify_center().text_color(white()).text_size(px(size * 0.38)).font_weight(FontWeight::BOLD).child(letters)
}
