use crate::{archive, bags, sites, gates, maps, money, places, weather, planes::Match, data::{Count, Data, SORTS, End, Paper, Rider, State, Section, Spot, Trip, length, span, time}, dav, live, sync, track::{self, Track}, edit::{self, Step}, frame::{self, BAR, Control, GAP}, fly::{Flight, Pose, along, mercator, latitude}, icons, motion::{Kind, Springs, ease, ease_out}, taps::Taps, text::{Field, Said}, two::TwoFingers, words::{LANGUAGES, fahrenheit, use_fahrenheit, warm, Language, by_code, count, country, date, day, far, flag, language, long_day, miles, month_name, of_system, say, speak, t as tr, use_miles, years}};
use gpui::{prelude::*, *};
use gpui_maps::{
    basemaps::{self, Basemap},
    camera_control::CameraTarget,
    map_view::{ExtrusionOverrides, MapView},
    render::{arcs::{ArcInstance, ArcSet, ArcStyle, pack_color}, extrusion::ExtrusionLook},
    style::Rgba as MapColour,
};
use jiff::civil::Date;
use serde_json::json;
#[cfg(not(target_family = "wasm"))]
use gpui_maps::tile_source::disk_cache::DiskCache;
use crate::system::Instant;
use std::{collections::{BTreeMap, BTreeSet}, hash::{DefaultHasher, Hash, Hasher}, path::PathBuf, sync::Arc, time::Duration};
use tripview_core::{Record, Store, kinds::{ME, Shape, UNNAMED}};

#[path = "stats_page.rs"]
mod stats_page;
use stats_page::Chosen;
#[path = "export_page.rs"]
mod export_page;
#[path = "add_page.rs"]
mod add_page;
#[path = "share_page.rs"]
mod share_page;
#[path = "pick_page.rs"]
mod pick_page;
#[path = "seat_page.rs"]
mod seat_page;
#[path = "edit_page.rs"]
mod edit_page;
#[path = "airport_page.rs"]
mod airport_page;
#[path = "money_page.rs"]
mod money_page;
#[path = "days_page.rs"]
mod days_page;
#[path = "legs_page.rs"]
mod legs_page;
#[path = "owed_page.rs"]
mod owed_page;
use owed_page::owed_card;
#[path = "aboard_page.rs"]
mod aboard_page;
#[path = "above_page.rs"]
mod above_page;
#[path = "away_page.rs"]
mod away_page;
#[path = "cloud_page.rs"]
mod cloud_page;
#[path = "link_page.rs"]
mod link_page;
#[path = "follow_page.rs"]
mod follow_page;
#[path = "compare_page.rs"]
mod compare_page;
#[path = "connect_page.rs"]
mod connect_page;
#[path = "board_page.rs"]
mod board_page;
#[path = "find_page.rs"]
mod find_page;
#[path = "inside.rs"]
mod inside;
#[path = "smooth.rs"]
mod smooth;
#[path = "plane_page.rs"]
mod plane_page;
#[path = "delay_page.rs"]
mod delay_page;
#[path = "delay_how.rs"]
mod delay_how;
#[path = "modal.rs"]
mod modal;
#[path = "licences_page.rs"]
mod licences_page;
#[path = "ui_map.rs"]
mod ui_map;
use ui_map::*;
#[path = "ui_live.rs"]
mod ui_live;
use ui_live::*;
#[path = "ui_pages.rs"]
mod ui_pages;
#[path = "ui_parts.rs"]
mod ui_parts;
pub use ui_parts::dot;
use ui_parts::*;
use add_page::Adding;

const ORANGE: u32 = 0xff8a00ff;
const BLUE: u32 = 0x2563ebff;
/// What deletes.
const RED: u32 = 0xe11d48ff;
const PANEL: f32 = 420.;

/// What the panel shows, and where pressing something leads.
#[derive(Clone, Debug, PartialEq, Hash)]
pub enum Page { Trips, People, Settings, /** A new flight. */ Add, Stats(String), /** The user beside a friend. */ Compare(String), /** A title, and the flights below it. */ Flights(String, Vec<String>), /** The picture to share, of a person. */ Card(String), /** A journey as a ticket to share. */ Pass(String), Trip(String), Way(String), Item(String), Person(String), /** By the id of its place. */ Airport(String), /** What leaves and lands there. */ Board(String), /** To correct a thing, by its id. */ Edit(String), /** Of all that is built in. */ Licences, /** Those of one letter. */ Libraries(char), /** The text of one of them. */ Licence(usize) }
impl Page {
    /// What a line of a trip opens: one thing, or several that are one journey. The rows, the map and the test of what guests can open all take it from here.
    pub(crate) fn of(way: &[String]) -> Page { if way.len() > 1 { Page::Way(way[0].clone()) } else { Page::Item(way[0].clone()) } }
    /// Whoever was sent a trip sees that, and what is in it. A new page has to say here whether it is one of these.
    pub(crate) fn is_for_guests(&self) -> bool { match self { Page::Trip(..) | Page::Way(..) | Page::Item(..) | Page::Stats(..) | Page::Flights(..) => true, Page::Trips | Page::People | Page::Settings | Page::Add | Page::Compare(..) | Page::Card(..) | Page::Pass(..) | Page::Person(..) | Page::Airport(..) | Page::Board(..) | Page::Edit(..) | Page::Licences | Page::Libraries(..) | Page::Licence(..) => false } }
}
/// The other things that can be pressed.
#[derive(Hash)]
enum Button { /** The system's own page for them. */ #[cfg(target_os = "android")] Notices, Back, Style, Compass, Settings, Meet, Planet, Window(Control), Paper(String), Link(String), Rename, Merge, Split, SplitAt(usize), Whose, Copy(String), Pick(String), Save, Cancel, Undo, Choice(&'static str), Drop(&'static str), Check, Forget, SyncNow, KeyCheck, KeyForget, PlaceService, Stat(String), AddPaper, Edit(String), Airport(String), KeepMap, ForgetMaps, Floor(i32), SortPaper(String), CheckIn, LastDays, Add, Paste, FromFile, AddFlights }
/// Asked over the panel.
#[derive(Clone, PartialEq)]
enum Ask { /** What an exported file holds. */ Import, Name(String), Merge(String), /** Who is on a trip, or on one thing. */ Aboard(String), /** With what it is, and which. */ Paper(String, String), /** The same, for one that is something else: what it is can be typed. */ Other(String, String), /** A thing, into another trip. */ Move(String), /** A flight that was only looked at, into a trip. */ Add(String), Delete(String) }
/// Meeting the other devices on the user's server.
#[derive(Default)]
struct Sync { server: Option<dav::Server>, busy: bool, /// Something was changed here since it was last sent.
    dirty: bool, tried: Option<Instant>, /// The last time all went well, and when that was by the clock.
    good: Option<(Instant, String)>, /// How many meet there, where that can be known.
    devices: Option<usize>, bad: Option<String>, /// Questions taken, to be given back once every device has the answer.
    taken: Vec<(String, Instant)>, /** What others left to be changed and was looked at: its file, and why it could not be done. They are taken away once what was done is on the server. */ came: Vec<(String, Option<String>)>, /** When the documents and the flights looked at were counted last. */ looked: Option<Instant>, /** Another round, at once. */ more: bool, /** The server tells us when something changes there: then it is not asked every minute. */ hears: bool, ear: Option<cloud_page::Ear> }

enum Server { Unasked, Asking, /** Said in English here, and translated when it is shown. */ Good(&'static str), Bad(String) }
/// What a press on the sync button sets going: the server, then every service, before their turns.
struct Round { since: Instant, /** The server was met, or could not be. */ met: bool, alone: bool, troubles: Vec<String> }
/// The service for flights to come: its key, the shop it is from, what came of trying it, and until when not to ask.
struct Live { keys: Vec<live::Key>, shop: usize, tried: Server, busy: bool, rest: Vec<(&'static str, Instant)>,
    /// The plane in the air: its flight, and where it was heard last.
    aloft: Option<(String, live::Aloft)>, seeking: bool, sought: Option<Instant>, /** For which flight the way of its plane is asked. */ following: Option<String>, /** What was kept on this device is read. */ recalled: bool }
/// The real way of the flight on the page.
#[derive(Default)]
struct Shown { flight: String, /** The way of a flight is looked up. */ ways: bool, /** The last days of a number are being asked for. */ days: bool, track: Option<Track>, /** It is still flying: when all of it was fetched last. */ whole: Option<Instant>, /** Being fetched. */ busy: bool, /** The weather of some place is being asked. */ sky: bool, /** And what money is worth. */ money: bool, /** And what may be taken on board. */ bags: bool, /** When a place was last asked about. */ found: Option<Instant>, /** The trip whose map is being fetched, how many tiles are there, and of how many. */ map: Option<(String, Arc<std::sync::atomic::AtomicUsize>, usize)>, /** The room the kept maps take. */ maps: Option<u64>, /** The point under the pointer, or pressed. */ at: Option<usize>, /** The last one there was, while its card folds up. */ was: Option<usize>, /** The flight looked for in the archive now. */ digging: Option<String>, /** A place is being looked for. */ finding: bool,
    /** Not to be tried again before. */ rest: BTreeMap<String, Instant> }
struct Toast { text: String, undo: Vec<Step>, since: Instant }

/// The same for a row and its pin, so that they answer together.
fn id_of(what: &impl Hash) -> usize { let mut h = DefaultHasher::new(); std::any::type_name_of_val(what).hash(&mut h); what.hash(&mut h); h.finish() as usize }

#[derive(Clone)]
struct Pin { at: Spot, name: String, go: Page, chosen: bool }
/// `times`: how often it was travelled, in either direction.
/// `tint`: its colour, where that does not say how often.
struct Route { from: Spot, to: Spot, air: bool, times: usize, tint: Option<[f32; 3]> }

/// Every airport or station with its code, and every route once. `away`: whose journeys count of the years that are not here, and whether those by air or on the ground. The most travelled come last, on top.
fn network<'a>(d: &'a Data, journeys: impl Iterator<Item = &'a Record>, away: &str, air: bool) -> (Vec<Pin>, Vec<Route>) {
    let key = |s: Spot| ((s.0 * 100.).round() as i64, (s.1 * 100.).round() as i64);
    let (mut places, mut routes) = (BTreeMap::<_, (Spot, &str, Vec<String>)>::new(), BTreeMap::<_, Route>::new());
    for r in journeys {
        let (a, b) = d.ends_at(r);
        for (at, p) in [(a, r.text("from")), (b, r.text("to"))] { if let (Some(at), Some(p)) = (at, p) { places.entry(key(at)).or_insert((at, p, vec![])).2.push(r.id.clone()) } }
        let (Some(from), Some(to)) = (a, b) else { continue };
        let (x, y) = (key(from), key(to));
        if x != y { routes.entry((x.min(y), x.max(y))).or_insert(Route { from, to, air: r.kind() == "flight", times: 0, tint: None }).times += 1 }
    }
    // Years that are not here: only how often each way was gone.
    for w in d.years.iter().flat_map(|y| &y.ways).filter(|w| w.air == air) {
        let Some(n) = w.times.get(away) else { continue };
        let (Some(from), Some(to)) = (d.spot(&w.from), d.spot(&w.to)) else { continue };
        for (at, p) in [(from, &w.from), (to, &w.to)] { places.entry(key(at)).or_insert((at, p, vec![])); }
        let (x, y) = (key(from), key(to));
        if x != y { routes.entry((x.min(y), x.max(y))).or_insert(Route { from, to, air, times: 0, tint: None }).times += n }
    }
    // An airport leads to its page, a station to what left or arrived there.
    let pins = places.into_values().map(|(at, p, all)| Pin { at, name: d.code(p).map_or_else(|| d.town(p), Into::into), go: if d.airport(p).is_some() { Page::Airport(p.into()) } else if let [one] = all.as_slice() { Page::Item(one.clone()) } else { Page::Flights(d.town(p), all) }, chosen: false }).collect();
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
    /// Where the map comes from, and the gate that is shown on a page.
    tiles: Arc<dyn gpui_maps::tile_source::TileSource>, at_gate: Option<(Page, Pin)>,
    /// The drawing of an airport's runways: whose, by night, in feet; how high it is; and itself once drawn.
    ground: Option<((String, bool, bool), f32, Option<Arc<Image>>)>,
    /// The airport whose inside is on the map, its floors, and the one chosen. And the airport whose floors are being asked.
    floors: Option<(String, crate::floors::Floors, i32)>, floors_of: Option<String>, inside: inside::Inside, /** The signs the map has been given. */ signs: BTreeSet<(String, bool)>,
    /// The ticket on show, and its picture once drawn.
    pass: Option<(crate::pass::Pass, Option<Arc<Image>>)>,
    boards: board_page::Boards, delays: delay_page::Delays, fetching: away_page::Fetching, moving: export_page::Moving, seen: above_page::Seen, /** For the question who is on it. */ ticked: Vec<String>, crowd: aboard_page::Crowd,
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
    cloud: cloud_page::CloudForm,
    /// A new device is being connected, from this side or from the other.
    connect: connect_page::Connecting,
    /// Trips that friends share, kept fresh here.
    follow: follow_page::Following,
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
    picking: Option<pick_page::Picking>, /** The one that folds up. */ folding: Option<pick_page::Picking>, /** Which of several seat maps is shown. */ which: usize,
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
    smooth: smooth::Smooth, modals: modal::Modals,
    grip: Option<Grip>, drawn: Drawn,
    pins: Vec<Pin>,
    routes: Vec<Route>, /** How far they are lifted now. */ bulge: f32,
    runtime: crate::system::Runtime,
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


impl App_ {
    pub fn new(data: PathBuf, cache: Option<PathBuf>, runtime: crate::system::Runtime, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let folder = data;
        let opened = if crate::guest::is() { crate::guest::store() } else { std::fs::create_dir_all(&folder).map_err(anyhow::Error::from).and_then(|_| Store::open(&folder.join("tripview.db"))) };
        let (store, data) = match opened { Ok(s) => { let d = Data::from(&s, folder.clone()); (Some(s), d) } Err(e) => (None, Err(e)) };
        let data = data.map_err(|e| { log::error!("{e:#}"); format!("{e:#}") });
        let kept = |k: &str| store.as_ref().and_then(|s| s.here(k).ok().flatten()).unwrap_or_default();
        if !crate::guest::is() { speak(data.as_ref().ok().and_then(|d| by_code(d.get("setting:language")?.text("value")?)).unwrap_or(of_system())); }
        use_miles(data.as_ref().ok().and_then(|d| d.get("setting:distances")?.text("value")) == Some("miles"));
        use_fahrenheit(data.as_ref().ok().and_then(|d| d.get(weather::DEGREES)?.text("value")) == Some("F"));
        #[cfg(target_family = "wasm")]
        let dark = crate::web::dark();
        #[cfg(not(target_family = "wasm"))]
        let dark = kept("dark") == "yes";
        let field = |text: &str, secret: bool, cx: &mut Context<Self>| cx.new(|cx| Field::new(text, "", secret, cx));
        let (search, name, address, user, password) = (field("", false, cx), field("", false, cx), field(&kept("dav_address"), false, cx), field(&kept("dav_user"), false, cx), field("", true, cx));
        let key = field("", false, cx);
        listening_key(&key, window, cx).detach();
        let own = data.as_ref().ok().and_then(|d| d.get(places::SETTING)?.text("value")).filter(|t| *t != places::OFF).unwrap_or_default().to_string();
        let place_service = field(&own, false, cx);
        let mut listening = vec![cx.subscribe(&search, |a, _, e: &Said, cx| if let Said::Changed = e { a.look_for(cx) })];
        let cloud = cloud_page::CloudForm::new(!kept("cloud_address").is_empty(), &kept("cloud_address"), &kept("cloud_app"), cx);
        let connect = connect_page::Connecting::new(cx);
        for f in [&search, &name, &address, &user, &password, &connect.field].into_iter().chain(cloud.fields()) {
            listening.push(cx.subscribe_in(f, window, |a, f, e: &Said, w, cx| match e {
                Said::Escape => { if *f == a.search { a.search.update(cx, |f, cx| f.set("", cx)) } a.ask = None; w.focus(&a.focus, cx); cx.notify() }
                Said::Enter if *f == a.name && matches!(a.ask, Some(Ask::Aboard(_))) => if !a.tick_new(cx) { a.save_aboard(w, cx) },
                Said::Enter if *f == a.name => a.save_name(w, cx),
                Said::Enter if *f == a.search => a.enter_the_number(w, cx),
                Said::Enter if *f == a.connect.field => { let t = f.read(cx).text().to_string(); a.join(t, w, cx) }
                Said::Enter if a.cloud.fields().contains(&f) => w.focus(&a.focus, cx),
                Said::Enter => a.check(w, cx),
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
        // Links and files that open the app.
        if !crate::guest::is() { cx.spawn_in(window, async move |this, cx| loop {
            let c = crate::door::comes().await;
            let done = this.update_in(cx, |a: &mut Self, w, cx| { w.activate_window(); match c {
                // From a notification.
                crate::door::Comes::Link(l) if l.starts_with(crate::notify::ITEM) => { let i = l[crate::notify::ITEM.len()..].to_string(); if a.data.as_ref().is_ok_and(|d| d.get(&i).is_some()) { a.go(match i.split(':').next() { Some("trip") => Page::Trip(i), Some("person") => Page::Person(i), _ => Page::Item(i) }, w, cx) } }
                crate::door::Comes::Link(l) => a.open_link(&l, cx),
                #[cfg(target_os = "android")]
                crate::door::Comes::Changed => a.show_again(w, cx),
                #[cfg(target_os = "android")]
                crate::door::Comes::Files(f) => a.read_shared(f, w, cx),
            } });
            if done.is_err() { break }
        }).detach() }
        // The keys are with the data. Then, twice a minute, whatever is due is asked.
        if !crate::guest::is() { cx.spawn_in(window, async move |this, cx| {
            let _ = this.update_in(cx, |a: &mut Self, w, cx| { a.take_keys(cx); a.see_as_before(w, cx); a.remind(cx) });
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
                    match saved { Some((at, user)) => { let read = cx.update(|_, cx| cx.read_credentials(&at)); let password = match read { Ok(r) => r.await.ok().flatten().and_then(|c| String::from_utf8(c.1).ok()), Err(_) => return }.or_else(|| user.is_empty().then(String::new)); let _ = this.update(cx, |a, _| if password.is_none() { a.sync.bad = Some(tr("Password not found in the keyring. Enter it again.").into()) }); password.map(|p| (at, user, p)) } None => None }
                }
            };
            if let Some((at, user, password)) = login { let _ = this.update(cx, |a, cx| {
                // What is in use is what the fields show; the password as dots.
                for (f, t) in [(&a.address, &at), (&a.user, &user), (&a.password, &password)] { f.update(cx, |f, cx| f.set(t, cx)) }
                match dav::address(&at).and_then(|u| dav::Server::new(u, &user, &password)) { Ok(s) => { a.sweep(s.clone()); a.sync.server = Some(s) } Err(p) => a.sync.bad = Some(tr(p.0).into()) }
            }); }
            let _ = this.update_in(cx, |a, w, cx| a.try_cloud(w, cx));
            if ["TRIP_DAV", "TRIP_CLOUD"].iter().all(|k| std::env::var_os(k).is_none()) && let Some(c) = Self::cloud_of_before(&this, cx).await {
                let _ = this.update_in(cx, |a, w, cx| match c { Ok(s) => { a.sweep(s.clone()); a.sync.server = Some(s); a.hear(w, cx) } Err(e) => a.sync.bad = Some(e) });
            }
            loop {
                if this.update_in(cx, |a, w, cx| { if !crate::notify::on_screen() { return } if a.sync_is_due() { a.sync_now(w, cx) } a.keep_following(w, cx); a.watch_flights(w, cx); a.watch_plane(cx); a.watch_track(w, cx); a.dig(w, cx); a.find_places(w, cx); a.look_at_the_sky(w, cx); a.look_at_money(w, cx); a.look_at_lists(w, cx); a.look_for_ways(w, cx); a.look_for_delays(w, cx) }).is_err() { break }
                cx.background_executor().timer(Duration::from_secs(30)).await;
            }
        }).detach() }
        let now = Instant::now();
        let adding = Adding::new(window, cx);
        let today = jiff::ZonedDateTime::now().date();
        let counts = Self::counted(&data, today);
        Self {
            cloud, connect, follow: Default::default(), tiles, at_gate: None, ground: None, floors: None, floors_of: None, inside: Default::default(), signs: BTreeSet::new(), place_service, pass: None, moving: Default::default(), delays: Default::default(), crowd: Default::default(), modals: Default::default(), boards: Default::default(), fetching: Default::default(), seen: Default::default(), ticked: vec![], folder, store, data, editing: None, picking: None, folding: None, which: 0, ask: None, asked: None, ask_down: 0., ask_held: None, facing: 0., typing: (None, 0, None), rails: false, splitting: false, sync: Sync { dirty: true, ..Default::default() }, shown: Shown::default(), toast: None, server: Server::Unasked, search, name, address, user, password, found: None, turns: 0., copied: None, counting: false, chosen: Chosen::default(), adding, _listening: listening,
            counts, today, past: vec![], page: Page::Trips, scroll: ScrollHandle::new(), focus: cx.focus_handle(), map, area: Bounds::default(), pins: vec![], routes: vec![],
            runtime, cache, dark, entered: now, flight: None, arcs: None, reveal: None, pulse: None, ripple: None, springs: Springs::default(), hover: None, hover_pin: false, press: None,
            sheet: 1, sheet_at: 0., tall: Default::default(), smooth: Default::default(), turning: None, round: None, grip: None, drawn: Default::default(), pins_at: Vec::new(), down_at: None, ignore_up: false, pinching: false, two: TwoFingers::default(), clock: now, finger_down: None, taps: Taps::default(),
            began: false, bulge: 0., last: now, times: Vec::new(), script: std::env::var_os("TRIP_SCRIPT").map(|_| now),
            live: Live { keys: vec![], shop: 0, tried: Server::Unasked, busy: false, rest: vec![], aloft: None, seeking: false, sought: None, following: None, recalled: false }, key, open: None,
        }
    }

    /// How high the map can be when the panel is under it.
    fn stops(window: &Window) -> [f32; 3] {
        let (m, [top, bottom]) = (frame::margins(window), insets());
        stops(f32::from(window.viewport_size().height - m.top - m.bottom) - if frame::ours(window) { BAR } else { 0. }, top.into(), bottom.into())
    }
    fn take_hold(&mut self, y: Pixels, bar: bool, cx: &mut Context<Self>) { let high = self.sheet_at; self.grip = Some(Grip { from: y, high, at: y, when: Instant::now(), speed: 0., far: 0., bar }); cx.notify() }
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
        if g.far < 6. && !g.bar { return cx.notify() }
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

    /// Such as that it is not shared any more: the trip goes.
    #[cfg(target_family = "wasm")]
    pub fn guest_says(&mut self, text: &str, _: &Window, cx: &mut Context<Self>) { self.data = Err(text.into()); cx.notify() }
    /// Another trip came, or the same one anew: see `guest.rs`.
    pub fn show_guest(&mut self, window: &Window, cx: &mut Context<Self>) {
        match crate::guest::store() { Ok(s) => self.store = Some(s), Err(e) => return log::error!("the shared trip: {e:#}") }
        self.show_again(window, cx);
        let first = if crate::guest::totals().is_some() { Some(Page::Stats(ME.into())) } else { crate::guest::trip().map(Page::Trip) };
        if let Some(first) = first.filter(|f| self.past.is_empty() && *f != self.page) {
            // The window has no size yet: `step` begins there once it has.
            if !self.began { self.page = first; return }
            self.enter(first, point(px(0.), px(0.)), window, cx)
        }
    }
    fn go(&mut self, to: Page, window: &Window, cx: &mut Context<Self>) {
        if to == self.page { return }
        // Nothing a guest can press may lead there: it is said loudly while the app is made, and does nothing later.
        if crate::guest::is() && !to.is_for_guests() { log::error!("pressed by a guest, and leads nowhere"); debug_assert!(false, "a guest pressed what leads nowhere"); return }
        // The two main areas are beside each other, not one inside the other.
        if matches!(to, Page::Trips | Page::People) { self.past.clear() } else if to == Page::Settings && self.past.iter().any(|p| p.0 == Page::Settings) { return } else { self.past.push((self.page.clone(), self.scroll.offset())) }
        self.enter(to, point(px(0.), px(0.)), window, cx);
    }
    fn back(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some((page, at)) = self.past.pop() { self.enter(page, at, window, cx) }
    }
    /// Closes what is open on the page first, such as a point on the way of a plane, and only then leaves it. False if there was nothing to close or leave.
    fn step_back(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        if self.close_modal(cx) || self.ask.take().is_some() || std::mem::take(&mut self.splitting) || self.shown.at.take().is_some() { cx.notify(); return true }
        if self.past.is_empty() { return false }
        self.back(window, cx);
        true
    }
    fn enter(&mut self, page: Page, scroll: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        self.counting = false;
        self.chosen.forget();
        (self.page, self.entered, self.pulse, self.hover, self.hover_pin) = (page, Instant::now(), None, None, false);
        (self.ask, self.splitting, self.picking, self.folding, self.which) = (None, false, None, None, 0);
        if let Page::Edit(id) = self.page.clone() { self.begin_editing(&id, window, cx) } else { self.editing = None }
        if matches!(self.page, Page::Item(_)) && !crate::guest::is() { self.watch_plane(cx) }
        if matches!(self.page, Page::Airport(_)) { self.look_at_the_sky(window, cx) }
        if !crate::guest::is() { self.look_at_the_board(cx); self.look_at_the_flight(window, cx); self.look_for_delays(window, cx); self.look_for_ways(window, cx); self.bring_what_is_shown(window, cx) }
        self.turns += 1.;
        self.scroll.set_offset(scroll);
        // What was chosen on the map has to be seen.
        if self.sheet == 2 { self.sheet = 1 }
        self.chart_map(window, cx);
    }
    /// Shows on the map what the page is about, and flies there.
    fn chart_map(&mut self, window: &Window, cx: &mut Context<Self>) {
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
        for (f, hint) in [(&self.search, tr("Search trips, airports and flights")), (&self.name, ""), (&self.address, "https://…"), (&self.user, ""), (&self.password, ""), (&self.key, ""), (&self.cloud.address, "https://…"), (&self.cloud.app, ""), (&self.cloud.secret, ""), (&self.connect.field, "TRIPVIEW-…")] { f.update(cx, |f, _| { f.ink = look.text; f.hint(hint) }) }
        let page = self.page.clone();
        self.smooth.inner.set(false);
        let rows = match &page { Page::Settings => self.settings_page(look, cx), Page::Add => self.add_page(look, cx), Page::Stats(p) => self.stats_page(p, look, cx), Page::Compare(p) => self.compare_page(p, look, cx), Page::Flights(_, f) => self.flights_page(f, look, cx), Page::Card(p) => self.card_page(p, look, cx), Page::Pass(i) => self.share_page(i, look, cx), Page::Way(w) => self.way_page(w, look, cx), Page::Trips => self.trips_page(look, cx), Page::People => self.people_page(look, cx), Page::Trip(t) => self.trip_page(t, look, cx), Page::Item(i) => self.item_page(i, look, cx), Page::Person(p) => self.person_page(p, look, cx), Page::Airport(p) => self.airport_page(p, look, cx), Page::Board(p) => self.board_page(p, look, cx), Page::Edit(i) => self.edit_page(i, look, cx), Page::Licences => self.licences_page(look, cx), Page::Libraries(l) => self.libraries_page(*l, look, cx), Page::Licence(i) => self.licence_page(*i, look, cx) };
        let rows = self.smooth(rows, window, cx);
        let title: SharedString = match (&page, &self.data) {
            (Page::Card(_), _) => tr("Card to share").into(), (Page::Pass(_), _) => tr("Ticket to share").into(), (Page::Flights(t, _), _) => if t.is_empty() { tr("Flights").into() } else { t.clone() },
            (Page::Trip(t), Ok(d)) => d.trip(t).map_or(String::new(), |t| t.name.clone()), (Page::Item(i), Ok(d)) => d.get(i).map_or(String::new(), |r| d.title(r)), (Page::Person(p), Ok(d)) => d.person(p), (Page::Stats(p), Ok(d)) => if let Some(n) = crate::guest::totals().map(|t| t.name).filter(|n| !n.is_empty()) { format!("{} · {n}", tr("Statistics")) } else if p == ME { tr("Statistics").into() } else { format!("{} · {}", tr("Statistics"), d.person(p)) }, (Page::Way(w), Ok(d)) => { let l = d.way(w); if l.is_empty() { String::new() } else { whole_title(d, &l) } } (Page::Compare(_), _) => tr("Comparison").into(), (Page::Settings, _) => tr("Settings").into(), (Page::Edit(_), _) => tr("Edit").into(), (Page::Airport(p) | Page::Board(p), Ok(d)) => d.airport_town(p), (Page::Licences, _) => tr("Licences").into(), (Page::Libraries(l), _) => format!("{} · {l}", tr("Open source libraries")), (Page::Licence(i), _) => crate::licences::libraries().get(*i).map_or(String::new(), |l| format!("{} {}", l.name, l.version)), (Page::Add, _) => tr("Add to your trips").into(), _ => String::new(),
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
            let first = crate::guest::is() && self.past.is_empty();
            div().h(px(46.)).flex().items_center().gap_3()
                .children((!first).then(|| div().relative().flex_none().size(px(42.)).child(round(id, level).child(div().relative().left(px(-2. * level.max(0.) - 1.)).top(px(-2.)).text_2xl().child("‹")).on_click(cx.listener(|a, _, w, cx| { a.step_back(w, cx); })))))
                .child(div().flex_1().min_w_0().text_size(px(22.)).font_weight(FontWeight::BOLD).truncate().child(title))
        };
        let mut asked = self.asked(look, window, cx);
        let modal = self.modal(look, window, cx);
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
        let panel = div().relative().flex().flex_col().when(!crate::guest::is(), |e| e.on_drop(cx.listener(move |a, p: &ExternalPaths, w, cx| match &onto { Some(to) => a.add_papers(to, p.paths(), w, cx), None => a.read_files(p.paths().to_vec(), w, cx) }))).when(beside, |e| e.pt(top)).when(!beside, |e| e.child(drawn(app.clone(), false)).child(grip(app.clone(), look, false)))
            .child(div().flex_none().px_4().pt_1().pb_2().child(header))
            .children(below.map(|b| div().flex_none().px_4().pb_2().child(b)))
            // Only up and down: else a finger drawn sideways, over the years, moves the page.
            .child(div().id("rows").flex_1().min_h_0().overflow_y_scroll().restrict_scroll_to_axis().track_scroll(&self.scroll).px_4().pb(bottom + px(24.))
                .children(problem.map(|p| card(look).child(tr("Could not open your trips.")).child(div().text_sm().text_color(look.soft).child(p))))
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
        let floors = self.floors.as_ref().filter(|f| f.1.levels.len() > 1).map(|(_, f, on)| (f.levels.clone(), *on));
        let there = floors.is_some();
        if there { self.inside.lift = floors }
        // It unfolds and folds up again, and what is below slides with it.
        let goal = if there { 1. } else { 0. };
        let open = self.springs.to(Kind::Sheet, id_of(&"lift"), goal);
        if open != goal { window.request_animation_frame() } else if !there { self.inside.lift = None }
        let shown = open.clamp(0., 1.);
        let least = if modes.is_some() { 84. } else { 0. };
        let tall = self.inside.lift.as_ref().map_or(0., |f| f.0.len() as f32 * 38. + 4.);
        let lift = self.inside.lift.clone().map(|(levels, on)| {
            let at = levels.iter().position(|l| *l == on).unwrap_or(0) as f32;
            let slid = self.springs.to(Kind::Selected, id_of(&"floors"), at);
            let mut all = div().relative().w(px(42.)).h(px((least + (tall - least) * open).max(0.))).opacity(shown).overflow_hidden().rounded(px(21.)).bg(look.card).border_1().border_color(look.line).shadow(shade(0.4, night)).occlude()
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
        let above = if modes.is_some() { 164. } else { 68. };
        // Where there is a lift, the other buttons go below it, if there is room.
        let fits = !there || f32::from(self.room(window).height) > 80. + tall + 170.;
        let modes = modes.filter(|_| shown < 0.99).map(|m| m.opacity(1. - shown));
        let above = above + (80. + tall - above) * open;
        let goal = if fits { 1. } else { 0. };
        let fit = self.springs.to(Kind::Sheet, id_of(&"eyes"), goal);
        if fit != goal { window.request_animation_frame() }
        let fit = fit.clamp(0., 1.);
        let eyes = (fit > 0.01).then(|| self.see_buttons(look, cx).opacity(fit));
        let hour = self.cloud_hour(look);
        let below = above + 96. * fit;
        let corner = self.area.top_right() + point(px(-37.), px(33.));
        let map = div().relative().overflow_hidden().flex_1().min_w_0().min_h_0()
            .on_mouse_down(MouseButton::Left, cx.listener(|a, _, _, _| a.flight = None))
            .on_scroll(cx.listener(|a, _, _, _| a.flight = None))
            .child(div().absolute().size_full().child(self.map.clone()))
            .child(over_map(app.clone(), corner))
            .children(if whole { None } else { self.told(look, cx) })
            .child(div().absolute().top(top + px(12.)).right_4().size(px(42.)).child(round(style_id, style).child(sun).on_click(cx.listener(|a, _, _, cx| { a.switch_style(cx); a.keep_style() }))))
            .children(modes.map(|m| div().absolute().top(top + px(68.)).right_4().child(m)))
            .children(eyes.map(|e| div().absolute().top(top + px(above)).right_4().child(e)))
            .children(hour.map(|h| div().absolute().bottom_3().left_3().child(h)))
            .children(lift.map(|l| div().absolute().top(top + px(68.)).right_4().child(l)))
            .when(!whole && self.ask.is_some(), |d| d.child(div().id("outside").absolute().size_full().occlude().on_click(cx.listener(|a, _, w, cx| a.leave_ask(w, cx)))))
            .when(north > 0.02, |d| d.child(div().absolute().top(top + px(below) - px(14. * (1. - north))).right_4().size(px(42.)).opacity(north.clamp(0., 1.))
                .child(round(compass_id, compass).child(needle).on_click(cx.listener(|a, _, w, cx| a.face_north(w, cx))))));
        // The clock and the signs of the phone lie on the map: dark on a light map, white on a dark one and before the black sky.
        #[cfg(target_os = "android")]
        {
            use gpui_mobile::StatusBarContentStyle::{Dark, Light};
            let ground = gpui_maps::render::globe::unproject_to_world_on_globe(self.map.read(cx).camera(), true, 40., f32::from(top) / 2.).is_some();
            gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle { status_bar_style: if ground && !self.dark && !self.seen.photo { Dark } else { Light }, ..Default::default() });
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
            // With the keyboard of the phone open, the back button only closes that. Before any field or page hears of it.
            .capture_key_down(cx.listener(|a, e: &KeyDownEvent, w, cx| if e.keystroke.key == "escape" && crate::back_is_for_keyboard() && !a.focus.is_focused(w) { w.focus(&a.focus, cx); cx.stop_propagation(); cx.notify() }))
            .on_key_down(cx.listener(|a, e: &KeyDownEvent, w, cx| match e.keystroke.key.as_str() {
                // Also the back button of Android, which closes the app unless told that something came of it.
                "escape" => {
                    if a.step_back(w, cx) { cx.stop_propagation() }
                }
                "f" if e.keystroke.modifiers.secondary(cx) => { a.go(Page::Trips, w, cx); a.scroll.set_offset(Point::default()); w.focus(&a.search.read(cx).focus.clone(), cx) }
                "z" if e.keystroke.modifiers.secondary(cx) => a.undo(w, cx),
                _ => {}
            }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|a, _, w, cx| a.back(w, cx)))
            .when(ours, |e| e.child(frame::outside(margins)))
            .child(div().absolute().top(margins.top).left(margins.left).w(inside.width).h(inside.height).occlude().when(!whole, |e| e.child(frame::around(margins, hole, look.back))).child(div().size_full().flex().flex_col().pb(px(keys)).children(bar).child(body)))
            .children(asked.map(|a| div().absolute().top_0().left_0().right_0().bottom(px(keys)).child(a)))
            // Over everything, but not over the shadow of the window.
            .children(modal.map(|m| div().absolute().top(margins.top).left(margins.left).w(inside.width).h(inside.height).rounded(px(if ours { 12. } else { 0. })).overflow_hidden().child(m)))
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, left_over, rest, stops, thousands, worn};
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
    fn the_content_scrolls_first_and_then_the_panel() {
        let ends = [30., 760.];
        // Down by 50: all of it is for the content, or what is left, or none of it where the panel is at its end already.
        assert_eq!((left_over(50., 80., 380., ends), left_over(50., 20., 380., ends), left_over(50., 0., 380., ends), left_over(50., 0., 760., ends)), (None, Some(30.), Some(50.), None));
        assert_eq!((left_over(-50., 80., 380., ends), left_over(-50., 20., 380., ends), left_over(-50., 0., 30., ends), left_over(0., 0., 380., ends)), (None, Some(-30.), None, None));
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
    #[test]
    fn no_source_file_is_longer_than_1000_lines() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let exts = ["rs", "py", "kt", "kts", "java", "sh", "md", "toml"];
        let mut long = Vec::new();
        fn walk(dir: &std::path::Path, root: &std::path::Path, exts: &[&str], long: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if !matches!(p.file_name().and_then(|n| n.to_str()), Some("vendor" | "target" | "planes" | "logos" | "data" | "cache" | "work" | "recordings" | "byair-apk" | ".git" | ".gradle" | "build" | "__pycache__")) {
                        walk(&p, root, exts, long);
                    }
                } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| exts.contains(&e)) {
                    let count = std::fs::read_to_string(&p).unwrap_or_default().lines().count();
                    if count > 1000 { long.push(format!("{}: {count} lines", p.strip_prefix(root).unwrap_or(&p).display())) }
                }
            }
        }
        walk(root, root, &exts, &mut long);
        long.sort();
        assert!(long.is_empty(), "source files over 1000 lines:\n{}", long.join("\n"));
    }
}
