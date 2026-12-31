//! What satellites see, as a layer of the map: the ground without clouds, and the clouds of now.
//! The ground is EOxCloudless (Sentinel-2, 10 m a point): free where nothing is sold, with its credit in full. The clouds are EUMETSAT's: pictures of its map service are CC BY 4.0
//! however new they are (its Data Policy of 25 November 2025, articles 4 and 5: "Advanced Image Products"), with its credit.
//! Meteosat sees Europe and Africa every ten minutes. Around it is a picture of the whole ring of satellites, every three hours. Beyond some 75° north and south there is none.
//! They show how warm what they see is, so the clouds are what is cold: low ones and fog, as warm as the ground, hardly show.
#[cfg(not(target_family = "wasm"))]
use gpui_maps::tile_source::disk_cache::DiskCache;
use gpui_maps::{geo::TileId, tile_source::{TileSource, http::{HttpTileSource, tile_client}, wms::{WmsConfig, WmsSource}}};
use crate::system::Later;
use image::{Rgba, RgbaImage};
use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}, time::Duration};
use tokio::sync::{OnceCell, Semaphore};

const PHOTOS: &str = "https://tiles.maps.eox.at/wmts/1.0.0/s2cloudless-2025_3857/default/g/{z}/{y}/{x}.jpg";
const PHOTOS_BY: &str = "EOxCloudless https://cloudless.eox.at by EOX IT Services GmbH (Contains modified Copernicus Sentinel data 2025)";
const CLOUDS: &str = "https://view.eumetsat.int/geoserver";
const NEAR: &str = "mtg_fd:ir105_hrfi";
const FAR: &str = "mumi:worldcloudmap_ir108";
/// The edge of what the map is given, and of what is asked for clouds: these are four of those.
pub const EDGE: u32 = 256;
const WIDE: u32 = 512;
/// A point there is a kilometre: closer there is nothing more to see.
const DEEPEST: u8 = 6;
/// So many pictures of clouds are held.
const HELD: usize = 96;

pub fn photos(cache: Option<PathBuf>) -> Arc<dyn TileSource> {
    let s = HttpTileSource::new(PHOTOS, 14, PHOTOS_BY);
    // A browser keeps what it likes itself.
    #[cfg(target_family = "wasm")]
    { let _ = cache; return Arc::new(s) }
    // Old ones may be shown for long when there is no internet: the ground stays.
    #[cfg(not(target_family = "wasm"))]
    Arc::new(match cache { Some(c) => s.with_disk_cache(DiskCache::new(c, 200 << 20).with_max_stale(Duration::from_secs(90 * 86400))), None => s })
}

/// When the newest pictures were taken: that of Meteosat, and that of the whole ring.
#[derive(Clone, Debug, PartialEq)]
pub struct Times { pub near: String, pub far: String }
/// The newest time that the description of a layer names.
fn newest(xml: &str) -> Option<String> {
    let at = xml.split("<Extent name=\"time\"").nth(1)?.split("default=\"").nth(1)?.split('"').next()?;
    at.parse::<jiff::Timestamp>().ok()?; Some(at.into())
}
pub async fn times() -> Result<Times, String> {
    let client = tile_client();
    let ask = async |layer: &str| -> Result<String, String> {
        let url = format!("{CLOUDS}/{}/wms?service=WMS&version=1.1.1&request=GetCapabilities", layer.replace(':', "/"));
        let text = client.get(url).timeout(Duration::from_secs(30)).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.without_url().to_string())?.text().await.map_err(|e| e.without_url().to_string())?;
        newest(&text).ok_or_else(|| format!("no time for {layer}"))
    };
    Ok(Times { near: ask(NEAR).await?, far: ask(FAR).await? })
}

fn smooth(from: f64, to: f64, x: f64) -> f64 { let t = ((x - from) / (to - from)).clamp(0., 1.); t * t * (3. - 2. * t) }
/// How much of Meteosat's picture counts at a spot, in degrees: all within 62° of the point under it (on the equator, south of Ghana), nothing beyond 70°, where it sees the Earth from the side.
fn near(lon: f64, lat: f64) -> f64 { smooth(70f64.to_radians().cos(), 62f64.to_radians().cos(), lat.to_radians().cos() * lon.to_radians().cos()) }
/// How thick a cloud is, from how bright the picture is. Winter makes the ground near the poles as cold as a cloud elsewhere, so there it has to be brighter.
fn thick(grey: u8, lat: f64, far: bool) -> f64 {
    let least = if far { 112. } else { 92. } + 45. * smooth(50., 72., lat.abs());
    smooth(least, least + 95., f64::from(grey))
}
fn latitude(y: f64) -> f64 { (std::f64::consts::PI * (1. - 2. * y)).sinh().atan().to_degrees() }

type Sheet = Arc<Vec<u8>>;
/// The clouds of one moment, asked for piece by piece as the map needs them.
pub struct Clouds { pub times: Times, near: WmsSource, far: WmsSource, held: Mutex<HashMap<TileId, Arc<OnceCell<Sheet>>>>, turns: Semaphore }
impl Clouds {
    pub fn new(times: Times) -> Self {
        let of = |layer: &str, time: &str| { let mut c = WmsConfig::new(format!("{CLOUDS}/wms"), &[layer]); c.tile_size = WIDE; WmsSource::new(c, "").with_time(Some(time.into())) };
        Self { near: of(NEAR, &times.near), far: of(FAR, &times.far), times, held: Mutex::default(), turns: Semaphore::new(4) }
    }
    async fn sheet(&self, t: TileId) -> anyhow::Result<Sheet> {
        let cell = {
            let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
            if held.len() >= HELD && !held.contains_key(&t) { let old: Vec<TileId> = held.keys().take(HELD / 3).copied().collect(); for o in old { held.remove(&o); } }
            held.entry(t).or_default().clone()
        };
        cell.get_or_try_init(|| async {
            let _turn = self.turns.acquire().await?;
            let n = f64::from(1u32 << t.z);
            let lon = move |i: u32| (f64::from(t.x) + (f64::from(i) + 0.5) / f64::from(WIDE)) / n * 360. - 180.;
            let lat = move |j: u32| latitude((f64::from(t.y) + (f64::from(j) + 0.5) / f64::from(WIDE)) / n);
            // Every 32nd point tells which of the two are needed.
            let some: Vec<f64> = (0..=16).flat_map(|i| (0..=16).map(move |j| (i, j))).map(|(i, j)| near(lon((i * 32).min(WIDE - 1)), lat((j * 32).min(WIDE - 1)))).collect();
            let get = async |s: &WmsSource, wanted: bool| -> anyhow::Result<Option<RgbaImage>> {
                if !wanted { return Ok(None) }
                tokio::time::timeout(Duration::from_secs(40), s.fetch_rgba(t, WIDE)).await?
            };
            let a = get(&self.near, some.iter().any(|w| *w > 0.)).await?; let b = get(&self.far, some.iter().any(|w| *w < 1.)).await?;
            Ok(Arc::new(tokio::task::spawn_blocking(move || {
                let across: Vec<f64> = (0..WIDE).map(|i| lon(i).to_radians().cos()).collect();
                let part = |p: &Option<RgbaImage>, i, j, lat, far| p.as_ref().map(|p| p.get_pixel(i, j)).filter(|p| p[3] > 127).map(|p| thick(p[0], lat, far));
                let mut out = Vec::with_capacity((WIDE * WIDE) as usize);
                for j in 0..WIDE {
                    let lat = lat(j); let c = lat.to_radians().cos();
                    for i in 0..WIDE {
                        let w = smooth(70f64.to_radians().cos(), 62f64.to_radians().cos(), c * across[i as usize]);
                        let v = match (part(&a, i, j, lat, false), part(&b, i, j, lat, true)) { (Some(a), Some(b)) => a * w + b * (1. - w), (Some(a), None) => a * w, (None, Some(b)) => b, _ => 0. };
                        out.push((v * 255.).round() as u8);
                    }
                }
                out
            }).await?))
        }).await.cloned()
    }
    /// How thick the clouds are over a piece of the map, point by point.
    async fn over(&self, t: TileId) -> anyhow::Result<Vec<u8>> {
        let z = t.z.saturating_sub(1).min(DEEPEST);
        let down = t.z - z;
        let sheet = self.sheet(TileId { z, x: t.x >> down, y: t.y >> down }).await?;
        // How many of its points one of ours is, and where ours begin in it.
        let step = f64::from(WIDE) / f64::from(1u32 << down) / f64::from(EDGE);
        let from = |v: u32| f64::from(v & ((1 << down) - 1)) * step * f64::from(EDGE);
        let (x0, y0) = (from(t.x), from(t.y));
        let at = |x: f64, y: f64| f64::from(sheet[(y.clamp(0., f64::from(WIDE - 1)) as usize) * WIDE as usize + x.clamp(0., f64::from(WIDE - 1)) as usize]);
        let mut out = Vec::with_capacity((EDGE * EDGE) as usize);
        for j in 0..EDGE { for i in 0..EDGE {
            let (x, y) = (x0 + (f64::from(i) + 0.5) * step - 0.5, y0 + (f64::from(j) + 0.5) * step - 0.5);
            let (fx, fy) = (x - x.floor(), y - y.floor()); let (x, y) = (x.floor(), y.floor());
            out.push(((at(x, y) * (1. - fx) + at(x + 1., y) * fx) * (1. - fy) + (at(x, y + 1.) * (1. - fx) + at(x + 1., y + 1.) * fx) * fy).round() as u8);
        } }
        Ok(out)
    }
}

/// The two as one layer, for the map has room for one.
pub struct Above { pub photos: Option<Arc<dyn TileSource>>, pub clouds: Option<Arc<Clouds>>, /** Of the clouds. */ pub colour: [u8; 3], pub credit: String }
impl Above {
    pub fn new(photos: Option<Arc<dyn TileSource>>, clouds: Option<Arc<Clouds>>, colour: [u8; 3]) -> Self {
        let year = clouds.as_ref().map(|c| c.times.near.get(..4).unwrap_or_default().to_string());
        let credit = [photos.as_ref().map(|_| PHOTOS_BY.to_string()), year.map(|y| format!("Contains modified EUMETSAT Meteosat data {y}, https://view.eumetsat.int (CC BY 4.0)"))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        Self { photos, clouds, colour, credit }
    }
    async fn draw(&self, t: TileId) -> anyhow::Result<RgbaImage> {
        let ground = match &self.photos { Some(p) => p.fetch_rgba(t, EDGE).await?, None => None };
        let mut out = ground.unwrap_or_else(|| RgbaImage::new(EDGE, EDGE));
        let Some(c) = &self.clouds else { return Ok(out) };
        let thick = match c.over(t).await {
            Ok(a) => a,
            // The ground alone rather than nothing.
            Err(e) if self.photos.is_some() => { log::warn!("clouds: {e:#}"); return Ok(out) }
            Err(e) => return Err(e),
        };
        let [r, g, b] = self.colour.map(f64::from);
        for (p, a) in out.pixels_mut().zip(thick) {
            let a = f64::from(a) / 255. * 0.92; let under = f64::from(p[3]) / 255. * (1. - a); let all = a + under;
            if all <= 0. { continue }
            let mix = |new: f64, old: u8| ((new * a + f64::from(old) * under) / all).round() as u8;
            *p = Rgba([mix(r, p[0]), mix(g, p[1]), mix(b, p[2]), (all * 255.).round() as u8]);
        }
        Ok(out)
    }
}
impl TileSource for Above {
    fn fetch<'a, 'b>(&'a self, _: TileId) -> Later<'b, anyhow::Result<Option<Vec<u8>>>> where 'a: 'b, Self: 'b { Box::pin(async { Ok(None) }) }
    fn fetch_rgba<'a, 'b>(&'a self, tile: TileId, _: u32) -> Later<'b, anyhow::Result<Option<RgbaImage>>> where 'a: 'b, Self: 'b { Box::pin(async move { self.draw(tile).await.map(Some) }) }
    fn max_zoom(&self) -> u8 { self.photos.as_ref().map_or(DEEPEST + 1, |p| p.max_zoom()) }
    fn attribution(&self) -> Option<&str> { Some(&self.credit) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clouds_are_put_together_from_two_pictures() {
        // Milan is Meteosat's, New York and Tokyo are not, and in between one becomes the other.
        assert_eq!((near(9., 45.), near(-74., 40.), near(139., 35.)), (1., 0., 0.)); assert!((0.01..0.99).contains(&near(20., 66.5)));
        assert_eq!(thick(70, 45., false), 0.); assert!(thick(180, 45., false) > 0.8 && thick(130, 70., true) == 0.);
        assert_eq!(newest(r#"<Dimension name="time" units="ISO8601"/><Extent name="time" default="2030-03-01T09:10:00Z" nearestValue="1">2024</Extent>"#).as_deref(), Some("2030-03-01T09:10:00Z"));
        assert_eq!((newest("<html>"), newest(r#"<Extent name="time" default="now">"#)), (None, None));
        let c = Arc::new(Clouds::new(Times { near: "2030-03-01T09:10:00Z".into(), far: "2030-03-01T06:00:00Z".into() }));
        // The left half is full of clouds.
        let cell = OnceCell::new(); cell.set(Arc::new((0..WIDE * WIDE).map(|i| if i % WIDE < 256 { 255 } else { 0 }).collect::<Vec<u8>>())).unwrap();
        c.held.lock().unwrap().insert(TileId { z: 6, x: 33, y: 22 }, Arc::new(cell));
        let a = Above::new(None, Some(c.clone()), [255; 3]);
        let run = |z, x, y| tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(a.fetch_rgba(TileId { z, x, y }, EDGE)).unwrap().unwrap();
        assert_eq!((run(7, 66, 44).get_pixel(10, 10)[3], run(7, 67, 44).get_pixel(200, 10)[3], run(9, 264, 176).get_pixel(5, 5)[3], run(9, 268, 176).get_pixel(250, 5)[3]), (235, 0, 235, 0));
        assert!(a.credit.contains("EUMETSAT Meteosat data 2030") && !a.credit.contains("EOX") && a.max_zoom() == 7);
        assert!(Above::new(Some(photos(None)), Some(c), [255; 3]).credit.contains("EOxCloudless"));
    }
}
