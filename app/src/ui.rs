use crate::{TRIPS, fly::{Flight, Pose, along}, motion::{Kind, Springs, ease, ease_out}, taps::Taps, two::TwoFingers};
use gpui::{prelude::*, *};
use gpui_maps::{
    basemaps::{self, Basemap},
    camera_control::CameraTarget,
    map_view::{ExtrusionOverrides, MapView},
    render::{arcs::{ArcInstance, ArcSet, ArcStyle, pack_color}, extrusion::ExtrusionLook},
    style::Rgba as MapColour,
    tile_source::disk_cache::DiskCache,
};
use serde_json::json;
use std::{path::PathBuf, sync::Arc, time::{Duration, Instant}};

// What can be pressed: trips from 0, stops from 10, and on the map their pins from 200.
const BACK: usize = 100;
const STYLE: usize = 101;
const COMPASS: usize = 102;
const PINS: usize = 200;
const CARD: (f32, f32, f32) = (172., 88., 10.); // width, height, gap
const ORANGE: u32 = 0xff8a00ff;
const BLUE: u32 = 0x2563ebff;

pub struct App_ {
    map: Entity<MapView>,
    runtime: tokio::runtime::Handle,
    cache: Option<PathBuf>,
    dark: bool,
    trip: Option<usize>,
    stop: Option<usize>,
    /// The trip whose cards are on screen: they leave before the next ones come.
    shown: Option<usize>,
    leaving: Option<Instant>,
    entered: Instant,
    flight: Option<(Flight, Instant)>,
    arcs: Option<Instant>,
    reveal: Option<(Instant, bool)>,
    pulse: Option<(usize, Instant)>,
    ripple: Option<(usize, Point<Pixels>, Instant)>,
    springs: Springs,
    hover: Option<usize>,
    press: Option<(usize, Instant)>,
    cards: ScrollHandle,
    slide_to: Option<Pixels>,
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
    rate: SharedString,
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

impl App_ {
    pub fn new(cache: Option<PathBuf>, runtime: tokio::runtime::Handle, cx: &mut Context<Self>) -> Self {
        let b = load(false, &cache);
        let map = cx.new(|_| {
            let mut m = MapView::new(5., 38., 1.2, 440., 780., b.style, b.source, runtime.clone());
            m.set_zoom_range(0.6, 19.5);
            m.set_skip_unchanged_frames(true); // a card can move without redrawing the map
            m.set_extrusion_overrides(ExtrusionOverrides { look: ExtrusionLook::ENHANCED, ..Default::default() });
            m
        });
        if let Some(s) = b.sprite { basemaps::spawn_sprites(map.downgrade(), s, None, runtime.clone(), cx) }
        let now = Instant::now();
        Self {
            map, runtime, cache, dark: false, trip: None, stop: None, shown: None, leaving: None, entered: now, flight: None,
            arcs: None, reveal: None, pulse: None, ripple: None, springs: Springs::default(), hover: None, press: None,
            cards: ScrollHandle::new(), slide_to: None, pins_at: Vec::new(), down_at: None, ignore_up: false, pinching: false,
            two: TwoFingers::default(), clock: now, finger_down: None, taps: Taps::default(), began: false, last: now,
            times: Vec::new(), rate: "".into(), script: std::env::var_os("TRIP_SCRIPT").map(|_| now),
        }
    }

    fn world(window: &Window) -> Pose {
        let s = window.viewport_size();
        let small = f32::from(s.width.min(s.height)) as f64;
        Pose { lon: 5., lat: 34., zoom: (small * 0.92 * std::f64::consts::PI / 512.).log2(), pitch: 0., bearing: 0. }
    }

    fn pose(&self, cx: &App) -> Pose {
        let c = self.map.read(cx).camera();
        Pose { lon: c.center_lon, lat: c.center_lat, zoom: c.zoom, pitch: c.pitch, bearing: c.bearing }
    }

    fn fly(&mut self, to: Pose, window: &Window, cx: &mut Context<Self>) {
        let s = window.viewport_size();
        self.flight = Some((Flight::new(self.pose(cx), to, f32::from(s.width.max(s.height)) as f64), Instant::now()));
        cx.notify();
    }

    fn show(&mut self, trip: Option<usize>, cx: &mut Context<Self>) {
        (self.trip, self.stop, self.pulse) = (trip, None, None);
        self.leaving = Some(Instant::now());
        self.pins(cx);
    }

    fn go_home(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.show(None, cx);
        self.arcs = Some(Instant::now() + Duration::from_millis(700));
        self.fly(Self::world(window), window, cx);
    }

    fn open_trip(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) {
        self.show(Some(i), cx);
        self.arcs = None;
        self.draw_arcs(0., cx);
        let (lon, lat, zoom) = TRIPS[i].view;
        self.fly(Pose { lon, lat, zoom, pitch: 0., bearing: 0. }, window, cx);
    }

    fn open_stop(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) {
        let Some(trip) = self.trip else { return };
        (self.stop, self.pulse) = (Some(i), None);
        self.labels(cx);
        let s = &TRIPS[trip].stops[i];
        let middle = 16. + i as f32 * (CARD.0 + CARD.2) + CARD.0 / 2.;
        self.slide_to = Some(px(f32::from(window.viewport_size().width) / 2. - middle));
        self.fly(Pose { lon: s.at.0, lat: s.at.1, zoom: if i == 0 { 14.6 } else { 16.6 }, pitch: 0.96, bearing: s.bearing.to_radians() }, window, cx);
    }

    fn press_pin(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) {
        if self.trip.is_some() { self.open_stop(i, window, cx) } else { self.open_trip(i, window, cx) }
    }

    fn face_north(&mut self, window: &Window, cx: &mut Context<Self>) {
        let to = Pose { pitch: 0., bearing: 0., ..self.pose(cx) };
        self.fly(to, window, cx);
    }

    fn places(&self) -> Vec<((f64, f64), &'static str)> {
        match self.trip {
            None => TRIPS.iter().map(|t| (t.stops[0].at, t.city)).collect(),
            Some(t) => TRIPS[t].stops.iter().map(|s| (s.at, s.name)).collect(),
        }
    }

    /// New pins drop in one after another.
    fn pins(&mut self, cx: &mut Context<Self>) {
        let places = self.places();
        self.pins_at = vec![None; places.len()];
        for i in 0..places.len() { self.springs.put(Kind::Pin, i, 0.) }
        self.entered = Instant::now();
        self.labels(cx);
    }

    /// The names under the pins, which the map keeps clear of its own.
    fn labels(&mut self, cx: &mut Context<Self>) {
        let (ink, halo) = if self.dark { ("#ffffff", "#10151c") } else { ("#1b2430", "#ffffff") };
        let features: Vec<_> = self.places().into_iter().enumerate().map(|(i, (at, name))| {
            let on = self.stop == Some(i);
            json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": [at.0, at.1] },
                "properties": { "circle-radius": 1, "circle-opacity": 0, "text-field": name, "text-size": if on { 17 } else { 13 },
                    "text-color": ink, "text-halo-color": halo, "text-halo-width": 1.8, "text-anchor": "top", "text-offset": [0, 1.0] } })
        }).collect();
        let labels = json!({ "type": "FeatureCollection", "features": features }).to_string();
        self.map.update(cx, |m, cx| {
            if let Err(e) = m.set_source("pins", &labels, cx) { log::error!("pins: {e}") }
            cx.notify();
        });
    }

    /// The flights, drawn as far as `t` seconds into their animation.
    fn draw_arcs(&mut self, t: f32, cx: &mut Context<Self>) {
        let colour = |r, g, b| pack_color(MapColour { r, g, b, a: 0.95 });
        let arcs = TRIPS.iter().enumerate().filter_map(|(i, trip)| {
            let part = ease((t - i as f32 * 0.18) / 1.1) as f64;
            if self.trip.is_some() || part < 0.01 { return None }
            let to = along(trip.home, trip.stops[0].at, part);
            Some(ArcInstance { source: [trip.home.0 as f32, trip.home.1 as f32], target: [to.0 as f32, to.1 as f32],
                source_color: colour(0.15, 0.39, 0.92), target_color: colour(1., 0.54, 0.), width_px: 3., filter: f32::NAN })
        }).collect();
        self.map.update(cx, |m, cx| {
            m.set_arc_layer("flights", Arc::new(ArcSet::new(arcs)), ArcStyle { height: 0.14, ..Default::default() }, cx);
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
            let p = Self::world(window);
            self.map.update(cx, |m, _| m.set_camera(p.lon, p.lat, p.zoom));
            self.pins(cx);
            for i in 0..TRIPS.len() { self.springs.put(Kind::Enter, i, 1.) }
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
                self.pulse = self.stop.map(|s| (s, now));
            }
            moving = true;
        }
        if let Some(start) = self.arcs {
            let t = now.saturating_duration_since(start).as_secs_f32();
            self.draw_arcs(if still { 9. } else { t }, cx);
            if t > 1.6 || still { self.arcs = None }
            moving = true;
        }
        if let Some((start, covered)) = self.reveal {
            let t = start.elapsed().as_secs_f32();
            if !covered && (t > 0.38 || still) { self.load_style(cx); self.reveal = Some((now, true)) }
            if covered && t > 0.75 { self.reveal = None }
            moving = true;
        }
        if let Some(start) = self.leaving {
            if start.elapsed().as_secs_f32() > 0.16 || still {
                (self.leaving, self.shown, self.entered, self.slide_to) = (None, self.trip, now, None);
                self.cards.set_offset(point(px(0.), px(0.)));
                for i in 0..self.places().len() { self.springs.put(Kind::Enter, i, 1.) }
            }
            moving = true;
        }
        if let Some(to) = self.slide_to {
            let to = to.clamp(-self.cards.max_offset().x.abs(), px(0.));
            let at = self.cards.offset();
            let left = f32::from(to - at.x);
            let x = if left.abs() < 0.5 || still { self.slide_to = None; to } else { at.x + px(left * (1. - (-11. * gap.min(0.034)).exp())) };
            self.cards.set_offset(point(x, at.y));
            moving = true;
        }
        if self.pulse.is_some_and(|p| p.1.elapsed().as_secs_f32() > 3.6) { self.pulse = None }
        if self.ripple.is_some_and(|r| r.2.elapsed().as_secs_f32() > 0.55) { self.ripple = None }
        // A finger held on a card, then lifted, reports nothing: let go of it here.
        if window.last_input_was_touch() && self.press.is_some_and(|p| p.1.elapsed().as_secs_f32() > 0.7) { self.press = None }
        moving |= self.pulse.is_some() || self.ripple.is_some() || (self.press.is_some() && window.last_input_was_touch())
            || self.entered.elapsed().as_secs_f32() < 1.;
        if moving { window.request_animation_frame() }
        // Everything rests when nothing moves, so only frames that follow each other count.
        if gap < 0.25 { self.times.push(gap) }
        if self.times.iter().sum::<f32>() > 1. {
            let slow = self.times.iter().copied().fold(0., f32::max);
            self.rate = format!("{:.0} fps · slowest {:.0} ms", self.times.len() as f32 / self.times.iter().sum::<f32>(), slow * 1000.).into();
            log::info!("{}", self.rate);
            if self.script.is_some() { eprintln!("{} trip={:?} stop={:?} zoom={:.1}", self.rate, self.trip, self.stop, self.map.read(cx).camera().zoom) }
            self.times.clear();
        }
    }

    /// 1 when pointed at, -1 when held down. A card and its pin answer together.
    fn level(&mut self, id: usize, twin: Option<usize>) -> f32 {
        let is = |x: Option<usize>| x.is_some() && (x == Some(id) || x == twin);
        let to = if is(self.press.map(|p| p.0)) { -1. } else if is(self.hover) { 1. } else { 0. };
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
        let Some(start) = self.script else { return };
        window.request_animation_frame();
        let t = start.elapsed().as_secs_f32();
        let tour = [(0., None, None, false), (5., Some(0), None, false), (9., Some(0), Some(1), false), (14., Some(2), None, false), (19., Some(2), Some(2), false), (24., Some(2), Some(2), true), (28., Some(1), None, true), (33., Some(1), Some(3), true)];
        let want = tour.into_iter().rfind(|w| w.0 <= t).unwrap();
        if want.3 != self.dark { self.switch_style(cx) }
        if want.1 != self.trip { if let Some(i) = want.1 { self.open_trip(i, window, cx) } }
        if want.2 != self.stop { if let Some(i) = want.2 { self.open_stop(i, window, cx) } }
        self.hover = if (3. ..5.).contains(&t) { Some(1) } else if (7.5..9.).contains(&t) { Some(10) } else { None };
        if t > 39. { cx.quit() }
    }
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
            app.update(cx, |a, cx| if over != (a.hover == Some(id)) { a.hover = over.then_some(id); cx.notify() });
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
        let places = app.read(cx).places();
        let projector = app.read(cx).map.read(cx).screen_projector();
        let at: Vec<_> = places.iter().map(|p| projector.project(p.0.0, p.0.1).map(|(x, y)| bounds.origin + point(px(x), px(y)))).collect();
        let looks: Vec<_> = app.update(cx, |a, _| {
            a.pins_at = at.clone();
            let since = a.entered.elapsed().as_secs_f32();
            (0..at.len()).map(|i| {
                let come = a.springs.to(Kind::Pin, i, if since > 0.25 + i as f32 * 0.07 { 1. } else { 0. });
                let level = a.level(PINS + i, Some(if a.trip.is_some() { 10 + i } else { i }));
                let chosen = a.springs.to(Kind::Selected, i, if a.stop == Some(i) { 1. } else { 0. });
                (come, level, chosen, a.pulse.filter(|p| p.0 == i).map(|p| p.1.elapsed().as_secs_f32()))
            }).collect()
        });
        for (at, (come, level, chosen, pulse)) in at.iter().zip(looks) {
            let Some(at) = *at else { continue };
            if let Some(t) = pulse {
                for wave in 0..2 {
                    let p = t / 1.2 - wave as f32 * 0.5;
                    if p > 0. && t < 3.6 { let p = p.fract(); dot(window, at, 10. + 34. * ease_out(p), mix(ORANGE, ORANGE, 0.).opacity(0.35 * (1. - p))) }
                }
            }
            let r = (8.5 + 2.5 * chosen + 3. * level) * come.max(0.);
            let at = at - point(px(0.), px(26. * (1. - come).max(0.)));
            let edge = Bounds::new(at - point(px(r), px(r)), size(px(2. * r), px(2. * r)));
            if r > 1. { window.paint_drop_shadows(edge, Corners::all(px(r)), &[BoxShadow::new(px(0.), px(2. + 2. * level.max(0.)), hsla(0., 0., 0., 0.35)).blur_radius(px(6. + 5. * level.max(0.)))]) }
            dot(window, at, r, white());
            dot(window, at, r - 2.8, mix(BLUE, ORANGE, chosen.max(level)));
        }
        let (reveal, dark) = { let a = app.read(cx); (a.reveal, a.dark) };
        if let Some((start, covered)) = reveal {
            let t = start.elapsed().as_secs_f32();
            let far = f32::from(bounds.size.width).hypot(f32::from(bounds.size.height));
            let (radius, alpha) = if covered { (far, 1. - ease((t - 0.2) / 0.5)) } else { (far * ease(t / 0.38), 1.) };
            dot(window, corner, radius, Hsla::from(rgb(if dark { 0x1b1f26 } else { 0xf8f4f0 })).opacity(alpha));
        }

        if app.read(cx).hover.is_some_and(|h| h >= PINS) { window.set_cursor_style(CursorStyle::PointingHand, &hitbox) }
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
        window.on_mouse_event({ let app = app.clone(); move |e: &ScrollEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture { app.update(cx, |a, _| { a.press = None; if e.source == ScrollSource::Touch || e.touch_phase == TouchPhase::Moved { a.slide_to = None } }) }
        }});
        window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || e.pressed_button.is_some() { return }
            let over = hitbox.is_hovered(window);
            app.update(cx, |a, cx| {
                let pin = a.pin_near(e.position).filter(|_| over).map(|i| PINS + i);
                if pin.is_some() && pin != a.hover || pin.is_none() && a.hover.is_some_and(|h| h >= PINS) { a.hover = pin; cx.notify() }
            });
        }});
        window.on_mouse_event({ let app = app.clone(); move |_: &MouseExitEvent, _, _, cx| app.update(cx, |a, cx| { a.hover = None; cx.notify() }) });
        window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || e.button != MouseButton::Left || !hitbox.is_hovered(window) { return }
            app.update(cx, |a, cx| {
                a.down_at = Some(e.position);
                if let Some(i) = a.pin_near(e.position) { a.press = Some((PINS + i, Instant::now())); cx.notify() }
            });
        }});
        window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture { return }
            app.update(cx, |a, cx| {
                a.press = None;
                let (from, ignore) = (a.down_at.take(), std::mem::take(&mut a.ignore_up));
                if from.is_some_and(|f| !ignore && (f - e.position).magnitude() < 8.) {
                    if let Some(i) = a.pin_near(e.position) { a.press_pin(i, window, cx) }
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
        let (panel, line, text, soft) = (mix(0xfffffff4, 0x1d2430f4, night), mix(0x00000014, 0xffffff24, night), mix(0x18202bff, 0xf2f6ffff, night), mix(0x5b6a7eff, 0xa3b1c6ff, night));
        let wave = mix(0x2563eb55, 0xffffff40, night);

        let gone = self.leaving.map_or(0., |s| ease(s.elapsed().as_secs_f32() / 0.16));
        let since = self.entered.elapsed().as_secs_f32();
        let shown = self.shown;
        let count = shown.map_or(TRIPS.len(), |t| TRIPS[t].stops.len());
        let cards: Vec<AnyElement> = (0..count).map(|i| {
            let id = if shown.is_some() { 10 + i } else { i };
            let level = self.level(id, Some(PINS + i));
            let chosen = self.springs.to(Kind::Selected, 50 + id, if shown.is_some() && self.stop == Some(i) { 1. } else { 0. });
            let wait = if since > i as f32 * 0.055 { 0. } else { 1. };
            let away = self.springs.to(Kind::Enter, i, wait);
            let grow = 2.5 * level + 1.5 * chosen;
            let lift = 5. * level.max(-0.2) + 5. * chosen - 90. * away - 30. * gone;
            let words: [AnyElement; 3] = match shown {
                None => { let t = &TRIPS[i]; [
                    div().text_lg().font_weight(FontWeight::BOLD).child(t.city).into_any_element(),
                    div().flex().text_sm().text_color(soft).child(t.codes.0)
                        // The arrow sets off when the card is pointed at.
                        .child(div().px_1().relative().left(px(3. * level.max(0.))).text_color(mix(0x5b6a7eff, ORANGE, level)).child("→"))
                        .child(div().relative().left(px(5. * level.max(0.))).child(t.codes.1)).into_any_element(),
                    div().text_xs().text_color(soft).child(t.dates).into_any_element(),
                ] },
                Some(t) => { let s = &TRIPS[t].stops[i]; [
                    div().text_xs().text_color(rgba(ORANGE)).font_weight(FontWeight::BOLD).child(s.time).into_any_element(),
                    div().font_weight(FontWeight::BOLD).truncate().child(s.name).into_any_element(),
                    div().text_xs().text_color(soft).truncate().child(s.kind).into_any_element(),
                ] },
            };
            div().flex_none().relative().w(px(CARD.0)).h(px(CARD.1)).child(
                div().id(id).absolute().left(px(-grow)).right(px(-grow)).top(px(-grow - lift)).bottom(px(-grow + lift))
                    .rounded(px(14.)).border_2().border_color(mix(if night > 0.5 { 0xffffff1c } else { 0x00000010 }, ORANGE, chosen.max(0.55 * level)))
                    .bg(panel).shadow(shade(level + chosen, night)).opacity(((1. - away) * (1. - gone)).clamp(0., 1.))
                    .child(touchable(id, app.clone(), 12., wave))
                    .child(div().relative().size_full().px_3().flex().flex_col().justify_center().gap_1().children(words))
                    .on_click(cx.listener(move |a, _, w, cx| if a.leaving.is_none() && a.shown == a.trip { if a.shown.is_some() { a.open_stop(i, w, cx) } else { a.open_trip(i, w, cx) } }))
            ).into_any_element()
        }).collect();

        let button = |id: usize, level: f32, round: f32| {
            let grow = 2. * level;
            div().id(id).absolute().top(px(-grow)).bottom(px(-grow)).left(px(-grow)).right(px(-grow)).rounded(px(round + grow)).border_1().border_color(line)
                .bg(panel).shadow(shade(level, night)).flex().items_center().justify_center().occlude()
                .child(touchable(id, app.clone(), round, wave))
        };
        let title = self.trip.map_or("Trips", |t| TRIPS[t].city);
        let back = self.level(BACK, None);
        let arrow = self.springs.to(Kind::Compass, 1, if self.trip.is_some() { 1. } else { 0. });
        let name = div().relative().font_weight(FontWeight::BOLD).child(title)
            .with_animation(title, Animation::new(Duration::from_millis(320)).with_easing(ease_out), |d, t| d.opacity(t).top(px(10. * (1. - t))));
        let title_button = div().relative().h(px(42.)).child(
            div().invisible().h_full().px_4().flex().items_center().font_weight(FontWeight::BOLD).child(div().w(px(16. * arrow.max(0.)))).child(title)
        ).child(button(BACK, back, 21.).child(
            div().relative().flex().items_center()
                .child(div().w(px(16. * arrow.max(0.))).overflow_hidden().relative().left(px(-3. * back.max(0.))).opacity(arrow.clamp(0., 1.)).child("‹"))
                .child(name))
            .on_click(cx.listener(|a, _, w, cx| if a.trip.is_some() { a.go_home(w, cx) })));

        let style = self.level(STYLE, None);
        let cover = mix(0xffffffff, 0x1d2430ff, night);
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
        let turned = self.flight.is_none() && (pose.bearing.abs() > 0.02 || pose.pitch > 0.02) || self.flight.is_some() && (pose.bearing.abs() > 0.05 || pose.pitch > 0.05);
        let north = self.springs.to(Kind::Compass, 0, if turned { 1. } else { 0. });
        let compass = self.level(COMPASS, None);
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

        div().size_full().relative().overflow_hidden().text_color(text)
            .on_mouse_down(MouseButton::Left, cx.listener(|a, _, _, _| a.flight = None))
            .on_scroll_wheel(cx.listener(|a, _, _, _| a.flight = None))
            .child(div().absolute().size_full().child(self.map.clone()))
            .child(over_map(app.clone(), point(window.viewport_size().width - px(37.), top + px(33.))))
            .child(div().absolute().top(top + px(12.)).left_4().child(title_button))
            .child(div().absolute().top(top + px(60.)).left_4().px_2().rounded_md().bg(panel).text_xs().text_color(soft).child(self.rate.clone()))
            .child(div().absolute().top(top + px(12.)).right_4().size(px(42.)).child(button(STYLE, style, 21.).child(sun).on_click(cx.listener(|a, _, _, cx| a.switch_style(cx)))))
            .when(north > 0.02, |d| d.child(div().absolute().top(top + px(68.) - px(14. * (1. - north))).right_4().size(px(42.)).opacity(north.clamp(0., 1.))
                .child(button(COMPASS, compass, 21.).child(needle).on_click(cx.listener(|a, _, w, cx| a.face_north(w, cx))))))
            .child(div().absolute().bottom(bottom + px(20.)).left_0().right_0().child(
                div().id("cards").px_4().pt(px(20.)).pb(px(14.)).flex().gap(px(CARD.2)).overflow_x_scroll().track_scroll(&self.cards).occlude().children(cards)))
    }
}
