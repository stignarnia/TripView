//! The inside of an airport on the map: walls, rooms, gates and floors, of any airport the map comes close to, on whatever page.
use super::*;

/// From here on the inside is shown, and just below it goes: a hair apart, else it would come and go at the edge.
const CLOSE: f64 = 11.5;
const FAR: f64 = 11.4;
/// Kilometres from the middle of the airport to that of the map.
const AROUND: f64 = 8.;

#[derive(Default)]
pub(super) struct Inside { /** The floors in the lift and the one chosen, kept while it closes. */ pub lift: Option<(Vec<i32>, i32)>, /** The one that is shown or on its way. */ place: Option<String>, /** A button leads there: until then the map may still be far. */ until: Option<Instant>, was: Option<(f64, f64, f64)>, turn: usize,
    /** Those of which OpenStreetMap knows nothing inside. */ bare: BTreeSet<String>, /** Not again before: the service did not answer. */ rest: BTreeMap<String, Instant> }
impl Inside { pub fn wait(&mut self, seconds: u64) { self.until = Some(Instant::now() + Duration::from_secs(seconds)) } }

impl App_ {
    /// Once the map has come to rest: nothing is asked of what one only flies over.
    pub(super) fn watch_the_inside(&mut self, window: &Window, cx: &mut Context<Self>) {
        let p = self.pose(cx);
        let now = (p.lon, p.lat, p.zoom);
        if self.round_only || self.inside.was == Some(now) { return }
        self.inside.was = Some(now); self.inside.turn += 1;
        if p.zoom < FAR && self.floors.is_none() { return }
        // Out again: at once, not when the map has come to rest, or it would shrink to a dot first.
        if p.zoom < FAR && !self.inside.until.is_some_and(|t| t > Instant::now()) { return self.leave_the_inside(cx) }
        let turn = self.inside.turn;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(350)).await;
            let _ = this.update_in(cx, |a, window, cx| if a.inside.turn == turn { a.look_inside(window, cx) });
        }).detach();
    }
    fn look_inside(&mut self, window: &Window, cx: &mut Context<Self>) {
        let p = self.pose(cx);
        let near = tripview_core::airports::nearest([p.lon, p.lat], AROUND);
        let place = near.map(|a| format!("place:{}", a.code));
        if let (Some(a), Some(place), true) = (near, &place, p.zoom >= CLOSE) {
            self.inside.until = None;
            if self.inside.bare.contains(place) { return if self.floors.as_ref().is_some_and(|f| f.0 != *place) { self.leave_the_inside(cx) } }
            if self.floors.as_ref().is_some_and(|f| f.0 == *place) || self.floors_of.as_ref() == Some(place) { self.inside.place = Some(place.clone()); return }
            if self.inside.rest.get(place).is_some_and(|t| *t > Instant::now()) { return }
            if self.floors.is_some() { self.leave_the_inside(cx) }
            let at = self.data.as_ref().ok().and_then(|d| d.spot(place)).unwrap_or((a.lon, a.lat));
            return self.fetch_floors(place, at, None, false, window, cx)
        }
        if self.inside.until.is_some_and(|t| t > Instant::now()) || p.zoom >= FAR && place.is_some() && place == self.inside.place { return }
        self.leave_the_inside(cx)
    }
    fn leave_the_inside(&mut self, cx: &mut Context<Self>) {
        self.inside.place = None;
        if self.floors.take().is_some() { self.draw_floors(cx) }
    }
    /// The floors of an airport: as they were kept, else asked of OpenStreetMap, once for all devices. `asked`: by a button, and then it is said if there are none.
    pub(super) fn fetch_floors(&mut self, place: &str, at: Spot, gate: Option<String>, asked: bool, window: &Window, cx: &mut Context<Self>) {
        use crate::floors::{self, Floors};
        if let Some((_, f, on)) = self.floors.as_mut().filter(|f| f.0 == place) { if let Some(l) = gate.and_then(|g| f.of_gate(&g)) { *on = l; self.draw_floors(cx) } return }
        self.inside.place = Some(place.into());
        let Ok(d) = &self.data else { return };
        let answer = d.get(&floors::id(place)).and_then(|a| a.get("answer"));
        let old = answer.and_then(|a| std::fs::read(d.path(a["file"].as_str()?)?).ok()).and_then(|b| Floors::open(&b));
        let young = answer.and_then(|a| a["asked"].as_str()?.parse::<jiff::Timestamp>().ok()).is_some_and(|t| jiff::Timestamp::now().duration_since(t).as_hours() < floors::FRESH * 24);
        if young && let Some(f) = old { return self.take_floors(place, f, gate, asked, cx) }
        // Another device has them: they come from the server, and are not asked for once more.
        if young && let Some(f) = answer.and_then(|a| a["file"].as_str()).filter(|f| !d.is_here(f)).map(String::from) && self.sync.server.is_some() && self.shown.rest.get(&f).is_none() {
            self.shown.rest.insert(f.clone(), Instant::now());
            self.fetch_files(vec![f.clone()], window, cx);
            let place = place.to_string();
            return cx.spawn_in(window, async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_millis(200)).await;
                let done = this.update_in(cx, |a, w, cx| { if a.inside.place.as_deref() != Some(&*place) { return true } if a.is_coming(&f) { return false } a.fetch_floors(&place, at, gate.clone(), asked, w, cx); true });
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
                    Err(e) => { log::warn!("the floors: {e}"); a.inside.rest.insert(place.clone(), Instant::now() + Duration::from_secs(60)); if old.is_none() && a.inside.place.as_deref() == Some(&*place) { a.say_so(tr("The floors could not be fetched. Try again later."), cx) } old }
                };
                if a.inside.place.as_deref() == Some(&*place) { if let Some(f) = found { a.take_floors(&place, f, gate, asked, cx) } }
                // Meanwhile the map went to another one.
                else { a.look_inside(window, cx) }
            });
        }).detach();
    }
    fn take_floors(&mut self, place: &str, f: crate::floors::Floors, gate: Option<String>, asked: bool, cx: &mut Context<Self>) {
        if asked && gate.is_none() && f.levels.len() < 2 { self.say_so(tr("The map does not know the floors of this airport."), cx) }
        if f.is_bare() { self.inside.bare.insert(place.into()); return self.leave_the_inside(cx) }
        let on = gate.as_ref().and_then(|g| f.of_gate(g)).or_else(|| f.first()).unwrap_or(0);
        self.springs.put(Kind::Selected, id_of(&"floors"), f.levels.iter().position(|l| *l == on).unwrap_or(0) as f32);
        self.floors = Some((place.into(), f, on));
        self.draw_floors(cx);
    }
}
