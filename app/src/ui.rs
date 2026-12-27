use crate::{archive, gates, maps, money, places, weather, planes::Match, data::{Count, Data, SORTS, End, Paper, Rider, State, Section, Spot, Trip, length, span, time}, dav, live, sync, track::{self, Track}, edit::{self, Step}, frame::{self, BAR, Control, GAP}, fly::{Flight, Pose, along, mercator, latitude}, icons, motion::{Kind, Springs, ease, ease_out}, taps::Taps, text::{Field, Said}, two::TwoFingers, words::{LANGUAGES, fahrenheit, use_fahrenheit, warm, Language, by_code, count, country, date, day, far, flag, language, long_day, miles, month_name, of_system, say, speak, t as tr, use_miles, years}};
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
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}, path::{Path, PathBuf}, sync::Arc, time::{Duration, Instant}};
use tripview_core::{Record, Store, kinds::{ME, Shape, UNNAMED}};

#[path = "stats_page.rs"]
mod stats_page;
use stats_page::Chosen;
#[path = "add_page.rs"]
mod add_page;
#[path = "share_page.rs"]
mod share_page;
#[path = "edit_page.rs"]
mod edit_page;
#[path = "airport_page.rs"]
mod airport_page;
#[cfg(target_os = "linux")]
#[path = "widget.rs"]
pub mod widget;
#[path = "licences_page.rs"]
mod licences_page;
use add_page::Adding;

const ORANGE: u32 = 0xff8a00ff;
const BLUE: u32 = 0x2563ebff;
const PANEL: f32 = 420.;

/// What the panel shows, and where pressing something leads.
#[derive(Clone, Debug, PartialEq, Hash)]
pub enum Page { Trips, People, Settings, /** A new flight. */ Add, Stats(String), /** A title, and the flights below it. */ Flights(String, Vec<String>), /** The picture to share, of a person. */ Card(String), /** A journey as a ticket to share. */ Pass(String), Trip(String), Way(String), Item(String), Person(String), /** By the id of its place. */ Airport(String), /** To correct a thing, by its id. */ Edit(String), /** Of all that is built in. */ Licences, /** Those of one letter. */ Libraries(char), /** The text of one of them. */ Licence(usize) }
/// The other things that can be pressed.
#[derive(Hash)]
enum Button { Back, Style, Compass, Settings, Meet, Planet, Window(Control), Paper(String), Link(String), Rename, Merge, Split, SplitAt(usize), Whose, Copy(String), Pick(String), Save, Cancel, Undo, Choice(&'static str), Drop(&'static str), Check, Forget, SyncNow, KeyCheck, KeyForget, PlaceService, Stat(String), AddPaper, Edit(String), Star, Airport(String), KeepMap, ForgetMaps, Floor(i32), SortPaper(String), CheckIn, Add, Paste, FromFile, AddFlights }
/// Asked over the panel.
#[derive(Clone, PartialEq)]
enum Ask { Name(String), Merge(String), Whose(String), /** With what it is, and which. */ Paper(String, String), /** A thing, into another trip. */ Move(String), Delete(String) }
/// Meeting the other devices on the user's server.
#[derive(Default)]
struct Sync { server: Option<dav::Server>, busy: bool, /// Something was changed here since it was last sent.
    dirty: bool, tried: Option<Instant>, /// The last time all went well, and when that was by the clock.
    good: Option<(Instant, String)>, devices: usize, bad: Option<String>, /// Questions taken, to be given back once every device has the answer.
    taken: Vec<(String, Instant)> }

enum Server { Unasked, Asking, /** Said in English here, and translated when it is shown. */ Good(&'static str), Bad(String) }
/// What a press on the sync button sets going: the server, then every service, before their turns.
struct Round { since: Instant, /** The server was met, or could not be. */ met: bool, alone: bool, troubles: Vec<String> }
/// The service for flights to come: its key, the shop it is from, what came of trying it, and until when not to ask.
struct Live { keys: Vec<live::Key>, shop: usize, tried: Server, busy: bool, rest: Vec<(&'static str, Instant)>,
    /// The plane in the air: its flight, and where it was heard last.
    aloft: Option<(String, live::Aloft)>, /** The one a flight waits for, and when that was asked. */ awaited: Option<(String, live::Aloft, jiff::Timestamp)>, seeking: bool, sought: Option<Instant> }
/// The real way of the flight on the page.
#[derive(Default)]
struct Shown { flight: String, track: Option<Track>, /** It is still flying: when all of it was fetched last. */ whole: Option<Instant>, /** Being fetched. */ busy: bool, /** The weather of some place is being asked. */ sky: bool, /** And what money is worth. */ money: bool, /** When a place was last asked about. */ found: Option<Instant>, /** The trip whose map is being fetched, how many tiles are there, and of how many. */ map: Option<(String, Arc<std::sync::atomic::AtomicUsize>, usize)>, /** The room the kept maps take. */ maps: Option<u64>, /** The point under the pointer, or pressed. */ at: Option<usize>, /** The last one there was, while its card folds up. */ was: Option<usize>, /** The flight looked for in the archive now. */ digging: Option<String>, /** A place is being looked for. */ finding: bool,
    /** Not to be tried again before. */ rest: BTreeMap<String, Instant> }
struct Toast { text: String, undo: Vec<Step>, since: Instant }

/// The same for a row and its pin, so that they answer together.
fn id_of(what: &impl Hash) -> usize { let mut h = DefaultHasher::new(); std::any::type_name_of_val(what).hash(&mut h); what.hash(&mut h); h.finish() as usize }

#[derive(Clone)]
struct Pin { at: Spot, name: String, go: Page, chosen: bool }
/// `times`: how often it was travelled, in either direction.
struct Route { from: Spot, to: Spot, air: bool, times: usize }

/// Every airport or station with its code, leading to what left or landed there, and every route once. The most travelled come last, on top.
fn network<'a>(d: &Data, journeys: impl Iterator<Item = &'a Record>) -> (Vec<Pin>, Vec<Route>) {
    let key = |s: Spot| ((s.0 * 100.).round() as i64, (s.1 * 100.).round() as i64);
    let (mut places, mut routes) = (BTreeMap::<_, (Spot, &str, Vec<String>)>::new(), BTreeMap::<_, Route>::new());
    for r in journeys {
        let (a, b) = d.ends_at(r);
        for (at, p) in [(a, r.text("from")), (b, r.text("to"))] { if let (Some(at), Some(p)) = (at, p) { places.entry(key(at)).or_insert((at, p, vec![])).2.push(r.id.clone()) } }
        let (Some(from), Some(to)) = (a, b) else { continue };
        let (x, y) = (key(from), key(to));
        if x != y { routes.entry((x.min(y), x.max(y))).or_insert(Route { from, to, air: r.kind() == "flight", times: 0 }).times += 1 }
    }
    let pins = places.into_values().map(|(at, p, all)| Pin { at, name: d.code(p).map_or_else(|| d.town(p), Into::into), go: if let [one] = all.as_slice() { Page::Item(one.clone()) } else { Page::Flights(d.town(p), all) }, chosen: false }).collect();
    let mut routes: Vec<Route> = routes.into_values().collect();
    routes.sort_by_key(|r| r.times);
    (pins, routes)
}
/// Blue for a route travelled once, towards orange the closer it comes to the most travelled one. By way of violet, for blue and orange mixed are grey.
fn worn(times: usize, most: usize) -> [f32; 3] {
    let (blue, violet, orange) = ([0.15, 0.39, 0.92], [0.66, 0.33, 0.78], [1., 0.54, 0.]);
    // A few times are not many, even when nothing was travelled more.
    let t = (times.max(1) - 1) as f32 / (most.max(8) - 1) as f32;
    let (a, b, t) = if t < 0.5 { (blue, violet, t * 2.) } else { (violet, orange, t * 2. - 1.) };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.min(1.))
}

#[derive(Clone, Copy)]
struct Look { night: f32, back: Hsla, card: Hsla, line: Hsla, text: Hsla, soft: Hsla, wave: Hsla }
impl Look { fn of(night: f32) -> Self { Self { night, back: mix(0xf3f5f8ff, 0x12161dff, night), card: mix(0xffffffff, 0x1d2430ff, night), line: mix(0x00000014, 0xffffff1c, night), text: mix(0x18202bff, 0xf2f6ffff, night), soft: mix(0x5b6a7eff, 0xa3b1c6ff, night), wave: mix(0x2563eb30, 0xffffff28, night) } } }

pub struct App_ {
    /// Nobody sees it: it only looks after the trips for a moment.
    round_only: bool,
    /// Where the map comes from, and the gate that is shown on a page.
    tiles: Arc<dyn gpui_maps::tile_source::TileSource>, at_gate: Option<(Page, Pin)>,
    /// The floors of the airport that is shown on a page, and the one chosen. And the airport whose floors are being asked.
    floors: Option<(Page, crate::floors::Floors, i32)>, floors_of: Option<String>, /** The signs the map has been given. */ signs: BTreeSet<(String, bool)>,
    /// The ticket on show, and its picture once drawn.
    pass: Option<(crate::pass::Pass, Option<Arc<Image>>)>,
    folder: PathBuf,
    store: Option<Store>,
    data: Result<Data, String>,
    ask: Option<Ask>,
    /// The last question, still drawn while its sheet slides away, how far it is pulled down, and since when.
    asked: Option<Ask>, ask_down: f32, ask_held: Option<(Pixels, Instant)>,
    /// The page that has the keys, and what is being typed in, how high the keyboard is, and since when: until it is in view.
    facing: f32, typing: (Option<FocusHandle>, u32, Option<Instant>),
    /// The map of all trips shows trains and buses, instead of flights.
    rails: bool,
    /// The trip is being cut in two.
    splitting: bool,
    sync: Sync,
    shown: Shown,
    toast: Option<Toast>,
    server: Server,
    search: Entity<Field>,
    name: Entity<Field>,
    address: Entity<Field>,
    /// Another service than the usual, to look places up.
    place_service: Entity<Field>,
    user: Entity<Field>,
    password: Entity<Field>,
    /// The trips that fit what is searched.
    found: Option<BTreeSet<String>>,
    turns: f32,
    /// What was just copied.
    copied: Option<(usize, Instant)>,
    /// A countdown is on screen.
    counting: bool,
    chosen: Chosen,
    adding: Adding,
    editing: Option<edit_page::Editing>,
    _listening: Vec<Subscription>,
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
    /// With the panel under the map: which of its three places it is at, how high the map is now, and the hand that pulls it.
    sheet: usize,
    sheet_at: f32,
    /// The sync sign goes round since then.
    turning: Option<Instant>,
    round: Option<Round>,
    /// How high the cards are that grow.
    tall: std::collections::HashMap<usize, f32>,
    grip: Option<Grip>,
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
    live: Live,
    key: Entity<Field>,
    /// The list that is unfolded.
    open: Option<&'static str>,
}

/// This device's file for the others, as it will lie on the server: `sync/<device>.jsonl`.
fn keep_sync_file(store: &Store, folder: &Path) {
    let write = || -> anyhow::Result<()> {
        let (text, dir) = (tripview_core::sync::write(store)?, folder.join("sync"));
        std::fs::create_dir_all(&dir)?;
        let part = dir.join("part"); std::fs::write(&part, text)?; // never half a file under a good name
        Ok(std::fs::rename(part, dir.join(format!("{}.jsonl", store.device())))?)
    };
    if let Err(e) = write() { log::error!("the sync file: {e:#}") }
}

fn load(dark: bool, cache: &Option<PathBuf>) -> basemaps::LoadedBasemap {
    let kind = if dark { Basemap::SwatDark } else { Basemap::Liberty };
    let mut b = basemaps::load_with_disk_cache(kind, cache.as_ref().map(|c| DiskCache::new(c, 200 << 20))).expect("bundled style");
    b.style.layers.extend(gates::signs());
    if let Some(folder) = kept_maps(cache) { b.source = Arc::new(maps::Kept { folder, inner: b.source }) }
    b
}
/// The small signs of the map, which it is given once they are there.
fn fetch_signs(map: WeakEntity<MapView>, base: String, cache: &Option<PathBuf>, runtime: &tokio::runtime::Handle, cx: &mut App) {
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
fn kept_maps(cache: &Option<PathBuf>) -> Option<PathBuf> { Some(cache.as_ref()?.parent()?.join("maps")) }

fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let part = |s: u32| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); (x + (y - x) * t.clamp(0., 1.)).round() as u32 };
    rgba(part(24) << 24 | part(16) << 16 | part(8) << 8 | part(0)).into()
}
fn mix_h(a: Hsla, b: Hsla, t: f32) -> Hsla { if t <= 0. { a } else { let (a, b): (Rgba, Rgba) = (a.into(), b.into()); let m = |x: f32, y: f32| x + (y - x) * t.min(1.); Rgba { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: m(a.a, b.a) }.into() } }
/// A logo at the size it is shown, made smaller with care: the graphics device only looks at some points of a large picture, and lines break. Twice the size, for sharp screens.
fn crisp(path: PathBuf, side: f32) -> Img {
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
/// A picture as wide as the panel. It keeps to its height, whatever its own shape.
fn photo(path: PathBuf, height: f32) -> Div { div().relative().w_full().h(px(height)).mb_3().child(img(path).absolute().size_full().rounded(px(14.)).object_fit(ObjectFit::Cover)) }
fn card(look: Look) -> Div { div().p_3().rounded(px(14.)).border_1().border_color(look.line).bg(look.card) }
fn short(t: &Trip) -> String { match (t.start, t.end) { (Some(a), Some(b)) if a != b => if a.month() == b.month() { format!("{} – {}", a.day(), day(b)) } else { format!("{} – {}", day(a), day(b)) }, (Some(a), _) => day(a), _ => String::new() } }
/// "Oslo → Tokyo", for all of it.
fn whole_title(d: &Data, legs: &[&Record]) -> String { let town = |r: &Record, f: &str| r.text(f).map(|p| d.town(p)).unwrap_or_default(); format!("{} → {}", town(legs[0], "from"), town(legs[legs.len() - 1], "to")) }

fn shade(level: f32, dark: f32) -> Vec<BoxShadow> {
    let up = level.clamp(-1., 1.5);
    vec![
        BoxShadow::new(px(0.), px(3. + 7. * up.max(-0.3)), hsla(0.6, 0.4, 0.05, 0.16 + 0.10 * up + 0.2 * dark)).blur_radius(px(10. + 14. * up.max(-0.4))),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., 0.10)).blur_radius(px(2.)),
    ]
}

pub fn dot(window: &mut Window, at: Point<Pixels>, radius: f32, colour: Hsla) {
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
    if a <= today && today <= b { return Some(tr("Now").into()) }
    match a.since(today).ok()?.get_days() { d if d < 0 => None, 1 => Some(tr("Tomorrow").into()), d => Some(say("In {} days", &[&d.to_string()])) }
}

fn listening_key(key: &Entity<Field>, window: &mut Window, cx: &mut Context<App_>) -> Subscription {
    cx.subscribe_in(key, window, |a, _, e: &Said, w, cx| match e { Said::Enter => a.check_key(w, cx), Said::Escape => { w.focus(&a.focus, cx); cx.notify() } _ => {} })
}
/// Says it on the desktop, for when the app is behind other windows.
fn tell(title: String, text: String) {
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || if let Err(e) = notify_rust::Notification::new().appname("TripView").summary(&title).body(&text).show() { log::warn!("a notification: {e}") });
    #[cfg(not(target_os = "linux"))]
    let _ = (title, text);
}

impl App_ {
    pub fn new(data: PathBuf, cache: Option<PathBuf>, runtime: tokio::runtime::Handle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let folder = data;
        let opened = std::fs::create_dir_all(&folder).map_err(anyhow::Error::from).and_then(|_| Store::open(&folder.join("tripview.db")));
        let (store, data) = match opened { Ok(s) => { keep_sync_file(&s, &folder); let d = Data::from(&s, folder.clone()); (Some(s), d) } Err(e) => (None, Err(e)) };
        let data = data.map_err(|e| { log::error!("{e:#}"); format!("{e:#}") });
        let kept = |k: &str| store.as_ref().and_then(|s| s.here(k).ok().flatten()).unwrap_or_default();
        speak(data.as_ref().ok().and_then(|d| by_code(d.get("setting:language")?.text("value")?)).unwrap_or(of_system()));
        use_miles(data.as_ref().ok().and_then(|d| d.get("setting:distances")?.text("value")) == Some("miles"));
        use_fahrenheit(data.as_ref().ok().and_then(|d| d.get(weather::DEGREES)?.text("value")) == Some("F"));
        let dark = kept("dark") == "yes";
        let field = |text: &str, secret: bool, cx: &mut Context<Self>| cx.new(|cx| Field::new(text, "", secret, cx));
        let (search, name, address, user, password) = (field("", false, cx), field("", false, cx), field(&kept("dav_address"), false, cx), field(&kept("dav_user"), false, cx), field("", true, cx));
        let key = field("", false, cx);
        listening_key(&key, window, cx).detach();
        let own = data.as_ref().ok().and_then(|d| d.get(places::SETTING)?.text("value")).filter(|t| *t != places::OFF).unwrap_or_default().to_string();
        let place_service = field(&own, false, cx);
        let mut listening = vec![cx.subscribe(&search, |a, _, e: &Said, cx| if let Said::Changed = e { a.look_for(cx) })];
        for f in [&search, &name, &address, &user, &password] {
            listening.push(cx.subscribe_in(f, window, |a, f, e: &Said, w, cx| match e {
                Said::Escape => { if *f == a.search { a.search.update(cx, |f, cx| f.set("", cx)) } a.ask = None; w.focus(&a.focus, cx); cx.notify() }
                Said::Enter if *f == a.name => a.save_name(w, cx),
                Said::Enter if *f != a.search => a.check(w, cx),
                _ => {}
            }));
        }
        let b = load(dark, &cache);
        let tiles = b.source.clone();
        let map = cx.new(|_| {
            let mut m = MapView::new(10., 34., 1.2, 760., 800., b.style, b.source, runtime.clone());
            m.set_zoom_range(0.6, 19.5);
            m.set_skip_unchanged_frames(true); // the panel can move without redrawing the map
            m.set_extrusion_overrides(ExtrusionOverrides { look: ExtrusionLook::ENHANCED, ..Default::default() });
            m.set_brand_mark(None); // their trademark policy allows it; the credit to the map data stays
            m
        });
        if let Some(s) = b.sprite { fetch_signs(map.downgrade(), s, &cache, &runtime, cx) }
        // A countdown on screen moves once a minute. Without one, nothing is drawn.
        cx.spawn(async move |this, cx| { let mut known = 0; loop { known = crate::keyboard_moves(known).await; if this.update(cx, |_, cx| cx.notify()).is_err() { break } } }).detach();
        cx.spawn(async move |this, cx| loop {
            let to = 60 - jiff::Timestamp::now().as_second().rem_euclid(60) as u64;
            cx.background_executor().timer(Duration::from_secs(to)).await;
            if this.update(cx, |a: &mut Self, cx| { if a.counting { cx.notify() } a.remind(cx) }).is_err() { break }
        }).detach();
        // The keys are with the data. Then, twice a minute, whatever is due is asked.
        cx.spawn_in(window, async move |this, cx| {
            let _ = this.update(cx, |a: &mut Self, cx| a.take_keys(cx));
            // Keys handed over in a file, once: `TRIP_KEY=file`, as `{"aviationstack": "…", "RapidAPI": "…"}`.
            let given = std::env::var_os("TRIP_KEY").and_then(|f| serde_json::from_slice::<serde_json::Value>(&std::fs::read(f).ok()?).ok());
            for (name, k) in given.as_ref().and_then(|g| g.as_object()).into_iter().flatten() {
                let (Some(shop), Some(k)) = (live::SHOPS.iter().find(|s| s.name == name), k.as_str()) else { continue };
                let _ = this.update_in(cx, |a, w, cx| a.keep_key(shop, Some(k), w, cx));
            }
            for service in live::SERVICES {
                let Ok(read) = cx.update(|_, cx| cx.read_credentials(&live::key_name(service))) else { break };
                let Ok(Some((name, key))) = read.await else { continue };
                let (Some(shop), Ok(key)) = (live::SHOPS.iter().position(|s| s.name == name), String::from_utf8(key)) else { continue };
                // They used to be in the keyring of each device. Now they are with the data, so that every device has them.
                let kept = this.update_in(cx, |a, w, cx| a.live.keys.iter().any(|k| k.shop().service == service) || a.keep_key(&live::SHOPS[shop], Some(&key), w, cx)).unwrap_or(false);
                if kept && let Ok(gone) = cx.update(|_, cx| cx.delete_credentials(&live::key_name(service))) && let Err(e) = gone.await { log::warn!("the keyring: {e:#}") }
            }
            let _ = this.update(cx, |a, cx| { if let Some(k) = a.live.keys.first() { a.live.shop = k.shop } a.show_key(cx) });
            // `TRIP_DAV=file`, as `{"address": "…", "user": "…", "password": "…"}`: a server for this run only, to try things. Nothing of it is kept, unless it says `"keep": true`.
            let given = std::env::var_os("TRIP_DAV").and_then(|f| serde_json::from_slice::<serde_json::Value>(&std::fs::read(f).ok()?).ok());
            let login = match given {
                Some(g) => { let _ = this.update_in(cx, |a, w, cx| a.go(Page::Settings, w, cx)); let [at, user, password] = ["address", "user", "password"].map(|k| g[k].as_str().unwrap_or_default().to_string());
                    if g["keep"] == true {
                        // As if typed into the settings and checked there.
                        let _ = this.update_in(cx, |a, w, cx| { for (f, t) in [(&a.address, &at), (&a.user, &user), (&a.password, &password)] { f.update(cx, |f, cx| f.set(t, cx)) } a.check(w, cx) });
                        None
                    } else { Some((at, user, password)) } }
                None => {
                    let saved = this.update(cx, |a, _| { let kept = |k: &str| a.store.as_ref()?.here(k).ok()?.filter(|t| !t.is_empty()); Some((kept("dav_address")?, kept("dav_user").unwrap_or_default())) }).ok().flatten();
                    match saved { Some((at, user)) => { let read = cx.update(|_, cx| cx.read_credentials(&at)); let password = match read { Ok(r) => r.await.ok().flatten().and_then(|c| String::from_utf8(c.1).ok()), Err(_) => return }; let _ = this.update(cx, |a, _| if password.is_none() { a.sync.bad = Some(tr("The password is not in the keyring: enter it again.").into()) }); password.map(|p| (at, user, p)) } None => None }
                }
            };
            if let Some((at, user, password)) = login { let _ = this.update(cx, |a, cx| {
                // What is in use is what the fields show; the password as dots.
                for (f, t) in [(&a.address, &at), (&a.user, &user), (&a.password, &password)] { f.update(cx, |f, cx| f.set(t, cx)) }
                match dav::address(&at).and_then(|u| dav::Server::new(u, &user, &password)) { Ok(s) => a.sync.server = Some(s), Err(p) => a.sync.bad = Some(tr(p.0).into()) }
            }); }
            loop {
                if this.update_in(cx, |a, w, cx| { if a.sync.tried.is_none_or(|t| t.elapsed() > Duration::from_secs(55)) { a.sync_now(w, cx) } a.watch_flights(w, cx); a.watch_plane(cx); a.watch_track(w, cx); a.dig(w, cx); a.find_places(w, cx); a.look_at_the_sky(w, cx); a.look_at_money(w, cx) }).is_err() { break }
                cx.background_executor().timer(Duration::from_secs(30)).await;
            }
        }).detach();
        let now = Instant::now();
        let adding = Adding::new(window, cx);
        let today = jiff::ZonedDateTime::now().date();
        let counts = Self::counted(&data, today);
        // `TRIP_PAGE=flight:…`: begins there.
        let begin = std::env::var("TRIP_PAGE").ok().filter(|i| data.as_ref().is_ok_and(|d| d.get(i).is_some()));
        Self {
            round_only: false, tiles, at_gate: None, floors: None, floors_of: None, signs: BTreeSet::new(), place_service, pass: None, folder, store, data, editing: None, ask: None, asked: None, ask_down: 0., ask_held: None, facing: 0., typing: (None, 0, None), rails: false, splitting: false, sync: Sync { dirty: true, ..Default::default() }, shown: Shown::default(), toast: None, server: Server::Unasked, search, name, address, user, password, found: None, turns: 0., copied: None, counting: false, chosen: Chosen::default(), adding, _listening: listening,
            counts, today, past: begin.iter().map(|_| (Page::Trips, Point::default())).collect(), page: begin.map_or(Page::Trips, |i| if i.starts_with("place:") { Page::Airport(i) } else { Page::Item(i) }), scroll: ScrollHandle::new(), focus: cx.focus_handle(), map, area: Bounds::default(), pins: vec![], routes: vec![],
            runtime, cache, dark, entered: now, flight: None, arcs: None, reveal: None, pulse: None, ripple: None, springs: Springs::default(), hover: None, hover_pin: false, press: None,
            sheet: 1, sheet_at: 0., tall: Default::default(), turning: None, round: None, grip: None, pins_at: Vec::new(), down_at: None, ignore_up: false, pinching: false, two: TwoFingers::default(), clock: now, finger_down: None, taps: Taps::default(),
            began: false, last: now, times: Vec::new(), script: std::env::var_os("TRIP_SCRIPT").map(|_| now),
            live: Live { keys: vec![], shop: 0, tried: Server::Unasked, busy: false, rest: vec![], aloft: None, awaited: None, seeking: false, sought: None }, key, open: None,
        }
    }

    /// How high the map can be when the panel is under it.
    fn stops(window: &Window) -> [f32; 3] {
        let (m, [top, bottom]) = (frame::margins(window), insets());
        stops(f32::from(window.viewport_size().height - m.top - m.bottom) - if frame::ours(window) { BAR } else { 0. }, top.into(), bottom.into())
    }
    fn take_hold(&mut self, y: Pixels, cx: &mut Context<Self>) { let high = self.sheet_at; self.grip = Some(Grip { from: y, high, at: y, when: Instant::now(), speed: 0., far: 0. }); cx.notify() }
    fn pull(&mut self, y: Pixels, window: &Window, cx: &mut Context<Self>) {
        let Some(g) = &mut self.grip else { return };
        let (now, stops) = (Instant::now(), Self::stops(window));
        let took = (now - g.when).as_secs_f32();
        if took > 0.004 { g.speed = 0.5 * g.speed + 0.5 * f32::from(y - g.at) / took; (g.at, g.when) = (y, now) }
        g.far = g.far.max(f32::from(y - g.from).abs());
        self.sheet_at = (g.high + f32::from(y - g.from)).clamp(stops[0], stops[2]);
        self.springs.put(Kind::Sheet, 0, self.sheet_at);
        cx.notify();
    }
    fn let_go(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(g) = self.grip.take() else { return };
        let speed = if g.when.elapsed().as_secs_f32() < 0.1 { g.speed } else { 0. };
        // Only pressed: up from the bottom, else down to give the map its room.
        self.sheet = if g.far < 6. { if self.sheet == 2 { 1 } else { self.sheet + 1 } } else { rest(Self::stops(window), self.sheet_at, speed) };
        if self.sheet > 0 { let view = self.marks(window); self.fly(view, window, cx) }
        cx.notify();
    }

    /// The sheet with a question is pulled down to be rid of it.
    fn hold_ask(&mut self, y: Pixels, cx: &mut Context<Self>) { self.ask_held = Some((y - px(self.ask_down), Instant::now())); cx.notify() }
    fn pull_ask(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let Some((from, _)) = self.ask_held else { return };
        self.ask_down = f32::from(y - from).max(0.);
        self.springs.put(Kind::Sheet, id_of(&"pulled"), self.ask_down);
        cx.notify();
    }
    fn drop_ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, when)) = self.ask_held.take() else { return };
        // Far enough, or quick.
        if self.ask_down > 90. || self.ask_down > 24. && self.ask_down / when.elapsed().as_secs_f32().max(0.01) > 500. { self.leave_ask(window, cx) }
        self.ask_down = 0.;
        cx.notify();
    }
    fn leave_ask(&mut self, window: &mut Window, cx: &mut Context<Self>) { self.ask = None; window.focus(&self.focus, cx); cx.notify() }

    fn room(&self, window: &Window) -> Size<Pixels> {
        let (s, m) = (window.viewport_size(), frame::margins(window));
        let s = size(s.width - m.left - m.right, s.height - m.top - m.bottom);
        if wide(window) { size(s.width - px(PANEL + GAP), s.height - px(BAR + GAP)) } else { size(s.width - if frame::ours(window) { px(2. * GAP) } else { px(0.) }, px(Self::stops(window)[self.sheet.max(1)])) }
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
        if matches!(to, Page::Trips | Page::People) { self.past.clear() } else if to == Page::Settings && self.past.iter().any(|p| p.0 == Page::Settings) { return } else { self.past.push((self.page.clone(), self.scroll.offset())) }
        self.enter(to, point(px(0.), px(0.)), window, cx);
    }
    fn back(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some((page, at)) = self.past.pop() { self.enter(page, at, window, cx) }
    }
    fn enter(&mut self, page: Page, scroll: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        self.counting = false;
        self.chosen.forget();
        (self.page, self.entered, self.pulse, self.hover, self.hover_pin) = (page, Instant::now(), None, None, false);
        (self.ask, self.splitting) = (None, false);
        if let Page::Edit(id) = self.page.clone() { self.begin_editing(&id, window, cx) } else { self.editing = None }
        self.turns += 1.;
        self.scroll.set_offset(scroll);
        // What was chosen on the map has to be seen.
        if self.sheet == 2 { self.sheet = 1 }
        self.chart_map(window, cx);
    }
    /// Shows on the map what the page is about, and flies there.
    fn chart_map(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.floors.as_ref().is_some_and(|f| f.0 != self.page) { self.floors = None; self.draw_floors(cx) }
        self.watch_track(window, cx);
        let view = self.marks(window);
        self.pins_at = vec![None; self.pins.len()];
        for i in 0..self.pins.len() { self.springs.put(Kind::Pin, i, 0.); self.springs.put(Kind::Selected, i, 0.) }
        self.labels(cx);
        self.draw_arcs(0., cx);
        self.arcs = Some(Instant::now() + Duration::from_millis(450));
        self.fly(view, window, cx);
    }

    fn counted(data: &Result<Data, String>, today: Date) -> BTreeMap<String, Count> { data.iter().flat_map(|d| d.people.iter().map(|p| (p.clone(), d.count(p, today)))).collect() }

    /// After a change here: shows it, and sends it to the other devices.
    fn reload(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.show_again(window, cx);
        self.sync.dirty = true;
        self.sync_soon(window, cx);
    }

    /// A moment later, for several changes often come together.
    fn sync_soon(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.sync.server.is_none() { return }
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = this.update_in(cx, |a, w, cx| if a.sync.dirty { a.sync_now(w, cx) });
        }).detach();
    }

    /// Two arrows in a ring: they go round while the devices meet, always to the end of a turn, and are red when that failed.
    fn meeting(&mut self, level: f32, look: Look, window: &Window) -> Svg {
        let angle = self.turning.map_or(0., |t| {
            let turns = t.elapsed().as_secs_f32() / 0.9;
            // The last turn ends where it began.
            if !self.sync.busy && self.round.is_none() && turns.fract() > 0.9 || turns > 140. { self.turning = None; 0. } else { window.request_animation_frame(); -turns.fract() * std::f32::consts::TAU }
        });
        let colour = if self.sync.bad.is_some() { rgb(0xe11d48).into() } else { look.soft };
        icon("sync", 22., mix_h(colour, rgba(ORANGE).into(), level.max(0.))).with_transformation(Transformation::rotate(radians(angle)))
    }
    /// Pressed: the devices meet now, and then every service is asked, without waiting for its turn.
    fn meet(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.round.is_some() || self.script.is_some() { return }
        self.round = Some(Round { since: Instant::now(), met: false, alone: false, troubles: vec![] });
        // What failed before is tried again.
        self.live.rest.clear(); self.shown.rest.clear(); self.live.sought = None;
        self.turning.get_or_insert(Instant::now());
        self.sync_now(window, cx);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            if !this.update_in(cx, |a, w, cx| a.go_round(w, cx)).unwrap_or(false) { break }
        }).detach();
    }
    /// One step of it. False once all is asked.
    fn go_round(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(r) = &mut self.round else { return false };
        let long = r.since.elapsed() > Duration::from_secs(120);
        if self.sync.busy && !r.met && !long { return true }
        if !r.met {
            r.met = true;
            r.alone = self.sync.server.is_none() || self.sync.good.as_ref().is_none_or(|g| g.0 < r.since);
            if self.sync.server.is_none() { r.troubles.push(tr("Your devices do not meet yet: enter a server in the settings.").into()) } else if let Some(b) = &self.sync.bad { r.troubles.push(b.clone()) }
            // The archive takes minutes for each flight: it goes on by itself.
            self.dig(window, cx);
        }
        self.watch_flights(window, cx); self.watch_plane(cx); self.watch_track(window, cx); self.find_places(window, cx); self.look_at_the_sky(window, cx); self.look_at_money(window, cx);
        let waits = self.shown.found.is_some_and(|t| t.elapsed() < Duration::from_secs(3));
        if (self.live.busy || self.live.seeking || self.shown.busy || self.shown.finding || self.shown.sky || self.shown.money || waits) && !long { return true }
        let mut said = self.round.take().map(|r| r.troubles).unwrap_or_default();
        said.extend(self.not_asked());
        said.dedup();
        let text = if said.is_empty() { tr("Everything is up to date.").to_string() } else { format!("{}\n{}", tr("Everything was asked, except:"), said.join("\n")) };
        self.say_so(&text, cx);
        false
    }
    /// Flights of these days that nobody could be asked about: without a key, or with nothing left this month.
    fn not_asked(&self) -> Option<String> {
        let (d, now, month) = (self.data.as_ref().ok()?, jiff::Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        if self.live.keys.is_empty() { return d.to_ask(now, &live::SHOPS[1], true).map(|_| tr("Flights: there is no key for a service in the settings.").into()) }
        self.live.keys.iter().find(|k| !self.live.rest.iter().any(|r| r.0 == k.shop().service) && d.to_ask(now, k.shop(), true).is_some()).map(|k| { let (n, of) = d.spent(k.shop(), &month); say("Flights: {} of {} questions to {} are used this month.", &[&n.to_string(), &of.to_string(), k.shop().name]) })
    }
    fn trouble(&mut self, text: String) { if let Some(r) = &mut self.round { r.troubles.push(text) } }
    /// Another device may know the answer already: only right after hearing from them, and not at all while the server cannot be reached, unless the user asks for it.
    fn may_ask(&self) -> bool {
        if let Some(r) = &self.round { return r.met }
        let synced = self.sync.server.is_some() || self.store.as_ref().and_then(|s| s.here("dav_address").ok().flatten()).is_some_and(|a| !a.is_empty());
        !synced || !self.sync.busy && self.sync.good.as_ref().is_some_and(|g| g.0.elapsed() <= Duration::from_secs(90))
    }
    /// Where a question is marked as taken, and by whom. Nowhere if the user asks without the server.
    fn met(&self) -> Option<(dav::Server, String)> { if self.round.as_ref().is_some_and(|r| r.alone) { return None } self.sync.server.clone().zip(self.store.as_ref().map(|s| s.device().to_string())) }

    /// Takes in what the other devices changed, and sends what changed here.
    fn sync_now(&mut self, window: &Window, cx: &mut Context<Self>) {
        // A tour for photographs meets nobody. While busy, what is new waits for the end of this round.
        if self.sync.busy || self.script.is_some() { return }
        let (Some(server), Some(store)) = (self.sync.server.clone(), &self.store) else { return };
        let url = server.url().to_string();
        let seen = sync::Seen::load(store, &url).unwrap_or_default();
        (self.sync.busy, self.sync.tried) = (true, Some(Instant::now()));
        self.turning.get_or_insert(Instant::now());
        if self.page == Page::Settings { cx.notify() }
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let off = |e: tokio::task::JoinError| dav::Problem("The server cannot be reached.", e.to_string());
            let pulled = { let s = server.clone(); runtime.spawn(async move { sync::pull(&s, seen).await }).await.unwrap_or_else(|e| Err(off(e))) };
            // Forgotten or changed on the way: this round is for nothing.
            let still = |a: &Self| a.sync.server.as_ref().is_some_and(|s| s.url() == url);
            let next = this.update_in(cx, |a, w, cx| -> anyhow::Result<Option<(sync::Pack, tripview_core::Files)>> {
                if !still(a) { return Ok(None) }
                let pulled = pulled.map_err(|p| anyhow::anyhow!("{} {}", tr(p.0), p.1))?;
                let folder = a.folder.clone();
                let Some(store) = &mut a.store else { return Ok(None) };
                let quiet = pulled.quiet(store.device());
                a.sync.devices = pulled.devices(store.device());
                let taken = sync::take_in(store, &url, pulled)?;
                a.sync.bad = taken.troubles.first().map(|t| say("{} could not be read or sent: {}", &[&t.file, &t.why]));
                if !taken.changed.is_empty() {
                    a.show_again(w, cx);
                    if let Ok(d) = &a.data {
                        if let Some(l) = d.get("setting:language").and_then(|r| by_code(r.text("value")?)) { speak(l) }
                        use_miles(d.get("setting:distances").and_then(|r| r.text("value")) == Some("miles"));
                        use_fahrenheit(d.get(weather::DEGREES).and_then(|r| r.text("value")) == Some("F"));
                    }
                }
                if !taken.back.is_empty() { a.say_so(tr("A trip deleted on another device is back: something in it was changed meanwhile."), cx) }
                if quiet && !a.sync.dirty && taken.changed.is_empty() { return Ok(None) }
                let Some(store) = &a.store else { return Ok(None) };
                let pack = sync::pack(store, &url)?;
                a.sync.dirty = false;
                Ok(Some((pack, tripview_core::Files::open(folder.join("files"))?)))
            });
            let done = match next {
                Err(_) => return, // the window is closed
                Ok(Err(e)) => Err(format!("{e:#}")),
                Ok(Ok(None)) => Ok(None),
                Ok(Ok(Some((pack, files)))) => { let s = server.clone(); runtime.spawn(async move { sync::push(&s, pack, &files).await }).await.unwrap_or_else(|e| Err(off(e))).map(Some).map_err(|p| format!("{} {}", tr(p.0), p.1)) }
            };
            let _ = this.update_in(cx, |a, w, cx| {
                a.sync.busy = false;
                if !still(a) { return a.sync_now(w, cx) }
                let again = a.sync.dirty; // changed while we were talking
                match done.and_then(|s| match (s, &a.store) { (Some(s), Some(store)) => sync::sent(store, &url, &s).map(|_| Some(s)).map_err(|e| format!("{e:#}")), _ => Ok(None) }) {
                    Ok(s) => {
                        a.sync.good = Some((Instant::now(), jiff::ZonedDateTime::now().strftime("%H:%M").to_string()));
                        if let Some(s) = s {
                            // Documents that failed, or are still on their way from another device, are looked for again next time.
                            if !s.troubles.is_empty() || s.awaited > 0 { a.sync.dirty = true }
                            if let Some(t) = s.troubles.first() { a.sync.bad = Some(say("{} could not be read or sent: {}", &[&t.file, &t.why])) }
                            if s.files_down > 0 { a.show_again(w, cx) }
                        }
                        let old: Vec<String> = a.sync.taken.extract_if(.., |t| t.1.elapsed().as_secs() as i64 > sync::PATIENCE).map(|t| t.0).collect();
                        if !old.is_empty() { let s = server.clone(); a.runtime.spawn(async move { for p in old { if let Err(e) = s.remove(&p).await { log::warn!("a question taken: {e:?}") } } }); }
                        if again { a.sync_soon(w, cx) }
                    }
                    Err(e) => { log::warn!("sync: {e}"); a.sync.dirty = true; a.sync.bad = Some(e.trim().into()) }
                }
                if a.page == Page::Settings { cx.notify() }
            });
        }).detach();
    }

    /// Reads everything again, and shows the page as it is now.
    fn show_again(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(s) = &self.store else { return };
        keep_sync_file(s, &self.folder);
        self.data = Data::from(s, self.folder.clone()).map_err(|e| format!("{e:#}"));
        self.counts = Self::counted(&self.data, self.today);
        self.chosen.forget();
        self.look_for(cx);
        self.take_keys(cx);
        if let Ok(d) = &self.data {
            let there = |p: &Page| match p { Page::Trip(t) => d.trip(t).is_some(), Page::Person(p) | Page::Item(p) | Page::Pass(p) | Page::Edit(p) => d.get(p).is_some(), Page::Way(w) => !d.way(w).is_empty(), _ => true };
            self.past.retain(|p| there(&p.0));
            if !there(&self.page) { let (page, at) = self.past.pop().unwrap_or((Page::Trips, Point::default())); return self.enter(page, at, window, cx) }
        }
        self.marks(window);
        self.pins_at = vec![None; self.pins.len()];
        self.labels(cx); self.draw_arcs(9., cx);
        cx.notify();
    }

    /// Changes the data, says so, and offers to undo it.
    /// What was done, and for a while the way back.
    fn say_done(&mut self, text: String, undo: Vec<Step>, cx: &mut Context<Self>) {
        self.toast = Some(Toast { text, undo, since: Instant::now() });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(9)).await;
            let _ = this.update(cx, |a, cx| if a.toast.as_ref().is_some_and(|t| t.since.elapsed() >= Duration::from_secs(9)) { a.toast = None; cx.notify() });
        }).detach();
    }
    fn change(&mut self, text: String, steps: Vec<Step>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &mut self.store else { return };
        if steps.is_empty() { return }
        let (text, undo) = match edit::apply(s, &steps) { Ok(undo) => (text, undo), Err(e) => (say("That did not work: {}", &[&format!("{e:#}")]), vec![]) };
        (self.ask, self.splitting) = (None, false);
        window.focus(&self.focus.clone(), cx);
        self.reload(window, cx);
        self.say_done(text, undo, cx);
    }
    /// A word at the foot of the panel, for a while.
    fn say_so(&mut self, text: &str, cx: &mut Context<Self>) {
        self.toast = Some(Toast { text: text.into(), undo: vec![], since: Instant::now() });
        cx.notify();
        // Longer where there is more to read.
        let while_ = Duration::from_secs(3 + 3 * text.lines().count().saturating_sub(1) as u64);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(while_).await;
            let _ = this.update(cx, |a, cx| if a.toast.as_ref().is_some_and(|t| t.undo.is_empty() && t.since.elapsed() >= while_) { a.toast = None; cx.notify() });
        }).detach();
    }
    fn undo(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(t), Some(s)) = (self.toast.take(), &mut self.store) else { return };
        if let Err(e) = edit::apply(s, &t.undo) { self.toast = Some(Toast { text: say("That did not work: {}", &[&format!("{e:#}")]), undo: vec![], since: Instant::now() }) }
        self.reload(window, cx);
    }
    fn ask(&mut self, ask: Ask, window: &mut Window, cx: &mut Context<Self>) {
        let now = match (&ask, &self.data) { (Ask::Name(r), Ok(d)) => d.get(r).and_then(|r| r.text("name")).unwrap_or_default().to_string(), _ => String::new() };
        self.name.update(cx, |f, cx| f.set(&now, cx));
        if let Ask::Name(_) = ask { window.focus(&self.name.read(cx).focus.clone(), cx) }
        self.ask = Some(ask);
        cx.notify();
    }
    fn save_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).text().trim().to_string();
        if name.is_empty() { return }
        match self.ask.clone() {
            Some(Ask::Name(r)) => self.change(tr("Renamed.").into(), edit::rename(&r, &name), window, cx),
            Some(Ask::Whose(trip)) => { let steps = self.data.as_ref().ok().and_then(|d| edit::give_new(d, &trip, &name).ok()).unwrap_or_default(); self.change(say("Trip given to {}.", &[&name]), steps, window, cx) }
            _ => {}
        }
    }
    fn look_for(&mut self, cx: &mut Context<Self>) {
        let all = self.search.read(cx).text().to_lowercase();
        let words: Vec<_> = all.split_whitespace().collect();
        self.found = match &self.data { Ok(d) if !words.is_empty() => Some(d.trips.iter().filter(|t| { let in_it = d.words(t); words.iter().all(|w| in_it.contains(w)) }).map(|t| t.id.clone()).collect()), _ => None };
        cx.notify();
    }

    fn set_language(&mut self, l: Language, window: &Window, cx: &mut Context<Self>) {
        speak(l);
        let code = LANGUAGES.iter().find(|x| x.0 == l).unwrap().1;
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set("setting:language".into(), "value".into(), code.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }

    fn set_miles(&mut self, yes: bool, window: &Window, cx: &mut Context<Self>) {
        use_miles(yes);
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set("setting:distances".into(), "value".into(), if yes { "miles" } else { "km" }.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }

    /// Tries the server, and keeps it if it works.
    fn check(&mut self, window: &Window, cx: &mut Context<Self>) {
        if matches!(self.server, Server::Asking) { return }
        let (address, user, typed) = (self.address.read(cx).text().to_string(), self.user.read(cx).text().trim().to_string(), self.password.read(cx).text().to_string());
        let url = match dav::address(&address) { Ok(u) => u, Err(p) => { self.server = Server::Bad(tr(p.0).into()); return cx.notify() } };
        self.server = Server::Asking; cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            // Left empty, it is the one in the keyring.
            let password = if typed.is_empty() { let Ok(read) = cx.update(|_, cx| cx.read_credentials(url.as_str())) else { return }; read.await.ok().flatten().and_then(|c| String::from_utf8(c.1).ok()).unwrap_or_default() } else { typed.clone() };
            let answer = { let (url, user, password) = (url.clone(), user.clone(), password.clone()); runtime.spawn(async move { dav::check(url, &user, &password).await }).await };
            let kept = if matches!(answer, Ok(Ok(_))) && !typed.is_empty() { let Ok(write) = cx.update(|_, cx| cx.write_credentials(url.as_str(), &user, password.as_bytes())) else { return }; write.await } else { Ok(()) };
            let _ = this.update_in(cx, |a, w, cx| {
                let mut found = None;
                a.server = match answer {
                    Ok(Ok(_)) => {
                        let saved = a.store.as_ref().map(|s| s.set_here("dav_address", url.as_str()).and_then(|_| s.set_here("dav_user", &user)));
                        match (saved, kept) {
                            (Some(Err(e)), _) => Server::Bad(say("That did not work: {}", &[&format!("{e:#}")])),
                            (_, Err(e)) => Server::Bad(say("The password could not be kept in the keyring: {}", &[&format!("{e:#}")])),
                            _ => { found = dav::Server::new(url.clone(), &user, &password).ok(); a.password.update(cx, |f, cx| f.set(&password, cx)); Server::Good("It works, and it is saved.") }
                        }
                    }
                    Ok(Err(p)) => Server::Bad(if p.1.is_empty() { tr(p.0).into() } else { format!("{} ({})", tr(p.0), p.1) }),
                    Err(e) => Server::Bad(say("That did not work: {}", &[&e.to_string()])),
                };
                cx.notify();
                if let Some(s) = found { a.sync = Sync { server: Some(s), dirty: true, busy: a.sync.busy, ..Default::default() }; a.sync_now(w, cx) }
            });
        }).detach();
    }
    fn forget(&mut self, cx: &mut Context<Self>) {
        let Some(s) = &self.store else { return };
        if let Ok(Some(old)) = s.here("dav_address") { if !old.is_empty() { cx.delete_credentials(&old).detach_and_log_err(cx) } }
        for k in ["dav_address", "dav_user"] { if let Err(e) = s.set_here(k, "") { log::error!("{e:#}") } }
        for f in [&self.address, &self.user, &self.password] { f.update(cx, |f, cx| f.set("", cx)) }
        self.sync = Sync { busy: self.sync.busy, dirty: true, ..Default::default() };
        self.server = Server::Good("Forgotten.");
        cx.notify();
    }

    /// The whole world, seen from between the places given.
    fn world(room: Size<Pixels>, spots: &[Spot]) -> Pose {
        let small = f32::from(room.width.min(room.height)) as f64;
        Pose { lon: if spots.is_empty() { 10. } else { spots[0].0 }, lat: 32., zoom: (small * 0.88 * std::f64::consts::PI / 512.).log2(), pitch: 0., bearing: 0. }
    }

    /// Puts the page's pins and routes on the map, and says where to look.
    fn marks(&mut self, window: &Window) -> Pose {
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
                (pins, routes) = network(d, trips.iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)).filter(on).filter(goes));
                let spots: Vec<Spot> = pins.iter().map(|p| p.at).collect();
                match fit(&spots, room) { Some(p) if p.zoom > 2.2 && (self.rails || matches!(self.page, Page::Person(_))) => p, _ if self.page == Page::Trips => Self::world(room, &[]), _ => Self::world(room, &spots) }
            }
            Page::Airport(p) => {
                (pins, routes) = network(d, d.at_airport(p).into_iter());
                match d.spot(p).or_else(|| d.airport(p).map(|a| (a.lon, a.lat))) { Some(at) if pins.len() < 2 => { pins = vec![Pin { at, name: d.airport_town(p), go: self.page.clone(), chosen: true }]; Pose { lon: at.0, lat: at.1, zoom: 12.5, pitch: 0.6, bearing: 0. } } _ => fit(&pins.iter().map(|p| p.at).collect::<Vec<_>>(), room).unwrap_or(Self::world(room, &[])) }
            }
            Page::Settings | Page::Add | Page::Licences | Page::Libraries(_) | Page::Licence(_) => Self::world(room, &[]),
            Page::Stats(_) | Page::Card(_) | Page::Flights(..) => {
                (pins, routes) = network(d, counted.iter().filter_map(|i| d.get(i)));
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
                        [Pin { at, .. }] => Pose { lon: at.0, lat: at.1, zoom: 16.4, pitch: 0.96, bearing: -0.35 },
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
    fn show_gates(&mut self, place: &str, gate: Option<String>, window: &Window, cx: &mut Context<Self>) {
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
    fn fetch_floors(&mut self, place: &str, at: Spot, gate: Option<String>, window: &Window, cx: &mut Context<Self>) {
        use crate::floors::{self, Floors};
        let page = self.page.clone();
        if let Some((_, f, on)) = self.floors.as_mut().filter(|f| f.0 == page) { if let Some(l) = gate.and_then(|g| f.of_gate(&g)) { *on = l; self.draw_floors(cx) } return }
        let Ok(d) = &self.data else { return };
        let answer = d.get(&floors::id(place)).and_then(|a| a.get("answer"));
        let old = answer.and_then(|a| std::fs::read(d.path(a["file"].as_str()?)?).ok()).and_then(|b| Floors::open(&b));
        let young = answer.and_then(|a| a["asked"].as_str()?.parse::<jiff::Timestamp>().ok()).is_some_and(|t| jiff::Timestamp::now().duration_since(t).as_hours() < floors::FRESH * 24);
        if young && let Some(f) = old { return self.take_floors(f, gate, cx) }
        if self.floors_of.is_some() { return }
        self.floors_of = Some(place.into());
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
    fn take_floors(&mut self, f: crate::floors::Floors, gate: Option<String>, cx: &mut Context<Self>) {
        let on = gate.as_ref().and_then(|g| f.of_gate(g)).or_else(|| f.first());
        let Some(on) = on.filter(|_| f.levels.len() > 1) else { if gate.is_none() { self.say_so(tr("The map does not know the floors of this airport."), cx) } return };
        self.springs.put(Kind::Selected, id_of(&"floors"), f.levels.iter().position(|l| *l == on).unwrap_or(0) as f32);
        self.floors = Some((self.page.clone(), f, on));
        self.draw_floors(cx);
    }
    /// The floor that is chosen, instead of the gates of all floors.
    fn draw_floors(&mut self, cx: &mut Context<Self>) {
        let (dark, cache) = (self.dark, self.cache.clone());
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
            } else if !there && shape.is_none() { m.set_style(load(dark, &cache).style) }
            m.set_source_below_labels("floors", true);
            if let Err(e) = m.set_source("floors", shape.as_deref().unwrap_or(r#"{"type":"FeatureCollection","features":[]}"#), cx) { log::error!("the floors: {e}") }
            cx.notify();
        });
        cx.notify();
    }
    fn face_north(&mut self, window: &Window, cx: &mut Context<Self>) {
        let to = Pose { pitch: 0., bearing: 0., ..self.pose(cx) };
        self.fly(to, window, cx);
    }

    /// The names under the pins, which the map keeps clear of its own.
    fn labels(&mut self, cx: &mut Context<Self>) {
        let (ink, halo) = if self.dark { ("#ffffff", "#10151c") } else { ("#1b2430", "#ffffff") };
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
    fn draw_arcs(&mut self, t: f32, cx: &mut Context<Self>) {
        let many = self.routes.len() > 20;
        let most = self.routes.iter().map(|r| r.times).max().unwrap_or(1);
        let wait = (0.9 / self.routes.len().max(1) as f32).min(0.18);
        let (mut air, mut ground) = (vec![], vec![]);
        // One flight alone, whose real way is known: that, coloured by height. Where nobody heard it, a thin grey line.
        let mut real = vec![];
        if let (Some(k), Some(r)) = (&self.shown.track, self.routes.first()) {
            let n = ((ease(t / 1.6) * k.points.len() as f32) as usize).min(k.points.len());
            let line = |a: Spot, b: Spot, x: [f32; 3], y: [f32; 3], a_: f32, w: f32| { let c = |c: [f32; 3]| pack_color(MapColour { r: c[0], g: c[1], b: c[2], a: a_ }); ArcInstance { source: [a.0 as f32, a.1 as f32], target: [b.0 as f32, b.1 as f32], source_color: c(x), target_color: c(y), width_px: w, filter: f32::NAN } };
            let (at, grey) = (|p: &track::Point| (p.lon, p.lat), [0.5, 0.55, 0.62]);
            let far_off = |p: &track::Point, s: Spot| tripview_core::airports::distance([p.lon, p.lat], [s.0, s.1]) > 5.;
            if let Some(p) = k.points.first().filter(|p| far_off(p, r.from)) { real.push(line(r.from, at(p), grey, grey, 0.6, 1.6)) }
            for i in 0..n.saturating_sub(1) { let (p, q) = (&k.points[i], &k.points[i + 1]); real.push(if k.heard(i) { line(at(p), at(q), track::colour(p), track::colour(q), 1., 3.4) } else { line(at(p), at(q), grey, grey, 0.6, 1.6) }) }
            if let Some(p) = k.points.last().filter(|p| n == k.points.len() && far_off(p, r.to)) { real.push(line(at(p), r.to, grey, grey, 0.6, 1.6)) }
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
        self.map.update(cx, |m, cx| {
            m.set_arc_layer("flights", Arc::new(ArcSet::new(air)), ArcStyle { height: 0.14, ..Default::default() }, cx);
            m.set_arc_layer("track", Arc::new(ArcSet::new(real)), ArcStyle { height: 0., ..Default::default() }, cx);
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

    /// Remembers it, on this device only.
    fn keep_style(&self) { if let Some(s) = &self.store { if let Err(e) = s.set_here("dark", if self.dark { "yes" } else { "no" }) { log::error!("{e:#}") } } }

    fn load_style(&mut self, cx: &mut Context<Self>) {
        let b = load(self.dark, &self.cache);
        self.map.update(cx, |m, cx| { m.set_style(b.style); cx.notify() });
        self.draw_floors(cx);
        if let Some(s) = b.sprite { fetch_signs(self.map.downgrade(), s, &self.cache, &self.runtime, cx) }
        self.labels(cx);
    }

    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "stats") { return self.play_stats(t, window, cx) }
        // A finger drawn across the statistics from its fourth second on: `TRIP_SWIPE=x,y,x,y`, from where to where.
        if std::env::var("TRIP_SCRIPT").is_ok_and(|s| s == "swipe") {
            if self.page != Page::Stats(ME.into()) { self.go(Page::Stats(ME.into()), window, cx) }
            let way: Vec<f32> = std::env::var("TRIP_SWIPE").unwrap_or_default().split(',').filter_map(|n| n.parse().ok()).collect();
            if let [ax, ay, bx, by] = way[..] && t > 4. && !self.ignore_up {
                self.ignore_up = true;
                cx.spawn_in(window, async move |_, cx| {
                    for i in 0..=20 {
                        let (k, phase) = (i as f32 / 20., match i { 0 => gpui::TouchPhase::Started, 20 => gpui::TouchPhase::Ended, _ => gpui::TouchPhase::Moved });
                        let at = point(px(ax + (bx - ax) * k), px(ay + (by - ay) * k));
                        let _ = cx.update(|w, cx| w.dispatch_event(gpui::PlatformInput::Touch(gpui::TouchEvent { id: gpui::TouchId(1), phase, position: at, predicted_position: None, force: None }), cx));
                        cx.background_executor().timer(Duration::from_millis(16)).await;
                    }
                }).detach();
            }
            if t > 12. { cx.quit() }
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
            if (3. ..9.).contains(&t) { self.scroll.set_offset(point(px(0.), -self.scroll.max_offset().y * ((t - 3.) / 3.).min(1.))) }
            if t > 12. && self.ask.is_none() && self.toast.is_some() { self.toast = None; self.ask(Ask::Delete(std::env::var("TRIP_SCRIPT").unwrap_or_default()[5..].into()), window, cx) }
            if t > 17. { cx.quit() }
            if t > 12. { return }
            if t > 14. { cx.quit() }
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
        // One item by its id, by day and in the dark.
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
        let ask = if (18. ..20.).contains(&t) { Some(Ask::Merge(id)) } else if (21. ..24.).contains(&t) { Some(Ask::Whose(friend)) } else { None };
        if ask != self.ask { self.ask = ask }
        if t > 32. { cx.quit() }
    }

    /// The statistics from top to bottom, unfolded, filtered, and in the dark.
    fn play_stats(&mut self, t: f32, window: &mut Window, cx: &mut Context<Self>) {
        let owed = self.data.as_ref().ok().and_then(|d| d.flown(ME, self.today).find(|r| d.owed(r).is_some()).map(|r| r.id.clone()));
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

    /// The plane one flew on, over the sky of that hour. Without its picture, only what is known of it in words.
    fn sky(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Option<Div> {
        let d = self.data.as_ref().ok()?; let r = d.get(item)?;
        let (plane, hour) = (d.plane(r)?, d.begins(r).filter(|m| !m.day_only).map_or(12, |m| m.local.hour()));
        let come = ease_out(self.entered.elapsed().as_secs_f32() / 1.1);
        let id = id_of(&Button::Copy("the plane".into())); let level = self.level(id);
        let near = plane.picture.as_ref().and_then(|p| match p.near { Match::Same => None, Match::Then(d) => Some(say("This very plane, as it looked on {}", &[&date(d)])), Match::Similar => Some(tr("The picture is of a similar plane").into()), Match::Blank => Some(tr("The picture is without its livery").to_string()) });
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
            let high = p.high * k;
            div().id(id).relative().h(px(high + 64.)).w_full().overflow_hidden().rounded(px(14.)).bg(linear_gradient(180., linear_color_stop(rgb(top), 0.), linear_color_stop(rgb(low), 1.)))
                .children((!(5..=20).contains(&hour)).then(|| div().absolute().inset_0().children(stars(wide + 20., (high + 64.) / 2.))))
                .child(div().absolute().top(px(34. - 4. * level + 10. * (1. - come))).left(px(8. + wide * 1.05 * (1. - come))).w(px(wide)).h(px(high)).child(img(p.path).size_full()).children(marks))
                .child(touchable(id, cx.entity(), 14., look.wave))
        });
        let model = plane.model.clone().map(|m| self.copyable("plane model", m.clone(), look, div().text_sm().font_weight(FontWeight::BOLD).child(m), cx));
        let tail = plane.registration.map(|n| self.sign("tail", tr("Tail number").into(), n, look, cx));
        let old = plane.age.map(|a| div().text_xs().text_color(look.soft).child(say("{} old on the day", &[&years(a)])));
        let again = (plane.flown > 0).then(|| div().text_xs().text_color(rgba(ORANGE)).child(tr("You have flown on this very plane before")));
        Some(div().mb_3().children(scene).child(div().pt_2().px_1().flex().items_center().gap_3().child(div().flex_1().min_w_0().children(model).children(old).children(near.map(|n| div().text_xs().text_color(look.soft).child(n))).children(again)).children(tail)))
    }

    /// Asks about the flight that is due, one at a time, and writes down the answer.
    fn watch_flights(&mut self, window: &Window, cx: &mut Context<Self>) {
        // A tour for photographs asks nobody.
        if self.live.busy || self.script.is_some() { return }
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let (now, month) = (jiff::Timestamp::now(), jiff::ZonedDateTime::now().strftime("%Y-%m").to_string());
        let pressed = self.round.is_some();
        // The first service that has something to be asked, and room for it this month.
        let due = self.live.keys.iter().filter(|k| !self.live.rest.iter().any(|r| r.0 == k.shop().service && r.1 > Instant::now())).find_map(|k| {
            let (f, (spent, limit)) = (d.to_ask(now, k.shop(), pressed)?, d.spent(k.shop(), &month));
            let numbers = d.known_as(f, k.shop());
            // A third of the month is left to the flights still to come.
            let room = if live::late(f, now) { limit - limit / 3 } else { limit };
            (spent + k.shop().cost * numbers.len() as u64 <= room).then(|| (k.clone(), f, numbers))
        });
        let Some((key, f, numbers)) = due else {
            // Nothing is due: since when does a plane fly? Once for each, and only while plenty is left for the flights.
            if pressed { return }
            let Some(tail) = d.plane_unknown().map(String::from) else { return };
            let Some(key) = self.live.keys.iter().find(|k| !k.shop().today && !self.live.rest.iter().any(|r| r.0 == k.shop().service && r.1 > Instant::now()) && { let (n, of) = d.spent(k.shop(), &month); n + of / 3 < of }).cloned() else { return };
            self.live.busy = true;
            let runtime = self.runtime.clone();
            cx.spawn_in(window, async move |this, cx| {
                let shop = key.shop();
                let answer = runtime.spawn(live::since(key, tail.clone(), now)).await.unwrap_or_else(|e| Err(live::Trouble::Other(e.to_string())));
                let _ = this.update_in(cx, |a, window, cx| {
                    a.live.busy = false;
                    let Some(s) = &mut a.store else { return };
                    let (id, mine) = (live::budget_id(shop, &month), format!("calls/{}", s.device()));
                    let before = s.get(&id).ok().flatten().and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
                    if let Err(e) = s.edit(|e| { e.set(&id, &mine, before + 1)?; if let Ok(v) = &answer { e.set(&live::plane_id(&tail), "answer", v.clone())? } Ok(()) }) { log::error!("live: {e:#}") }
                    if let Err(e) = answer { log::warn!("the age of a plane: {e:?}"); a.live.rest.push((shop.service, Instant::now() + Duration::from_secs(3600))) }
                    a.reload(window, cx);
                });
            }).detach();
            return
        };
        let (flight, title) = (f.clone(), format!("{} · {} → {}", d.called_by(f), f.text("from").map(|p| d.town(p)).unwrap_or_default(), f.text("to").map(|p| d.town(p)).unwrap_or_default()));
        self.live.busy = true;
        // The same words on every device that knows the same.
        let question = format!("{} {} {}", key.shop().service, flight.id, d.get(&live::answer_id(&flight.id, key.shop().service)).and_then(|a| a.get("answer")?["asked"].as_str()).unwrap_or("never"));
        let meet = self.met();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let shop = key.shop();
            if let Some((server, device)) = meet {
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    // Another device is asking: its answer comes with the next round.
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a question: {other:?}") } a.live.busy = false; a.live.rest.retain(|r| r.0 != shop.service); a.live.rest.push((shop.service, Instant::now() + Duration::from_secs(60))); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let (answer, asked) = runtime.spawn(live::ask(key, flight.clone(), numbers, now)).await.unwrap_or_else(|e| (Err(live::Trouble::Other(e.to_string())), 1));
            let _ = this.update_in(cx, |a, window, cx| {
                a.live.busy = false;
                // The call is counted even if it failed: they count it too.
                let count = |a: &mut Self| -> anyhow::Result<()> {
                    let Some(s) = &mut a.store else { return Ok(()) };
                    let (id, mine) = (live::budget_id(shop, &month), format!("calls/{}", s.device()));
                    let before = s.get(&id)?.and_then(|r| r.get(&mine)?.as_u64()).unwrap_or(0);
                    s.edit(|e| e.set(&id, &mine, before + shop.cost * asked))
                };
                let done = count(a).and_then(|_| match answer {
                    Ok(reply) => {
                        let id = live::answer_id(&flight.id, shop.service);
                        let Some(s) = &mut a.store else { return Ok(false) };
                        let before = s.get(&id)?.and_then(|r| r.get("answer").cloned());
                        // One that was known and is missing now is kept as it was, and only asked again later.
                        let after = reply.map(|r| match &before { Some(b) => live::kept(b, r), None => r }).unwrap_or_else(|| match &before { Some(b) => { let mut b = b.clone(); b["asked"] = now.to_string().into(); b } None => live::nothing(now) });
                        s.edit(|e| e.set(&id, "answer", after.clone()))?;
                        Ok(before.is_some())
                    }
                    Err(e) => {
                        // Try again later, not every minute.
                        let (wait, why) = match e { live::Trouble::Key => (6 * 3600, tr("The key is refused.").to_string()), live::Trouble::Enough => (3600, tr("The service says it was asked too often.").to_string()), live::Trouble::Other(e) => (600, say("The service cannot be reached: {}", &[&e])) };
                        a.live.rest.retain(|r| r.0 != shop.service); a.live.rest.push((shop.service, Instant::now() + Duration::from_secs(wait))); a.live.tried = Server::Bad(format!("{}: {why}", shop.name)); a.trouble(format!("{}: {why}", shop.name));
                        Ok(false)
                    }
                });
                a.reload(window, cx);
                match done {
                    // What the very first answer says is no news.
                    Ok(true) => {
                        let news = a.data.as_ref().ok().and_then(|d| d.get(&flight.id)).map(|after| live::news(&flight, after)).unwrap_or_default();
                        if !news.is_empty() { let text = news.iter().map(live::sentence).collect::<Vec<_>>().join("\n"); a.say_so(&format!("{title}\n{text}"), cx); tell(title, text) }
                    }
                    Ok(false) => {}
                    Err(e) => log::error!("live: {e:#}"),
                }
            });
        }).detach();
    }
    /// The track of the flight on the page, if it is on this device.
    fn open_track(&mut self) {
        let Page::Item(i) = &self.page else { (self.shown.flight, self.shown.track, self.shown.at, self.shown.whole) = (String::new(), None, None, None); return };
        if *i != self.shown.flight { (self.shown.flight, self.shown.track, self.shown.at, self.shown.whole) = (i.clone(), None, None, None) }
        if self.shown.track.is_some() && self.shown.whole.is_none() { return }
        let Ok(d) = &self.data else { return };
        let file = d.get(&track::id(i)).and_then(|a| d.path(a.get("answer")?["file"].as_str()?));
        if let Some(t) = file.and_then(|f| Track::open(&std::fs::read(f).ok()?)) { (self.shown.track, self.shown.whole, self.shown.at) = (Some(t), None, None) }
    }
    /// Fetches the real track: of the flight on the page, or of one that has just landed. Each once.
    fn watch_track(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.busy || self.script.is_some() { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let page = match &self.page { Page::Item(i) => d.get(i), _ => None };
        let Some((flight, leg, flying)) = page.into_iter().chain(d.landed(now)).filter(|r| self.shown.rest.get(&r.id).is_none_or(|t| *t < Instant::now())).find_map(|r| { let (l, f) = d.leg(r, now)?; Some((r.id.clone(), l, f)) }) else { return };
        let recent = flying && self.shown.flight == flight && self.shown.track.is_some() && self.shown.whole.is_some_and(|t| t.elapsed() < Duration::from_secs(300));
        let known = d.get(&track::hex_id(&leg.tail)).and_then(|a| a.get("answer").cloned());
        let said = live::SERVICES.iter().find_map(|s| d.get(&live::answer_id(&flight, s))?.get("answer")?["hex"].as_str().map(str::to_lowercase)).filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
        self.shown.busy = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            type Got = Result<(Option<String>, Option<Vec<u8>>, Option<Track>), String>;
            let (l, k) = (leg.clone(), known.clone());
            let got: Got = runtime.spawn(async move {
                let hex = match k.as_ref().map(|k| k["hex"].as_str()) { Some(Some(h)) => Some(h.to_string()), _ if said.is_some() => said, _ => track::hex(&l.tail).await? };
                let Some(h) = &hex else { return Ok((None, None, None)) };
                if flying { let t = track::follow(h, &l, recent).await?; return Ok((hex, None, t)) }
                let file = track::fetch(h, &l).await?;
                Ok((hex, file, None))
            }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.busy = false;
                let (hex, file, live) = match got { Ok(g) => g, Err(e) => { log::warn!("a track: {e}"); a.trouble(tr("The way a plane flew: the service did not answer.").into()); a.shown.rest.insert(flight, Instant::now() + Duration::from_secs(600)); return } };
                if flying {
                    a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(if live.is_some() { 55 } else { 600 }));
                    if let Some(t) = live && a.shown.flight == flight {
                        match &mut a.shown.track { Some(old) if recent => { let n = old.points.len(); old.grow(t); if old.points.len() == n { a.shown.whole = a.shown.whole.filter(|w| w.elapsed() < Duration::from_secs(120)) } } _ => (a.shown.track, a.shown.whole, a.shown.at) = (Some(t), Some(Instant::now()), None) }
                        // Where it is now is the end of its track.
                        if let Some(p) = a.shown.track.as_ref().and_then(|t| t.points.last()) { a.live.aloft = (!p.ground && now.as_second() as f64 - p.at < 300.).then(|| (flight.clone(), live::Aloft { lon: p.lon, lat: p.lat, track: p.way, height: p.feet.map(|f| f * 0.3048), km_h: p.knots.map(|k| k * 1.852), old: 0., callsign: String::new() })) }
                        a.draw_arcs(9., cx);
                    }
                }
                let Some(s) = &mut a.store else { return };
                let folder = a.folder.join("files");
                let times = file.as_ref().and_then(|b| { let d = a.data.as_ref().ok()?; Some(Track::open(b)?.times(&leg, d.zones(d.get(&flight)?))) }).unwrap_or_else(|| json!({}));
                let write = || -> anyhow::Result<bool> {
                    let news = known.is_none() && hex.is_some();
                    if flying && !news { return Ok(false) }
                    let id = file.as_ref().map(|b| tripview_core::Files::open(folder)?.put(b).map(|f| (f, b.len()))).transpose()?;
                    s.edit(|e| {
                        if news { e.set(&track::hex_id(&leg.tail), "answer", json!({ "asked": now.to_string(), "hex": hex }))? }
                        if flying { return Ok(()) }
                        if let Some((f, n)) = &id { e.set(f, "name", format!("Track {} {}", leg.tail, now.strftime("%Y-%m-%d")))?; e.set(f, "type", "application/gzip")?; e.set(f, "bytes", *n)? }
                        e.set(&track::id(&flight), "answer", json!({ "asked": now.to_string(), "by": "adsb.lol", "file": id.map(|i| i.0), "fields": times }))
                    })?;
                    Ok(true)
                };
                match write() {
                    Ok(true) => { a.reload(window, cx); if a.shown.flight == flight && a.shown.track.is_some() && !flying { a.chart_map(window, cx) } }
                    Ok(false) => {}
                    Err(e) => { log::error!("a track: {e:#}"); a.shown.rest.insert(flight, Instant::now() + Duration::from_secs(600)); }
                }
            });
        }).detach();
    }
    /// Looks in the archive for the track of a flight that was added late, one at a time, and each once for all devices.
    fn find_places(&mut self, window: &Window, cx: &mut Context<Self>) {
        // Not more than one question a second: their rule.
        if self.shown.finding || self.script.is_some() || self.shown.found.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) { return }
        // Another device may have it already.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let Some(service) = places::service(d) else { return };
        let Some(sought) = places::missing(d).into_iter().find(|s| self.shown.rest.get(&s.place).is_none_or(|t| *t < Instant::now())) else { return };
        let meet = self.met();
        self.shown.finding = true;
        let (runtime, now) = (self.runtime.clone(), jiff::Timestamp::now());
        cx.spawn_in(window, async move |this, cx| {
            if let Some((server, device)) = meet {
                let question = format!("place {} {}", sought.place, sought.words());
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a place: {other:?}") } a.shown.finding = false; a.shown.rest.insert(sought.place.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let s = sought.clone();
            let got = runtime.spawn(async move { places::ask(&service, &s).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.finding = false; a.shown.found = Some(Instant::now());
                let kept = got.and_then(|mut v| { v["asked"] = now.to_string().into(); let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| e.set(&places::answer_id(&sought.place), "answer", v)).map_err(|e| format!("{e:#}")) });
                match kept {
                    Ok(_) => a.reload(window, cx),
                    Err(e) => { log::warn!("looking for a place: {e}"); a.trouble(refused(&e, tr("New places: the service did not answer."))); a.shown.rest.insert(sought.place, Instant::now() + Duration::from_secs(3600)); }
                }
            });
        }).detach();
    }
    /// Asks about the weather of the trips to come, one place at a time.
    fn look_at_the_sky(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.sky || self.script.is_some() { return }
        // Another device may have it already.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let (now, rest) = (jiff::Timestamp::now(), |k: &str| self.shown.rest.get(&weather::answer_id(k)).is_some_and(|t| *t > Instant::now()));
        let Some((key, _)) = weather::due(d, now, self.today, if self.round.is_some() { weather::PRESSED } else { weather::FRESH }, rest) else { return };
        let meet = self.met();
        // The same for all who look within the same hour, and another one later.
        let question = format!("weather {key} {}", now.as_second() / if self.round.is_some() { 60 } else { 3600 });
        self.shown.sky = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let id = weather::answer_id(&key);
            if let Some((server, device)) = meet {
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking the weather: {other:?}") } a.shown.sky = false; a.shown.rest.insert(id.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let got = runtime.spawn(async move { weather::ask(&key, now).await }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.sky = false;
                let kept = got.and_then(|v| { let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| e.set(&id, "answer", v)).map_err(|e| format!("{e:#}")) });
                match kept { Ok(_) => { a.reload(window, cx); a.look_at_the_sky(window, cx) } Err(e) => { log::warn!("the weather: {e}"); a.trouble(refused(&e, tr("The weather: the service did not answer."))); a.shown.rest.insert(id, Instant::now() + Duration::from_secs(1800)); } }
            });
        }).detach();
    }
    /// What foreign money is worth, once a day while a trip needs it.
    fn look_at_money(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.money || self.script.is_some() || !self.may_ask() || self.shown.rest.get(money::ANSWER).is_some_and(|t| *t > Instant::now()) { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        if !money::due(d, now, self.today, if self.round.is_some() { money::PRESSED } else { money::FRESH }) { return }
        self.shown.money = true;
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let got = runtime.spawn(money::ask(now)).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.money = false;
                let kept = got.and_then(|v| { let s = a.store.as_mut().ok_or_else(|| "no data".to_string())?; s.edit(|e| e.set(money::ANSWER, "answer", v)).map_err(|e| format!("{e:#}")) });
                match kept { Ok(_) => a.reload(window, cx), Err(e) => { log::warn!("money: {e}"); a.trouble(refused(&e, tr("Money: the service did not answer."))); a.shown.rest.insert(money::ANSWER.into(), Instant::now() + Duration::from_secs(3600)); } }
            });
        }).detach();
    }
    /// The money of these countries, a line each, with what it is worth if that is known.
    fn money_of(&self, lands: &[&str], look: Look) -> Option<Div> {
        let d = self.data.as_ref().ok()?;
        let all: std::collections::BTreeSet<_> = lands.iter().filter_map(|l| money::of(l)).filter(|m| m.code != "EUR").collect();
        let worth: Vec<_> = all.iter().map(|m| (m, money::worth(d, m.code, jiff::Timestamp::now()))).collect();
        let day_of = worth.iter().find_map(|w| w.1.as_ref().map(|w| w.day));
        (!all.is_empty()).then(|| card(look).flex().flex_col().gap_1().text_sm().children(worth.iter().map(|(m, w)| div().flex().justify_between().gap_3()
            .child(div().min_w_0().truncate().child(format!("{} ({})", m.name(), m.code))).children(w.as_ref().map(|w| div().flex_none().font_weight(FontWeight::BOLD).child(w.text.clone())))))
            .children(day_of.map(|t| div().pt_1().text_xs().text_color(look.soft).child(format!("{} · {}", money::CREDIT, day(t))))))
    }
    fn keep_setting(&mut self, id: &str, to: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set(id.into(), "value".into(), to.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }
    /// Fetches the map around the places of a trip, for when there is no internet, or takes it away again.
    fn keep_map(&mut self, trip: &str, window: &Window, cx: &mut Context<Self>) {
        let (Some(folder), Ok(d), None) = (kept_maps(&self.cache), &self.data, &self.shown.map) else { return };
        if maps::is_kept(&folder, trip) {
            let others = d.trips.iter().filter(|t| t.id != trip && maps::is_kept(&folder, &t.id)).flat_map(|t| maps::tiles(&maps::spots(d, &t.id))).collect();
            let gone = maps::remove(&folder, trip, maps::tiles(&maps::spots(d, trip)), others);
            self.shown.maps = None;
            return match gone { Ok(()) => self.say_so(tr("The map of this trip is no longer on this device."), cx), Err(e) => { log::error!("removing a map: {e}"); self.say_so(tr("The map could not be removed."), cx) } };
        }
        let tiles = maps::tiles(&maps::spots(d, trip));
        if tiles.is_empty() { return self.say_so(tr("Nothing of this trip is on the map yet."), cx) }
        let done = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        self.shown.map = Some((trip.into(), done.clone(), tiles.len()));
        let (runtime, trip) = (self.runtime.clone(), trip.to_string());
        let task = runtime.spawn(async move { maps::keep(maps::service(), folder, &trip, tiles, done).await });
        cx.spawn_in(window, async move |this, cx| {
            // How far it is, some times a second.
            while !task.is_finished() { cx.background_executor().timer(Duration::from_millis(250)).await; if this.update(cx, |_, cx| cx.notify()).is_err() { return } }
            let got = task.await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update(cx, |a, cx| {
                a.shown.map = None; a.shown.maps = None;
                match got { Ok((_, all)) => a.say_so(tr(if all { "The map of this trip is now on this device." } else { "Most of the map is here. No more is allowed at once: press again for the rest." }), cx), Err(e) => { log::warn!("keeping the map: {e}"); a.say_so(tr("The map could not be fetched. What came is kept: try again later."), cx) } }
            });
        }).detach();
        cx.notify();
    }
    /// The days of a trip that the weather is known of: one narrow column each, with the town where it changes.
    fn forecast(&self, trip: &str, look: Look) -> Option<Div> {
        let d = self.data.as_ref().ok()?;
        if !weather::wanted(d) { return None }
        let now = jiff::Timestamp::now();
        let mut town = String::new();
        let days: Vec<Div> = weather::days(d, trip, self.today).into_iter().filter_map(|(day, place)| {
            let w = weather::on(d, &place, day, now)?;
            let here = d.city(&place);
            // A hotel is not a town: only where one can be named, and only when it is another.
            let here = if d.code(&place).is_some() { here } else { d.get(&place).and_then(|p| p.text("city")).unwrap_or_default().into() };
            let new = !here.is_empty() && here != town; if new { town = here }
            let rainy = w.rain.filter(|r| *r >= 20);
            Some(div().w(px(62.)).flex().flex_col().items_center().gap_1().text_xs()
                .child(div().w_full().h(px(18.)).text_center().truncate().text_color(look.soft).when(new, |e| e.child(town.clone())))
                .child(div().font_weight(FontWeight::BOLD).child(format!("{} {}", crate::words::weekday_name(day.weekday().to_monday_zero_offset() as usize), day.day())))
                .child(icon(weather::called(w.code).1, 20., sky_colour(w.code, look)))
                .child(div().flex().gap_1().child(div().font_weight(FontWeight::BOLD).child(warm(w.high))).child(div().text_color(look.soft).child(warm(w.low))))
                .child(div().h(px(18.)).text_color(mix(BLUE, 0x8db4ffff, look.night)).children(rainy.map(|r| format!("{r}%")))))
        }).collect();
        (!days.is_empty()).then(|| card(look).child(div().flex().flex_wrap().gap_y_3().children(days)).child(div().pt_1().text_xs().text_color(look.soft).child(weather::CREDIT)))
    }
    fn set_places(&mut self, to: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(s) = &mut self.store { if let Err(e) = edit::apply(s, &[Step::Set(places::SETTING.into(), "value".into(), to.into())]) { log::error!("{e:#}") } }
        self.reload(window, cx);
    }
    fn dig(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.shown.digging.is_some() || self.script.is_some() || self.round_only { return }
        // Another device may have it already, as with the questions about flights.
        if !self.may_ask() { return }
        let Ok(d) = &self.data else { return };
        let now = jiff::Timestamp::now();
        let page = match &self.page { Page::Item(i) => Some(i.as_str()), _ => None };
        let Some((flight, leg)) = d.to_dig(page, now).find(|(r, _)| self.shown.rest.get(&r.id).is_none_or(|t| *t < Instant::now())).map(|(r, l)| (r.id.clone(), l)) else { return };
        let known = d.get(&track::hex_id(&leg.tail)).and_then(|a| a.get("answer")?["hex"].as_str().map(String::from));
        let meet = self.met();
        self.shown.digging = Some(flight.clone()); cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let (l, k) = (leg.clone(), known.clone());
            if let Some((server, device)) = meet {
                let question = format!("archive {flight} {}", leg.sought());
                let took = runtime.spawn(async move { sync::take(&server, &question, &device, now).await }).await;
                let mine = this.update(cx, |a, _| match took {
                    Ok(Ok(Some(path))) => { a.sync.taken.push((path, Instant::now())); true }
                    other => { if !matches!(other, Ok(Ok(None))) { log::warn!("taking a track: {other:?}") } a.shown.digging = None; a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(900)); false }
                });
                if !matches!(mine, Ok(true)) { return }
            }
            let got: Result<(Option<String>, archive::Found), String> = runtime.spawn(async move {
                let Some(h) = (match k { Some(h) => Some(h), None => track::hex(&l.tail).await? }) else { return Ok((None, archive::Found::Nothing)) };
                let found = archive::fetch(&h, &l).await?;
                Ok((Some(h), found))
            }).await.unwrap_or_else(|e| Err(e.to_string()));
            let _ = this.update_in(cx, |a, window, cx| {
                a.shown.digging = None; cx.notify();
                let wait = |a: &mut Self, hours: u64| { a.shown.rest.insert(flight.clone(), Instant::now() + Duration::from_secs(hours * 3600)); };
                let (hex, found) = match got { Ok(g) => g, Err(e) => { log::warn!("the archive: {e}"); return wait(a, 1) } };
                // A day may be published late. After two weeks it will not be.
                if found == archive::Found::NotThere && now.as_second() as f64 - leg.lands < 14. * 86400. { return wait(a, 6) }
                let file = match &found { archive::Found::Days(days) => track::finish(days, &leg), _ => None };
                let times = file.as_ref().and_then(|b| { let d = a.data.as_ref().ok()?; Some(Track::open(b)?.times(&leg, d.zones(d.get(&flight)?))) });
                let folder = a.folder.join("files");
                let Some(s) = &mut a.store else { return };
                let write = || -> anyhow::Result<()> {
                    let id = file.as_ref().map(|b| tripview_core::Files::open(folder)?.put(b).map(|f| (f, b.len()))).transpose()?;
                    // What another source said of it stays, where the track says nothing.
                    let mut answer = s.get(&track::id(&flight))?.and_then(|r| r.get("answer").cloned()).filter(|a| a.is_object()).unwrap_or_else(|| json!({ "by": "adsb.lol", "file": null, "fields": {} }));
                    answer["asked"] = now.to_string().into(); answer["archive"] = leg.sought().into();
                    if let Some((f, _)) = &id { answer["file"] = f.as_str().into(); answer["by"] = "adsb.lol".into() }
                    if !answer["fields"].is_object() { answer["fields"] = json!({}) }
                    for (k, v) in times.as_ref().and_then(|t| t.as_object()).into_iter().flatten() { answer["fields"][k] = v.clone() }
                    s.edit(|e| {
                        if known.is_none() && let Some(h) = &hex { e.set(&track::hex_id(&leg.tail), "answer", json!({ "asked": now.to_string(), "hex": h }))? }
                        if let Some((f, n)) = &id { let day = jiff::Timestamp::from_second(leg.leaves as i64)?.strftime("%Y-%m-%d"); e.set(f, "name", format!("Track {} {day}", leg.tail))?; e.set(f, "type", "application/gzip")?; e.set(f, "bytes", *n)? }
                        e.set(&track::id(&flight), "answer", answer)
                    })
                };
                match write() {
                    Ok(()) => { a.reload(window, cx); if file.is_some() && matches!(&a.page, Page::Item(i) if *i == flight) { a.chart_map(window, cx) } }
                    Err(e) => { log::error!("a track from the archive: {e:#}"); wait(a, 1) }
                }
            });
        }).detach();
    }
    /// The point of the track under the pointer.
    fn track_near(&self, at: Point<Pixels>, reach: f32, cx: &App) -> Option<usize> {
        let t = self.shown.track.as_ref()?;
        let (p, at) = (self.map.read(cx).screen_projector(), at - self.area.origin);
        t.points.iter().enumerate().filter_map(|(i, x)| { let (a, b) = p.project(x.lon, x.lat)?; Some((i, (a - f32::from(at.x)).hypot(b - f32::from(at.y)))) }).filter(|x| x.1 < reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }
    /// What the plane said at a point: its colour and the time, and below it all the rest, in cells as wide as `cell`.
    fn said_there(&self, i: usize, cell: f32, look: Look) -> Option<(Div, usize)> {
        let t = self.shown.track.as_ref()?;
        let [r, g, b] = track::colour(t.points.get(i)?);
        let zone = self.data.as_ref().ok().and_then(|d| d.get(&self.shown.flight)?.moment("departs")?.zone);
        let (time, all) = t.told(i, zone.as_deref());
        let many = all.len();
        let cell = |(k, v): (&'static str, String)| div().w(px(cell)).h(px(36.)).pt(px(5.)).child(div().text_size(px(10.)).line_height(px(13.)).text_color(look.soft).truncate().child(k)).child(div().text_xs().line_height(px(16.)).font_weight(FontWeight::BOLD).truncate().child(v));
        Some((div().text_color(look.text)
            .child(div().pb_1().flex().items_center().gap_2().child(div().size(px(9.)).rounded_full().bg(Rgba { r, g, b, a: 1. })).child(div().flex_1().text_sm().font_weight(FontWeight::BOLD).child(time)).child(div().text_size(px(10.)).text_color(look.soft).child("adsb.lol")))
            .child(div().flex().flex_wrap().children(all.into_iter().map(cell))), many))
    }
    /// Beside the point, over the map.
    fn told(&self, look: Look, cx: &App) -> Option<Div> {
        let (t, i) = (self.shown.track.as_ref()?, self.shown.at?);
        let p = t.points.get(i)?;
        let (x, y) = self.map.read(cx).screen_projector().project(p.lon, p.lat)?;
        let (w, h) = (f32::from(self.area.size.width), f32::from(self.area.size.height));
        let wide = 2. * 212. + 28.;
        let two = w > wide + 40.;
        let width = if two { wide } else { 240. };
        let (inside, many) = self.said_there(i, 212., look)?;
        let tall = 58. + 36. * if two { many.div_ceil(2) } else { many } as f32;
        // Beside the point where there is room, and never past the edge of the map.
        let left = if x + 26. + width < w { x + 26. } else if x - 26. - width > 0. { x - 26. - width } else { (w - width) / 2. }.min(w - width - 8.).max(8.);
        let top = (y - tall / 2.).clamp(8., (h - tall - 8.).max(8.));
        Some(div().absolute().left(px(left)).top(px(top)).w(px(width)).p_3().rounded(px(14.)).bg(look.card).border_1().border_color(look.line).shadow(shade(1., look.night)).child(inside))
    }
    /// On a phone the map is too small for it: there it unfolds at the top of the panel.
    fn told_below(&mut self, look: Look, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let id = id_of(&("tall", "told"));
        if self.shown.at.is_some() { self.shown.was = self.shown.at }
        let cell = (f32::from(window.viewport_size().width) - 32. - 26.) / 2.;
        let high = self.springs.to(Kind::Sheet, id, if self.shown.at.is_some() { self.tall.get(&id).copied().unwrap_or(0.) } else { 0. });
        if self.shown.at.is_none() {
            self.tall.insert(id, 0.);
            if high < 1. { self.shown.was = None; return None }
            // It folds up again, with what it said last.
            window.request_animation_frame();
            let (inside, _) = self.said_there(self.shown.was?, cell, look)?;
            return Some(card(look).p_0().h(px(high)).overflow_hidden().child(div().p_3().child(inside)))
        }
        if !self.tall.contains_key(&id) { self.tall.insert(id, 0.); self.springs.put(Kind::Sheet, id, 0.) }
        let (inside, _) = self.said_there(self.shown.at?, cell, look)?;
        if high != self.tall[&id] { window.request_animation_frame() }
        Some(self.growing("told", true, inside, look, cx))
    }
    /// Moves the page while the keyboard comes, so that the field typed in can be seen.
    fn keep_in_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (now, high) = (window.focused(cx), crate::keyboard());
        if self.typing.0 != now || self.typing.1 != high { self.typing = (now, high, Some(Instant::now())) }
        if high == 0 || !self.typing.2.is_some_and(|t| t.elapsed() < Duration::from_millis(900)) { return }
        let typed = [&self.address, &self.user, &self.password, &self.key, &self.place_service, &self.adding.text].into_iter().chain(&self.adding.form).chain(self.editing.iter().flat_map(|e| e.fields())).map(|f| f.read(cx)).find(|f| Some(&f.focus) == self.typing.0.as_ref()).map(|f| f.bounds());
        if let Some(b) = typed {
            let seen = self.scroll.bounds();
            // Room for the button below it, too.
            let (below, above) = (b.bottom() + px(64.) - seen.bottom(), seen.top() + px(34.) - b.top());
            let by = if below > px(0.) { -below } else if above > px(0.) { above } else { px(0.) };
            if by != px(0.) { let at = self.scroll.offset(); self.scroll.set_offset(point(at.x, (at.y + by).min(px(0.)))) }
        }
        window.request_animation_frame();
    }
    /// Follows the plane while it flies. Costs nothing and needs no key.
    fn watch_plane(&mut self, cx: &mut Context<Self>) {
        if self.live.seeking || self.script.is_some() { return }
        let (now, tail_of) = (jiff::Timestamp::now(), |r: &tripview_core::Record| Some((r.id.clone(), r.text("registration")?.to_string())));
        let flying = self.data.as_ref().ok().and_then(|d| d.in_the_air(now)).and_then(tail_of);
        if flying.is_none() && self.live.aloft.take().is_some() { cx.notify() }
        // Nobody is on the way: then where the plane is that the next flight waits for.
        let waits = flying.is_none();
        let Some((flight, tail)) = flying.or_else(|| self.data.as_ref().ok().and_then(|d| d.awaited(now, 4)).and_then(tail_of)) else { if self.live.awaited.take().is_some() { cx.notify() } return };
        // Once a minute is enough, or every five for one that is waited for: a day has 500 questions for all.
        if self.live.sought.is_some_and(|t| t.elapsed() < Duration::from_secs(if waits { 295 } else { 55 })) { return }
        self.live.sought = Some(Instant::now());
        // The track on the page says it already.
        if self.shown.flight == flight && self.shown.whole.is_some() { return }
        self.live.seeking = true;
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let found = runtime.spawn(live::seek(tail)).await;
            let _ = this.update(cx, |a, cx| {
                a.live.seeking = false;
                match found {
                    // One that is not heard now was heard before: that stays, for a while.
                    Ok(Ok(p)) if waits => { if let Some(p) = p { a.live.awaited = Some((flight, p, now)); cx.notify() } }
                    // On the ground it is not drawn: it may not have left yet, or be there already.
                    Ok(Ok(p)) => { let p = p.filter(|p| p.height.is_some() && p.old < 300.).map(|p| (flight, p)); if p != a.live.aloft { a.live.aloft = p; cx.notify() } }
                    Ok(Err(e)) => { log::warn!("where the plane is: {e:?}"); a.trouble(tr("Where the plane is: the service did not answer.").into()) }
                    Err(e) => log::warn!("where the plane is: {e}"),
                }
            });
        }).detach();
    }
    /// Tries the key, and keeps it if it works.
    /// Puts the saved key of the chosen shop into the field.
    fn show_key(&mut self, cx: &mut Context<Self>) {
        let key = self.live.keys.iter().find(|k| k.shop == self.live.shop).map(|k| k.key.clone()).unwrap_or_default();
        self.key.update(cx, |f, cx| f.set(&key, cx)); cx.notify();
    }

    /// Takes the keys out of the data: they may have come from another device.
    fn take_keys(&mut self, cx: &mut Context<Self>) {
        let Ok(d) = &self.data else { return };
        let keys: Vec<_> = live::SERVICES.iter().filter_map(|s| live::Key::read(d.get(&live::key_id(s))?.text("value")?)).collect();
        if keys == self.live.keys { return }
        let none = self.live.keys.is_empty();
        self.live.keys = keys;
        self.live.rest.clear();
        if none && let Some(k) = self.live.keys.first() { self.live.shop = k.shop }
        self.show_key(cx);
    }
    /// Writes a key into the data, or takes it away. True if that worked.
    fn keep_key(&mut self, shop: &live::Shop, key: Option<&str>, window: &Window, cx: &mut Context<Self>) -> bool {
        let id = live::key_id(shop.service);
        let step = match key { Some(k) => Step::Set(id, "value".into(), format!("{} {k}", shop.name).into()), None => Step::Delete(id) };
        let Some(s) = &mut self.store else { return false };
        if let Err(e) = edit::apply(s, &[step]) { log::error!("a key: {e:#}"); return false }
        self.reload(window, cx);
        true
    }

    fn check_key(&mut self, window: &Window, cx: &mut Context<Self>) {
        if matches!(self.live.tried, Server::Asking) { return }
        let typed = self.key.read(cx).text().trim().to_string();
        if typed.is_empty() { return }
        let key = live::Key { shop: self.live.shop, key: typed };
        self.live.tried = Server::Asking; cx.notify();
        let runtime = self.runtime.clone();
        cx.spawn_in(window, async move |this, cx| {
            let answer = runtime.spawn(live::check(key.clone())).await.unwrap_or_else(|e| Err(live::Trouble::Other(e.to_string())));
            let _ = this.update_in(cx, |a, w, cx| {
                a.live.tried = match answer {
                    Ok(()) => if a.keep_key(key.shop(), Some(&key.key), w, cx) { Server::Good("It works, and it is saved.") } else { Server::Bad(say("That did not work: {}", &[""])) },
                    Err(live::Trouble::Key) => Server::Bad(tr("The key is refused.").into()),
                    Err(live::Trouble::Enough) => Server::Bad(tr("The service says it was asked too often.").into()),
                    Err(live::Trouble::Other(e)) => Server::Bad(say("The service cannot be reached: {}", &[&e])),
                };
                cx.notify();
            });
        }).detach();
    }

    fn mark(&self, item: &str, look: Look) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        d.get(item).map_or_else(|| div().into_any_element(), |r| mark(d, r, look))
    }

    fn trip_row(&mut self, n: usize, trip: &str, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let Some(t) = d.trip(trip) else { return div().into_any_element() };
        let with: Vec<_> = t.people.iter().filter(|p| *p != ME && *p != UNNAMED).map(|p| d.person(p).split(' ').next().unwrap_or_default().to_string()).collect();
        let first = t.items.first().cloned().unwrap_or_default();
        let sub = [d.contents(t), if with.is_empty() { String::new() } else { say("with {}", &[&with.join(", ")]) }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        let inside = div().p_3().flex().items_center().gap_3().child(match &t.picture { Some(p) => img(p.clone()).flex_none().size(px(38.)).rounded(px(10.)).object_fit(ObjectFit::Cover).into_any_element(), None => self.mark(&first, look) })
            .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(t.name.clone())).child(div().text_xs().text_color(look.soft).truncate().child(sub)))
            .child(div().flex_none().text_xs().text_color(look.soft).child(short(t)));
        let go = Page::Trip(t.id.clone());
        self.row(n, go, look, inside, cx)
    }

    fn trips_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let mut mine: Vec<(String, Option<Date>, Option<Date>)> = d.trips_of(ME).iter().map(|t| (t.id.clone(), t.start, t.end)).collect();
        let look_glass = icon("search", 18., look.soft);
        let mut out = vec![card(look).py_2().flex().items_center().gap_2().child(look_glass).child(div().flex_1().min_w_0().child(self.search.clone())).into_any_element()];
        if let Some(f) = &self.found {
            mine = d.trips.iter().filter(|t| f.contains(&t.id)).map(|t| (t.id.clone(), t.start, t.end)).collect();
            let ports: Vec<_> = tripview_core::airports::search(self.search.read(cx).text(), 5).into_iter().map(|a| format!("place:{}", a.code)).map(|p| (d.airport_town(&p), p)).collect();
            if mine.is_empty() && ports.is_empty() { out.push(div().p_6().text_color(look.soft).child(tr("Nothing found.")).into_any_element()); return out }
            if !ports.is_empty() { let n = out.len(); out.push(self.heading(n, tr("Airports"), look)) }
            for (town, p) in ports {
                let n = out.len();
                let inside = div().px_3().py_2().flex().items_center().gap_3().child(div().w(px(44.)).font_weight(FontWeight::BOLD).child(p[6..].to_string())).child(div().flex_1().min_w_0().text_sm().truncate().child(town));
                out.push(self.row(n, Page::Airport(p), look, inside, cx));
            }
        }
        let Ok(d) = &self.data else { return out };
        if mine.is_empty() && self.found.is_none() { let add = self.pill(Button::AddFlights, tr("Add a flight"), true, look, |a, w, cx| a.go_add(w, cx), cx); return vec![div().p_6().flex().flex_col().gap_3().text_color(look.soft).child(tr("No trips yet.")).child(add).into_any_element()] }
        let next = mine.iter().rev().filter(|_| self.found.is_none()).find(|t| t.2.or(t.1).is_some_and(|e| e >= self.today)).map(|t| t.0.clone());
        if let Some(t) = next.as_ref().and_then(|t| d.trip(t)) {
            let start = t.items.iter().find_map(|i| { let r = d.get(i)?; Some([time(&d.begins(r)?), d.title(r)].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ")) }).unwrap_or_default();
            let (tag, name, dates, pic) = (when(t, self.today).unwrap_or_default(), t.name.clone(), span(t.start, t.end), t.picture.clone());
            let inside = div().relative().h(px(170.)).rounded(px(13.)).bg(linear_gradient(135., linear_color_stop(rgb(0x1e40af), 0.), linear_color_stop(rgb(0x0ea5e9), 1.)))
                .children(pic.map(|p| img(p).absolute().size_full().rounded(px(13.)).object_fit(ObjectFit::Cover)))
                .child(div().absolute().size_full().rounded(px(13.)).bg(linear_gradient(180., linear_color_stop(hsla(0., 0., 0., 0.), 0.2), linear_color_stop(hsla(0., 0., 0., 0.55), 1.))))
                .child(div().absolute().top_3().left_3().px_3().py_1().rounded_full().bg(rgba(ORANGE)).text_color(white()).text_xs().font_weight(FontWeight::BOLD).child(tag))
                .child(div().absolute().bottom_3().left_4().right_4().text_color(white()).child(div().text_2xl().font_weight(FontWeight::BOLD).truncate().child(name)).child(div().text_sm().child(dates)).child(div().text_sm().truncate().child(start)));
            out.push(self.row(0, Page::Trip(next.clone().unwrap()), look, inside, cx));
        }
        if let Some(c) = self.counts.get(ME).filter(|_| self.found.is_none()) { let inside = numbers(c, look); out.push(self.row(1, Page::Stats(ME.into()), look, inside, cx)) }
        let stars: Vec<_> = self.data.as_ref().ok().filter(|_| self.found.is_none()).map(|d| d.favourites().into_iter().map(|p| (d.airport_town(&p), p)).collect()).unwrap_or_default();
        if !stars.is_empty() {
            let chips: Vec<_> = stars.into_iter().map(|(town, p)| self.pill(Button::Airport(p.clone()), &format!("{} · {town}", &p[6..]), false, look, move |a, w, cx| a.go(Page::Airport(p.clone()), w, cx), cx)).collect();
            let n = out.len(); out.push(self.heading(n, tr("Your airports"), look)); out.push(self.come(n + 1, div().flex().flex_wrap().gap_2().children(chips)));
        }
        let mut year = None;
        for (id, start, _) in mine {
            if Some(&id) == next.as_ref() { continue }
            let n = out.len();
            let y = start.map(|s| s.year());
            if y != year { year = y; out.push(self.heading(n, y.map_or(tr("No date").into(), |y| y.to_string()), look)) }
            out.push(self.trip_row(n, &id, look, cx));
        }
        out
    }

    fn trip_page(&mut self, trip: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(t) = d.trip(trip) else { return vec![] };
        let people = t.people.iter().map(|p| if p == ME { tr("You").into() } else { d.person(p) }).collect::<Vec<_>>().join(", ");
        let mut days: Vec<(Option<Date>, Vec<usize>)> = vec![];
        for (n, w) in t.ways.iter().enumerate() {
            let day = d.get(&w[0]).and_then(|r| d.begins(r)).map(|m| m.local.date());
            match days.last_mut() { Some(l) if l.0 == day => l.1.push(n), _ => days.push((day, vec![n])) }
        }
        let (picture, dates, start, ways) = (t.picture.clone(), span(t.start, t.end), t.start, t.ways.clone());
        let can_give = edit::can_give(d, trip);
        let purpose = d.get(trip).and_then(|r| r.text("purpose")).map(|p| (match p { "business" => "business", "leisure" => "leisure", _ => "more" }, cap(tr(p))));
        let (sections, papers) = d.get(trip).map(|r| (d.about(r), d.papers(r))).unwrap_or_default();
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 150.)))
            .child(div().px_1().text_color(look.soft).text_sm().child(dates).child(div().flex().items_center().gap_1().child(icon("person", 14., look.soft)).child(people))
            .children(purpose.map(|(i, w)| div().flex().items_center().gap_1().child(icon(i, 14., look.soft)).child(w)))))];
        let mut buttons = vec![];
        let id = trip.to_string();
        if can_give { buttons.push(self.pill(Button::Whose, tr("Whose?"), true, look, { let id = id.clone(); move |a, w, cx| a.ask(Ask::Whose(id.clone()), w, cx) }, cx)) }
        buttons.push(self.edit_pills(&id, look, cx).0);
        buttons.push(self.pill(Button::Rename, tr("Rename"), false, look, { let id = id.clone(); move |a, w, cx| a.ask(Ask::Name(id.clone()), w, cx) }, cx));
        buttons.push(self.pill(Button::Merge, tr("Merge"), false, look, move |a, w, cx| a.ask(Ask::Merge(id.clone()), w, cx), cx));
        if ways.len() > 1 { let on = self.splitting; buttons.push(self.pill(Button::Split, if on { tr("Cancel") } else { tr("Split") }, on, look, |a, _, cx| { a.splitting = !a.splitting; a.springs.to(Kind::Sheet, id_of(&"splitting"), if a.splitting { 1. } else { 0. }); cx.notify() }, cx)) }
        if let Some(folder) = kept_maps(&self.cache) {
            let going = self.shown.map.as_ref().map(|(t, done, of)| (t == trip, done.load(std::sync::atomic::Ordering::Relaxed) * 100 / (*of).max(1)));
            let words = match going { Some((true, n)) => say("Fetching the map… {}%", &[&n.to_string()]), _ if maps::is_kept(&folder, trip) => tr("Remove the map").into(), _ => tr("Keep the map").to_string() };
            let id = trip.to_string();
            buttons.push(self.pill(Button::KeepMap, &words, going.is_some_and(|g| g.0), look, move |a, w, cx| a.keep_map(&id, w, cx), cx));
        }
        out.push(self.come(1, div().flex().flex_wrap().gap_2().children(buttons)));
        if let Some(f) = self.forecast(trip, look) { out.push(self.heading(2, tr("Weather"), look)); out.push(self.come(3, f)) }
        if self.data.as_ref().is_ok_and(|d| d.trip(trip).is_some_and(|t| t.end.is_none_or(|e| e >= self.today))) {
            let lands = self.data.as_ref().map(|d| money::lands(d, trip)).unwrap_or_default();
            if let Some(m) = self.money_of(&lands.iter().map(String::as_str).collect::<Vec<_>>(), look) { out.push(self.heading(4, tr("Money"), look)); out.push(self.come(5, m)) }
        }
        let cut = self.springs.to(Kind::Sheet, id_of(&"splitting"), if self.splitting { 1. } else { 0. });
        for (day, rows) in days {
            let n = out.len();
            let title = day.map_or(tr("No date").to_string(), |x| match start.and_then(|s| x.since(s).ok()) { Some(s) if s.get_days() >= 0 => say("{} · day {}", &[&long_day(x), &(s.get_days() + 1).to_string()]), _ => long_day(x) });
            out.push(self.heading(n, title, look));
            for w in rows {
                if cut > 0.01 && w > 0 {
                    let id = trip.to_string();
                    let open = cut.clamp(0., 1.);
                    let cut = self.pill(Button::SplitAt(w), tr("Split here"), true, look, move |a, win, cx| if let Ok(d) = &a.data { match edit::split(d, &id, w) { Ok((steps, _)) => a.change(tr("Trip split.").into(), steps, win, cx), Err(e) => log::error!("{e:#}") } }, cx);
                    let dash = || div().flex_1().h(px(2.)).border_t_1().border_dashed().border_color(rgba(ORANGE));
                    // It unfolds, and takes the gap between the rows with it.
                    out.push(div().h(px(38. * open)).mt(px(-8. * (1. - open))).opacity(open).overflow_hidden().flex().items_center().gap_2().child(dash()).child(cut).child(dash()).into_any_element());
                }
                out.push(self.way_row(n + 1, &ways[w], look, cx));
            }
        }
        self.papers(trip, papers, &mut out, look, cx);
        self.all(sections, &mut out, look, cx);
        out
    }

    /// One thing on the timeline. Connecting flights are one, with their changes inside.
    fn way_row(&mut self, n: usize, way: &[String], look: Look, cx: &mut Context<Self>) -> AnyElement {
        let Ok(d) = &self.data else { return div().into_any_element() };
        let legs: Vec<&Record> = way.iter().filter_map(|i| d.get(i)).collect();
        let Some(first) = legs.first() else { return div().into_any_element() };
        let last = legs[legs.len() - 1];
        let several = legs.len() > 1;
        let mut inside = if d.shape(first) == Shape::Journey { div().p_3().child(self.ticket(&legs, look, false)) } else {
            div().p_3().child(div().flex().items_center().gap_3().child(self.mark(&way[0], look))
                .child(div().flex_1().min_w_0().child(div().font_weight(FontWeight::BOLD).truncate().child(d.title(first))).child(div().text_xs().text_color(look.soft).truncate().child(d.subtitle(first))))
                .child(div().flex_none().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(d.begins(first).map(|m| time(&m)).unwrap_or_default())))
        };
        if several {
            // A line of stops: where, when in, how long there, when out.
            let place = |r: &Record, f: &str| r.text(f).map(|p| d.code(p).map(String::from).unwrap_or(d.town(p))).unwrap_or_default();
            let at = |m: Option<tripview_core::Moment>| m.map(|m| time(&m)).unwrap_or_default();
            let ink = mix(BLUE, 0x8db4ffff, look.night);
            let stop = |colour: Hsla, bold: bool, left: String, right: String| div().flex().items_center().gap_3().h(px(18.)).child(div().w(px(38.)).flex_none().flex().justify_center().child(div().size(px(9.)).rounded_full().border_2().border_color(colour).bg(if bold { colour } else { look.card })))
                .child(div().w(px(42.)).flex_none().child(left)).child(div().flex_1().min_w_0().truncate().when(bold, |e| e.font_weight(FontWeight::BOLD)).child(right));
            let line = |colour: Hsla, text: String| div().flex().items_center().gap_3().h(px(20.)).child(div().w(px(38.)).h_full().flex_none().flex().justify_center().child(div().w(px(2.)).h_full().bg(colour))).child(div().w(px(42.)).flex_none()).child(div().flex_1().min_w_0().truncate().text_color(look.soft).child(text));
            let mut list = div().pt_2().text_xs().flex().flex_col();
            for (i, r) in legs.iter().enumerate() {
                if i == 0 { list = list.child(stop(ink, true, at(d.begins(r)), place(r, "from"))) }
                let words = [d.number(r).unwrap_or_default(), d.minutes(r).map(length).unwrap_or_default()].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ");
                list = list.child(line(ink, words));
                match legs.get(i + 1) {
                    Some(next) => { let wait = d.wait(r, next).map(length).unwrap_or_default(); list = list.child(stop(rgba(ORANGE).into(), false, at(d.ends(r)), format!("{} · {}", place(r, "to"), wait))) }
                    None => list = list.child(stop(ink, true, at(d.ends(last)), place(r, "to"))),
                }
            }
            inside = inside.child(list);
        }
        let go = if several { Page::Way(way[0].clone()) } else { Page::Item(way[0].clone()) };
        self.row(n, go, look, inside, cx)
    }

    /// Connecting flights: the whole of it above, then each with the change between.
    fn way_page(&mut self, first: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let legs = d.way(first);
        let Some(a) = legs.first() else { return vec![] };
        let head = card(look).p_4().child(self.ticket(&legs, look, true));
        let title = match a.kind() { "flight" => tr("Flights"), "train" => tr("Trains"), _ => tr("Rides") };
        let rows: Vec<(String, Div, Option<Div>)> = legs.iter().enumerate().map(|(i, r)| (r.id.clone(), div().p_3().child(self.ticket(&[r], look, false)), legs.get(i + 1).map(|n| layover(d, r, n, look)))).collect();
        let owed = d.owed_on_the_way(&legs).map(|(sign, n)| say(if d.missed(&legs).is_some() { "A connection was missed: you may be owed {} in compensation. Ask the airline, unless the cause was out of its control" } else { "You may be owed {} in compensation: ask the airline, unless the cause was out of its control" }, &[&format!("{sign}{n}")]));
        let mut out = vec![self.come(0, head)];
        if let Some(o) = owed { let c = late_colour(5, look); out.push(self.come(1, card(look).flex().items_start().gap_2().text_sm().text_color(c).child(div().flex_none().pt(px(2.)).child(icon("clock", 16., c))).child(div().flex_1().min_w_0().child(o)))) }
        let n = out.len(); out.push(self.heading(n, title, look));
        for (id, inside, change) in rows {
            let n = out.len();
            out.push(self.row(n, Page::Item(id), look, inside, cx));
            if let Some(c) = change { out.push(self.come(n + 1, c)) }
        }
        out
    }

    /// A journey as on a ticket: who flies, from where to where, and how the times went.
    fn ticket(&self, legs: &[&Record], look: Look, large: bool) -> Div {
        let (Ok(d), Some(a), Some(z)) = (&self.data, legs.first(), legs.last()) else { return div() };
        let (from, to) = (d.end(a, true), d.end(z, false));
        let state = d.state(legs, jiff::Timestamp::now());
        let (word, colour) = match state {
            State::Cancelled => (tr("Cancelled"), late_colour(99, look)), State::Planned => (tr("Planned"), rgba(ORANGE).into()),
            State::Moving => (tr(if a.kind() == "flight" { "In the air" } else { "On the way" }), mix(BLUE, 0x8db4ffff, look.night)),
            State::Done => (tr("Arrived"), to.late.map_or(look.soft, |m| late_colour(m, look))),
        };
        let chip = div().flex_none().px_2().py(px(2.)).rounded(px(7.)).border_1().border_dashed().border_color(colour).text_color(colour).text_xs().font_weight(FontWeight::BOLD).child(word.to_uppercase());
        let names = legs.iter().map(|r| d.called_by(r)).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
        // Who flew it, where another one sold it.
        let mut others: Vec<_> = vec![];
        for o in legs.iter().filter_map(|r| d.operated_by(r)) { if !others.contains(&o) { others.push(o) } }
        let flew = (!others.is_empty()).then(|| div().pt_2().flex().flex_wrap().items_center().gap_2().text_xs().text_color(look.soft).child(tr("Operated by").to_string()).children(others.into_iter().map(|(name, logo)| {
            div().flex().items_center().gap_1().children(logo.map(|p| {
                // Square pictures of wide logos: the empty part above and below is left out. Four are too high for that.
                let wide = if p.file_stem().is_some_and(|n| ["AT", "EY", "JL", "LO"].iter().any(|t| *t == n)) { 24. } else { 60. };
                div().flex_none().w(px(wide + 8.)).h(px(26.)).rounded(px(7.)).bg(white()).flex().items_center().justify_center().overflow_hidden().child(crisp(p, wide).flex_none().size(px(wide)).object_fit(ObjectFit::Contain))
            })).child(div().font_weight(FontWeight::BOLD).text_color(look.text).child(name))
        })));
        let took = if legs.len() > 1 { d.way_minutes(legs) } else { d.minutes(a) };
        let stops = (legs.len() > 1).then(|| count(legs.len() - 1, if a.kind() == "flight" { "stop" } else { "change" }));
        let done = match state { State::Done => 1., State::Moving => 0.5, _ => 0. };
        let ink = mix(BLUE, 0x8db4ffff, look.night);
        // The way between: walked so far in blue, the sign of its kind on it.
        let track = div().relative().w_full().h(px(20.)).flex().items_center()
            .child(div().flex_1().h(px(0.)).border_t_2().border_dashed().border_color(if done > 0. { ink } else { look.line })).child(div().px_1().child(div().when(a.kind() == "flight", |e| e.child(icon("flight", 18., ink).with_transformation(Transformation::rotate(radians(std::f32::consts::FRAC_PI_2))))).when(a.kind() != "flight", |e| e.child(icon(icons::of(a.kind()), 18., ink)))))
            .child(div().flex_1().h(px(0.)).border_t_2().border_dashed().border_color(if done == 1. { ink } else { look.line }));
        div().child(div().flex().items_center().gap_3().child(self.mark(&a.id, look)).child(div().flex_1().min_w_0().text_sm().font_weight(FontWeight::BOLD).truncate().child(names)).child(chip))
            .children(flew)
            .child(div().pt_3().flex().items_start().gap_3().child(corner(&from, false, large, look))
                .child(div().w(px(92.)).flex_none().pt_1().flex().flex_col().items_center().text_xs().text_color(look.soft).child(took.map(length).unwrap_or_default()).child(track).children(stops))
                .child(corner(&to, true, large, look)))
    }

    /// Where the plane is that this flight waits for, and what follows if it cannot be there in time.
    fn plane_before(&self, r: &tripview_core::Record) -> Option<(String, Option<String>)> {
        let (d, now) = (self.data.as_ref().ok()?, jiff::Timestamp::now());
        let (_, p, asked) = self.live.awaited.as_ref().filter(|a| a.0 == r.id && d.state(&[r], now) == State::Planned)?;
        // What it was when it was heard, and how old that is now.
        let p = live::Aloft { old: p.old + now.duration_since(*asked).as_secs() as f64, ..p.clone() };
        let (from, leaves) = (r.text("from")?, crate::data::leaves(r)?);
        let s = d.spot(from)?;
        let (at, late) = live::before(&p, [s.0, s.1], leaves, now)?;
        let text = match at {
            live::Before::Here => tr("The plane is at the airport already").to_string(),
            live::Before::At(code) => say("The plane is still at {}", &[&tripview_core::airports::airport(code).map_or(code.into(), |a| format!("{} ({code})", a.city))]),
            live::Before::Flying(km) => say("The plane is in the air, {} away", &[&format!("{} {}", thousands(far(km).round() as u64), if miles() { "mi" } else { "km" })]),
        };
        let zone = r.moment("departs").and_then(|m| m.zone).and_then(|z| jiff::tz::TimeZone::get(&z).ok());
        Some((text, late.zip(zone).map(|(t, z)| say("With it you cannot leave before {}", &[&z.to_datetime(t).strftime("%H:%M").to_string()]))))
    }
    /// The page of a flight, a train, a bus or a car.
    fn journey_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let code = r.text("booking").and_then(|b| d.get(b)).and_then(|b| b.text("code").or(b.text("reference"))).map(String::from);
        let (from, to, riders, rest, papers, clock) = (d.end(r, true), d.end(r, false), d.riders(r), d.rest(r), d.papers(r), d.clock_change(r));
        let (seats, coach, picture) = (r.text("seats").map(String::from), r.text("coach").map(String::from), r.text("picture").and_then(|p| d.path(p)));
        let flight = r.kind() == "flight";
        let (head, purpose) = (self.ticket(&[r], look, true), d.purpose(r).map(|p| cap(tr(p))));
        let owed = d.owed(r).map(|(sign, n)| format!("{sign}{n}"));
        let sky_there = if weather::wanted(d) { weather::on_arrival(d, r, jiff::Timestamp::now()) } else { None };
        let hindered = weather::hindrances(d, r, jiff::Timestamp::now());
        let before = self.plane_before(r);
        let phases = d.phases(r);
        let deadlines = d.deadlines(r, jiff::Timestamp::now());
        let next = d.next(r, jiff::Timestamp::now()).map(|(w, m)| say(w, &[&if m < 2880 { length(m as u64) } else { count(m as usize / 1440, "day") }]));
        let check = d.check_in(r, jiff::Timestamp::now()).map(|(w, m)| say(w, &[&if m < 2880 { length(m as u64) } else { count(m as usize / 1440, "day") }]));
        self.counting = next.is_some() || check.is_some();
        let page = d.check_in_page(r, jiff::Timestamp::now());
        // Only for a flight still to come: what the rules were for an old one is not known.
        let bags = d.airline(r).filter(|_| d.state(&[r], jiff::Timestamp::now()) == State::Planned).and_then(|f| crate::airlines::cabin(f.brand.code));
        let page = page.map(|u| div().mt_2().flex().justify_center().child(self.pill(Button::CheckIn, tr("Go to check-in"), true, look, move |_, _, cx| cx.open_url(u), cx)));
        let sky = self.sky(item, look, cx);
        // Like the stub of a ticket: what one shows or looks for.
        let mut stub = vec![];
        for (key, name, value) in from.signs.iter().cloned() { stub.push(self.sign(&format!("stub {key}"), name, value, look, cx)) }
        let mine = riders.iter().find(|p| p.id == ME);
        if let Some(s) = mine.and_then(|m| m.seat.clone()).or(seats) { stub.push(self.sign("seat", tr("Seat").into(), s, look, cx)) }
        if let Some(c) = coach.or(mine.and_then(|m| m.facts.iter().find(|l| l.of[0].1.ends_with("/coach")).map(|l| l.value.clone()))) { stub.push(self.sign("coach", tr("Coach").into(), c, look, cx)) }
        if let Some(c) = code { stub.push(self.sign("code", tr("Booking code").into(), c, look, cx)) }
        if let Some(p) = purpose { stub.push(self.sign("purpose", tr("Purpose").into(), p, look, cx)) }
        let next = next.map(|n| div().mt_3().flex().justify_center().text_lg().font_weight(FontWeight::BOLD).text_color(mix(BLUE, 0x8db4ffff, look.night)).child(n));
        let aloft = self.live.aloft.as_ref().filter(|a| a.0 == item).map(|(_, p)| {
            let high = p.height.map(|h| if miles() { say("{} ft high", &[&thousands((h / 30.48).max(0.).round() as u64 * 100)]) } else { say("{} m high", &[&thousands((h / 50.).max(0.).round() as u64 * 50)]) });
            let fast = p.km_h.map(|v| format!("{} {}", far(v).round(), if miles() { "mph" } else { "km/h" }));
            div().mt_1().flex().justify_center().text_sm().text_color(look.soft).child([high, fast].into_iter().flatten().collect::<Vec<_>>().join(" · "))
        });
        let head = card(look).p_4().child(head).children(next).children(check.map(|c| div().mt_1().flex().justify_center().text_sm().text_color(look.soft).child(c))).children(page).children(aloft).children(before.map(|(text, late)| div().mt_1().text_center().text_sm().text_color(look.soft).child(text).children(late.map(|l| div().text_color(late_colour(15, look)).child(l))))).when(!stub.is_empty(), |e| e.child(div().mt_4().pt_3().border_t_1().border_dashed().border_color(look.line).flex().flex_wrap().gap_2().children(stub)));
        let (shared, share) = (item.to_string(), tr("Ticket to share"));
        let (change, booked) = self.edit_pills(item, look, cx);
        let share = self.pill(Button::Stat("pass".into()), share, false, look, move |a, w, cx| a.go(Page::Pass(shared.clone()), w, cx), cx);
        let mut out = vec![self.come(0, div().children(sky).children(picture.map(|p| photo(p, 170.))).child(head)), self.come(1, div().flex().flex_wrap().justify_center().gap_2().child(change).children(booked).child(share))];

        let turned = from.late.zip(to.late).map(|(a, z)| z - a);
        for (end, sign, title) in [(from, if flight { "takeoff" } else { icons::of(item.split(':').next().unwrap()) }, tr("Departure")), (to, if flight { "landing" } else { icons::of(item.split(':').next().unwrap()) }, tr("Arrival"))] {
            let leaving = title == tr("Departure");
            let n = out.len(); out.push(self.heading(n, title, look));
            let c = self.end_card(end, sign, leaving, look, cx); out.push(self.come(n + 1, c));
        }
        if let Some(all) = phases {
            let n = out.len(); out.push(self.heading(n, tr("From gate to gate"), look));
            let whole = all.iter().map(|p| p.1).sum::<i64>().max(1) as f32;
            let ink = |up: bool| if up { mix(BLUE, 0x8db4ffff, look.night) } else { Hsla::from(rgba(ORANGE)) };
            // As long as they took, but never too short to be seen.
            let bar = div().flex().gap_1().h(px(8.)).children(all.map(|(_, m, up)| { let mut e = div().h_full().min_w(px(6.)).rounded_full().bg(ink(up)); e.style().flex_grow = Some(m as f32 / whole); e.style().flex_basis = Some(px(0.).into()); e }));
            let words = div().pt_2().flex().justify_between().gap_2().children(all.into_iter().enumerate().map(|(i, (name, m, _))| div().when(i == 1, |e| e.text_center()).when(i == 2, |e| e.text_right())
                .child(div().text_sm().font_weight(FontWeight::BOLD).child(length(m as u64))).child(div().text_xs().text_color(look.soft).child(tr(name).to_string()))));
            out.push(self.come(n + 1, card(look).child(bar).child(words)));
        }
        let mut notes = vec![];
        if let Some((code, c)) = sky_there { let (word, sign) = weather::called(code); notes.push((sign, sky_colour(code, look), say("{}, {} when you arrive", &[tr(word), &warm(c)]))) }
        if let Some(o) = owed { notes.push(("clock", late_colour(5, look), say("You may be owed {} in compensation: ask the airline, unless the cause was out of its control", &[&o]))) }
        if let Some(m) = turned.filter(|m| m.abs() >= 5) { notes.push(("clock", late_colour(if m < 0 { 0 } else { m }, look), say(if m < 0 { "{} made up on the way" } else { "{} lost on the way" }, &[&length(m.unsigned_abs())]))) }
        if let Some(m) = clock.filter(|_| flight) { notes.push(("clock", look.soft, if m == 0 { tr("The clock stays the same").into() } else { say(if m > 0 { "Clocks go forward {}" } else { "Clocks go back {}" }, &[&length(m.unsigned_abs())]) })) }
        if self.shown.digging.as_deref() == Some(item) { notes.push(("flight", look.soft, tr("Looking for the way it really flew").into())) }
        if !notes.is_empty() { let n = out.len(); out.push(self.come(n, card(look).flex().flex_col().gap_2().children(notes.into_iter().map(|(i, c, t)| div().flex().items_start().gap_2().text_sm().text_color(c).child(div().flex_none().pt(px(2.)).child(icon(i, 16., c))).child(div().flex_1().min_w_0().child(t)))))) }
        if !hindered.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("What may delay it"), look));
            let c = late_colour(5, look);
            out.push(self.come(n + 1, card(look).flex().flex_col().gap_2().children(hindered.into_iter().map(|(sign, text, word)| div().flex().items_start().gap_2().text_sm().child(div().flex_none().pt(px(2.)).child(icon(sign, 16., c))).child(div().flex_1().min_w_0().child(say(text, &[&word])))))));
        }
        if !riders.is_empty() {
            let n = out.len(); out.push(self.heading(n, tr("On board"), look));
            for p in riders { let n = out.len(); let c = self.rider(item, p, flight, look, cx); out.push(self.come(n, c)) }
        }
        if let Some((all, page)) = deadlines {
            let n = out.len(); out.push(self.heading(n, tr("At the airport"), look));
            let inside = div().p_3().flex().flex_col().gap_2().children(all.into_iter().map(|(name, at)| div().flex().items_center().justify_between().text_sm().child(tr(name).to_string()).child(div().font_weight(FontWeight::BOLD).child(at))))
                .child(div().flex().items_center().justify_between().text_xs().text_color(look.soft).child(tr("As the airline said in December 2026: see its page").to_string()).child(icon("open", 14., look.soft)));
            out.push(self.press_row(n + 1, id_of(&Button::Link(page.into())), look, inside, move |_, _, cx| cx.open_url(page), cx));
        }
        if let Some(b) = bags {
            let n = out.len(); out.push(self.heading(n, tr("Hand baggage"), look));
            let line = |name: &str, size: String, about: &str| div().flex().items_start().justify_between().gap_3().child(div().child(div().text_sm().font_weight(FontWeight::BOLD).child(tr(name).to_string())).child(div().text_xs().text_color(look.soft).child(tr(about).to_string()))).child(div().flex_none().text_sm().child(size));
            let inside = div().p_3().flex().flex_col().gap_3().child(line("Under the seat", b.under.to_string(), "With every ticket")).child(line("Above the seats", b.above.to_string(), if b.always { "With every ticket" } else { "Depends on the ticket" }))
                .child(div().flex().items_center().justify_between().text_xs().text_color(look.soft).child(tr("As the airline said in December 2026: see its page").to_string()).child(icon("open", 14., look.soft)));
            let page = b.page; out.push(self.press_row(n + 1, id_of(&Button::Link(page.into())), look, inside, move |_, _, cx| cx.open_url(page), cx));
        }
        self.papers(item, papers, &mut out, look, cx);
        self.all(rest, &mut out, look, cx);
        out
    }

    /// Planned and real, large and in colour, then all else that is known of this end.
    fn end_card(&mut self, end: End, sign: &'static str, leaving: bool, look: Look, cx: &mut Context<Self>) -> Div {
        let colour = end.late.map_or(look.text, |m| late_colour(m, look));
        let moved = end.real.is_some() && end.real != end.planned;
        let shown = end.real.clone().or(end.planned.clone()).unwrap_or_default();
        let place = end.code.as_ref().map_or(end.town.clone(), |c| format!("{} · {c}", end.town));
        let tile = div().flex_none().size(px(38.)).rounded(px(12.)).flex().items_center().justify_center().bg(colour.opacity(0.13)).child(icon(sign, 20., colour));
        let place = self.copyable(&format!("{leaving} place"), place.clone(), look, div().text_sm().font_weight(FontWeight::BOLD).truncate().child(place), cx);
        let place = div().flex().items_center().gap_1().child(div().min_w_0().child(place)).children(end.airport.clone().map(|p| {
            let id = id_of(&(leaving, "airport")); let level = self.level(id).max(0.);
            div().id(id).relative().flex_none().size(px(24.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 12., look.wave)).child(icon("open", 14. + 2. * level, mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level))).on_click(cx.listener(move |a, _, w, cx| a.go(Page::Airport(p.clone()), w, cx)))
        }));
        let day = self.copyable(&format!("{leaving} date"), end.date.clone(), look, div().text_xs().text_color(look.soft).child(end.date), cx);
        let clock = self.copyable(&format!("{leaving} time"), shown.clone(), look, div().flex().items_baseline().justify_end().gap_2()
            .when(moved, |e| e.child(div().text_sm().text_color(look.soft).line_through().child(end.planned.unwrap_or_default()))).child(div().text_2xl().font_weight(FontWeight::BOLD).text_color(colour).child(shown)), cx);
        let mut out = card(look).child(div().flex().items_center().gap_3().child(tile).child(div().flex_1().min_w_0().child(place).child(day))
            .child(div().flex_none().text_right().child(clock).children(end.late.map(|m| div().flex().justify_end().child(late_chip(m, look))))));
        for (name, value, late) in end.steps {
            let c = late.map_or(look.text, |m| late_colour(m, look));
            out = out.child(self.copyable(&format!("{leaving} {name}"), value.clone(), look, div().pt_2().flex().text_sm().child(div().flex_1().text_color(look.soft).child(name)).child(div().font_weight(FontWeight::BOLD).text_color(c).child(value)), cx));
        }
        let gate = end.signs.iter().find(|s| s.0.ends_with("_gate")).map(|s| s.2.clone()).zip(end.airport);
        if !end.signs.is_empty() { let signs: Vec<_> = end.signs.into_iter().map(|(k, n, v)| self.sign(k, n, v, look, cx)).collect(); out = out.child(div().pt_3().flex().flex_wrap().gap_2().children(signs)) }
        if let Some((g, p)) = gate { let go = self.pill(Button::Stat(format!("gate {leaving}")), tr("Show it on the map"), false, look, move |a, w, cx| a.show_gates(&p, Some(g.clone()), w, cx), cx); out = out.child(div().pt_3().flex().child(go)) }
        out
    }

    /// A small sign as in an airport: gates are yellow.
    fn sign(&mut self, key: &str, name: String, value: String, look: Look, cx: &mut Context<Self>) -> AnyElement {
        let gate = key.ends_with("gate") || key.ends_with("platform");
        let (back, ink, soft): (Hsla, Hsla, Hsla) = if gate { (rgb(0xffd21f).into(), rgb(0x1f1a00).into(), rgb(0x6b5a00).into()) } else { (mix(0x2563eb14, 0x6b9bff26, look.night), look.text, look.soft) };
        self.copyable(&format!("sign {key}"), value.clone(), look, div().px_3().py_1().rounded(px(10.)).bg(back).child(div().text_xs().text_color(soft).child(name)).child(div().font_weight(FontWeight::BOLD).text_color(ink).child(value)), cx)
    }

    /// Someone on board, with their seat drawn.
    fn rider(&mut self, item: &str, p: Rider, flight: bool, look: Look, cx: &mut Context<Self>) -> Div {
        let id = format!("{item} {}", p.id);
        let level = self.level(id_of(&Button::Copy(format!("{id} seat")))).max(0.);
        let name = self.copyable(&format!("{id} name"), p.name.clone(), look, div().font_weight(FontWeight::BOLD).truncate().child(p.name.clone()), cx);
        let class = p.cabin.map(|c| {
            let ink: Hsla = match c.to_lowercase().as_str() { "economy" => mix(0x0d9488ff, 0x5eead4ff, look.night), "business" | "first" => mix(0xb7791fff, 0xfcd34dff, look.night), _ => mix(0x7c3aedff, 0xc4b5fdff, look.night) };
            let word = cap(tr(&c));
            self.copyable(&format!("{id} class"), word.clone(), look, div().flex().child(div().flex().items_center().gap_1().pl_1().pr_2().py(px(2.)).rounded(px(10.)).bg(ink.opacity(0.14)).text_xs().font_weight(FontWeight::BOLD).text_color(ink).child(icon("seat", 14., ink)).child(word)), cx)
        });
        let kind = p.seat_type.clone().filter(|k| flight && ["window", "middle", "aisle"].contains(&k.as_str()));
        let words = p.seat_type.map(|k| tr(&k).to_string());
        let seat = (p.seat.is_some() || words.is_some()).then(|| {
            let copied = [p.seat.clone(), words.clone()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            self.copyable(&format!("{id} seat"), p.seat.clone().unwrap_or(copied), look, div().flex().items_center().gap_3().children(kind.map(|k| cabin_row(&k, level, look)))
                .child(div().text_right().children(p.seat.map(|s| div().text_xl().font_weight(FontWeight::BOLD).text_color(rgba(ORANGE)).child(s))).children(words.map(|w| div().text_xs().text_color(look.soft).child(w)))), cx)
        });
        let facts = (!p.facts.is_empty()).then(|| div().pt_1().children(self.lines(p.facts, look, cx)));
        card(look).child(div().flex().items_center().gap_3().child(face(&p.id, &p.name, 38.)).child(div().flex_1().min_w_0().flex().flex_col().gap_1().child(name).children(class)).children(seat.map(|s| div().flex_none().child(s)))).children(facts)
    }

    /// Anything with a value: a press copies it, and it says so.
    fn copyable(&mut self, key: &str, value: String, look: Look, inside: Div, cx: &mut Context<Self>) -> AnyElement {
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
    fn pill(&mut self, what: Button, text: &str, strong: bool, look: Look, on: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static, cx: &mut Context<Self>) -> AnyElement {
        let id = id_of(&what);
        let level = self.level(id);
        let ink = if strong { white() } else { look.text };
        div().id(id).relative().top(px(-1.5 * level.max(0.))).h(px(32.)).px_4().rounded(px(16.)).flex().flex_none().items_center().justify_center().text_sm().font_weight(FontWeight::BOLD).text_color(ink)
            .bg(if strong { mix_h(rgba(BLUE).into(), rgba(ORANGE).into(), 0.25 * level.max(0.)) } else { look.card }).border_1().border_color(if strong { transparent_black() } else { mix_h(look.line, rgba(ORANGE).into(), 0.7 * level.max(0.)) }).shadow(shade(level - 0.7, look.night))
            .child(touchable(id, cx.entity(), 16., look.wave)).child(div().relative().child(text.to_string())).on_click(cx.listener(move |a, _, w, cx| on(a, w, cx))).into_any_element()
    }

    /// A card that grows and shrinks smoothly when what is in it does. `clip`: nothing unfolds out of it right now.
    fn growing(&mut self, name: &'static str, clip: bool, inside: Div, look: Look, cx: &mut Context<Self>) -> Div {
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
        match tall { None => shell.child(inside), Some(t) => { let at = self.springs.to(Kind::Sheet, id, t); shell.h(px(at + 2.)).when(clip, |e| e.overflow_hidden()).child(div().absolute().top_0().left_0().right_0().child(inside)) } }
    }

    /// Two or more, of which one is on.
    fn choice(&mut self, options: Vec<(&'static str, bool)>, look: Look, on: impl Fn(&mut Self, usize, &mut Window, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> Div {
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
    fn dropdown(&mut self, name: &'static str, options: Vec<&'static str>, chosen: usize, look: Look, on: impl Fn(&mut Self, usize, &mut Window, &mut Context<Self>) + Clone + 'static, cx: &mut Context<Self>) -> Div {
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
    fn input(&self, name: &str, field: &Entity<Field>, look: Look) -> Div {
        div().pt_2().child(div().text_xs().text_color(look.soft).pb_1().child(name.to_string())).child(div().px_3().py_2().rounded(px(10.)).border_1().border_color(look.line).bg(look.back).text_sm().child(field.clone()))
    }

    fn settings_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let spoken = LANGUAGES.iter().position(|l| l.0 == language()).unwrap_or(0);
        let tongue = self.dropdown("Language", LANGUAGES.iter().map(|l| l.2).collect(), spoken, look, |a, i, w, cx| a.set_language(LANGUAGES[i].0, w, cx), cx);
        let units = self.choice(vec![("Kilometres", !miles()), ("Miles", miles())], look, |a, i, w, cx| a.set_miles(i == 1, w, cx), cx);
        let dark = self.dark;
        let shade_of = self.choice(vec![("Light", !dark), ("Dark", dark)], look, |a, i, _, cx| if a.dark != (i == 1) { a.switch_style(cx); a.keep_style() }, cx);
        let plain = self.address.read(cx).text().trim_start().to_lowercase().starts_with("http://");
        let saved = self.store.as_ref().and_then(|s| s.here("dav_address").ok().flatten()).is_some_and(|a| !a.is_empty()) || self.sync.server.is_some();
        let asking = matches!(self.server, Server::Asking);
        let mut buttons = vec![self.pill(Button::Check, if asking { tr("Checking…") } else { tr("Check and save") }, true, look, |a, w, cx| a.check(w, cx), cx)];
        if saved { if self.sync.server.is_some() { buttons.push(self.pill(Button::SyncNow, tr("Sync now"), false, look, |a, w, cx| a.meet(w, cx), cx)) } buttons.push(self.pill(Button::Forget, tr("Forget this server"), false, look, |a, _, cx| a.forget(cx), cx)) }
        let answer = match &self.server { Server::Good(s) => Some((tr(s).to_string(), rgb(0x16a34a))), Server::Bad(s) => Some((s.clone(), rgb(0xe11d48))), _ => None };
        let state = match &self.sync { s if s.bad.is_some() => s.bad.as_ref().map(|e| (say("Not in sync: {}", &[e]), rgb(0xe11d48))), s if s.good.is_some() => s.good.as_ref().map(|g| (say("Synced at {} · {}", &[&g.1, &count(s.devices.max(1), "device")]), rgb(0x16a34a))), s if s.busy => Some((tr("Syncing…").into(), rgb(0x64748b))), _ => None };
        let sync = div().text_sm().child(div().text_color(look.soft).child(tr("Your devices will meet in this folder. The check writes a small file there and removes it. The password goes to this device's keyring.")))
            .child(self.input(tr("Address of the WebDAV folder"), &self.address, look)).child(self.input(tr("User name"), &self.user, look)).child(self.input(tr("Password"), &self.password, look))
            .when(plain, |e| e.child(div().pt_2().text_color(rgba(ORANGE)).child(tr("Without https, the password can be read by others on the way."))))
            .child(div().pt_3().flex().flex_col().gap_2().children(buttons)).children(answer.map(|(s, c)| div().pt_2().text_color(c).child(s)))
            .children(state.map(|(s, c)| div().pt_2().text_color(c).child(s)))
            .child(div().pt_2().text_xs().text_color(look.soft).child(tr("Everything you change is there within seconds, and what your other devices change comes here within a minute.")));
        let shops = self.dropdown("Service", live::SHOPS.iter().map(|s| s.name).collect(), self.live.shop, look, |a, i, _, cx| if a.live.shop != i { a.live.shop = i; a.live.tried = Server::Unasked; a.show_key(cx) }, cx);
        let trying = matches!(self.live.tried, Server::Asking);
        let mut keys = vec![self.pill(Button::KeyCheck, if trying { tr("Checking…") } else { tr("Check and save") }, true, look, |a, w, cx| a.check_key(w, cx), cx)];
        let shop = self.live.shop;
        let mine = self.live.keys.iter().any(|k| k.shop == shop);
        if mine { keys.push(self.pill(Button::KeyForget, tr("Forget this key"), false, look, move |a, w, cx| { a.keep_key(&live::SHOPS[shop], None, w, cx); a.live.tried = Server::Good("Forgotten."); a.show_key(cx) }, cx)) }
        let tried = match &self.live.tried { Server::Good(s) => Some((tr(s).to_string(), rgb(0x16a34a))), Server::Bad(s) => Some((s.clone(), rgb(0xe11d48))), _ => None };
        let month = jiff::ZonedDateTime::now().strftime("%Y-%m").to_string();
        // Only of the chosen one, and what was spent only where its own key spent it.
        let (spent, of) = self.data.as_ref().map(|d| d.spent(&live::SHOPS[shop], &month)).unwrap_or((0, live::SHOPS[shop].month));
        let limit = if mine { say("{} of {} used this month", &[&spent.to_string(), &of.to_string()]) } else { say("Up to {} a month", &[&live::SHOPS[shop].month.to_string()]) };
        let flights = div().text_sm().child(div().text_color(look.soft).child(tr("Gates, delays, belts and the plane of your next flights come from services on the internet, with keys of your own, which your other devices get too. The free ones are enough: one or both. Without a key, everything else works.")))
            .child(div().pt_3().child(shops)).child(div().pt_2().text_xs().text_color(look.soft).child(limit)).child(self.input(tr("Key"), &self.key, look)).child(div().pt_3().flex().flex_col().gap_2().children(keys))
            .children(tried.map(|(s, c)| div().pt_2().text_color(c).child(s)));
        let (sync, flights) = (self.growing("sync", true, sync, look, cx), self.growing("flights", self.open != Some("Service"), flights, look, cx));
        let finds = self.data.as_ref().is_ok_and(|d| places::service(d).is_some());
        let own = self.place_service.read(cx).text().trim().to_string();
        let lookup = self.choice(vec![("Look them up", finds), ("Leave them off", !finds)], look, |a, i, w, cx| { let to = if i == 1 { places::OFF.to_string() } else { a.place_service.read(cx).text().trim().to_string() }; a.set_places(&to, w, cx) }, cx);
        let mut lookup = div().text_sm().child(div().pb_3().text_color(look.soft).child(tr("The name of a new station, and the name and address of a new hotel, are sent once to OpenStreetMap to put it on the map. Never whose trip it is, nor when."))).child(lookup);
        if finds {
            let bad = !own.is_empty() && !own.starts_with("https://");
            lookup = lookup.child(self.input(tr("Another service (Nominatim), if you have one"), &self.place_service, look))
                .when(bad, |e| e.child(div().pt_2().text_color(rgba(ORANGE)).child(tr("The address must begin with https://"))))
                .child(div().pt_3().flex().flex_col().child(self.pill(Button::PlaceService, tr("Save"), false, look, |a, w, cx| { let t = a.place_service.read(cx).text().trim().to_string(); if t.is_empty() || t.starts_with("https://") { a.set_places(&t, w, cx) } }, cx)))
                .child(div().pt_2().text_xs().text_color(look.soft).child("© OpenStreetMap contributors, ODbL"));
        }
        let lookup = self.growing("places", true, lookup, look, cx);
        let shows = self.data.as_ref().is_ok_and(weather::wanted);
        let skies = self.choice(vec![("Show the weather", shows), ("Leave it off", !shows)], look, |a, i, w, cx| { a.keep_setting(weather::SETTING, if i == 0 { "on" } else { "off" }, w, cx); a.look_at_the_sky(w, cx) }, cx);
        let degrees = self.choice(vec![("Celsius", !fahrenheit()), ("Fahrenheit", fahrenheit())], look, |a, i, w, cx| { use_fahrenheit(i == 1); a.keep_setting(weather::DEGREES, if i == 1 { "F" } else { "C" }, w, cx) }, cx);
        let skies = div().text_sm().child(div().pb_3().text_color(look.soft).child(tr("The weather of the next 16 days, where your trips go. For it, places are sent to Open-Meteo, rounded to some ten kilometres. Never whose trip it is, nor when."))).child(skies)
            .when(shows, |e| e.child(div().pt_3().child(degrees)).child(div().pt_2().text_xs().text_color(look.soft).child(weather::CREDIT)));
        let skies = self.growing("weather", true, skies, look, cx);
        let here = self.data.as_ref().map(|d| { let n = |k: &str| d.trips.iter().flat_map(|t| &t.items).filter(|i| i.starts_with(k)).count(); say("{} on this device", &[&[count(d.trips.len(), "trip"), count(n("flight:"), "flight"), count(n("stay:"), "stay")].join(" · ")]) }).unwrap_or_default();
        // Counted once, for it looks at every file.
        let room = kept_maps(&self.cache).map(|f| *self.shown.maps.get_or_insert_with(|| maps::size(&f))).filter(|n| *n > 0).map(|n| {
            let away = self.pill(Button::ForgetMaps, tr("Take away"), false, look, |a, _, cx| if let (Some(f), None) = (kept_maps(&a.cache), &a.shown.map) { if let Err(e) = maps::forget(&f) { log::error!("the maps: {e}") } a.shown.maps = None; cx.notify() }, cx);
            div().pt_3().flex().items_center().justify_between().gap_2().child(div().flex_1().min_w_0().child(say("Maps kept for your trips: {} MB", &[&(n >> 20).max(1).to_string()]))).child(away)
        });
        let licences = self.row(16, Page::Licences, look, div().px_3().py_2().flex().items_center().justify_between().text_sm().child(tr("Licences of what is in the app").to_string()).child(icon("open", 16., look.soft)), cx);
        vec![self.heading(0, tr("Language").to_string(), look), self.come(1, tongue), self.heading(2, tr("Appearance").to_string(), look), self.come(3, shade_of), self.heading(4, tr("Distances").to_string(), look), self.come(5, units), self.heading(6, tr("Sync").to_string(), look), self.come(7, sync), self.heading(8, tr("Flights to come").to_string(), look), self.come(9, flights), self.heading(10, tr("New places").to_string(), look), self.come(11, lookup), self.heading(12, tr("Weather").to_string(), look), self.come(13, skies), self.heading(14, tr("Your data").to_string(), look), self.come(15, card(look).text_sm().child(here).children(room)), licences]
    }

    /// What is being asked, over the panel.
    fn asked(&mut self, look: Look, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = if self.ask.is_some() { 1. } else { 0. };
        let (come, down) = (self.springs.to(Kind::Sheet, id_of(&"asked"), open), if self.ask_held.is_some() { self.ask_down } else { self.springs.to(Kind::Sheet, id_of(&"pulled"), 0.) });
        if come != open || self.ask_held.is_none() && down != 0. { window.request_animation_frame() }
        if self.ask.is_some() { self.asked = self.ask.clone() } else if come < 0.02 { self.asked = None }
        let ask = self.asked.clone()?;
        let Ok(d) = &self.data else { return None };
        let mut picks: Vec<(String, String, String)> = vec![]; // id, name, below it
        let (title, note, typed) = match &ask {
            Ask::Name(r) => (tr("Rename"), None, Some(if r.starts_with("person:") { tr("Name of the person") } else { tr("Name of the trip") })),
            Ask::Merge(trip) => {
                let this = d.trip(trip)?;
                let far = |t: &Trip| match (t.start, this.start) { (Some(a), Some(b)) => a.since(b).map_or(i32::MAX, |s| s.get_days().abs()), _ => i32::MAX };
                let mut near: Vec<_> = d.trips.iter().filter(|t| t.id != *trip && t.owner == this.owner).collect();
                near.sort_by_key(|t| far(t));
                picks.extend(near.into_iter().take(12).map(|t| (t.id.clone(), t.name.clone(), format!("{} · {}", span(t.start, t.end), d.contents(t)))));
                (tr("Merge with which trip?"), Some(tr("Everything in it moves here.")), None)
            }
            Ask::Paper(_, file) => {
                let is = d.get(file).and_then(|f| f.text("sort"));
                picks.extend(SORTS.iter().map(|(id, name)| (id.to_string(), tr(name).to_string(), if is == Some(id) { tr("As it is now").to_string() } else { String::new() })));
                picks.push(("away".into(), tr("Take it away from here").into(), String::new()));
                (tr("What is it?"), None, None)
            }
            Ask::Move(item) => {
                let (this, from) = (d.get(item)?, d.begins(d.get(item)?).map(|m| m.local.date()));
                let far = |t: &Trip| match (t.start, from) { (Some(a), Some(b)) => a.since(b).map_or(i32::MAX, |s| s.get_days().abs()), _ => i32::MAX };
                let mut near: Vec<_> = d.trips.iter().filter(|t| Some(t.id.as_str()) != this.text("trip")).collect();
                near.sort_by_key(|t| far(t));
                picks.extend(near.into_iter().take(12).map(|t| (t.id.clone(), t.name.clone(), format!("{} · {}", span(t.start, t.end), d.contents(t)))));
                (tr("Into which trip?"), None, None)
            }
            Ask::Delete(id) => {
                let all = d.trip(id).map_or(0, |t| t.items.len());
                picks.push(("yes".into(), tr("Delete it").into(), if all > 0 { say("With all that is in it: {}", &[&d.contents(d.trip(id)?)]) } else { String::new() }));
                (tr("Delete it?"), Some(tr("On all your devices. Right after it, it can be undone.")), None)
            }
            Ask::Whose(trip) => {
                let this = d.trip(trip)?;
                picks.extend(d.people.iter().filter(|p| **p != this.owner && *p != ME).map(|p| (p.clone(), d.person(p), String::new())));
                (tr("Whose trip is it?"), None, Some(tr("Someone new")))
            }
        };
        let mut list = vec![];
        for (id, name, sub) in picks {
            let person = id.starts_with("person:");
            let inside = div().px_3().py_2().flex().items_center().gap_3().when(person, |e| e.child(face(&id, &name, 28.))).child(div().flex_1().min_w_0().child(div().text_sm().font_weight(FontWeight::BOLD).truncate().child(name.clone())).when(!sub.is_empty(), |e| e.child(div().text_xs().text_color(look.soft).truncate().child(sub))));
            let ask = ask.clone();
            list.push(self.press_row(0, id_of(&Button::Pick(id.clone())), look, inside, cx.listener(move |a, _, w, cx| {
                let Ok(d) = &a.data else { return };
                let (text, steps) = match &ask { Ask::Merge(t) => (tr("Trips merged.").to_string(), edit::merge(d, t, &id)), Ask::Whose(t) => (say("Trip given to {}.", &[&d.person(&id)]), edit::give(d, t, &id)),
                    Ask::Paper(from, file) => if id == "away" { (tr("Document taken away.").to_string(), edit::drop_paper(d, from, file)) } else { (tr("Document sorted.").to_string(), edit::sort_paper(file, &id)) }, Ask::Name(_) => return,
                    Ask::Move(item) => (tr("Moved.").to_string(), crate::correct::hand_over(d, item, &id)), Ask::Delete(id) => (tr("Deleted.").to_string(), crate::correct::delete(d, id)) };
                // The page of what was edited is over.
                if matches!(ask, Ask::Move(_) | Ask::Delete(_)) && matches!(a.page, Page::Edit(_)) { a.back(w, cx) }
                a.change(text, steps, w, cx)
            }), cx));
        }
        let save = typed.is_some().then(|| self.pill(Button::Save, tr("Save"), true, look, |a, w, cx| a.save_name(w, cx), cx));
        let cancel = self.pill(Button::Cancel, tr("Cancel"), false, look, |a, w, cx| a.leave_ask(w, cx), cx);
        let field = typed.map(|t| self.input(t, &self.name, look));
        let high = self.tall.get(&id_of(&("tall", "asked"))).copied().unwrap_or(700.);
        let app = cx.entity();
        let measure = canvas({ let app = app.clone(); move |b, _, cx| app.update(cx, |a, _| { a.tall.insert(id_of(&("tall", "asked")), b.size.height.into()); }) }, |_, _, _, _| ()).absolute().size_full();
        Some(div().absolute().inset_0().occlude().flex().flex_col().justify_end().p_3()
            .child(div().id("beside").absolute().inset_0().bg(look.back.opacity(0.75 * come.clamp(0., 1.))).on_click(cx.listener(|a, _, w, cx| a.leave_ask(w, cx))))
            .child(card(look).relative().top(px((1. - come) * (high + 24.) + down)).occlude().p_4().pt_0().rounded(px(18.)).shadow(shade(1., look.night)).max_h(relative(0.9)).flex().flex_col().gap_2()
                .child(measure).child(grip(app, look, true))
                .child(div().text_lg().font_weight(FontWeight::BOLD).child(title.to_string())).children(note.map(|n| div().text_sm().text_color(look.soft).child(n.to_string())))
                .when(!list.is_empty(), |e| e.child(div().id("picks").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().p_1().flex().flex_col().gap_2().children(list)))
                .children(field).child(div().pt_1().flex().gap_2().children(save).child(cancel))).into_any_element())
    }

    /// To correct a thing, and its booking if it has one.
    fn edit_pills(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> (AnyElement, Option<AnyElement>) {
        let booking = self.data.as_ref().ok().and_then(|d| Some(d.get(d.get(item)?.text("booking")?)?.id.clone()));
        let id = item.to_string();
        let change = self.pill(Button::Edit(id.clone()), tr("Edit"), false, look, move |a, w, cx| a.go(Page::Edit(id.clone()), w, cx), cx);
        (change, booking.map(|b| self.pill(Button::Edit(b.clone()), tr("Booking"), false, look, move |a, w, cx| a.go(Page::Edit(b.clone()), w, cx), cx)))
    }
    fn item_page(&mut self, item: &str, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let Some(r) = d.get(item) else { return vec![] };
        let booking = r.text("booking").and_then(|b| d.get(b));
        if d.shape(r) == Shape::Journey { return self.journey_page(item, look, cx) }
        let chips: Vec<(&str, &str, String)> = [("room", tr("Room"), r.text("room")), ("door", tr("Door code"), r.text("door")), ("code", tr("Booking code"), booking.and_then(|b| b.text("code").or(b.text("reference"))))].into_iter().filter_map(|(k, n, v)| Some((k, n, v?.to_string()))).collect();
        let picture = r.text("picture").and_then(|p| d.path(p));
        let address = r.text("place").and_then(|p| d.get(p)).and_then(|p| p.text("address")).map(String::from);
        let ends = div().flex().items_start().gap_2().child(side(d.begins(r), tr("Check-in"), look)).child(div().flex_none().pt_2().child(icon(icons::of(r.kind()), 24., rgba(BLUE).into()))).child(side(d.ends(r), tr("Check-out"), look).text_right());
        let (sections, papers) = (d.about(r), d.papers(r));
        let address = address.map(|a| div().pt_2().child(self.copyable("address", a.clone(), look, div().text_sm().child(a), cx)));
        let chips: Vec<_> = chips.into_iter().map(|(k, n, v)| self.sign(k, n.into(), v, look, cx)).collect();
        let head = card(look).child(ends).children(address).when(!chips.is_empty(), |e| e.child(div().pt_3().flex().flex_wrap().gap_2().children(chips)));
        let (change, booked) = self.edit_pills(item, look, cx);
        let mut out = vec![self.come(0, div().children(picture.map(|p| photo(p, 170.))).child(head)), self.come(1, div().flex().justify_center().gap_2().child(change).children(booked))];
        self.papers(item, papers, &mut out, look, cx);
        self.all(sections, &mut out, look, cx);
        out
    }

    /// Emails and papers: a press opens them.
    fn papers(&mut self, of: &str, papers: Vec<Paper>, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        out.push(self.heading(out.len(), tr("Documents"), look));
        for p in papers {
            let (n, id) = (out.len(), p.id);
            let (whose, sorted) = (of.to_string(), id.clone());
            let sign = match p.picture { Some(p) => div().size(px(36.)).flex_none().rounded(px(6.)).bg(white()).child(crisp(p, 36.).size_full().object_fit(ObjectFit::Contain)), None => div().w(px(36.)).flex_none().flex().justify_center().child(icon("file", 18., rgba(BLUE).into())) };
            let inside = div().px_3().py_2().flex().items_center().gap_3().child(sign).child(div().flex_1().min_w_0().child(div().text_sm().child(p.name)).child(div().text_xs().text_color(look.soft).child(p.about)));
            // Two emails may bring the same picture, so the place in the list is part of the name.
            let row = self.press_row(n, id_of(&Button::Paper(format!("{n} {id}"))), look, inside, cx.listener(move |a, _, _, cx| if let Ok(d) = &a.data { match d.open(&id) { Ok(Some(p)) => cx.open_with_system(&p), Ok(None) => log::warn!("{id} is not on this device"), Err(e) => log::error!("{e:#}") } }), cx);
            out.push(if p.attached { div().pl_6().child(row).into_any_element() } else {
                let id = id_of(&Button::SortPaper(sorted.clone())); let level = self.level(id).max(0.);
                let sort = div().id(id).relative().flex_none().size(px(32.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 16., look.wave))
                    .child(icon("more", 20. + 2. * level, mix_h(look.soft, rgba(ORANGE).into(), level))).on_click(cx.listener(move |a, _, w, cx| a.ask(Ask::Paper(whose.clone(), sorted.clone()), w, cx)));
                div().flex().items_center().gap_1().child(div().flex_1().min_w_0().child(row)).child(sort).into_any_element()
            });
        }
        let to = of.to_string();
        let add = self.pill(Button::AddPaper, tr("Add a document"), false, look, move |a, w, cx| a.pick_papers(to.clone(), w, cx), cx);
        out.push(self.come(out.len(), div().flex().child(add)));
    }
    fn pick_papers(&mut self, to: String, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            let paths = match picked.await { Ok(Ok(Some(p))) => p, Ok(Err(e)) => { log::error!("choosing a document: {e:#}"); return } _ => return };
            let _ = this.update_in(cx, |a, w, cx| a.add_papers(&to, &paths, w, cx));
        }).detach();
    }
    /// Copies them into the data. The place they came from is no longer needed.
    fn add_papers(&mut self, to: &str, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        const MOST: u64 = 50 << 20;
        let Ok(d) = &self.data else { return };
        let (mut steps, mut added, mut bad) = (vec![], vec![], None);
        for p in paths {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let done = std::fs::metadata(p).map_err(anyhow::Error::from).and_then(|m| { anyhow::ensure!(m.is_file() && m.len() <= MOST, "{}", tr("Only files of up to 50 MB.")); let b = std::fs::read(p)?; Ok((d.keep(&b)?, b)) });
            match done { Ok((id, b)) => { if !added.contains(&id) { steps.extend(edit::add_paper(d, to, &id, &name, &b)); added.push(id) } } Err(e) => bad = Some(format!("{name}: {e:#}")) }
        }
        let text = if added.len() == 1 { tr("Document added.").to_string() } else { say("{} documents added.", &[&added.len().to_string()]) };
        self.change(text, steps, window, cx);
        if let Some(b) = bad { self.say_so(&b, cx) }
        // A single one is sorted at once.
        else if let [one] = added.as_slice() { self.ask(Ask::Paper(to.into(), one.clone()), window, cx) }
    }
    /// Says what is due, each thing once on each device.
    fn remind(&mut self, cx: &mut Context<Self>) {
        if self.script.is_some() { return }
        let (Ok(d), Some(s)) = (&self.data, &self.store) else { return };
        let mut said: Vec<String> = s.here("reminded").ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let due: Vec<_> = d.reminders(jiff::Timestamp::now()).into_iter().filter(|r| !said.contains(&r.key)).collect();
        if due.is_empty() { return }
        // Those of long ago are never due again.
        said.extend(due.iter().map(|r| r.key.clone())); let old = said.len().saturating_sub(200); said.drain(..old);
        if let Err(e) = s.set_here("reminded", &serde_json::to_string(&said).unwrap_or_default()) { return log::error!("{e:#}") }
        let all: Vec<_> = due.iter().filter_map(|r| Some((d.title(d.get(&r.item)?), say(r.text, &[&length(r.minutes as u64)])))).collect();
        self.say_so(&all.iter().map(|(a, b)| format!("{a}\n{b}")).collect::<Vec<_>>().join("\n"), cx);
        for (title, text) in all { tell(title, text) }
    }
    fn all(&mut self, sections: Vec<Section>, out: &mut Vec<AnyElement>, look: Look, cx: &mut Context<Self>) {
        for s in sections { let n = out.len(); out.push(self.heading(n, s.name, look)); let c = self.facts(s.lines, look, cx); out.push(self.come(n, c)) }
    }

    fn facts(&mut self, lines: Vec<crate::data::Line>, look: Look, cx: &mut Context<Self>) -> Div { card(look).py_1().children(self.lines(lines, look, cx)) }
    /// Fields, one to a line. A press copies; what leads somewhere has a sign beside it that goes there.
    fn lines(&mut self, lines: Vec<crate::data::Line>, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        lines.into_iter().enumerate().map(|(i, l)| {
            let long = l.value.chars().count() > 46;
            let key = l.of.first().map(|o| format!("{} {}", o.0, o.1)).unwrap_or(l.name.clone());
            let mut value = div().min_w_0().text_sm().child(l.value.clone());
            if !long { value = value.flex_1().text_right() }
            if l.link.is_some() { value = value.text_color(mix(BLUE, 0x8db4ffff, look.night)) }
            let row = div().py_2().flex().gap_3().when(long, |e| e.flex_col().gap_1()).child(div().flex_none().max_w(px(170.)).text_sm().text_color(look.soft).child(l.name)).child(value)
                .children(l.picture.map(|p| div().h(px(32.)).w(px(72.)).flex_none().rounded(px(6.)).bg(white()).child(crisp(p, 72.).size_full().object_fit(ObjectFit::Contain))));
            // A web page is copied whole, not as the word that stands for it.
            let copy = l.link.clone().filter(|u| u.starts_with("http")).unwrap_or(l.value);
            let row = self.copyable(&key, copy, look, row, cx);
            let go = l.link.map(|u| {
                let id = id_of(&Button::Link(u.clone())); let level = self.level(id).max(0.);
                div().id(id).relative().flex_none().size(px(28.)).rounded_full().flex().items_center().justify_center().cursor_pointer().child(touchable(id, cx.entity(), 14., look.wave)).child(icon("open", 15. + 2. * level, mix_h(mix(BLUE, 0x8db4ffff, look.night), rgba(ORANGE).into(), level))).on_click(move |_, _, cx| cx.open_url(&u))
            });
            div().when(i > 0, |e| e.border_t_1().border_color(look.line)).flex().items_center().gap_1().child(div().flex_1().min_w_0().child(row)).children(go).into_any_element()
        }).collect()
    }

    fn people_page(&mut self, look: Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(d) = &self.data else { return vec![] };
        let others = |t: &&Trip| t.people.iter().any(|p| p != ME) || t.owner != ME;
        let soon: Vec<String> = d.trips.iter().rev().filter(others).filter(|t| t.end.or(t.start).is_some_and(|e| e >= self.today)).take(5).map(|t| t.id.clone()).collect();
        let people: Vec<_> = d.people.iter().filter(|p| *p != ME).map(|p| {
            let trips = d.trips_of(p); let both = trips.iter().filter(|t| t.owner == ME || t.people.iter().any(|x| x == ME)).count();
            (p.clone(), d.person(p), [Some(count(trips.len(), "trip")), (both > 0).then(|| say("{} together", &[&both.to_string()]))].into_iter().flatten().collect::<Vec<_>>().join(" · "))
        }).collect();
        let mut out = vec![self.heading(0, tr("Travelling now and next"), look)];
        if soon.is_empty() { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child(tr("Nobody has a trip coming up.")))) }
        for t in soon { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        out.push(self.heading(2, tr("People"), look));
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
        let (sections, papers) = d.get(person).map(|r| (d.about(r), d.papers(r))).unwrap_or_default();
        let mut out = vec![self.come(0, div().flex().justify_center().py_2().child(face(person, &d.person(person), 72.)))];
        if person != UNNAMED { let id = person.to_string(); let b = self.pill(Button::Rename, tr("Rename"), false, look, move |a, w, cx| a.ask(Ask::Name(id.clone()), w, cx), cx); let (change, _) = self.edit_pills(person, look, cx); out.push(self.come(1, div().flex().justify_center().gap_2().child(change).child(b))) }
        if person == UNNAMED { out.push(self.come(1, card(look).text_sm().text_color(look.soft).child(tr("A friend's flights, without a name yet. Open a trip to say whose it was.")))) }
        if let Some(c) = self.counts.get(person) { let inside = numbers(c, look); out.push(self.row(1, Page::Stats(person.into()), look, inside, cx)) }
        for (title, trips) in [(tr("Together"), together), (if person == UNNAMED { tr("Their trips") } else { tr("Without you") }, alone)] {
            if trips.is_empty() { continue }
            let n = out.len(); out.push(self.heading(n, title, look));
            for t in trips { let n = out.len(); out.push(self.trip_row(n, &t, look, cx)) }
        }
        self.papers(person, papers, &mut out, look, cx);
        self.all(sections, &mut out, look, cx);
        out
    }
}
/// One end of a stay: the hour, then the day.
fn side(t: Option<tripview_core::Moment>, name: &str, look: Look) -> Div {
    div().flex_1().min_w_0().child(div().text_xs().text_color(look.soft).child(name.to_string())).child(div().text_2xl().font_weight(FontWeight::BOLD).child(t.as_ref().map(time).unwrap_or_default())).children(t.map(|t| div().text_xs().text_color(look.soft).child(date(t.local.date()))))
}
/// Green on time or early, amber from 5 minutes, red from 15, where airlines too begin to count.
/// Warm for the sun, blue for what falls, grey for clouds.
fn sky_colour(code: u64, look: Look) -> Hsla { match weather::called(code).1 { "sun" => rgba(ORANGE).into(), "cloud" => look.soft, "bolt" => mix(0x7c3aedff, 0xc4b5fdff, look.night), _ => mix(BLUE, 0x8db4ffff, look.night) } }
/// Why a service did not answer: it says itself if that was once too often.
fn refused(e: &str, text: &str) -> String { if e.ends_with("429") { format!("{}: {}", text.split(':').next().unwrap_or(text), tr("The service says it was asked too often.")) } else { text.into() } }
fn late_colour(m: i64, look: Look) -> Hsla { match m { ..5 => mix(0x16a34aff, 0x4ade80ff, look.night), 5..15 => mix(0xd97706ff, 0xfbbf24ff, look.night), _ => mix(0xe11d48ff, 0xfb7185ff, look.night) } }
fn cap(w: &str) -> String { let mut l = w.chars(); l.next().map(|f| f.to_uppercase().collect::<String>() + l.as_str()).unwrap_or_default() }
fn late_words(m: i64) -> String { match m { -4..5 => tr("On time").into(), ..-4 => say("{} early", &[&length(m.unsigned_abs())]), _ => say("{} late", &[&length(m as u64)]) } }
/// Stars for flights by night: always the same ones, some larger and brighter.
fn stars(wide: f32, high: f32) -> Vec<Div> {
    let mut n = 0x9e37_79b9u32;
    let mut some = || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n >> 8) as f32 / 16_777_216. };
    (0..46).map(|_| {
        let (x, y, k) = (some(), some(), some().powi(3));
        let size = 0.9 + 1.5 * k;
        // Fewer and fainter towards the horizon.
        div().absolute().left(px(x * wide)).top(px(4. + y * y * (high - 8.))).size(px(size)).rounded_full().bg(white().opacity((0.35 + 0.6 * k) * (1. - 0.6 * y)))
    }).collect()
}
fn late_chip(m: i64, look: Look) -> Div { let c = late_colour(m, look); div().flex().items_center().gap_1().px_2().rounded(px(8.)).bg(c.opacity(0.13)).text_xs().font_weight(FontWeight::BOLD).text_color(c).child(div().size(px(5.)).rounded_full().bg(c)).child(late_words(m)) }
/// An end on the ticket: the code large, the town, and the time in the colour of how it went.
/// The logo of who runs it, or the sign of its kind.
fn mark(d: &Data, r: &Record, look: Look) -> AnyElement {
    let tile = div().flex_none().size(px(38.)).rounded(px(10.)).flex().items_center().justify_center().overflow_hidden();
    match d.logo(r) {
        Some(p) => tile.bg(white()).child(crisp(p, 32.).size(px(32.)).object_fit(ObjectFit::Contain)).into_any_element(),
        None => tile.bg(mix(0x2563eb18, 0x6b9bff2c, look.night)).child(icon(icons::of(r.kind()), 20., mix(BLUE, 0x8db4ffff, look.night))).into_any_element(),
    }
}
fn corner(e: &End, right: bool, large: bool, look: Look) -> Div {
    let colour = e.late.map_or(look.text, |m| late_colour(m, look));
    let moved = e.real.is_some() && e.real != e.planned;
    let name = match &e.code { Some(c) => div().child(div().when(large, |d| d.text_3xl()).when(!large, |d| d.text_2xl()).font_weight(FontWeight::BOLD).child(c.clone())).child(div().text_xs().text_color(look.soft).truncate().child(e.town.clone())), None => div().child(div().when(large, |d| d.text_lg()).font_weight(FontWeight::BOLD).child(e.town.clone())) };
    div().flex_1().min_w_0().when(right, |d| d.text_right()).child(name)
        .child(div().pt_1().flex().items_baseline().gap_1().when(right, |d| d.justify_end()).when(moved, |d| d.child(div().text_xs().text_color(look.soft).line_through().child(e.planned.clone().unwrap_or_default())))
            .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(colour).child(e.real.clone().or(e.planned.clone()).unwrap_or_default())))
        .children(e.late.map(|m| div().text_xs().text_color(colour).truncate().child(late_words(m)))).when(large, |d| d.child(div().text_xs().text_color(look.soft).child(e.date.clone())))
}
/// Changing: how long, whether that is enough, and from which gate to which.
fn layover(d: &Data, a: &Record, b: &Record, look: Look) -> Div {
    let Some((m, went)) = d.change(a, b) else { return div() };
    let town = a.text("to").map(|p| d.town(p)).unwrap_or_default();
    let (colour, words): (Hsla, _) = match m { ..60 => (late_colour(99, look), "Tight: little time to change"), 60..240 => (late_colour(0, look), "Plenty of time to change"), _ => (late_colour(5, look), "A long wait") };
    let gates = [d.end(a, false), d.end(b, true)].map(|e| e.signs.iter().filter(|s| s.0 != "belt" && s.0 != "check_in").map(|s| format!("{} {}", s.1, s.2)).collect::<Vec<_>>().join(" · "));
    card(look).mx_4().border_dashed().border_color(colour).child(div().flex().items_center().gap_2().child(div().px_2().rounded(px(7.)).bg(colour).text_xs().font_weight(FontWeight::BOLD).text_color(if look.night > 0.5 { black() } else { white() }).child(say("{} to change in {}", &[&length(m.max(0) as u64), &town]))).when(went, |e| e.child(div().text_xs().text_color(look.soft).child(tr("Actual time")))))
        .children(d.moved(a, b).map(|(w, x, y)| div().pt_1().text_sm().font_weight(FontWeight::BOLD).text_color(late_colour(if w.contains("airport") { 99 } else { 5 }, look)).child(say(w, &[&x, &y]))))
        .child(div().pt_1().text_xs().text_color(colour).child(tr(words))).when(gates.iter().any(|g| !g.is_empty()), |e| e.child(div().pt_1().flex().justify_between().text_xs().text_color(look.soft).child(gates[0].clone()).child(gates[1].clone())))
}
/// Half a row of seats beside the window, with one's own lit. Pointed at, it hops.
fn cabin_row(kind: &str, level: f32, look: Look) -> Div {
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
fn thousands(n: u64) -> String { let s = n.to_string(); s.bytes().enumerate().fold(String::new(), |mut o, (i, b)| { if i > 0 && (s.len() - i) % 3 == 0 { o.push(' ') } o.push(b as char); o }) }
fn numbers(c: &Count, look: Look) -> Div {
    let one = |n: String, what: &'static str| div().flex_1().flex().flex_col().items_center().child(div().font_weight(FontWeight::BOLD).child(n)).child(div().text_xs().text_color(look.soft).child(what));
    div().p_3().flex().child(one(c.trips.to_string(), tr("trips"))).child(one(c.flights.to_string(), tr("flights"))).child(one(thousands(far(c.km).round() as u64), tr(if miles() { "miles flown" } else { "km flown" }))).child(one(c.airports.to_string(), tr("airports"))).child(one(c.airlines.to_string(), tr("airlines")))
}
/// A coloured disc with the initials.
fn face(id: &str, name: &str, size: f32) -> Div {
    let hue = (id_of(&id.to_string()) % 360) as f32 / 360.;
    let letters: String = if id == UNNAMED { "?".into() } else { name.split(' ').filter_map(|w| w.chars().next()).take(2).collect() };
    div().flex_none().size(px(size)).rounded_full().bg(hsla(hue, 0.55, 0.45, 1.)).flex().items_center().justify_center().text_color(white()).text_size(px(size * 0.38)).font_weight(FontWeight::BOLD).child(letters)
}

/// Under the map, where the panel can be pulled up and down: how high the map is at each of its places.
fn stops(high: f32, top: f32, bottom: f32) -> [f32; 3] { [top, high * 0.42, (high - bottom - 92.).max(high * 0.42)] }
/// The place it goes to when let go at `at` with a speed, in pixels a second.
fn rest(stops: [f32; 3], at: f32, speed: f32) -> usize {
    let to = at + speed * 0.18;
    (0..3).min_by(|a, b| (stops[*a] - to).abs().total_cmp(&(stops[*b] - to).abs())).unwrap_or(1)
}
/// The panel in someone's hand.
#[derive(Clone, Copy)]
struct Grip { from: Pixels, high: f32, at: Pixels, when: Instant, speed: f32, far: f32 }

/// The bar to pull the panel by, with a finger or the mouse. Pressed, it gives the room to the other one.
fn grip(app: Entity<App_>, look: Look, asked: bool) -> impl IntoElement {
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
fn insets() -> [Pixels; 2] {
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
            let r = (if at_many { 4.2 } else { 8.5 } + 2.5 * chosen + 3. * level) * come.max(0.);
            let at = at - point(px(0.), px(26. * (1. - come).max(0.)));
            let edge = Bounds::new(at - point(px(r), px(r)), size(px(2. * r), px(2. * r)));
            if r > 1. { window.paint_drop_shadows(edge, Corners::all(px(r)), &[BoxShadow::new(px(0.), px(2. + 2. * level.max(0.)), hsla(0., 0., 0., 0.35)).blur_radius(px(6. + 5. * level.max(0.)))]) }
            dot(window, at, r, white());
            dot(window, at, r - if at_many { 1.3 } else { 2.8 }, mix(BLUE, ORANGE, chosen.max(level)));
        }
        // The plane in the air, and the one under the pointer on its track, turned the way they fly on the screen.
        let planes: Vec<(f64, f64, f64, Hsla)> = { let a = app.read(cx); let r = |c: [f32; 3]| Hsla::from(Rgba { r: c[0], g: c[1], b: c[2], a: 1. });
            a.live.aloft.as_ref().map(|(_, p)| p).or(a.live.awaited.as_ref().filter(|w| a.page == Page::Item(w.0.clone())).map(|w| &w.1)).map(|p| (p.lon, p.lat, p.track.unwrap_or(0.), rgba(ORANGE).into())).into_iter().chain(a.shown.track.as_ref().zip(a.shown.at).and_then(|(t, i)| t.points.get(i)).map(|p| (p.lon, p.lat, p.way.unwrap_or(0.), r(track::colour(p))))).collect() };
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

impl Render for App_ {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.play(window, cx);
        self.step(window, cx);
        // A field that is gone with its page would keep the keys, and the back button with them.
        if self.facing != self.turns { self.facing = self.turns; if self.page != Page::Trips || !self.search.read(cx).focus.is_focused(window) { window.focus(&self.focus, cx) } }
        let [top, bottom] = insets();
        let covered = crate::keyboard() as f32 / window.scale_factor();
        let keys = self.springs.to(Kind::Sheet, id_of(&"keyboard"), covered).max(0.);
        if keys != covered { window.request_animation_frame() }
        self.keep_in_view(window, cx);
        let app = cx.entity();
        let night = self.springs.to(Kind::Theme, 0, if self.dark { 1. } else { 0. });
        let look = Look::of(night);
        for (f, hint) in [(&self.search, tr("Search your trips and airports")), (&self.name, ""), (&self.address, "https://…"), (&self.user, ""), (&self.password, ""), (&self.key, "")] { f.update(cx, |f, _| { f.ink = look.text; f.hint(hint) }) }
        let page = self.page.clone();
        let rows = match &page { Page::Settings => self.settings_page(look, cx), Page::Add => self.add_page(look, cx), Page::Stats(p) => self.stats_page(p, look, cx), Page::Flights(_, f) => self.flights_page(f, look, cx), Page::Card(p) => self.card_page(p, look, cx), Page::Pass(i) => self.share_page(i, look, cx), Page::Way(w) => self.way_page(w, look, cx), Page::Trips => self.trips_page(look, cx), Page::People => self.people_page(look, cx), Page::Trip(t) => self.trip_page(t, look, cx), Page::Item(i) => self.item_page(i, look, cx), Page::Person(p) => self.person_page(p, look, cx), Page::Airport(p) => self.airport_page(p, look, cx), Page::Edit(i) => self.edit_page(i, look, cx), Page::Licences => self.licences_page(look, cx), Page::Libraries(l) => self.libraries_page(*l, look, cx), Page::Licence(i) => self.licence_page(*i, look, cx) };
        let title: SharedString = match (&page, &self.data) {
            (Page::Card(_), _) => tr("Card to share").into(), (Page::Pass(_), _) => tr("Ticket to share").into(), (Page::Flights(t, _), _) => if t.is_empty() { tr("Flights").into() } else { t.clone() },
            (Page::Trip(t), Ok(d)) => d.trip(t).map_or(String::new(), |t| t.name.clone()), (Page::Item(i), Ok(d)) => d.get(i).map_or(String::new(), |r| d.title(r)), (Page::Person(p), Ok(d)) => d.person(p), (Page::Stats(p), Ok(d)) => if p == ME { tr("Statistics").into() } else { format!("{} · {}", tr("Statistics"), d.person(p)) }, (Page::Way(w), Ok(d)) => { let l = d.way(w); if l.is_empty() { String::new() } else { whole_title(d, &l) } } (Page::Settings, _) => tr("Settings").into(), (Page::Edit(_), _) => tr("Edit").into(), (Page::Airport(p), Ok(d)) => d.airport_town(p), (Page::Licences, _) => tr("Licences").into(), (Page::Libraries(l), _) => format!("{} · {l}", tr("Libraries")), (Page::Licence(i), _) => crate::licences::libraries().get(*i).map_or(String::new(), |l| format!("{} {}", l.name, l.version)), (Page::Add, _) => tr("Add to your trips").into(), _ => String::new(),
        }.into();
        let problem = self.data.as_ref().err().cloned();

        let round = |id: usize, level: f32| {
            let grow = 2. * level;
            div().id(id).absolute().top(px(-grow)).bottom(px(-grow)).left(px(-grow)).right(px(-grow)).rounded(px(21. + grow)).border_1().border_color(look.line)
                .bg(look.card).shadow(shade(level, night)).flex().items_center().justify_center().occlude().child(touchable(id, app.clone(), 21., look.wave))
        };
        let header = if matches!(page, Page::Trips | Page::People) {
            let mut tabs = vec![];
            for (i, (go, name)) in [(Page::Trips, tr("Trips")), (Page::People, tr("Friends and family"))].into_iter().enumerate() {
                let (id, on) = (id_of(&(1, i)), page == go);
                let (lit, level) = (self.springs.to(Kind::Selected, 1000 + i, if on { 1. } else { 0. }), self.level(id));
                tabs.push(div().id(id).relative().flex_1().h(px(38.)).rounded(px(19.)).flex().items_center().justify_center().text_sm().font_weight(FontWeight::BOLD)
                    .bg(mix_h(look.card.opacity(0.), look.card, (lit + 0.4 * level.max(0.)).min(1.))).text_color(mix_h(look.soft, look.text, lit)).when(lit > 0.5, |e| e.shadow(shade(-0.4, night)))
                    .child(touchable(id, app.clone(), 19., look.wave)).child(div().relative().child(name)).on_click(cx.listener(move |a, _, w, cx| a.go(go.clone(), w, cx))));
            }
            let tabs = div().flex_1().min_w_0().p_1().rounded(px(23.)).bg(mix(0x0000000d, 0xffffff14, night)).flex().gap_1().children(tabs);
            // Without a title bar of ours, the way to the settings is here.
            let gear = (!frame::ours(window)).then(|| { let id = id_of(&Button::Settings); let level = self.level(id);
                div().relative().flex_none().size(px(42.)).child(round(id, level).child(icon("settings", 22., mix_h(look.soft, rgba(ORANGE).into(), level.max(0.)))).on_click(cx.listener(|a, _, w, cx| a.go(Page::Settings, w, cx)))) });
            let meet = (!frame::ours(window)).then(|| { let id = id_of(&Button::Meet); let level = self.level(id); let sign = self.meeting(level, look, window);
                div().relative().flex_none().size(px(42.)).child(round(id, level).child(sign).on_click(cx.listener(|a, _, w, cx| a.meet(w, cx)))) });
            let plus = (!frame::ours(window)).then(|| { let id = id_of(&Button::Add); let level = self.level(id);
                div().relative().flex_none().size(px(42.)).child(round(id, level).child(icon("add", 24., mix_h(look.soft, rgba(ORANGE).into(), level.max(0.)))).on_click(cx.listener(|a, _, w, cx| a.go_add(w, cx)))) });
            div().flex().items_center().gap_2().child(tabs).children(plus).children(meet).children(gear)
        } else {
            let id = id_of(&Button::Back);
            let level = self.level(id);
            div().h(px(46.)).flex().items_center().gap_3()
                .child(div().relative().flex_none().size(px(42.)).child(round(id, level).child(div().relative().left(px(-2. * level.max(0.) - 1.)).top(px(-2.)).text_2xl().child("‹")).on_click(cx.listener(|a, _, w, cx| a.back(w, cx)))))
                .child(div().flex_1().min_w_0().text_lg().font_weight(FontWeight::BOLD).truncate().child(title))
        };
        let mut asked = self.asked(look, window, cx);
        let toast = self.toast.as_ref().map(|t| (t.text.clone(), !t.undo.is_empty(), t.since));
        let toast = toast.map(|(text, can, since)| {
            let undo = can.then(|| self.pill(Button::Undo, tr("Undo"), true, look, |a, w, cx| a.undo(w, cx), cx));
            let come = ease_out(since.elapsed().as_secs_f32() / 0.3);
            if come < 1. { window.request_animation_frame() }
            div().absolute().bottom(px(14. - 30. * (1. - come))).left_4().right_4().opacity(come).occlude().child(card(look).shadow(shade(1.2, night)).flex().items_center().gap_3().child(div().flex_1().min_w_0().text_sm().child(text)).children(undo))
        });
        let beside = wide(window);
        let whole = !frame::ours(window) && !beside;
        let below = if whole { self.told_below(look, window, cx) } else { None };
        // Typing on a phone: the map makes room for the keyboard.
        let sheet = Self::stops(window)[if whole && covered > 0. && self.ask.is_none() { 0 } else { self.sheet }];
        if self.grip.is_none() {
            // It goes there by a spring, but stands there at once when the window is new or changes.
            self.sheet_at = if self.sheet_at == 0. { self.springs.put(Kind::Sheet, 0, sheet); sheet } else { self.springs.to(Kind::Sheet, 0, sheet) };
            if self.sheet_at != sheet && !beside { window.request_animation_frame() }
        }
        // On a trip or an item it is a document of that. Anywhere else, flights are looked for in it.
        let onto = match &self.page { Page::Trip(i) | Page::Item(i) => Some(i.clone()), _ => None };
        let panel = div().relative().flex().flex_col().on_drop(cx.listener(move |a, p: &ExternalPaths, w, cx| match &onto { Some(to) => a.add_papers(to, p.paths(), w, cx), None => a.read_files(p.paths().to_vec(), w, cx) })).when(beside, |e| e.pt(top)).when(!beside, |e| e.child(grip(app.clone(), look, false)))
            .child(div().flex_none().px_4().pt_1().pb_2().child(header))
            .children(below.map(|b| div().flex_none().px_4().pb_2().child(b)))
            // Only up and down: else a finger drawn sideways, over the years, moves the page.
            .child(div().id("rows").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&self.scroll).px_4().pb(bottom + px(24.))
                .children(problem.map(|p| card(look).child(tr("Your trips could not be opened.")).child(div().text_sm().text_color(look.soft).child(p))))
                .child(div().flex().flex_col().gap_2().children(rows)))
            .when(!whole, |e| e.children(asked.take())).children(toast);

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

        // Planes or trains, one above the other. The light slides from one to the other.
        let modes = matches!(self.page, Page::Trips | Page::People | Page::Person(_)).then(|| {
            let slid = self.springs.to(Kind::Selected, id_of(&"modes"), if self.rails { 1. } else { 0. });
            let mut both = div().relative().w(px(42.)).h(px(84.)).rounded(px(21.)).bg(look.card).border_1().border_color(look.line).shadow(shade(0.4, night)).occlude()
                .child(div().absolute().left(px(3.)).top(px(3. + 42. * slid)).size(px(34.)).rounded_full().bg(rgba(BLUE)));
            for (i, name) in ["flight", "train"].into_iter().enumerate() {
                let id = id_of(&Button::Choice(name)); let level = self.level(id).max(0.);
                let lit = if i == 0 { 1. - slid } else { slid }.clamp(0., 1.);
                both = both.child(div().id(id).absolute().left(px(-1.)).top(px(42. * i as f32 - 1.)).size(px(42.)).rounded_full().cursor_pointer().flex().items_center().justify_center().child(touchable(id, app.clone(), 21., look.wave))
                    .child(icon(name, 20. + 3. * level, mix_h(mix_h(look.soft, rgba(ORANGE).into(), level), white(), lit)))
                    .on_click(cx.listener(move |a, _, w, cx| if a.rails != (i == 1) { a.rails = i == 1; a.chart_map(w, cx); cx.notify() })));
            }
            both
        });
        // The floors of an airport, the highest above, as in a lift.
        let floors = self.floors.as_ref().filter(|f| f.0 == self.page).map(|(_, f, on)| (f.levels.clone(), *on));
        let tall = floors.as_ref().map_or(0., |f| f.0.len() as f32 * 38. + 4.);
        let lift = floors.map(|(levels, on)| {
            let at = levels.iter().position(|l| *l == on).unwrap_or(0) as f32;
            let slid = self.springs.to(Kind::Selected, id_of(&"floors"), at);
            let mut all = div().relative().w(px(42.)).h(px(tall)).rounded(px(21.)).bg(look.card).border_1().border_color(look.line).shadow(shade(0.4, night)).occlude()
                .child(div().absolute().left(px(3.)).top(px(3. + 38. * slid)).size(px(34.)).rounded_full().bg(rgba(BLUE)));
            for (i, l) in levels.into_iter().enumerate() {
                let id = id_of(&Button::Floor(l)); let level = self.level(id).max(0.);
                let lit = (1. - (slid - i as f32).abs()).clamp(0., 1.);
                all = all.child(div().id(id).absolute().left(px(1.)).top(px(1. + 38. * i as f32)).size(px(38.)).rounded_full().cursor_pointer().flex().items_center().justify_center().child(touchable(id, app.clone(), 19., look.wave))
                    .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(mix_h(mix_h(look.text, rgba(ORANGE).into(), level), white(), lit)).child(l.to_string()))
                    .on_click(cx.listener(move |a, _, _, cx| if let Some(f) = a.floors.as_mut().filter(|f| f.2 != l) { f.2 = l; a.draw_floors(cx) })));
            }
            all
        });
        let below = if modes.is_some() { 164. } else if lift.is_some() { 80. + tall } else { 68. };
        let corner = self.area.top_right() + point(px(-37.), px(33.));
        let map = div().relative().overflow_hidden().flex_1().min_w_0().min_h_0()
            .on_mouse_down(MouseButton::Left, cx.listener(|a, _, _, _| a.flight = None))
            .on_scroll(cx.listener(|a, _, _, _| a.flight = None))
            .child(div().absolute().size_full().child(self.map.clone()))
            .child(over_map(app.clone(), corner))
            .children(if whole { None } else { self.told(look, cx) })
            .child(div().absolute().top(top + px(12.)).right_4().size(px(42.)).child(round(style_id, style).child(sun).on_click(cx.listener(|a, _, _, cx| { a.switch_style(cx); a.keep_style() }))))
            .children(modes.map(|m| div().absolute().top(top + px(68.)).right_4().child(m)))
            .children(lift.map(|l| div().absolute().top(top + px(68.)).right_4().child(l)))
            .when(!whole && self.ask.is_some(), |d| d.child(div().id("outside").absolute().size_full().occlude().on_click(cx.listener(|a, _, w, cx| a.leave_ask(w, cx)))))
            .when(north > 0.02, |d| d.child(div().absolute().top(top + px(below) - px(14. * (1. - north))).right_4().size(px(42.)).opacity(north.clamp(0., 1.))
                .child(round(compass_id, compass).child(needle).on_click(cx.listener(|a, _, w, cx| a.face_north(w, cx))))));
        // The clock and the signs of the phone lie on the map: dark on a light map, white on a dark one and before the black sky.
        #[cfg(target_os = "android")]
        {
            use gpui_mobile::StatusBarContentStyle::{Dark, Light};
            let ground = gpui_maps::render::globe::unproject_to_world_on_globe(self.map.read(cx).camera(), true, 40., f32::from(top) / 2.).is_some();
            gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle { status_bar_style: if ground && !self.dark { Dark } else { Light }, ..Default::default() });
        }
        let margins = frame::margins(window);
        window.set_client_inset(margins.top.max(margins.left).max(margins.bottom).max(margins.right));
        let ours = frame::ours(window);
        let bar = ours.then(|| {
            let (planet, gear) = (id_of(&Button::Planet), id_of(&Button::Settings));
            // Pointed at, the plane sets off for another round.
            let extra = if self.hover == Some(planet) { 1. } else { 0. };
            let turns = self.springs.to(Kind::Orbit, 0, self.turns + extra);
            let gear_level = self.level(gear);
            let plus = id_of(&Button::Add); let plus_level = self.level(plus);
            let meet = id_of(&Button::Meet); let meet_level = self.level(meet); let sign = self.meeting(meet_level, look, window);
            let ids = [Control::Small, Control::Large, Control::Close].map(|c| (c, id_of(&Button::Window(c))));
            let near = self.springs.to(Kind::Level, id_of(&"controls"), if ids.iter().any(|i| self.hover == Some(i.1)) { 1. } else { 0. });
            let maximized = window.is_maximized();
            let controls: Vec<_> = ids.into_iter().map(|(c, id)| {
                let level = self.level(id);
                div().id(id).relative().size(px(24.)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(touchable(id, app.clone(), 12., transparent_black())).child(frame::control(c, level, near, maximized))
                    .on_click(move |_, window, _| match c { Control::Small => window.minimize_window(), Control::Large => window.zoom_window(), Control::Close => window.remove_window() })
            }).collect();
            div().id("bar").flex_none().h(px(BAR)).w_full().pl_4().pr_3().flex().items_center().gap_2()
                .on_mouse_down(MouseButton::Left, |e, window, _| if e.click_count == 2 { window.zoom_window() } else { window.start_window_move() })
                .on_mouse_down(MouseButton::Right, |e, window, _| window.show_window_menu(e.position))
                .child(div().id(planet).relative().flex().items_center().gap_2().child(touchable(planet, app.clone(), 12., transparent_black())).child(frame::planet(turns, night)).child(div().relative().font_weight(FontWeight::BOLD).child("TripView")))
                .child(div().flex_1())
                .child(div().id(plus).relative().size(px(32.)).rounded_full().flex().items_center().justify_center().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(touchable(plus, app.clone(), 16., look.wave))
                    .child(icon("add", 24., mix_h(look.soft, rgba(ORANGE).into(), plus_level.max(0.)))).on_click(cx.listener(|a, _, w, cx| a.go_add(w, cx))))
                .child(div().id(meet).relative().size(px(32.)).rounded_full().flex().items_center().justify_center().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(touchable(meet, app.clone(), 16., look.wave)).child(sign).on_click(cx.listener(|a, _, w, cx| a.meet(w, cx))))
                .child(div().id(gear).relative().size(px(32.)).rounded_full().flex().items_center().justify_center().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(touchable(gear, app.clone(), 16., look.wave))
                    // One tooth further, so that it ends upright.
                    .child(icon("settings", 22., mix_h(look.soft, rgba(ORANGE).into(), gear_level.max(0.))).with_transformation(Transformation::rotate(radians(gear_level * std::f32::consts::FRAC_PI_4))))
                    .on_click(cx.listener(|a, _, w, cx| if a.page == Page::Settings { a.back(w, cx) } else { a.go(Page::Settings, w, cx) })))
                .child(div().w(px(6.))).children(controls)
        });
        let inside = window.viewport_size();
        let inside = size(inside.width - margins.left - margins.right, inside.height - margins.top - margins.bottom);
        let head = px(if ours { BAR } else { 0. });
        // On a phone the map reaches the edges, and the panel brings its own ground.
        let gap = if ours { GAP } else { 0. };
        let hole = if beside { Bounds::new(point(margins.left + px(PANEL), margins.top + head), size(inside.width - px(PANEL + GAP), inside.height - head - px(GAP))) }
            else { Bounds::new(point(margins.left + px(gap), margins.top + head), size(inside.width - px(2. * gap), px(self.sheet_at))) };
        let body = div().flex_1().min_h_0().w_full().flex();
        let body = if beside { body.pb(px(0.)).child(panel.flex_none().w(px(PANEL)).h_full()).child(div().flex_1().min_w_0().flex().pr(px(GAP)).pb(px(GAP)).child(map)) }
            else { body.flex_col().child(div().flex_none().h(hole.size.height).flex().px(px(gap)).child(map)).child(panel.flex_1().min_h_0().w_full().when(whole, |e| e.bg(look.back).shadow(shade(1., night)))) };
        div().size_full().relative().text_color(look.text).font_family("Inter").track_focus(&self.focus)
            .on_key_down(cx.listener(|a, e: &KeyDownEvent, w, cx| match e.keystroke.key.as_str() {
                // Also the back button of Android, which closes the app unless told that something came of it.
                "escape" => {
                    let open = a.ask.take().is_some() || std::mem::take(&mut a.splitting) || a.shown.at.take().is_some();
                    if open { cx.notify() } else if a.past.is_empty() { return } else { a.back(w, cx) }
                    cx.stop_propagation();
                }
                "f" if e.keystroke.modifiers.secondary(cx) => { a.go(Page::Trips, w, cx); a.scroll.set_offset(Point::default()); w.focus(&a.search.read(cx).focus.clone(), cx) }
                "z" if e.keystroke.modifiers.secondary(cx) => a.undo(w, cx),
                _ => {}
            }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|a, _, w, cx| a.back(w, cx)))
            .when(ours, |e| e.child(frame::outside(margins)))
            .child(div().absolute().top(margins.top).left(margins.left).w(inside.width).h(inside.height).occlude().when(!whole, |e| e.child(frame::around(margins, hole, look.back))).child(div().size_full().flex().flex_col().pb(px(keys)).children(bar).child(body)))
            .children(asked.map(|a| div().absolute().top_0().left_0().right_0().bottom(px(keys)).child(a)))
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, rest, stops, thousands, worn};
    use gpui::{px, size};
    #[test]
    fn routes_turn_orange_the_more_they_are_travelled() {
        assert_eq!((worn(1, 13), worn(13, 13)), ([0.15, 0.39, 0.92], [1., 0.54, 0.]));
        assert!(worn(2, 13)[2] > worn(5, 13)[2] && worn(5, 13)[2] > worn(12, 13)[2]);
        assert!(worn(2, 2)[2] > 0.7, "twice is not often");
    }
    #[test]
    fn the_panel_rests_where_it_is_thrown() {
        let s = stops(900., 30., 20.);
        assert!(s[0] < s[1] && s[1] < s[2] && s[2] < 900. - 20. - 80.);
        assert_eq!((rest(s, 380., 0.), rest(s, 380., 2500.), rest(s, 380., -2500.), rest(s, 760., 0.)), (1, 2, 0, 2));
    }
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
