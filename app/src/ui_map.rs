use super::*;


pub(super) fn load(dark: bool, cache: &Option<PathBuf>) -> basemaps::LoadedBasemap {
    let kind = if dark { Basemap::SwatDark } else { Basemap::Liberty };
    let mut b = basemaps::load_with_disk_cache(kind, cache.as_ref().map(|c| DiskCache::new(c, 200 << 20))).expect("bundled style");
    b.style.layers.extend(gates::signs());
    if let Some(folder) = kept_maps(cache) { b.source = Arc::new(maps::Kept { folder, inner: b.source }) }
    b
}
/// The small signs of the map, which it is given once they are there.
pub(super) fn fetch_signs(map: WeakEntity<MapView>, base: String, cache: &Option<PathBuf>, runtime: &tokio::runtime::Handle, cx: &mut App) {
    let folder = cache.as_ref().and_then(|c| Some(c.parent()?.join("signs")));
    let task = runtime.spawn(async move { maps::signs(&base, folder).await });
    let epoch = map.upgrade().map(|m| m.read(cx).style_epoch());
    cx.spawn(async move |cx| match task.await {
        Ok(Ok(signs)) => { let _ = map.update(cx, |m, cx| if basemaps::sprites_land(m, epoch, Arc::new(signs)) { cx.notify() }); }
        Ok(Err(e)) => log::warn!("the signs of the map: {e:#}"),
        Err(_) => {}
    }).detach();
}
/// Where the maps of trips are, beside those that were only looked at.
pub(super) fn kept_maps(cache: &Option<PathBuf>) -> Option<PathBuf> { Some(cache.as_ref()?.parent()?.join("maps")) }

/// How far the way of a flight is lifted off the ground. It rises steeply at its ends: from afar that is a fine curve, from close by it goes off sideways and then turns, so there it lies flat.
fn bulge(zoom: f64) -> f32 { let k = ((zoom - 4.) / 3.).clamp(0., 1.); (0.14 * (1. - k * k * (3. - 2. * k))) as f32 }

/// A view that holds all of these.
pub(super) fn fit(spots: &[Spot], area: Size<Pixels>) -> Option<Pose> {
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


impl App_ {
    /// The whole world, seen from between the places given.
    pub(super) fn world(room: Size<Pixels>, spots: &[Spot]) -> Pose {
        let small = f32::from(room.width.min(room.height)) as f64;
        Pose { lon: if spots.is_empty() { 10. } else { spots[0].0 }, lat: 32., zoom: (small * 0.88 * std::f64::consts::PI / 512.).log2(), pitch: 0., bearing: 0. }
    }

    /// Puts the page's pins and routes on the map, and says where to look.
    pub(super) fn marks(&mut self, window: &Window) -> Pose {
        self.open_track();
        let room = self.room(window);
        let counted: Vec<String> = match self.page.clone() { Page::Stats(p) | Page::Card(p) => self.tally(&p).map(|s| s.flights.clone()).unwrap_or_default(), Page::Flights(_, f) => f, _ => vec![] };
        let (mut pins, mut routes): (Vec<Pin>, Vec<Route>) = (vec![], vec![]);
        let Ok(d) = &self.data else { return Self::world(room, &[]) };
        let route = |i: &str| { let r = d.get(i)?; let (a, b) = d.ends_at(r); (d.shape(r) == Shape::Journey && a != b).then_some(Route { from: a?, to: b?, air: r.kind() == "flight", times: 1 }) };
        let same = |a: Spot, b: Spot| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        let view = match &self.page {
            Page::Trips | Page::People | Page::Person(_) => {
                let trips: Vec<&Trip> = match &self.page { Page::Trips => d.trips_of(ME), Page::Person(p) => d.trips_of(p), _ => d.trips.iter().filter(|t| t.owner != ME || t.people.iter().any(|p| p != ME)).collect() };
                // Only what this person was on: others may have joined for a part.
                let on = |r: &&Record| match &self.page { Page::Person(p) => r.members("people").any(|x| x == p), _ => true };
                let goes = |r: &&Record| d.shape(r) == Shape::Journey && (r.kind() != "flight") == self.rails && r.kind() != "car" && r.get("cancelled") != Some(&serde_json::Value::Bool(true));
                (pins, routes) = network(d, trips.iter().filter(|t| !d.summed.contains(&t.id)).flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(on).filter(goes), match &self.page { Page::Trips => ME, Page::Person(p) => p, _ => crate::years::OTHERS }, !self.rails);
                let spots: Vec<Spot> = pins.iter().map(|p| p.at).collect();
                match fit(&spots, room) { Some(p) if p.zoom > 2.2 && (self.rails || matches!(self.page, Page::Person(_))) => p, _ if self.page == Page::Trips => Self::world(room, &[]), _ => Self::world(room, &spots) }
            }
            Page::Airport(p) | Page::Board(p) => {
                (pins, routes) = network(d, d.at_airport(p).into_iter(), "", true);
                match d.spot(p).or_else(|| d.airport(p).map(|a| (a.lon, a.lat))) { Some(at) if pins.len() < 2 => { pins = vec![Pin { at, name: d.airport_town(p), go: self.page.clone(), chosen: true }]; Pose { lon: at.0, lat: at.1, zoom: 12.5, pitch: 0.6, bearing: 0. } } _ => fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).unwrap_or(Self::world(room, &[])) }
            }
            Page::Settings | Page::Add | Page::Licences | Page::Libraries(_) | Page::Licence(_) => Self::world(room, &[]),
            Page::Stats(_) | Page::Card(_) | Page::Flights(..) => {
                (pins, routes) = network(d, counted.iter().filter_map(|i| d.get(i)), "", true);
                fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).filter(|p| p.zoom > 2.2).unwrap_or(Self::world(room, &[]))
            }
            Page::Trip(_) | Page::Way(_) => {
                let items: Vec<_> = match &self.page { Page::Way(w) => d.way(w), Page::Trip(t) => d.trip(t).into_iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).collect(), _ => vec![] };
                let way = |i: &str| d.trips.iter().flat_map(|t| &t.ways).find(|w| w.len() > 1 && w.iter().any(|x| x == i)).map(|w| Page::Way(w[0].clone())).filter(|p| *p != self.page);
                for r in &items {
                    routes.extend(route(&r.id));
                    let (a, b) = d.ends_at(r);
                    for (at, field) in [(a, "from"), (b, "to")] {
                        let Some(at) = at else { continue };
                        let name = if d.shape(r) == Shape::Journey { r.text(field).map(|p| d.town(p)).unwrap_or_default() } else { d.title(r) };
                        if !pins.iter().any(|p| same(p.at, at)) { pins.push(Pin { at, name, go: way(&r.id).unwrap_or(Page::Item(r.id.clone())), chosen: false }) }
                    }
                }
                fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).unwrap_or(Self::world(room, &[]))
            }
            Page::Item(i) | Page::Pass(i) | Page::Edit(i) => match d.get(i) {
                Some(r) => {
                    routes.extend(route(i));
                    let (a, b) = d.ends_at(r);
                    let towns = d.shape(r) == Shape::Journey;
                    for (at, field) in [(a, "from"), (b, "to")] { if let Some(at) = at { if !pins.iter().any(|p| same(p.at, at)) { pins.push(Pin { at, name: if towns { r.text(field).map(|p| d.town(p)).unwrap_or_default() } else { d.title(r) }, go: self.page.clone(), chosen: true }) } } }
                    match pins[..] {
                        [] => Self::world(room, &[]),
                        // One place: down to the street, looking at it from the side.
                        [Pin { at, .. }] if self.shown.track.is_none() => Pose { lon: at.0, lat: at.1, zoom: 16.4, pitch: 0.96, bearing: -0.35 },
                        _ => fit(&pins.iter().map(|p| p.at).chain(self.shown.track.iter().flat_map(|t| t.points.iter().step_by(8).map(|p| (p.lon, p.lat)))).collect::<Vec<_>>(), room).unwrap(),
                    }
                }
                None => Self::world(room, &[]),
            },
        };
        if let Some((_, p)) = self.at_gate.as_ref().filter(|g| g.0 == self.page) { pins.push(p.clone()) }
        (self.pins, self.routes) = (pins, routes);
        view
    }

    /// The gates of an airport from close by, or one of them, on the map.
    pub(super) fn show_gates(&mut self, place: &str, gate: Option<String>, window: &Window, cx: &mut Context<Self>) {
        let Some(at) = self.data.as_ref().ok().and_then(|d| d.spot(place).or_else(|| d.airport(place).map(|a| (a.lon, a.lat)))) else { return };
        self.fetch_floors(place, at, gate.clone(), window, cx);
        let (tiles, runtime, page) = (self.tiles.clone(), self.runtime.clone(), self.page.clone());
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(gates::around(tiles, at)).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                if a.page != page { return }
                let all = match got { Ok(all) => all, Err(e) => { log::warn!("the gates: {e}"); return a.say_so(tr("The map could not be fetched. Try again later."), cx) } };
                // From above, as one looks at a plan.
                let near = |at: Spot, zoom: f64| Pose { lon: at.0, lat: at.1, zoom, pitch: 0.25, bearing: 0. };
                match &gate {
                    Some(g) => {
                        // One that is not there yet: to the nearest that is, and saying so.
                        let (g, at) = match gates::find(&all, g).map(|at| (g.clone(), at)) {
                            Some(found) => found,
                            None => {
                                let Some((next, at)) = gates::beside(&all, g) else {
                                    a.say_so(tr("The map does not know where this gate is."), cx);
                                    if let Some(at) = gates::middle(&all) { a.fly(near(at, 16.), window, cx) }
                                    return
                                };
                                a.say_so(&say("Gate {} is not in OpenStreetMap yet. This is {}, the nearest number.", &[g, &next]), cx);
                                (next, at)
                            }
                        };
                        a.at_gate = Some((page, Pin { at, name: say("Gate {}", &[&g]), go: a.page.clone(), chosen: true }));
                        a.marks(window); a.labels(cx);
                        a.fly(near(at, 17.4), window, cx);
                    }
                    None => { let Some(at) = gates::middle(&all) else { return a.say_so(tr("The map does not know the gates of this airport."), cx) }; a.fly(near(at, 16.), window, cx) }
                }
            });
        }).detach();
    }
    /// The floors of an airport: as they were kept, else asked of OpenStreetMap, once for all devices.
    pub(super) fn fetch_floors(&mut self, place: &str, at: Spot, gate: Option<String>, window: &Window, cx: &mut Context<Self>) {
        use crate::floors::{self, Floors};
        let page = self.page.clone();
        if let Some((_, f, on)) = self.floors.as_mut().filter(|f| f.0 == page) { if let Some(l) = gate.and_then(|g| f.of_gate(&g)) { *on = l; self.draw_floors(cx) } return }
        let Ok(d) = &self.data else { return };
        let answer = d.get(&floors::id(place)).and_then(|a| a.get("answer"));
        let old = answer.and_then(|a| std::fs::read(d.path(a["file"].as_str()?)?).ok()).and_then(|b| Floors::open(&b));
        let young = answer.and_then(|a| a["asked"].as_str()?.parse::<jiff::Timestamp>().ok()).is_some_and(|t| jiff::Timestamp::now().duration_since(t).as_hours() < floors::FRESH * 24);
        if young && let Some(f) = old { return self.take_floors(f, gate, cx) }
        // Another device has them: they come from the server, and are not asked for once more.
        if young && let Some(f) = answer.and_then(|a| a["file"].as_str()).filter(|f| !d.is_here(f)).map(String::from) && self.sync.server.is_some() && self.shown.rest.get(&f).is_none() {
            self.shown.rest.insert(f.clone(), Instant::now());
            self.fetch_files(vec![f.clone()], window, cx);
            let (place, page) = (place.to_string(), page);
            return cx.spawn_in(window, async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_millis(200)).await;
                let done = this.update_in(cx, |a, w, cx| { if a.page != page { return true } if a.is_coming(&f) { return false } a.fetch_floors(&place, at, gate.clone(), w, cx); true });
                if done.unwrap_or(true) { break }
            }).detach()
        }
        if self.floors_of.is_some() { return }
        self.floors_of = Some(place.into());
        let before = answer.and_then(|a| a["file"].as_str()).map(String::from);
        let (place, task) = (place.to_string(), self.runtime.spawn(floors::ask(at)));
        cx.spawn_in(window, async move |this, cx| {
            let got = task.await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.floors_of = None;
                let found = match got {
                    Ok(b) => {
                        let folder = a.folder.join("files");
                        let mut write = || -> anyhow::Result<()> {
                            let Some(s) = &mut a.store else { return Ok(()) };
                            let file = tripview_core::Files::open(folder)?.put(&b)?;
                            s.edit(|e| {
                                // The old one serves nobody any more.
                                if let Some(b) = before.filter(|b| *b != file) { e.delete(&b)? }
                                e.set(&file, "name", format!("Floors {}", place.trim_start_matches("place:")))?; e.set(&file, "type", "application/gzip")?; e.set(&file, "bytes", b.len())?;
                                e.set(&floors::id(&place), "answer", json!({ "asked": jiff::Timestamp::now().to_string(), "by": "overpass", "file": file }))
                            })?;
                            Ok(())
                        };
                        if let Err(e) = write() { log::error!("the floors: {e:#}") }
                        a.reload(window, cx);
                        Floors::open(&b)
                    }
                    // Old ones rather than none.
                    Err(e) => { log::warn!("the floors: {e}"); if old.is_none() && a.page == page { a.say_so(tr("The floors could not be fetched. Try again later."), cx) } old }
                };
                if let Some(f) = found && a.page == page { a.take_floors(f, gate, cx) }
            });
        }).detach();
    }
    pub(super) fn take_floors(&mut self, f: crate::floors::Floors, gate: Option<String>, cx: &mut Context<Self>) {
        let on = gate.as_ref().and_then(|g| f.of_gate(g)).or_else(|| f.first());
        let Some(on) = on.filter(|_| f.levels.len() > 1) else { if gate.is_none() { self.say_so(tr("The map does not know the floors of this airport."), cx) } return };
        self.springs.put(Kind::Selected, id_of(&"floors"), f.levels.iter().position(|l| *l == on).unwrap_or(0) as f32);
        self.floors = Some((self.page.clone(), f, on));
        self.draw_floors(cx);
    }
    /// The floor that is chosen, instead of the gates of all floors.
    pub(super) fn draw_floors(&mut self, cx: &mut Context<Self>) {
        let plain = self.basemap().style;
        let shape = self.floors.as_ref().map(|(_, f, on)| f.draw(*on, self.dark));
        let signs: Vec<_> = self.floors.iter().flat_map(|f| f.1.signs()).filter(|s| self.signs.insert(s.clone())).filter_map(|(k, pale)| Some((crate::floors::sign_name(&k, pale), crate::signs::picture(&k, pale)?))).collect();
        self.map.update(cx, |m, cx| {
            for (name, picture) in signs { m.add_image(name, picture, crate::signs::SHARP, false) }
            // What the map itself shows of all floors at once goes: gates, shops and the houses as blocks, which would hide the inside.
            let there = m.style().layers.iter().any(|l| l.id() == gates::LAYER);
            if there && shape.is_some() {
                let mut s = m.style().clone();
                s.layers.retain(|l| l.id() != gates::LAYER && !l.id().starts_with("poi") && !l.id().contains("one_way") && l.kind() != "fill-extrusion");
                m.set_style(s);
            } else if !there && shape.is_none() { m.set_style(plain) }
            m.set_source_below_labels("floors", true);
            if let Err(e) = m.set_source("floors", shape.as_deref().unwrap_or(r#"{"type":"FeatureCollection","features":[]}"#), cx) { log::error!("the floors: {e}") }
            cx.notify();
        });
        cx.notify();
    }
    pub(super) fn face_north(&mut self, window: &Window, cx: &mut Context<Self>) {
        let to = Pose { pitch: 0., bearing: 0., ..self.pose(cx) };
        self.fly(to, window, cx);
    }

    /// The names under the pins, which the map keeps clear of its own.
    pub(super) fn labels(&mut self, cx: &mut Context<Self>) {
        let (ink, halo) = if self.dark || self.seen.photo { ("#ffffff", "#10151c") } else { ("#1b2430", "#ffffff") };
        // Many pins are small, so that they do not hide their own names.
        let many = self.pins.len() > 20;
        let features: Vec<_> = self.pins.iter().map(|p| {
            json!({ "type": "Feature", "geometry": { "type": "Point", "coordinates": [p.at.0, p.at.1] },
                "properties": { "circle-radius": 1, "circle-opacity": 0, "text-field": p.name, "text-size": if p.chosen { 16 } else if many { 12 } else { 13 },
                    "text-color": ink, "text-halo-color": halo, "text-halo-width": 1.8, "text-anchor": "top", "text-offset": [0, if many { 0.5 } else { 1.0 }] } })
        }).collect();
        let labels = json!({ "type": "FeatureCollection", "features": features }).to_string();
        self.map.update(cx, |m, cx| {
            if let Err(e) = m.set_source("pins", &labels, cx) { log::error!("pins: {e}") }
            cx.notify();
        });
    }

    /// The routes, drawn as far as `t` seconds into their animation.
    pub(super) fn draw_arcs(&mut self, t: f32, cx: &mut Context<Self>) {
        let many = self.routes.len() > 20;
        let most = self.routes.iter().map(|r| r.times).max().unwrap_or(1);
        let wait = (0.9 / self.routes.len().max(1) as f32).min(0.18);
        let (mut air, mut ground) = (vec![], vec![]);
        // One flight alone, whose real way is known: that, coloured by height. Where nobody heard it, a thin grey line.
        let mut real = vec![];
        if let Some(k) = &self.shown.track {
            let r = self.routes.first();
            let n = ((ease(t / 1.6) * k.points.len() as f32) as usize).min(k.points.len());
            let line = |a: Spot, b: Spot, x: [f32; 3], y: [f32; 3], a_: f32, w: f32| { let c = |c: [f32; 3]| pack_color(MapColour { r: c[0], g: c[1], b: c[2], a: a_ }); ArcInstance { source: [a.0 as f32, a.1 as f32], target: [b.0 as f32, b.1 as f32], source_color: c(x), target_color: c(y), width_px: w, filter: f32::NAN } };
            let (at, grey) = (|p: &track::Point| (p.lon, p.lat), [0.5, 0.55, 0.62]);
            let far_off = |p: &track::Point, s: Spot| tripview_core::airports::distance([p.lon, p.lat], [s.0, s.1]) > 5.;
            if let Some((p, r)) = k.points.first().zip(r).filter(|(p, r)| far_off(p, r.from)) { real.push(line(r.from, at(p), grey, grey, 0.6, 1.6)) }
            for i in 0..n.saturating_sub(1) { let (p, q) = (&k.points[i], &k.points[i + 1]); real.push(if k.heard(i) { line(at(p), at(q), track::colour(p), track::colour(q), 1., 3.4) } else { line(at(p), at(q), grey, grey, 0.6, 1.6) }) }
            if let Some((p, r)) = k.points.last().zip(r).filter(|(p, r)| n == k.points.len() && far_off(p, r.to)) { real.push(line(at(p), r.to, grey, grey, 0.6, 1.6)) }
        }
        let instead = !real.is_empty() || self.shown.track.is_some();
        for (i, r) in self.routes.iter().enumerate().filter(|_| !instead) {
            let part = ease((t - i as f32 * wait) / 1.) as f64;
            if part < 0.01 { continue }
            let to = along(r.from, r.to, part);
            let [red, green, blue] = worn(r.times, most);
            let colour = pack_color(MapColour { r: red, g: green, b: blue, a: if many { 0.7 } else { 0.95 } });
            let arc = ArcInstance { source: [r.from.0 as f32, r.from.1 as f32], target: [to.0 as f32, to.1 as f32], source_color: colour, target_color: colour,
                 width_px: if many { 1.6 } else { 3. }, filter: f32::NAN };
            if r.air { air.push(arc) } else { ground.push(arc) }
        }
        let bulge = bulge(self.pose(cx).zoom);
        self.bulge = bulge;
        self.map.update(cx, |m, cx| {
            m.set_arc_layer("flights", Arc::new(ArcSet::new(air)), ArcStyle { height: bulge, ..Default::default() }, cx);
            m.set_arc_layer("track", Arc::new(ArcSet::new(real)), ArcStyle { height: 0., ..Default::default() }, cx);
            m.set_arc_layer("ground", Arc::new(ArcSet::new(ground)), ArcStyle { height: 0., ..Default::default() }, cx);
            cx.notify();
        });
    }

    pub(super) fn switch_style(&mut self, cx: &mut Context<Self>) {
        if self.reveal.is_some_and(|r| !r.1) { return }
        self.dark = !self.dark;
        self.reveal = Some((Instant::now(), false));
        cx.notify();
    }

    /// Remembers it, on this device only.
    pub(super) fn keep_style(&self) { if let Some(s) = &self.store { if let Err(e) = s.set_here("dark", if self.dark { "yes" } else { "no" }) { log::error!("{e:#}") } } }

    pub(super) fn load_style(&mut self, cx: &mut Context<Self>) {
        let b = self.basemap();
        self.map.update(cx, |m, cx| { m.set_style(b.style); cx.notify() });
        self.lay(cx);
        self.draw_floors(cx);
        if let Some(s) = b.sprite { fetch_signs(self.map.downgrade(), s, &self.cache, &self.runtime, cx) }
        self.labels(cx);
    }

    pub(super) fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let gap = (now - self.last).as_secs_f32();
        self.last = now;
        let still = cx.reduce_motion();
        if !self.began {
            self.began = true;
            self.watch_track(window, cx);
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
        else if (bulge(self.pose(cx).zoom) - self.bulge).abs() > 0.002 { self.draw_arcs(9., cx) }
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
        moving |= self.pulse.is_some() || self.ripple.is_some() || (self.press.is_some() && window.last_input_was_touch()) || self.entered.elapsed().as_secs_f32() < 1.3 || (matches!(self.page, Page::Stats(_)) && self.chosen.grown.elapsed().as_secs_f32() < 1.);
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
    pub(super) fn level(&mut self, id: usize) -> f32 {
        let to = if self.press.is_some_and(|p| p.0 == id) { -1. } else if self.hover == Some(id) { 1. } else { 0. };
        self.springs.to(Kind::Level, id, to)
    }

    /// Turns a finger into the mouse drag the map understands.
    pub(super) fn finger(&mut self, e: &TouchDragEvent, window: &mut Window, cx: &mut Context<Self>) {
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
    pub(super) fn pinch(&mut self, e: &PinchEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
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

    pub(super) fn pin_near(&self, at: Point<Pixels>) -> Option<usize> {
        self.pins_at.iter().enumerate().filter_map(|(i, p)| Some((i, ((*p)? - at).magnitude()))).filter(|p| p.1 < 22.)
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0)
    }

}

/// Under the map, where the panel can be pulled up and down: how high the map is at each of its places.
pub(super) fn stops(high: f32, top: f32, bottom: f32) -> [f32; 3] { [top, high * 0.42, (high - bottom - 92.).max(high * 0.42)] }
/// The place it goes to when let go at `at` with a speed, in pixels a second.
pub(super) fn rest(stops: [f32; 3], at: f32, speed: f32) -> usize {
    let to = at + speed * 0.18;
    (0..3).min_by(|a, b| (stops[*a] - to).abs().total_cmp(&(stops[*b] - to).abs())).unwrap_or(1)
}
/// The panel in someone's hand.
#[derive(Clone, Copy)]
pub(super) struct Grip { pub(super) from: Pixels, pub(super) high: f32, pub(super) at: Pixels, pub(super) when: Instant, pub(super) speed: f32, pub(super) far: f32 }

/// The bar to pull the panel by, with a finger or the mouse. Pressed, it gives the room to the other one.
pub(super) fn grip(app: Entity<App_>, look: Look, asked: bool) -> impl IntoElement {
    div().relative().flex_none().h(px(26.)).w_full().flex().items_center().justify_center()
        .child(div().w(px(40.)).h(px(5.)).rounded_full().bg(look.soft.opacity(0.45)))
        .child(canvas(|b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal), move |_, hitbox, window, _| {
            window.set_cursor_style(CursorStyle::ResizeUpDown, &hitbox);
            window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &TouchDragEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble { return }
                match e.phase {
                    TouchPhase::Started => if hitbox.is_hovered(window) { window.prevent_default(); app.update(cx, |a, cx| if asked { a.hold_ask(e.position.y, cx) } else { a.take_hold(e.position.y, cx) }) },
                    TouchPhase::Moved => app.update(cx, |a, cx| if asked { a.pull_ask(e.position.y, cx) } else { a.pull(e.position.y, window, cx) }),
                    _ => app.update(cx, |a, cx| if asked { a.drop_ask(window, cx) } else { a.let_go(window, cx) }),
                }
            }});
            window.on_mouse_event({ let (app, hitbox) = (app.clone(), hitbox.clone()); move |e: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && e.button == MouseButton::Left && hitbox.is_hovered(window) { app.update(cx, |a, cx| if asked { a.hold_ask(e.position.y, cx) } else { a.take_hold(e.position.y, cx) }) }
            }});
            window.on_mouse_event({ let app = app.clone(); move |e: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && e.pressed_button == Some(MouseButton::Left) { app.update(cx, |a, cx| if asked { a.pull_ask(e.position.y, cx) } else { a.pull(e.position.y, window, cx) }) }
            }});
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| if phase == DispatchPhase::Capture { app.update(cx, |a, cx| if asked { a.drop_ask(window, cx) } else { a.let_go(window, cx) }) });
        }).absolute().size_full())
}

/// Space taken by the status and navigation bars: top, bottom.
pub(super) fn insets() -> [Pixels; 2] {
    #[cfg(target_os = "android")]
    if let Some(w) = gpui_mobile::android::jni::platform().and_then(|p| p.primary_window()) {
        let i = w.safe_area_insets_logical();
        // The keyboard may be counted as the bar below. It has its own way: `keyboard`.
        return [px(i.top), px(i.bottom.min(64.))];
    }
    [px(0.); 2]
}

/// Lies over something that can be pressed: tells the app about the pointer, and paints
/// the wave that spreads from where it was pressed.
pub(super) fn touchable(id: usize, app: Entity<App_>, radius: f32, wave: Hsla) -> impl IntoElement {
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
pub(super) fn over_map(app: Entity<App_>, corner: Point<Pixels>) -> impl IntoElement {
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
            let r = (if at_many { 4.2 } else { 8.5 } + 2.5 * chosen + 3. * level) * come.max(0.);
            let at = at - point(px(0.), px(26. * (1. - come).max(0.)));
            let edge = Bounds::new(at - point(px(r), px(r)), size(px(2. * r), px(2. * r)));
            if r > 1. { window.paint_drop_shadows(edge, Corners::all(px(r)), &[BoxShadow::new(px(0.), px(2. + 2. * level.max(0.)), hsla(0., 0., 0., 0.35)).blur_radius(px(6. + 5. * level.max(0.)))]) }
            dot(window, at, r, white());
            dot(window, at, r - if at_many { 1.3 } else { 2.8 }, mix(BLUE, ORANGE, chosen.max(level)));
        }
        // The plane in the air, and the one under the pointer on its track, turned the way they fly on the screen.
        let planes: Vec<(f64, f64, f64, Hsla)> = { let a = app.read(cx); let r = |c: [f32; 3]| Hsla::from(Rgba { r: c[0], g: c[1], b: c[2], a: 1. });
            a.live.aloft.as_ref().filter(|(f, _)| matches!(&a.page, Page::Item(i) if i == f) || a.data.as_ref().is_ok_and(|d| d.get(f).is_some_and(|r| r.text("trip").is_some()))).map(|(_, p)| p).map(|p| (p.lon, p.lat, p.track.unwrap_or(0.), rgba(ORANGE).into())).into_iter().chain(a.shown.track.as_ref().zip(a.shown.at).and_then(|(t, i)| t.points.get(i)).map(|p| (p.lon, p.lat, p.way.unwrap_or(0.), r(track::colour(p))))).collect() };
        for (lon, lat, way, colour) in planes {
            let Some((x, y)) = projector.project(lon, lat) else { continue };
            let way = way.to_radians();
            let turn = projector.project(lon + 0.05 * way.sin() / lat.to_radians().cos().max(0.05), lat + 0.05 * way.cos()).map_or(way as f32, |(a, b)| (a - x).atan2(y - b));
            let (at, size_) = (bounds.origin + point(px(x), px(y)), size(px(30.), px(30.)));
            dot(window, at, 21., white()); dot(window, at, 19., colour);
            let middle = at.scale(window.scale_factor());
            let spin = TransformationMatrix::unit().translate(middle).rotate(radians(turn)).translate(point(-middle.x, -middle.y));
            if let Err(e) = window.paint_svg(Bounds::new(at - point(px(15.), px(15.)), size_), "flight".into(), None, spin, white(), cx) { log::warn!("the plane: {e:#}") }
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
                let at = if over && pin.is_none() { a.track_near(e.position, 16., cx) } else { None };
                if at != a.shown.at { a.shown.at = at; cx.notify() }
            });
        }});
        window.on_mouse_event({ let app = app.clone(); move |_: &MouseExitEvent, _, _, cx| app.update(cx, |a, cx| { (a.hover, a.shown.at) = (None, None); cx.notify() }) });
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
                    match a.pin_near(e.position) {
                        Some(i) => a.go(a.pins[i].go.clone(), window, cx),
                        // A finger does not hover: it presses the line.
                        None => a.shown.at = a.track_near(e.position, if cfg!(target_os = "android") { 32. } else { 16. }, cx),
                    }
                }
                cx.notify();
            });
        });
    }).absolute().size_full()
}
