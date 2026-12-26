use crate::{data::{Count, Data, Spot, Trip, date, span, time}, fly::{Flight, Pose, along, mercator, latitude}, icons, motion::{Kind, Springs, ease, ease_out}, taps::Taps, two::TwoFingers};
use gpui::{prelude::*, *};
use gpui_maps::{
    basemaps::{self, Basemap},
    camera_control::CameraTarget,
    map_view::{ExtrusionOverrides, MapView},
    render::{arcs::{ArcInstance, ArcSet, ArcStyle, pack_color}, extrusion::ExtrusionLook},
    style::Rgba as MapColour,
    tile_source::disk_cache::DiskCache,
};
use jiff::civil::Date;
use serde_json::json;
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}, path::PathBuf, sync::Arc, time::{Duration, Instant}};
use tripview_core::kinds::{ME, Shape, UNNAMED};

const ORANGE: u32 = 0xff8a00ff;
const BLUE: u32 = 0x2563ebff;
const PANEL: f32 = 420.;

/// What the panel shows, and where pressing something leads.
#[derive(Clone, Debug, PartialEq, Hash)]
pub enum Page { Trips, People, Trip(String), Item(String), Person(String) }
/// The other things that can be pressed.
#[derive(Hash)]
enum Button { Back, Style, Compass, Paper(String), Link(String) }

/// The same for a row and its pin, so that they answer together.
fn id_of(what: &impl Hash) -> usize { let mut h = DefaultHasher::new(); std::any::type_name_of_val(what).hash(&mut h); what.hash(&mut h); h.finish() as usize }

struct Pin { at: Spot, name: String, go: Page, chosen: bool }
struct Route { from: Spot, to: Spot, air: bool }

#[derive(Clone, Copy)]
struct Look { night: f32, back: Hsla, card: Hsla, line: Hsla, text: Hsla, soft: Hsla, wave: Hsla }

pub struct App_ {
    data: Result<Data, String>,
    counts: BTreeMap<String, Count>,
    today: Date,
    page: Page,
    /// Where one came from, and how far the panel was scrolled there.
    past: Vec<(Page, Point<Pixels>)>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    map: Entity<MapView>,
    /// Where the map is on the screen.
    area: Bounds<Pixels>,
    pins: Vec<Pin>,
    routes: Vec<Route>,
    runtime: tokio::runtime::Handle,
    cache: Option<PathBuf>,
    dark: bool,
    entered: Instant,
    flight: Option<(Flight, Instant)>,
    arcs: Option<Instant>,
    reveal: Option<(Instant, bool)>,
    pulse: Option<(usize, Instant)>,
    ripple: Option<(usize, Point<Pixels>, Instant)>,
    springs: Springs,
    hover: Option<usize>,
    hover_pin: bool,
    press: Option<(usize, Instant)>,
    pins_at: Vec<Option<Point<Pixels>>>,
    down_at: Option<Point<Pixels>>,
    ignore_up: bool,
    pinching: bool,
    two: TwoFingers,
    clock: Instant,
    finger_down: Option<Point<Pixels>>,
    taps: Taps,
    began: bool,
    last: Instant,
    times: Vec<f32>,
    script: Option<Instant>,
}

fn load(dark: bool, cache: &Option<PathBuf>) -> basemaps::LoadedBasemap {
    let kind = if dark { Basemap::SwatDark } else { Basemap::Liberty };
    basemaps::load_with_disk_cache(kind, cache.as_ref().map(|c| DiskCache::new(c, 200 << 20))).expect("bundled style")
}

fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let part = |s: u32| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); (x + (y - x) * t.clamp(0., 1.)).round() as u32 };
    rgba(part(24) << 24 | part(16) << 16 | part(8) << 8 | part(0)).into()
}

fn shade(level: f32, dark: f32) -> Vec<BoxShadow> {
    let up = level.clamp(-1., 1.5);
    vec![
        BoxShadow::new(px(0.), px(3. + 7. * up.max(-0.3)), hsla(0.6, 0.4, 0.05, 0.16 + 0.10 * up + 0.2 * dark)).blur_radius(px(10. + 14. * up.max(-0.4))),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.10)).blur_radius(px(2.)),
    ]
}

fn dot(window: &mut Window, at: Point<Pixels>, radius: f32, colour: Hsla) {
    if radius <= 0. { return }
    let r = px(radius);
    window.paint_quad(fill(Bounds::new(at - point(r, r), size(r * 2., r * 2.)), colour).corner_radii(r));
}

fn icon(name: &'static str, size: f32, colour: Hsla) -> Svg { svg().path(name).flex_none().size(px(size)).text_color(colour) }

/// The widest part of the panel, and whether it stands beside the map or under it.
fn wide(window: &Window) -> bool { f32::from(window.viewport_size().width) >= 820. }

/// A view that holds all of these.
fn fit(spots: &[Spot], area: Size<Pixels>) -> Option<Pose> {
    let first = spots.first()?.0;
    // Counted from the first one, so that a trip over the Pacific does not go round the world.
    let xs: Vec<f64> = spots.iter().map(|s| (s.0 - first + 540.).rem_euclid(360.) - 180.).collect();
    let ys: Vec<f64> = spots.iter().map(|s| mercator(s.1.clamp(-84., 84.))).collect();
    let ends = |v: &[f64]| (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max));
    let ((x0, x1), (y0, y1)) = (ends(&xs), ends(&ys));
    let (w, h) = (f32::from(area.width).max(200.) as f64, f32::from(area.height).max(200.) as f64);
    let zoom = |room: f64, span: f64| (room / (512. * span.max(1e-9))).log2();
    let zoom = zoom(w * 0.72, (x1 - x0) / 360.).min(zoom(h * 0.66, y1 - y0)).clamp(1.2, 13.);
    Some(Pose { lon: (first + (x0 + x1) / 2. + 540.).rem_euclid(360.) - 180., lat: latitude((y0 + y1) / 2.), zoom, pitch: 0., bearing: 0. })
}

fn when(trip: &Trip, today: Date) -> Option<String> {
    let (a, b) = (trip.start?, trip.end.or(trip.start)?);
    if a <= today && today <= b { return Some("Now".into()) }
    match a.since(today).ok()?.get_days() { d if d < 0 => None, 1 => Some("Tomorrow".into()), d => Some(format!("In {d} days")) }
}

impl App_ {
    pub fn new(data: PathBuf, cache: Option<PathBuf>, runtime: tokio::runtime::Handle, cx: &mut Context<Self>) -> Self {
        let b = load(false, &cache);
        let map = cx.new(|_| {
            let mut m = MapView::new(10., 34., 1.2, 760., 800., b.style, b.source, runtime.clone());
            m.set_zoom_range(0.6, 19.5);
            m.set_skip_unchanged_frames(true); // the panel can move without redrawing the map
            m.set_extrusion_overrides(ExtrusionOverrides { look: ExtrusionLook::ENHANCED, ..Default::default() });
            m.set_brand_mark(None); // their trademark policy allows it; the credit to the map data stays
            m
        });
        if let Some(s) = b.sprite { basemaps::spawn_sprites(map.downgrade(), s, None, runtime.clone(), cx) }
        let now = Instant::now();
        let today = jiff::ZonedDateTime::now().date();
        let data = Data::load(data).map_err(|e| { log::error!("{e:#}"); format!("{e:#}") });
        let counts = data.iter().flat_map(|d| d.people.iter().map(|p| (p.clone(), d.count(p, today)))).collect();
        Self {
            data, counts, today, page: Page::Trips, past: vec![], scroll: ScrollHandle::new(), focus: cx.focus_handle(), map, area: Bounds::default(), pins: vec![], routes: vec![],
            runtime, cache, dark: false, entered: now, flight: None, arcs: None, reveal: None, pulse: None, ripple: None, springs: Springs::default(), hover: None, hover_pin: false, press: None,
            pins_at: Vec::new(), down_at: None, ignore_up: false, pinching: false, two: TwoFingers::default(), clock: now, finger_down: None, taps: Taps::default(),
            began: false, last: now, times: Vec::new(), script: std::env::var_os("TRIP_SCRIPT").map(|_| now),
        }
    }

    fn room(&self, window: &Window) -> Size<Pixels> {
        let s = window.viewport_size();
        if wide(window) { size(s.width - px(PANEL), s.height) } else { size(s.width, s.height * 0.42) }
    }

    fn pose(&self, cx: &App) -> Pose {
        let c = self.map.read(cx).camera();
        Pose { lon: c.center_lon, lat: c.center_lat, zoom: c.zoom, pitch: c.pitch, bearing: c.bearing }
    }

    fn fly(&mut self, to: Pose, window: &Window, cx: &mut Context<Self>) {
        let s = self.room(window);
        self.flight = Some((Flight::new(self.pose(cx), to, f32::from(s.width.max(s.height)) as f64), Instant::now()));
        cx.notify();
    }

    fn go(&mut self, to: Page, window: &Window, cx: &mut Context<Self>) {
        if to == self.page { return }
        // The two main areas are beside each other, not one inside the other.
        if matches!(to, Page::Trips | Page::People) { self.past.clear() } else { self.past.push((self.page.clone(), self.scroll.offset())) }
        self.enter(to, point(px(0.), px(0.)), window, cx);
    }
    fn back(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some((page, at)) = self.past.pop() { self.enter(page, at, window, cx) }
    }
    fn enter(&mut self, page: Page, scroll: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        (self.page, self.entered, self.pulse, self.hover, self.hover_pin) = (page, Instant::now(), None, None, false);
        self.scroll.set_offset(scroll);
        let view = self.marks(window);
        self.pins_at = vec![None; self.pins.len()];
        for i in 0..self.pins.len() { self.springs.put(Kind::Pin, i, 0.); self.springs.put(Kind::Selected, i, 0.) }
        self.labels(cx);
        self.draw_arcs(0., cx);
        self.arcs = Some(Instant::now() + Duration::from_millis(450));
        self.fly(view, window, cx);
    }

    /// The whole world, seen from between the places given.
    fn world(room: Size<Pixels>, spots: &[Spot]) -> Pose {
        let small = f32::from(room.width.min(room.height)) as f64;
        Pose { lon: if spots.is_empty() { 10. } else { spots[0].0 }, lat: 32., zoom: (small * 0.88 * std::f64::consts::PI / 512.).log2(), pitch: 0., bearing: 0. }
    }

    /// Puts the page's pins and routes on the map, and says where to look.
    fn marks(&mut self, window: &Window) -> Pose {
        let room = self.room(window);
        let (mut pins, mut routes): (Vec<Pin>, Vec<Route>) = (vec![], vec![]);
        let Ok(d) = &self.data else { return Self::world(room, &[]) };
        let route = |i: &str| { let r = d.get(i)?; let (a, b) = d.ends_at(r); (d.shape(r) == Shape::Journey && a != b).then_some(Route { from: a?, to: b?, air: r.kind() == "flight" }) };
        let same = |a: Spot, b: Spot| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        let view = match &self.page {
            Page::Trips | Page::People | Page::Person(_) => {
                let trips: Vec<&Trip> = match &self.page { Page::Trips => d.trips_of(ME), Page::Person(p) => d.trips_of(p), _ => d.trips.iter().filter(|t| t.owner != ME || t.people.iter().any(|p| p != ME)).collect() };
                let mut seen = BTreeSet::new();
                for t in &trips {
                    // The newest trip to a place speaks for the others.
                    if let Some(at) = t.spot { if !pins.iter().any(|p| (p.at.0 - at.0).abs() < 0.4 && (p.at.1 - at.1).abs() < 0.4) { pins.push(Pin { at, name: t.name.clone(), go: Page::Trip(t.id.clone()), chosen: false }) } }
                    // Only what this person was on: others may have joined for a part.
                    let on = |i: &&String| match &self.page { Page::Person(p) => d.get(i).is_some_and(|r| r.members("people").any(|x| x == p)), _ => true };
                    for r in t.items.iter().filter(on).filter_map(|i| route(i)) {
                        let k = |s: Spot| ((s.0 * 10.) as i64, (s.1 * 10.) as i64); let (a, b) = (k(r.from), k(r.to));
                        if seen.insert((a.min(b), a.max(b))) { routes.push(r) }
                    }
                }
                let mut spots: Vec<Spot> = pins.iter().map(|p| p.at).collect();
                if matches!(self.page, Page::Person(_)) { spots.extend(routes.iter().flat_map(|r| [r.from, r.to])) }
                match (&self.page, fit(&spots, room)) { (Page::Person(_), Some(p)) if p.zoom > 2.2 => p, (Page::Trips, _) => Self::world(room, &[]), _ => Self::world(room, &spots) }
            }
            Page::Trip(t) => {
                let items: Vec<_> = d.trip(t).into_iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).collect();
                for r in &items {
                    routes.extend(route(&r.id));
                    let (a, b) = d.ends_at(r);
                    for (at, field) in [(a, "from"), (b, "to")] {
                        let Some(at) = at else { continue };
                        let name = if d.shape(r) == Shape::Journey { r.text(field).map(|p| d.town(p)).unwrap_or_default() } else { d.title(r) };
                        if !pins.iter().any(|p| same(p.at, at)) { pins.push(Pin { at, name, go: Page::Item(r.id.clone()), chosen: false }) }
                    }
                }
                fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).unwrap_or(Self::world(room, &[]))
            }
            Page::Item(i) => match d.get(i) {
                Some(r) => {
                    routes.extend(route(i));
                    let (a, b) = d.ends_at(r);
                    let towns = d.shape(r) == Shape::Journey;
                    for (at, field) in [(a, "from"), (b, "to")] { if let Some(at) = at { if !pins.iter().any(|p| same(p.at, at)) { pins.push(Pin { at, name: if towns { r.text(field).map(|p| d.town(p)).unwrap_or_default() } else { d.title(r) }, go: self.page.clone(), chosen: true }) } } }
                    match pins[..] {
                        [] => Self::world(room, &[]),
                        // One place: down to the street, looking at it from the side.
                        [Pin { at, .. }] => Pose { lon: at.0, lat: at.1, zoom: 16.4, pitch: 0.96, bearing: -0.35 },
                        _ => fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).unwrap(),
                    }
                }
                None => Self::world(room, &[]),
            },
        };
        (self.pins, self.routes) = (pins, routes);
        view
    }

    fn face_north(&mut self, window: &Window, cx: &mut Context<Self>) {
        let to = Pose { pitch: 0., bearing: 0., ..self.pose(cx) };
        self.fly(to, window, cx);
    }

    /// The names under the pins, which the map keeps clear of its own.
    fn labels(&mut self, cx: &mut Context<Self>) {
        let (ink, halo) = if self.dark { ("#ffffff", "#10151c") } else { ("#1b2430", "#ffffff") };
        let features: Vec<_> = self.pins.iter().map(|p| {
            json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": [p.at.0, p.at.1] },
                "properties": { "circle-radius": 1, "circle-opacity": 0, "text-field": p.name, "text-size": if p.chosen { 16 } else { 13 },
                    "text-color": ink, "text-halo-color": halo, "text-halo-width": 1.8, "text-anchor": "top", "text-offset": [0, 1.0] } })
        }).collect();
        let labels = json!({ "type": "FeatureCollection", "features": features }).to_string();
        self.map.update(cx, |m, cx| {
            if let Err(e) = m.set_source("pins", &labels, cx) { log::error!("pins: {e}") }
            cx.notify();
        });
    }

    /// The routes, drawn as far as `t` seconds into their animation.
    fn draw_arcs(&mut self, t: f32, cx: &mut Context<Self>) {
        let many = self.routes.len() > 20;
        let colour = |r, g, b| pack_color(MapColour { r, g, b, a: if many { 0.6 } else { 0.95 } });
        let wait = (0.9 / self.routes.len().max(1) as f32).min(0.18);
        let (mut air, mut ground) = (vec![], vec![]);
        for (i, r) in self.routes.iter().enumerate() {
            let part = ease((t - i as f32 * wait) / 1.) as f64;
            if part < 0.01 { continue }
            let to = along(r.from, r.to, part);
            let arc = ArcInstance { source: [r.from.0 as f32, r.from.1 as f32], target: [to.0 as f32, to.1 as f32], source_color: colour(0.15, 0.39, 0.92),
                target_color: if r.air { colour(1., 0.54, 0.) } else { colour(0.1, 0.65, 0.5) }, width_px: if many { 1.6 } else { 3. }, filter: f32::NAN };
            if r.air { air.push(arc) } else { ground.push(arc) }
        }
        self.map.update(cx, |m, cx| {
            m.set_arc_layer("flights", Arc::new(ArcSet::new(air)), ArcStyle { height: 0.14, ..Default::default() }, cx);
            m.set_arc_layer("ground", Arc::new(ArcSet::new(ground)), ArcStyle { height: 0., ..Default::default() }, cx);
            cx.notify();
        });
    }

    fn switch_style(&mut self, cx: &mut Context<Self>) {
        if self.reveal.is_some_and(|r| !r.1) { return }
        self.dark = !self.dark;
        self.reveal = Some((Instant::now(), false));
        cx.notify();
    }

    fn load_style(&mut self, cx: &mut Context<Self>) {
        let b = load(self.dark, &self.cache);
        self.map.update(cx, |m, cx| { m.set_style(b.style); cx.notify() });
        if let Some(s) = b.sprite { basemaps::spawn_sprites(self.map.downgrade(), s, None, self.runtime.clone(), cx) }
        self.labels(cx);
    }

    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let gap = (now - self.last).as_secs_f32();
        self.last = now;
        let still = cx.reduce_motion();
        if !self.began {
            self.began = true;
            window.focus(&self.focus, cx);
            let p = self.marks(window);
            self.map.update(cx, |m, _| m.set_camera(p.lon, p.lat, p.zoom));
            self.pins_at = vec![None; self.pins.len()];
            for i in 0..self.pins.len() { self.springs.put(Kind::Pin, i, 0.) }
            self.labels(cx);
            self.arcs = Some(now + Duration::from_millis(500));
        }
        let mut moving = self.springs.step(gap.min(0.034), still);
        if let Some((f, start)) = &self.flight {
            let (p, done) = f.at(if still { f64::MAX } else { start.elapsed().as_secs_f64() });
            self.map.update(cx, |m, cx| {
                m.jump_to(CameraTarget { center: Some((p.lon, p.lat)), zoom: Some(p.zoom), pitch: Some(p.pitch), bearing: Some(p.bearing), ..Default::default() });
                cx.notify();
            });
            if done {
                self.flight = None;
                self.pulse = (self.pins.len() == 1 && self.pins[0].chosen).then_some((0, now));
            }
            moving = true;
        }
        if let Some(start) = self.arcs {
            let t = now.saturating_duration_since(start).as_secs_f32();
            self.draw_arcs(if still { 9. } else { t }, cx);
            if t > 2. || still { self.arcs = None }
            moving = true;
        }
        if let Some((start, covered)) = self.reveal {
            let t = start.elapsed().as_secs_f32();
            if !covered && (t > 0.38 || still) { self.load_style(cx); self.reveal = Some((now, true)) }
            if covered && t > 0.75 { self.reveal = None }
            moving = true;
        }
        if self.pulse.is_some_and(|p| p.1.elapsed().as_secs_f32() > 3.6) { self.pulse = None }
        if self.ripple.is_some_and(|r| r.2.elapsed().as_secs_f32() > 0.55) { self.ripple = None }
        // A finger held on a row, then lifted, reports nothing: let go of it here.
        if window.last_input_was_touch() && self.press.is_some_and(|p| p.1.elapsed().as_secs_f32() > 0.7) { self.press = None }
        moving |= self.pulse.is_some() || self.ripple.is_some() || (self.press.is_some() && window.last_input_was_touch()) || self.entered.elapsed().as_secs_f32() < 1.3;
        if moving { window.request_animation_frame() }
        // Everything rests when nothing moves, so only frames that follow each other count.
        if gap < 0.25 { self.times.push(gap) }
        if self.times.iter().sum::<f32>() > 1. {
            let slow = self.times.iter().copied().fold(0., f32::max);
            let rate = format!("{:.0} fps, slowest {:.0} ms", self.times.len() as f32 / self.times.iter().sum::<f32>(), slow * 1000.);
            log::info!("{rate}");
            if let Some(s) = self.script { eprintln!("{:4.1} s: {rate}", s.elapsed().as_secs_f32()) }
            self.times.clear();
        }
    }

    /// 1 when pointed at, -1 when held down.
    fn level(&mut self, id: usize) -> f32 {
        let to = if self.press.is_some_and(|p| p.0 == id) { -1. } else if self.hover == Some(id) { 1. } else { 0. };
        self.springs.to(Kind::Level, id, to)
    }

    /// Turns a finger into the mouse drag the map understands.
    fn finger(&mut self, e: &TouchDragEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mouse = match e.phase {
            TouchPhase::Started => {
                self.flight = None;
                let again = self.taps.down(e.position, Instant::now());
                self.finger_down = Some(e.position);
                PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: e.position, modifiers: Default::default(), click_count: if again { 2 } else { 1 }, first_mouse: false })
            }
            TouchPhase::Moved if self.finger_down.is_none() || self.pinching => return,
            TouchPhase::Moved => PlatformInput::MouseMove(MouseMoveEvent { position: e.position, pressed_button: Some(MouseButton::Left), modifiers: Default::default() }),
            _ => {
                let Some(from) = self.finger_down.take() else { return };
                self.taps.up(e.phase, from, e.position, Instant::now());
                self.ignore_up = e.phase == TouchPhase::Cancelled;
                PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: e.position, modifiers: Default::default(), click_count: 1 })
            }
        };
        // Not from inside this event: GPUI has the listeners in its hands until it ends.
        window.defer(cx, move |window, cx| { window.dispatch_event(mouse, cx); });
    }

    /// Two fingers. True when this took the gesture, false to leave the zoom to the map.
    fn pinch(&mut self, e: &PinchEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        (self.flight, self.press) = (None, None);
        self.pinching = matches!(e.phase, TouchPhase::Started | TouchPhase::Moved);
        if let Some(position) = self.finger_down.take() {
            self.ignore_up = true;
            let up = PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position, modifiers: Default::default(), click_count: 1 });
            window.defer(cx, move |window, cx| { window.dispatch_event(up, cx); });
        }
        #[cfg(target_os = "android")]
        let fingers = gpui_mobile::fingers::down();
        #[cfg(not(target_os = "android"))]
        let fingers: Vec<(f32, f32)> = Vec::new();
        let ms = self.clock.elapsed().as_secs_f64() * 1000.;
        let intents = match fingers[..] {
            [a, b, ..] if self.pinching => self.two.moved([a, b], ms),
            _ if !self.pinching => self.two.ended(ms),
            _ => return false,
        };
        if intents.is_empty() { return cfg!(target_os = "android") }
        self.map.update(cx, |m, cx| { m.apply_gesture(intents); cx.notify() });
        cx.notify();
        true
    }

    fn pin_near(&self, at: Point<Pixels>) -> Option<usize> {
        self.pins_at.iter().enumerate().filter_map(|(i, p)| Some((i, ((*p)? - at).magnitude()))).filter(|p| p.1 < 22.)
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0)
    }

    /// Plays a fixed tour, to measure and photograph it.
    fn play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(start), Ok(d)) = (self.script, &self.data) else { return };
        window.request_animation_frame();
        let t = start.elapsed().as_secs_f32();
        let Some(trip) = d.trips_of(ME).into_iter().max_by_key(|t| t.items.len()) else { return };
        let item = |shape| trip.items.iter().find(|i| d.get(i).is_some_and(|r| d.shape(r) == shape && (shape != Shape::Stay || d.ends_at(r).0.is_some()))).cloned().unwrap_or_default();
        let friend = d.people.iter().find(|p| *p != ME && *p != UNNAMED).cloned().unwrap_or_default();
        let tour = [(0., Page::Trips), (5., Page::Trip(trip.id.clone())), (10., Page::Item(item(Shape::Journey))), (15., Page::Item(item(Shape::Stay))), (21., Page::People), (25., Page::Person(friend)), (30., Page::Trips)];
        let want = tour.into_iter().rfind(|w| w.0 <= t).unwrap().1;
        if (t > 30.) != self.dark { self.switch_style(cx) }
        self.go(want, window, cx);
        if t > 35. { cx.quit() }
    }

    // The panel.

    /// Something that can be pressed. The `n`-th on the page comes in after the ones above it.
    fn row(&mut self, n: usize, go: Page, look: Look, inside: impl IntoElement, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&go);
        self.press_row(n, id, look, inside, cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx)), cx)
    }
    fn press_row(&mut self, n: usize, id: usize, look: Look, inside: impl IntoElement, on: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let level = self.level(id);
        let grow = 2. * level;
        self.come(n, div().relative().child(
            div().id(id).relative().left(px(-grow)).top(px(-grow.max(0.))).mr(px(-2. * grow)).rounded(px(14.)).border_1().border_color(mix_h(look.line, rgba(ORANGE).into(), 0.7 * level.max(0.)))
                .bg(look.card).shadow(shade(level - 0.6, look.night)).overflow_hidden()
                .child(touchable(id, cx.entity(), 13., look.wave)).child(div().relative().child(inside)).on_click(on)))
    }
    fn come(&self, n: usize, what: Div) -> AnyElement {
        let t = ease_out((self.entered.elapsed().as_secs_f32() - n.min(16) as f32 * 0.03) / 0.34);
        what.relative().top(px(18. * (1. - t))).opacity(t).into_any_element()
    }
    fn heading(&self, n: usize, text: impl Into<SharedString>, look: Look) -> AnyElement {
        self.come(n, div().pt_3().px_1().text_sm().font_weight(FontWeight::BOLD).text_color(look.soft).child(text.into()))
    }

    fn mark(&self, item: &str, look: Look) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let Some(r) = d.get(item) else { return div().into_any_element() };
        let tile = div().flex_none().size(px(38.)).rounded(px(10.)).flex().items_center().justify_center().overflow_hidden();
        match d.logo(r) {
            Some(p) => tile.bg(white()).child(img(p).size(px(32.)).object_fit(ObjectFit::Contain)).into_any_element(),
            None => tile.bg(mix(0x2563eb18, 0x6b9bff2c, look.night)).child(icon(icons::of(r.kind()), 20., mix(BLUE, 0x8db4ffff, look.night))).into_any_element(),
        }
    }

    fn trip_row(&mut self, n: usize, trip: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let Some(t) = d.trip(trip) else { return div().into_any_element() };
        let with: Vec<_> = t.people.iter().filter(|p| *p != ME && *p != UNNAMED).map(|p| d.person(p).split(' ').next().unwrap_or_default().to_string()).collect();
        let first = t.items.first().cloned().unwrap_or_default();
        let sub = [d.contents(t), if with.is_empty() { String::new() } else { format!("with {}", with.join(", ")) }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let inside = div().p_3().flex().items_center().gap_3().child(match &t.picture { Some(p) => img(p.clone()).flex_none().size(px(38.)).rounded(px(10.)).object_fit(ObjectFit::Cover).into_any_element(), None => self.mark(&first, look) })
            .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(t.name.clone())).child(div().text_xs().text_color(look.soft).truncate().child(sub)))
            .child(div().flex_none().text_xs().text_color(look.soft).child(short(t)));
        let go = Page::Trip(t.id.clone());
        self.row(n, go, look, inside, cx)
    }

    fn trips_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let mine: Vec<(String, Option<Date>, Option<Date>)> = d.trips_of(ME).iter().map(|t| (t.id.clone(), t.start, t.end)).collect();
        let mut out = vec![];
        if mine.is_empty() { return vec![div().p_6().text_color(look.soft).child("No trips yet.").into_any_element()] }
        let next = mine.iter().rev().find(|t| t.2.or(t.1).is_some_and(|e| e >= self.today)).map(|t| t.0.clone());
        if let Some(t) = next.as_ref().and_then(|t| d.trip(t)) {
            let start = t.items.iter().find_map(|i| { let r = d.get(i)?; Some(format!("{} · {}", time(d.begins(r)?.local), d.title(r))) }).unwrap_or_default();
            let (tag, name, dates, pic) = (when(t, self.today).unwrap_or_default(), t.name.clone(), span(t.start, t.end), t.picture.clone());
            let inside = div().relative().h(px(170.)).rounded(px(13.)).bg(linear_gradient(135., linear_color_stop(rgb(0x1e40af), 0.), linear_color_stop(rgb(0x0ea5e9), 1.)))
                .children(pic.map(|p| img(p).absolute().size_full().rounded(px(13.)).object_fit(ObjectFit::Cover)))
                .child(div().absolute().size_full().rounded(px(13.)).bg(linear_gradient(180., linear_color_stop(hsla(0., 0., 0., 0.), 0.2), linear_color_stop(hsla(0., 0., 0., 0.55), 1.))))
                .child(div().absolute().top_3().left_3().px_3().py_1().rounded_full().bg(rgba(ORANGE)).text_color(white()).text_xs().font_weight(FontWeight::BOLD).child(tag))
                .child(div().absolute().bottom_3().left_4().right_4().text_color(white()).child(div().text_2xl().font_weight(FontWeight::BOLD).truncate().child(name)).child(div().text_sm().child(dates)).child(div().text_sm().truncate().child(start)));
            out.push(self.row(0, Page::Trip(next.clone().unwrap()), look, inside, cx));
        }
        if let Some(c) = self.counts.get(ME) { out.push(self.come(1, numbers(c, look))) }
        let mut year = None;
        for (id, start, _) in mine {
            if Some(&id) == next.as_ref() { continue }
            let n = out.len();
            let y = start.map(|s| s.year());
            if y != year { year = y; out.push(self.heading(n, y.map_or("No date".into(), |y| y.to_string()), look)) }
            out.push(self.trip_row(n, &id, look, cx));
        }
        out
    }

    fn trip_page(&mut self, trip: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(t) = d.trip(trip) else { return vec![] };
        let people = t.people.iter().map(|p| if p == ME { "You".into() } else { d.person(p) }).collect::<Vec<_>>().join(", ");
        let mut days: Vec<(Option<Date>, Vec<(String, String, String, String)>)> = vec![];
        for i in &t.items {
            let Some(r) = d.get(i) else { continue };
            let begins = d.begins(r).map(|m| m.local);
            let row = (i.clone(), begins.map(time).unwrap_or_default(), d.title(r), d.subtitle(r));
            let day = begins.map(|b| b.date());
            match days.last_mut() { Some(l) if l.0 == day => l.1.push(row), _ => days.push((day, vec![row])) }
        }
        let (picture, dates, guessed, start) = (t.picture.clone(), span(t.start, t.end), t.guessed, t.start);
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 150.)))
            .child(div().px_1().text_color(look.soft).text_sm().child(dates).child(div().flex().items_center().gap_1().child(icon("person", 14., look.soft)).child(people))
                .when(guessed, |e| e.child(div().text_xs().child("Put together from your flights")))))];
        for (day, rows) in days {
            let n = out.len();
            let title = day.map_or("No date".to_string(), |x| match start.and_then(|s| x.since(s).ok()) { Some(s) if s.get_days() >= 0 => format!("{} · day {}", x.strftime("%A %-d %B"), s.get_days() + 1), _ => x.strftime("%A %-d %B").to_string() });
            out.push(self.heading(n, title, look));
            for (id, time, title, sub) in rows {
                let inside = div().p_3().flex().items_center().gap_3().child(self.mark(&id, look))
                    .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(title)).child(div().text_xs().text_color(look.soft).truncate().child(sub)))
                    .child(div().flex_none().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(time));
                out.push(self.row(n + 1, Page::Item(id), look, inside, cx));
            }
        }
        out
    }

    fn item_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let booking = r.text("booking").and_then(|b| d.get(b));
        let journey = d.shape(r) == Shape::Journey;
        // Now first: what one looks for at the counter.
        let me = |k: &str| r.text(&format!("people/{ME}/{k}")).map(String::from);
        let chips: Vec<(&str, String)> = [("Seat", me("seat").or(r.text("seats").map(Into::into))), ("Coach", me("coach")), ("Terminal", r.text("from_terminal").map(Into::into)), ("Gate", r.text("from_gate").map(Into::into)), ("Room", r.text("room").map(Into::into)),
            ("Booking code", booking.and_then(|b| b.text("code").or(b.text("reference"))).map(Into::into))].into_iter().filter_map(|(k, v)| Some((k, v?))).collect();
        let end = |f: &str, t: Option<tripview_core::Moment>| {
            let place = r.text(f).or(r.text("place"));
            let (big, small) = match place.and_then(|p| d.code(p)) { Some(c) if journey => (c.to_string(), place.map(|p| d.town(p)).unwrap_or_default()), _ => (t.as_ref().map(|t| time(t.local)).unwrap_or_default(), if journey { place.map(|p| d.town(p)).unwrap_or_default() } else if f == "from" { "Check-in".into() } else { "Check-out".into() }) };
            let hour = if big.contains(':') { None } else { t.as_ref().map(|t| time(t.local)) };
            div().flex_1().min_w_0().child(div().text_3xl().font_weight(FontWeight::BOLD).child(big)).child(div().text_sm().text_color(look.soft).child(small))
                .children(hour.map(|h| div().text_xl().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(h))).children(t.map(|t| div().text_xs().text_color(look.soft).child(date(t.local.date()))))
        };
        let took = if journey { d.minutes(r).map(|m| format!("{} h {:02}", m / 60, m % 60)) } else { None };
        let picture = r.text("picture").and_then(|p| d.path(p));
        let address = r.text("place").and_then(|p| d.get(p)).and_then(|p| p.text("address")).map(String::from);
        let head = card(look).child(div().flex().items_start().gap_2().child(end("from", d.begins(r)))
                .child(div().flex_none().pt_2().flex().flex_col().items_center().gap_1().child(div().child(icon(icons::of(r.kind()), 24., rgba(BLUE).into()))).children(took.map(|t| div().text_xs().text_color(look.soft).child(t))))
                .child(end("to", d.ends(r)).text_right()))
            .children(address.map(|a| div().pt_2().text_sm().child(a)))
            .when(!chips.is_empty(), |e| e.child(div().pt_3().flex().flex_wrap().gap_2().children(chips.into_iter().map(|(k, v)| div().px_3().py_1().rounded(px(10.)).bg(mix(0x2563eb14, 0x6b9bff26, look.night)).child(div().text_xs().text_color(look.soft).child(k)).child(div().font_weight(FontWeight::BOLD).child(v))))));
        let (sections, papers) = (d.sections(r), d.papers(r));
        let more: Vec<_> = booking.map(|b| d.sections(b)).unwrap_or_default().into_iter().map(|mut s| { if s.name == "More" { s.name = "Booking, more".into() } s }).collect();
        let place = if journey { vec![] } else { r.text("place").and_then(|p| d.get(p)).map(|p| d.sections(p)).unwrap_or_default() };
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 170.))).child(head))];
        if !papers.is_empty() {
            out.push(self.heading(1, "Documents", look));
            for (id, name) in papers {
                let n = out.len();
                let inside = div().p_3().flex().items_center().gap_3().child(icon("file", 18., rgba(BLUE).into())).child(div().flex_1().min_w_0().truncate().text_sm().child(name));
                out.push(self.press_row(n, id_of(&Button::Paper(id.clone())), look, inside, cx.listener(move |a, _, _, cx| if let Ok(d) = &a.data { match d.open(&id) { Ok(Some(p)) => cx.open_with_system(&p), Ok(None) => log::warn!("{id} is not on this device"), Err(e) => log::error!("{e:#}") } }), cx));
            }
        }
        for s in sections.into_iter().chain(place).chain(more) { let n = out.len(); out.push(self.heading(n, s.name.clone(), look)); let c = self.facts(s.lines, look, cx); out.push(self.come(n, c)) }
        out
    }

    /// Fields, each with who said it. A source that disagrees has its say below.
    fn facts(&mut self, lines: Vec<crate::data::Line>, look: Look, cx: &mut Context<Self>) -> Div {
        let mut out = card(look).py_1();
        for (i, l) in lines.into_iter().enumerate() {
            let long = l.value.chars().count() > 46;
            let mut value = div().min_w_0().text_sm().child(l.value.clone());
            if !long { value = value.flex_1().text_right() }
            if l.link.is_some() { value = value.text_color(mix(BLUE, 0x8db4ffff, look.night)) }
            let names = div().flex_none().max_w(px(170.)).child(div().text_sm().text_color(look.soft).child(l.name)).when(!l.source.is_empty(), |e| e.child(div().text_xs().text_color(look.soft.opacity(0.7)).child(l.source)));
            let row = div().py_2().when(i > 0, |e| e.border_t_1().border_color(look.line)).child(div().flex().gap_3().when(long, |e| e.flex_col().gap_1()).child(names).child(value))
                .children(l.others.into_iter().map(|(who, what)| div().text_xs().text_right().text_color(rgba(ORANGE)).child(format!("{who} says {what}"))));
            out = out.child(match l.link { Some(u) => row.id(id_of(&Button::Link(u.clone()))).cursor_pointer().on_click(cx.listener(move |_, _, _, cx| cx.open_url(&u))).into_any_element(), None => row.into_any_element() });
        }
        out
    }

    fn people_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let others = |t: &&Trip| t.people.iter().any(|p| p != ME) || t.owner != ME;
        let soon: Vec<String> = d.trips.iter().rev().filter(others).filter(|t| t.end.or(t.start).is_some_and(|e| e >= self.today)).take(5).map(|t| t.id.clone()).collect();
        let people: Vec<_> = d.people.iter().filter(|p| *p != ME).map(|p| {
            let trips = d.trips_of(p); let both = trips.iter().filter(|t| t.owner == ME || t.people.iter().any(|x| x == ME)).count();
            (p.clone(), d.person(p), format!("{} trip{}{}", trips.len(), if trips.len() == 1 { "" } else { "s" }, if both > 0 { format!(" · {both} together") } else { String::new() }))
        }).collect();
        let mut out = vec![self.heading(0, "Travelling now and next", look)];
        if soon.is_empty() { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child("Nobody has a trip coming up."))) }
        for t in soon { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        out.push(self.heading(2, "People", look));
        for (id, name, sub) in people {
            let n = out.len();
            let inside = div().p_3().flex().items_center().gap_3().child(face(&id, &name, 38.)).child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(name)).child(div().text_xs().text_color(look.soft).child(sub)));
            out.push(self.row(n, Page::Person(id), look, inside, cx));
        }
        out
    }

    fn person_page(&mut self, person: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let (together, alone): (Vec<_>, Vec<_>) = d.trips_of(person).into_iter().partition(|t| t.owner == ME || t.people.iter().any(|p| p == ME));
        let (together, alone): (Vec<_>, Vec<_>) = (together.iter().map(|t| t.id.clone()).collect(), alone.iter().map(|t| t.id.clone()).collect());
        let sections = d.get(person).map(|r| d.sections(r)).unwrap_or_default();
        let mut out = vec![self.come(0, div().flex().justify_center().py_2().child(face(person, &d.person(person), 72.)))];
        if person == UNNAMED { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child("Flights byAir marks as a friend's, without saying whose."))) }
        if let Some(c) = self.counts.get(person) { out.push(self.come(1, numbers(c, look))) }
        for (title, trips) in [("Together", together), (if person == UNNAMED { "Their trips" } else { "Without you" }, alone)] {
            if trips.is_empty() { continue }
            let n = out.len(); out.push(self.heading(n, title, look));
            for t in trips { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        }
        for s in sections { let n = out.len(); out.push(self.heading(n, s.name.clone(), look)); let c = self.facts(s.lines, look, cx); out.push(self.come(n, c)) }
        out
    }
}

fn mix_h(a: Hsla, b: Hsla, t: f32) -> Hsla { if t <= 0. { a } else { let (a, b): (Rgba, Rgba) = (a.into(), b.into()); let m = |x: f32, y: f32| x + (y - x) * t.min(1.); Rgba { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) }.into() } }
/// A picture as wide as the panel. It keeps to its height, whatever its own shape.
fn photo(path: PathBuf, height: f32) -> Div { div().relative().w_full().h(px(height)).mb_3().child(img(path).absolute().size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)) }
fn card(look: Look) -> Div { div().p_3().rounded(px(14.)).border_1().border_color(look.line).bg(look.card) }
fn short(t: &Trip) -> String { match (t.start, t.end) { (Some(a), Some(b)) if a != b => if a.month() == b.month() { format!("{} – {}", a.day(), b.strftime("%-d %b")) } else { format!("{} – {}", a.strftime("%-d %b"), b.strftime("%-d %b")) }, (Some(a), _) => a.strftime("%-d %b").to_string(), _ => String::new() } }
fn thousands(n: u64) -> String { let s = n.to_string(); s.bytes().enumerate().fold(String::new(), |mut o, (i, b)| { if i > 0 && (s.len() - i) % 3 == 0 { o.push(' ') } o.push(b as char); o }) }
fn numbers(c: &Count, look: Look) -> Div {
    let one = |n: String, what: &'static str| div().flex_1().flex().flex_col().items_center().child(div().font_weight(FontWeight::BOLD).child(n)).child(div().text_xs().text_color(look.soft).child(what));
    card(look).flex().child(one(c.trips.to_string(), "trips")).child(one(c.flights.to_string(), "flights")).child(one(thousands(c.km.round() as u64), "km flown")).child(one(c.airports.to_string(), "airports")).child(one(c.airlines.to_string(), "airlines"))
}
/// A coloured disc with the initials.
fn face(id: &str, name: &str, size: f32) -> Div {
    let hue = (id_of(&id.to_string()) % 360) as f32 / 360.;
    let letters: String = if id == UNNAMED { "?".into() } else { name.split(' ').filter_map(|w| w.chars().next()).take(2).collect() };
    div().flex_none().size(px(size)).rounded_full().bg(hsla(hue, 0.55, 0.45, 1.)).flex().items_center().justify_center().text_color(white()).text_size(px(size * 0.38)).font_weight(FontWeight::BOLD).child(letters)
}

/// Space taken by the status and navigation bars: top, bottom.
fn insets() -> [Pixels; 2] {
    #[cfg(target_os = "android")]
    if let Some(w) = gpui_mobile::android::jni::platform().and_then(|p| p.primary_window()) {
        let i = w.safe_area_insets_logical();
        return [px(i.top), px(i.bottom)];
    }
    [px(0.); 2]
}

/// Lies over something that can be pressed: tells the app about the pointer, and paints
/// the wave that spreads from where it was pressed.
fn touchable(id: usize, app: Entity<App_>, radius: f32, wave: Hsla) -> impl IntoElement {
    canvas(|bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal), move |bounds, hitbox, window, cx| {
        if let Some((_, from, start)) = app.read(cx).ripple.filter(|r| r.0 == id) {
            let t = start.elapsed().as_secs_f32() / 0.55;
            let (g, from) = (ease_out(t), bounds.origin + from);
            // From a spot under the pointer to the whole of it, never past its corners.
            let edge = |a: Pixels, b: Pixels| a + (b - a) * g;
            let area = Bounds::from_corners(point(edge(from.x, bounds.left()), edge(from.y, bounds.top())), point(edge(from.x, bounds.right()), edge(from.y, bounds.bottom())));
            let round = (f32::from(area.size.width.min(area.size.height)) / 2.).min(radius + (1. - g) * 60.);
            window.paint_quad(fill(area, wave.opacity(1. - ease(t))).corner_radii(px(round)));
        }
        let on = |app: &Entity<App_>| app.clone();
        window.on_mouse_event({ let (app, hitbox) = (on(&app), hitbox.clone()); move |e: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || e.pressed_button.is_some() { return }
            let over = hitbox.is_hovered(window);
            app.update(cx, |a, cx| if !a.hover_pin && over != (a.hover == Some(id)) { a.hover = over.then_some(id); cx.notify() });
        }});
        window.on_mouse_event({ let (app, hitbox) = (on(&app), hitbox.clone()); move |e: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !hitbox.is_hovered(window) { return }
            app.update(cx, |a, cx| { (a.press, a.ripple) = (Some((id, Instant::now())), Some((id, e.position - bounds.origin, Instant::now()))); cx.notify() });
        }});
        window.on_mouse_event({ let (app, hitbox) = (on(&app), hitbox.clone()); move |_: &TouchDragEvent, phase, window, cx| {
            // A finger that lands on it. Not claimed, so that it can still scroll the cards.
            if phase != DispatchPhase::Bubble || !hitbox.is_hovered(window) { return }
            app.update(cx, |a, cx| { a.press = Some((id, Instant::now())); cx.notify() });
        }});
        window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
    }).absolute().top_0().left_0().size_full()
}

/// The map's own layer: pins, the style change, and what the pointer does out there.
fn over_map(app: Entity<App_>, corner: Point<Pixels>) -> impl IntoElement {
    canvas(|bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal), move |bounds, hitbox, window, cx| {
        // Painted after the map, so its camera is the one on the screen.
        let places: Vec<_> = app.read(cx).pins.iter().map(|p| p.at).collect();
        let projector = app.read(cx).map.read(cx).screen_projector();
        let at: Vec<_> = places.iter().map(|p| projector.project(p.0, p.1).map(|(x, y)| bounds.origin + point(px(x), px(y)))).collect();
        let looks: Vec<_> = app.update(cx, |a, _| {
            (a.pins_at, a.area) = (at.clone(), bounds);
            let since = a.entered.elapsed().as_secs_f32();
            (0..at.len()).map(|i| {
                let come = a.springs.to(Kind::Pin, i, if since > 0.25 + i as f32 * (0.8 / at.len() as f32).min(0.07) { 1. } else { 0. });
                let level = a.level(id_of(&a.pins[i].go));
                let chosen = a.springs.to(Kind::Selected, i, if a.pins[i].chosen { 1. } else { 0. });
                (come, level, chosen, a.pulse.filter(|p| p.0 == i).map(|p| p.1.elapsed().as_secs_f32()))
            }).collect()
        });
        let at_many = at.len() > 20;
        for (at, (come, level, chosen, pulse)) in at.iter().zip(looks) {
            let Some(at) = *at else { continue };
            if let Some(t) = pulse {
                for wave in 0..2 {
                    let p = t / 1.2 - wave as f32 * 0.5;
                    if p > 0. && t < 3.6 { let p = p.fract(); dot(window, at, 10. + 34. * ease_out(p), mix(ORANGE, ORANGE, 0.).opacity(0.35 * (1. - p))) }
                }
            }
            let r = (if at_many { 6.5 } else { 8.5 } + 2.5 * chosen + 3. * level) * come.max(0.);
            let at = at - point(px(0.), px(26. * (1. - come).max(0.)));
            let edge = Bounds::new(at - point(px(r), px(r)), size(px(2. * r), px(2. * r)));
            if r > 1. { window.paint_drop_shadows(edge, Corners::all(px(r)), &[BoxShadow::new(px(0.), px(2. + 2. * level.max(0.)), hsla(0., 0., 0., 0.35)).blur_radius(px(6. + 5. * level.max(0.)))]) }
            dot(window, at, r, white());
            dot(window, at, r - if at_many { 2. } else { 2.8 }, mix(BLUE, ORANGE, chosen.max(level)));
        }
        let (reveal, dark) = { let a = app.read(cx); (a.reveal, a.dark) };
        if let Some((start, covered)) = reveal {
            let t = start.elapsed().as_secs_f32();
            let far = f32::from(bounds.size.width).hypot(f32::from(bounds.size.height));
            let (radius, alpha) = if covered { (far, 1. - ease((t - 0.2) / 0.5)) } else { (far * ease(t / 0.38), 1.) };
            dot(window, corner, radius, Hsla::from(rgb(if dark { 0x1b1f26 } else { 0xf8f4f0 })).opacity(alpha));
        }

        if app.read(cx).hover_pin { window.set_cursor_style(CursorStyle::PointingHand, &hitbox) }
        window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &TouchDragEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble { return }
            if e.phase == TouchPhase::Started {
                if !hitbox.is_hovered(window) { return }
                window.prevent_default(); // claims the finger
            }
            app.update(cx, |a, cx| a.finger(e, window, cx));
        }});
        window.on_mouse_event({ let app = app.clone(); move |e: &PinchEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && app.update(cx, |a, cx| a.pinch(e, window, cx)) { cx.stop_propagation() }
        }});
        window.on_mouse_event({ let app = app.clone(); move |_: &ScrollEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture { app.update(cx, |a, _| { a.press = None }) }
        }});
        window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || e.pressed_button.is_some() { return }
            let over = hitbox.is_hovered(window);
            app.update(cx, |a, cx| {
                let pin = a.pin_near(e.position).filter(|_| over).map(|i| id_of(&a.pins[i].go));
                if pin.is_some() && (pin != a.hover || !a.hover_pin) || pin.is_none() && a.hover_pin { (a.hover, a.hover_pin) = (pin, pin.is_some()); cx.notify() }
            });
        }});
        window.on_mouse_event({ let app = app.clone(); move |_: &MouseExitEvent, _, _, cx| app.update(cx, |a, cx| { a.hover = None; cx.notify() }) });
        window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || e.button != MouseButton::Left || !hitbox.is_hovered(window) { return }
            app.update(cx, |a, cx| {
                a.down_at = Some(e.position);
                if let Some(i) = a.pin_near(e.position) { a.press = Some((id_of(&a.pins[i].go), Instant::now())); cx.notify() }
            });
        }});
        window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture { return }
            app.update(cx, |a, cx| {
                a.press = None;
                let (from, ignore) = (a.down_at.take(), std::mem::take(&mut a.ignore_up));
                if from.is_some_and(|f| !ignore && (f - e.position).magnitude() < 8.) {
                    if let Some(i) = a.pin_near(e.position) { a.go(a.pins[i].go.clone(), window, cx) }
                }
                cx.notify();
            });
        });
    }).absolute().size_full()
}

impl Render for App_ {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.play(window, cx);
        self.step(window, cx);
        let [top, bottom] = insets();
        let app = cx.entity();
        let night = self.springs.to(Kind::Theme, 0, if self.dark { 1. } else { 0. });
        let look = Look { night, back: mix(0xf3f5f8ff, 0x12161dff, night), card: mix(0xffffffff, 0x1d2430ff, night), line: mix(0x00000014, 0xffffff1c, night), text: mix(0x18202bff, 0xf2f6ffff, night), soft: mix(0x5b6a7eff, 0xa3b1c6ff, night), wave: mix(0x2563eb30, 0xffffff28, night) };
        let page = self.page.clone();
        let rows = match &page { Page::Trips => self.trips_page(look, cx), Page::People => self.people_page(look, cx), Page::Trip(t) => self.trip_page(t, look, cx), Page::Item(i) => self.item_page(i, look, cx), Page::Person(p) => self.person_page(p, look, cx) };
        let title: SharedString = match (&page, &self.data) {
            (Page::Trip(t), Ok(d)) => d.trip(t).map_or(String::new(), |t| t.name.clone()), (Page::Item(i), Ok(d)) => d.get(i).map_or(String::new(), |r| d.title(r)), (Page::Person(p), Ok(d)) => d.person(p), _ => String::new(),
        }.into();
        let problem = self.data.as_ref().err().cloned();

        let round = |id: usize, level: f32| {
            let grow = 2. * level;
            div().id(id).absolute().top(px(-grow)).bottom(px(-grow)).left(px(-grow)).right(px(-grow)).rounded(px(21. + grow)).border_1().border_color(look.line)
                .bg(look.card).shadow(shade(level, night)).flex().items_center().justify_center().occlude().child(touchable(id, app.clone(), 21., look.wave))
        };
        let header = if matches!(page, Page::Trips | Page::People) {
            let mut tabs = vec![];
            for (i, (go, name)) in [(Page::Trips, "Trips"), (Page::People, "Friends and family")].into_iter().enumerate() {
                let (id, on) = (id_of(&(1, i)), page == go);
                let (lit, level) = (self.springs.to(Kind::Selected, 1000 + i, if on { 1. } else { 0. }), self.level(id));
                tabs.push(div().id(id).relative().flex_1().h(px(38.)).rounded(px(19.)).flex().items_center().justify_center().text_sm().font_weight(FontWeight::BOLD)
                    .bg(mix_h(look.card.opacity(0.), look.card, (lit + 0.4 * level.max(0.)).min(1.))).text_color(mix_h(look.soft, look.text, lit)).when(lit > 0.5, |e| e.shadow(shade(-0.4, night)))
                    .child(touchable(id, app.clone(), 19., look.wave)).child(div().relative().child(name)).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))));
            }
            div().p_1().rounded(px(23.)).bg(mix(0x0000000d, 0xffffff14, night)).flex().gap_1().children(tabs)
        } else {
            let id = id_of(&Button::Back);
            let level = self.level(id);
            div().h(px(46.)).flex().items_center().gap_3()
                .child(div().relative().flex_none().size(px(42.)).child(round(id, level).child(div().relative().left(px(-2. * level.max(0.) - 1.)).top(px(-2.)).text_2xl().child("‹")).on_click(cx.listener(|a, _, w, cx| a.back(w, cx)))))
                .child(div().flex_1().min_w_0().text_lg().font_weight(FontWeight::BOLD).truncate().child(title))
        };
        let panel = div().flex().flex_col().bg(look.back).pt(top)
            .child(div().flex_none().px_4().pt_3().pb_2().child(header))
            .child(div().id("rows").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).px_4().pb(bottom + px(24.))
                .children(problem.map(|p| card(look).child("Your trips could not be opened.").child(div().text_sm().text_color(look.soft).child(p))))
                .child(div().flex().flex_col().gap_2().children(rows)));

        let (style_id, compass_id) = (id_of(&Button::Style), id_of(&Button::Compass));
        let style = self.level(style_id);
        let cover = look.card;
        let sun = canvas(|_, _, _| (), move |b, _, window, _| {
            let (c, n) = (b.center(), night.clamp(0., 1.));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4 + style * 0.5 + n * 2.;
                dot(window, c + point(px(a.cos() * 9.5), px(a.sin() * 9.5)), 1.4 * (1. - n), rgba(ORANGE).into());
            }
            dot(window, c, 5. + 3.2 * n, mix(ORANGE, 0xf6e7b2ff, n));
            if n > 0.05 { dot(window, c + point(px(4.2 + 9. * (1. - n)), px(-3.2 - 9. * (1. - n))), 7. * n, cover) }
        }).size(px(24.));

        let pose = self.pose(cx);
        let edge = if self.flight.is_none() { 0.02 } else { 0.05 };
        let north = self.springs.to(Kind::Compass, 0, if pose.bearing.abs() > edge || pose.pitch > edge { 1. } else { 0. });
        let compass = self.level(compass_id);
        let map = self.map.clone();
        let needle = canvas(|_, _, _| (), move |b, _, window, cx| {
            let camera = *map.read(cx).camera();
            let (sin, cos) = (-camera.bearing).sin_cos();
            let flat = camera.pitch.cos().max(0.35);
            let at = |x: f32, y: f32| b.center() + point(px(x * cos - y * sin), px((x * sin + y * cos) * flat));
            let long = 13. + compass;
            for (tip, colour) in [(-long, 0xef4444ff), (long, 0x9aa7b8ff)] {
                let mut p = PathBuilder::fill();
                p.move_to(at(-4.6, 0.)); p.line_to(at(0., tip)); p.line_to(at(4.6, 0.)); p.close();
                if let Ok(p) = p.build() { window.paint_path(p, rgba(colour)) }
            }
            dot(window, b.center(), 1.8, white());
        }).size(px(30.));

        let beside = wide(window);
        let corner = point(window.viewport_size().width - px(37.), top + px(33.));
        let map = div().relative().overflow_hidden().flex_1().min_w_0().min_h_0()
            .on_mouse_down(MouseButton::Left, cx.listener(|a, _, _, _| a.flight = None))
            .on_scroll(cx.listener(|a, _, _, _| a.flight = None))
            .child(div().absolute().size_full().child(self.map.clone()))
            .child(over_map(app.clone(), corner))
            .child(div().absolute().top(top + px(12.)).right_4().size(px(42.)).child(round(style_id, style).child(sun).on_click(cx.listener(|a, _, _, cx| a.switch_style(cx)))))
            .when(north > 0.02, |d| d.child(div().absolute().top(top + px(68.) - px(14. * (1. - north))).right_4().size(px(42.)).opacity(north.clamp(0., 1.))
                .child(round(compass_id, compass).child(needle).on_click(cx.listener(|a, _, w, cx| a.face_north(w, cx))))));
        let root = div().size_full().flex().overflow_hidden().text_color(look.text).font_family("Inter").track_focus(&self.focus)
            .on_key_down(cx.listener(|a, e: &KeyDownEvent, w, cx| if e.keystroke.key == "escape" { a.back(w, cx) }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|a, _, w, cx| a.back(w, cx)));
        if beside { root.child(panel.flex_none().w(px(PANEL)).h_full()).child(map) } else { root.flex_col().child(map).child(panel.flex_none().w_full().h(relative(0.58))) }
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, thousands};
    use gpui::{px, size};
    #[test]
    fn a_view_holds_every_place_even_across_the_pacific() {
        let room = size(px(800.), px(700.));
        let p = fit(&[(9., 45.), (18., 59.)], room).unwrap();
        assert!((p.lon - 13.5).abs() < 1e-6 && (45. ..59.).contains(&p.lat) && (3.5..6.).contains(&p.zoom), "{p:?}");
        let p = fit(&[(140., 35.), (-120., 37.)], room).unwrap();
        assert!((p.lon.abs() - 170.).abs() < 1e-6, "{p:?}");
        assert!(fit(&[], room).is_none());
        assert_eq!(thousands(1234567), "1 234 567");
    }
}
