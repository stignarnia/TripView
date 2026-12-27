//! Maps kept for a trip, so that they are there without internet. OpenFreeMap allows it (its terms, 19 December 2026) where the user starts each download,
//! with at most 3 000 tiles and 50 MB in one, 4 questions at a time, and the name of the app said. The tiles stay on this device and are not synced.
use crate::data::{Data, Spot};
use gpui_maps::{basemap::OPENFREEMAP_PLANET_TILE_URL as TILES, geo::TileId, tile_source::TileSource};
use std::{collections::{BTreeSet, HashSet}, future::Future, path::{Path, PathBuf}, pin::Pin, sync::{Arc, atomic::{AtomicUsize, Ordering}}, time::Duration};
use tripview_core::airports::distance;

/// A little under what is allowed.
const MOST: usize = 2900;
const MOST_BYTES: usize = 48 << 20;
const AT_ONCE: usize = 4;
/// Kilometres around each place, down to single streets.
const AROUND: f64 = 10.;
const DEEPEST: u8 = 14;

/// Which edition of the map: a new version of the app may bring a new one.
fn edition() -> &'static str { TILES.split("/planet/").nth(1).and_then(|t| t.split('/').next()).unwrap_or("map") }
fn file(folder: &Path, edition: &str, t: TileId) -> PathBuf { folder.join(edition).join(t.z.to_string()).join(format!("{}-{}.pbf", t.x, t.y)) }
/// That the map of a trip was kept, all of it.
fn mark(folder: &Path, trip: &str) -> PathBuf { folder.join(edition()).join(format!("{}.trip", trip.replace([':', '/', '\\', '.'], "-"))) }
pub fn is_kept(folder: &Path, trip: &str) -> bool { mark(folder, trip).exists() }

/// The tiles of the internet, with those that were kept before them. An empty file is a tile that does not exist.
pub struct Kept { pub folder: PathBuf, pub inner: Arc<dyn TileSource> }
impl TileSource for Kept {
    fn fetch<'a, 'b>(&'a self, tile: TileId) -> Pin<Box<dyn Future<Output = anyhow::Result<Option<Vec<u8>>>> + Send + 'b>> where 'a: 'b, Self: 'b {
        Box::pin(async move {
            let some = |b: Vec<u8>| (!b.is_empty()).then_some(b);
            if let Ok(b) = std::fs::read(file(&self.folder, edition(), tile)) { return Ok(some(b)) }
            match self.inner.fetch(tile).await {
                // Of an older edition rather than none.
                Err(e) => std::fs::read_dir(&self.folder).into_iter().flatten().flatten().find_map(|d| std::fs::read(file(&self.folder, d.file_name().to_str()?, tile)).ok()).map(some).ok_or(e),
                good => good,
            }
        })
    }
    fn max_zoom(&self) -> u8 { self.inner.max_zoom() }
    fn attribution(&self) -> Option<&str> { self.inner.attribution() }
    fn layer_min_zoom(&self, layer: &str) -> Option<u8> { self.inner.layer_min_zoom(layer) }
}

/// The places of a trip, those near each other once.
pub fn spots(d: &Data, trip: &str) -> Vec<Spot> {
    let mut out: Vec<Spot> = vec![];
    for r in d.trip(trip).into_iter().flat_map(|t| &t.items).filter_map(|i| d.get(i)) {
        let (a, b) = d.ends_at(r);
        for s in [a, b].into_iter().flatten() { if !out.iter().any(|o| distance([o.0, o.1], [s.0, s.1]) < 3.) { out.push(s) } }
    }
    out
}
fn at(s: Spot, z: u8) -> (f64, f64) { let n = f64::from(1u32 << z); ((s.0 + 180.) / 360. * n, (1. - s.1.clamp(-85., 85.).to_radians().tan().asinh() / std::f64::consts::PI) / 2. * n) }
/// What to fetch for these places: the whole view first, then closer and closer, and the middle before the edge, so that what comes last is the edge.
pub fn tiles(spots: &[Spot]) -> Vec<TileId> {
    let mut all: Vec<(u8, u64, TileId)> = vec![];
    for z in 0..=DEEPEST {
        let n = 1i64 << z;
        for s in spots {
            let (x, y) = at(*s, z);
            // Tiles are smaller towards the poles.
            let reach = AROUND / (40075. * s.1.clamp(-85., 85.).to_radians().cos() / n as f64);
            for i in (x - reach).floor() as i64..=(x + reach).floor() as i64 { for j in ((y - reach).floor() as i64).max(0)..=((y + reach).floor() as i64).min(n - 1) {
                let far = ((i as f64 + 0.5 - x).hypot(j as f64 + 0.5 - y) / reach.max(1.) * 1000.) as u64;
                all.push((z, far, TileId { z, x: i.rem_euclid(n) as u32, y: j as u32 }));
            } }
        }
    }
    all.sort_by_key(|t| (t.0, t.1));
    let mut seen = HashSet::new();
    all.into_iter().map(|t| t.2).filter(|t| seen.insert((t.z, t.x, t.y))).collect()
}

/// Fetches what is not there yet, as much as is allowed in one go, and says how many bytes came, and whether that was all: if not, the user may ask for the rest. `done`: how many tiles are through, for the one who waits.
pub async fn keep(service: &str, folder: PathBuf, trip: &str, tiles: Vec<TileId>, done: Arc<AtomicUsize>) -> Result<(usize, bool), String> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(40)).user_agent(concat!("TripView/", env!("CARGO_PKG_VERSION"), " (offline maps)")).build().map_err(|e| e.to_string())?;
    let mut left = tiles.into_iter().filter(|t| { let there = file(&folder, edition(), *t).exists(); if there { done.fetch_add(1, Ordering::Relaxed); } !there });
    let (mut going, mut bytes, mut asked) = (tokio::task::JoinSet::new(), 0, 0);
    loop {
        while going.len() < AT_ONCE && bytes < MOST_BYTES && asked < MOST {
            let Some(t) = left.next() else { break };
            asked += 1;
            let (client, url, to) = (client.clone(), service.replace("{z}", &t.z.to_string()).replace("{x}", &t.x.to_string()).replace("{y}", &t.y.to_string()), file(&folder, edition(), t));
            going.spawn(async move {
                let lost = |e: reqwest::Error| e.without_url().to_string();
                let r = client.get(url).send().await.map_err(lost)?;
                let body = match r.status().as_u16() { 200 => r.bytes().await.map_err(lost)?.to_vec(), 404 => vec![], other => return Err(format!("the service said {other}")) };
                // Whole or not at all.
                let write = || { std::fs::create_dir_all(to.parent().unwrap_or(&to))?; let part = to.with_extension("part"); std::fs::write(&part, &body)?; std::fs::rename(&part, &to) };
                write().map_err(|e: std::io::Error| e.to_string())?;
                Ok::<usize, String>(body.len())
            });
        }
        let Some(one) = going.join_next().await else { break };
        bytes += one.map_err(|e| e.to_string())??;
        done.fetch_add(1, Ordering::Relaxed);
    }
    if left.next().is_some() { return Ok((bytes, false)) }
    std::fs::create_dir_all(folder.join(edition())).and_then(|_| std::fs::write(mark(&folder, trip), "")).map_err(|e| e.to_string())?;
    Ok((bytes, true))
}
pub fn service() -> &'static str { TILES }

/// The small signs of a map, out of the two files at `base`: asked for once a week, and otherwise, or without internet, as they were kept in `folder`.
pub async fn signs(base: &str, folder: Option<PathBuf>) -> anyhow::Result<gpui_maps::sprite::SpriteAtlas> {
    let build = |list: &[u8], picture: &[u8]| gpui_maps::sprite::slice_atlas(picture, &gpui_maps::sprite::parse_sprite_manifest(list)?);
    let name = |end: &str| folder.as_ref().map(|f| f.join(format!("{}@2x.{end}", base.rsplit("//").next().unwrap_or(base).replace(['/', ':', '\\'], "-"))));
    let (list, picture) = (name("json"), name("png"));
    let kept = || Some((std::fs::read(list.as_ref()?).ok()?, std::fs::read(picture.as_ref()?).ok()?));
    let young = picture.as_ref().and_then(|p| p.metadata().ok()?.modified().ok()?.elapsed().ok()).is_some_and(|t| t < Duration::from_secs(7 * 86400));
    if young && let Some(a) = kept().and_then(|(l, p)| build(&l, &p).ok()) { return Ok(a) }
    let fetch = async {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).user_agent(concat!("TripView/", env!("CARGO_PKG_VERSION"))).build()?;
        let mut got = vec![];
        for end in ["json", "png"] { got.push(client.get(format!("{base}@2x.{end}")).send().await?.error_for_status()?.bytes().await?) }
        // Only what can be used is kept.
        let atlas = build(&got[0], &got[1])?;
        if let (Some(f), Some(l), Some(p)) = (&folder, &list, &picture) { if let Err(e) = std::fs::create_dir_all(f).and_then(|_| std::fs::write(l, &got[0])).and_then(|_| std::fs::write(p, &got[1])) { log::warn!("the signs of the map: {e}") } }
        anyhow::Ok(atlas)
    };
    match fetch.await { Ok(a) => Ok(a), Err(e) => kept().and_then(|(l, p)| build(&l, &p).ok()).ok_or(e) }
}

fn walk(at: &Path, out: &mut BTreeSet<(PathBuf, u64)>) { for e in std::fs::read_dir(at).into_iter().flatten().flatten() { match e.metadata() { Ok(m) if m.is_dir() => walk(&e.path(), out), Ok(m) => { out.insert((e.path(), m.len())); } _ => {} } } }
/// How much room they take.
pub fn size(folder: &Path) -> u64 { let mut all = BTreeSet::new(); walk(folder, &mut all); all.iter().map(|f| f.1).sum() }
/// Takes away the map of one trip: its tiles, but for those that `others` need too.
pub fn remove(folder: &Path, trip: &str, tiles: Vec<TileId>, others: Vec<TileId>) -> std::io::Result<()> {
    let gone = |f: PathBuf| match std::fs::remove_file(f) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e), _ => Ok(()) };
    // The mark first: a map that is only partly there is not called kept.
    gone(mark(folder, trip))?;
    let needed: HashSet<_> = others.into_iter().map(|t| (t.z, t.x, t.y)).collect();
    tiles.into_iter().filter(|t| !needed.contains(&(t.z, t.x, t.y))).try_for_each(|t| gone(file(folder, edition(), t)))
}
/// Takes them all away.
pub fn forget(folder: &Path) -> std::io::Result<()> { if folder.exists() { std::fs::remove_dir_all(folder) } else { Ok(()) } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpListener};
    struct Net(Result<Vec<u8>, ()>);
    impl TileSource for Net {
        fn fetch<'a, 'b>(&'a self, _: TileId) -> Pin<Box<dyn Future<Output = anyhow::Result<Option<Vec<u8>>>> + Send + 'b>> where 'a: 'b, Self: 'b { let r = self.0.clone(); Box::pin(async move { r.map(Some).map_err(|_| anyhow::anyhow!("no net")) }) }
        fn max_zoom(&self) -> u8 { 14 }
    }
    #[test]
    fn what_is_asked_stays_within_what_is_allowed() {
        let (milan, oslo) = ((9.19, 45.46), (10.75, 59.91));
        let one = tiles(&[milan]);
        assert!((180..400).contains(&one.len()), "{}", one.len());
        assert_eq!((one[0].z, one.last().unwrap().z), (0, 14));
        // The tile the city lies in is among the first of its size.
        let deep: Vec<_> = one.iter().filter(|t| t.z == 14).collect();
        assert_eq!((deep[0].x, deep[0].y), (at(milan, 14).0 as u32, at(milan, 14).1 as u32));
        assert!(tiles(&[milan, oslo]).len() < one.len() + tiles(&[oslo]).len());
        let many: Vec<Spot> = (0..30).map(|n| (n as f64 * 5., 50.)).collect();
        assert!(tiles(&many).len() > MOST);
        // Across the line where the days change, and at the pole.
        assert!(tiles(&[(179.99, -17.), (0., 89.)]).iter().all(|t| t.x < 1 << t.z && t.y < 1 << t.z));
    }
    #[test]
    fn a_map_taken_away_leaves_those_of_other_trips() {
        let folder = std::env::temp_dir().join(format!("tripview-away-{}", std::process::id())); let _ = forget(&folder);
        let (one, two) = (tiles(&[(9.19, 45.46)]), tiles(&[(9.19, 45.46), (10.75, 59.91)]));
        for t in &two { let f = file(&folder, edition(), *t); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, "x").unwrap() }
        for t in ["trip:1", "trip:2"] { std::fs::write(mark(&folder, t), "").unwrap() }
        remove(&folder, "trip:2", two.clone(), one.clone()).unwrap();
        assert!(is_kept(&folder, "trip:1") && !is_kept(&folder, "trip:2"));
        assert!(one.iter().all(|t| file(&folder, edition(), *t).exists()));
        assert_eq!(two.iter().filter(|t| file(&folder, edition(), **t).exists()).count(), one.len());
        remove(&folder, "trip:1", one, vec![]).unwrap();
        assert_eq!(size(&folder), 0);
        forget(&folder).unwrap();
    }
    #[test]
    fn the_signs_are_kept_too() {
        let folder = std::env::temp_dir().join(format!("tripview-signs-{}", std::process::id())); let _ = forget(&folder);
        let mut png = vec![]; image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255])).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let server = TcpListener::bind("127.0.0.1:0").unwrap(); let base = format!("http://{}/signs", server.local_addr().unwrap());
        std::thread::spawn(move || for c in server.incoming().take(2) { let mut c = c.unwrap(); let mut b = [0; 2048]; let n = c.read(&mut b).unwrap();
            let body = if b[..n].starts_with(b"GET /signs@2x.json ") { br#"{"star":{"x":0,"y":0,"width":4,"height":4,"pixelRatio":2}}"#.to_vec() } else { png.clone() };
            let _ = c.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()); let _ = c.write_all(&body); });
        let run = tokio::runtime::Runtime::new().unwrap();
        assert!(run.block_on(signs(&base, Some(folder.clone()))).is_ok());
        // The server answers no more. Young ones are taken as they are, old ones too where nothing else can be had.
        assert!(run.block_on(signs(&base, Some(folder.clone()))).is_ok());
        for f in std::fs::read_dir(&folder).unwrap().flatten() { std::fs::File::options().write(true).open(f.path()).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(30 * 86400)).unwrap() }
        assert!(run.block_on(signs(&base, Some(folder.clone()))).is_ok());
        assert!(run.block_on(signs(&base, None)).is_err());
        forget(&folder).unwrap();
    }
    #[test]
    fn kept_tiles_are_there_without_the_internet() {
        let folder = std::env::temp_dir().join(format!("tripview-maps-{}", std::process::id())); let _ = forget(&folder);
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/{{z}}/{{x}}/{{y}}", server.local_addr().unwrap());
        // One tile that is not there; and none is asked for twice.
        std::thread::spawn(move || { let mut seen = HashSet::new(); for c in server.incoming() { let mut c = c.unwrap(); let mut b = [0; 2048]; let n = c.read(&mut b).unwrap(); let ask = String::from_utf8_lossy(&b[..n]).to_string(); assert!(ask.to_lowercase().contains("user-agent: tripview/") && seen.insert(ask.lines().next().unwrap().to_string()));
            let _ = c.write_all(if ask.starts_with("GET /1/0/0 ") { b"HTTP/1.1 404 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".as_slice() } else { b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\ntile" }); } });
        let t = |z, x, y| TileId { z, x, y };
        let run = tokio::runtime::Runtime::new().unwrap();
        let done = Arc::new(AtomicUsize::new(0));
        assert_eq!(run.block_on(keep(&url, folder.clone(), "trip:a", vec![t(0, 0, 0), t(1, 0, 0), t(1, 1, 0)], done.clone())), Ok((8, true)));
        assert_eq!(run.block_on(keep(&url, folder.clone(), "trip:b", vec![t(0, 0, 0), t(1, 1, 0), t(1, 1, 1)], done.clone())), Ok((4, true)));
        assert_eq!((done.load(Ordering::Relaxed), size(&folder), is_kept(&folder, "trip:b"), is_kept(&folder, "trip:c")), (6, 12, true, false));
        let look = |net, tile| run.block_on(Kept { folder: folder.clone(), inner: Arc::new(Net(net)) }.fetch(tile)).ok();
        assert_eq!(look(Err(()), t(0, 0, 0)), Some(Some(b"tile".to_vec())));
        assert_eq!(look(Err(()), t(1, 0, 0)), Some(None));
        assert_eq!(look(Err(()), t(2, 0, 0)), None);
        assert_eq!(look(Ok(b"new".to_vec()), t(2, 0, 0)), Some(Some(b"new".to_vec())));
        // One of an older edition, only while there is no other.
        std::fs::create_dir_all(folder.join("old/2")).unwrap(); std::fs::write(folder.join("old/2/0-0.pbf"), "old").unwrap();
        assert_eq!([look(Err(()), t(2, 0, 0)), look(Ok(b"new".to_vec()), t(2, 0, 0))], [Some(Some(b"old".to_vec())), Some(Some(b"new".to_vec()))]);
        // No more than is allowed in one go: the rest is for another one.
        let far: Vec<_> = (0..MOST as u32 + 5).map(|n| t(13, n, 0)).collect();
        let first = run.block_on(keep(&url, folder.clone(), "trip:d", far.clone(), done.clone()));
        assert_eq!((first, is_kept(&folder, "trip:d")), (Ok((MOST * 4, false)), false));
        assert_eq!((run.block_on(keep(&url, folder.clone(), "trip:d", far, done.clone())), is_kept(&folder, "trip:d")), (Ok((20, true)), true));
        // What fails is said, and the trip does not count as kept.
        assert!(run.block_on(keep("http://127.0.0.1:1/{z}/{x}/{y}", folder.clone(), "trip:c", vec![t(5, 0, 0)], done)).is_err() && !is_kept(&folder, "trip:c"));
        forget(&folder).unwrap();
        assert_eq!(size(&folder), 0);
    }
    /// `TRIP_MAPS=folder`: a few real tiles, to see that the service still gives them.
    #[test]
    #[ignore = "asks the real service"]
    fn the_service_gives_tiles() {
        let folder = PathBuf::from(std::env::var("TRIP_MAPS").unwrap());
        let some: Vec<_> = tiles(&[(9.28, 45.45)]).into_iter().filter(|t| t.z <= 11).collect();
        let n = tokio::runtime::Runtime::new().unwrap().block_on(keep(service(), folder.clone(), "trip:demo", some.clone(), Arc::new(AtomicUsize::new(0)))).unwrap().0;
        println!("{} tiles, {n} bytes", some.len());
        assert!(n > 100_000 && size(&folder) as usize == n);
    }
}
