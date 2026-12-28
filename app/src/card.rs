//! A card with one's flights, to share: the map and the numbers in front, the calendar behind.
//! Drawn once as SVG, so that what is seen in the app is what is saved.
use crate::{fly::along, words::{flag, say, t}};
use resvg::{tiny_skia, usvg};
use std::{collections::BTreeSet, fmt::Write, sync::LazyLock};

pub const WIDE: f32 = 1080.;
pub const HIGH: f32 = 1520.;

/// Outlines of the continents from Natural Earth, which gives them to everyone: "lon lat lon lat…", a line each.
pub(crate) const LAND: &str = include_str!("land.txt");

#[derive(Clone, Default)]
pub struct Card {
    pub name: String, pub period: String, pub made: String,
    pub flights: String, pub distance: String, pub time: String, pub airports: String, pub airlines: String,
    pub countries: Vec<String>, pub world: String,
    pub month: String, pub day: String,
    pub ways: Vec<((f64, f64), (f64, f64))>,
    /// The calendar: a name for each row, and how full each of its places is. None where there is no such day.
    pub rows: Vec<(String, Vec<Option<f32>>)>,
}

fn clean(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
const LEFT: f64 = 40.;
const TOP: f64 = 190.;
/// Where a place lies on the flat map of the card.
fn at((lon, lat): (f64, f64)) -> (f64, f64) { (LEFT + (lon + 180.) / 360. * 1000., TOP + (80. - lat) / 360. * 1000. * 1.12) }

pub(crate) fn text(out: &mut String, x: f32, y: f32, size: f32, bold: bool, colour: &str, anchor: &str, words: &str) {
    let _ = write!(out, r#"<text x="{x}" y="{y}" font-size="{size}" font-weight="{}" fill="{colour}" text-anchor="{anchor}">{}</text>"#, if bold { 700 } else { 500 }, clean(words));
}
pub(crate) fn frame(back: (&str, &str), inside: &str) -> String {
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDE}" height="{HIGH}" viewBox="0 0 {WIDE} {HIGH}" font-family="Inter, Inter Variable, sans-serif"><defs>
<linearGradient id="back" x1="0" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>
<linearGradient id="land" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#93b4ff"/><stop offset="1" stop-color="#4f7ff0"/></linearGradient>
<clipPath id="card"><rect width="{WIDE}" height="{HIGH}" rx="64"/></clipPath></defs><g clip-path="url(#card)"><rect width="{WIDE}" height="{HIGH}" fill="url(#back)"/>{inside}</g></svg>"##, back.0, back.1)
}
/// The planet with its ring and the plane going round it, as in the title bar.
pub(crate) fn sign(out: &mut String, x: f32, y: f32, ring: &str) {
    let _ = write!(out, r##"<g transform="translate({x} {y})"><circle r="21" fill="#2563eb"/><circle cx="-7" cy="-7" r="8" fill="#ffffff" opacity="0.25"/><ellipse rx="34" ry="11" transform="rotate(-24)" fill="none" stroke="{ring}" stroke-width="4"/><circle cx="31" cy="-14" r="6.5" fill="#ff8a00"/></g>"##);
}

impl Card {
    pub fn front(&self) -> String {
        let (ink, soft) = ("#1b2559", "#7480a8");
        let mut o = String::new();
        sign(&mut o, 96., 100., "#ff8a00");
        text(&mut o, 150., 98., 44., true, ink, "start", &self.name);
        text(&mut o, 150., 134., 26., false, soft, "start", &self.period);
        o.push_str(r#"<path fill="url(#land)" d=""#);
        for line in LAND.lines() {
            let n: Vec<f64> = line.split(' ').filter_map(|x| x.parse().ok()).collect();
            for (i, p) in n.chunks_exact(2).enumerate() { let (x, y) = at((p[0], p[1])); let _ = write!(o, "{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' }); }
            o.push('Z');
        }
        o.push_str(r#""/>"#);
        let thin = if self.ways.len() > 60 { 1.6 } else { 2.6 };
        for (a, b) in &self.ways {
            let mut d = String::new(); let mut last = f64::NAN;
            for i in 0..=40 {
                let p = along(*a, *b, i as f64 / 40.); let (x, y) = at(p);
                // Over the edge of the map it goes on at the other side.
                let _ = write!(d, "{}{x:.1} {y:.1}", if last.is_nan() || (p.0 - last).abs() > 180. { 'M' } else { 'L' }); last = p.0;
            }
            let _ = write!(o, r##"<path d="{d}" fill="none" stroke="#ff8a00" stroke-width="{thin}" stroke-opacity="0.8" stroke-linecap="round"/>"##);
        }
        for p in self.ways.iter().flat_map(|w| [w.0, w.1]).map(|(x, y)| ((x * 10.) as i64, (y * 10.) as i64)).collect::<BTreeSet<_>>() {
            let (x, y) = at((p.0 as f64 / 10., p.1 as f64 / 10.));
            let _ = write!(o, r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.2" fill="#1b2559" stroke="#ffffff" stroke-width="1.8"/>"##);
        }
        let mid = WIDE / 2.;
        text(&mut o, mid, 700., 34., true, ink, "middle", &format!("{} {}  ·  {} {}", self.world, t("of the world"), self.countries.len(), t("countries")));
        // In up to three rows, smaller when there are many.
        let n = self.countries.len(); let (across, size) = match n { ..=14 => (14, 48.), 15..=34 => (17, 42.), _ => (n.div_ceil(3).max(22), 32f32.min(1100. / n.div_ceil(3) as f32)) };
        // Rows of the same length: 29 are 15 and 14, not 17 and 12.
        let across = n.div_ceil(n.div_ceil(across).max(1)).max(1); let step = (930. / across as f32).min(size * 1.28);
        for (row, some) in self.countries.chunks(across).enumerate() {
            let first = mid - step * (some.len() - 1) as f32 / 2.;
            for (i, c) in some.iter().enumerate() { text(&mut o, first + step * i as f32, 764. + size * 1.15 * row as f32, size, false, ink, "middle", &flag(c)) }
        }
        text(&mut o, 80., 1010., 150., true, ink, "start", &self.flights);
        text(&mut o, 86., 1060., 30., false, soft, "start", t("flights"));
        for (x, y, big, small) in [(80., 1190., &self.distance, "distance"), (80., 1340., &self.time, "in the air"), (680., 1190., &self.airports, "airports"), (680., 1340., &self.airlines, "airlines")] {
            text(&mut o, x, y, 62., true, ink, "start", big); text(&mut o, x + 2., y + 42., 28., false, soft, "start", t(small));
        }
        text(&mut o, mid, 1462., 24., false, soft, "middle", &say("TripView · made on {}", &[&self.made]));
        frame(("#ffffff", "#e8eefc"), &o)
    }

    pub fn back(&self) -> String {
        let (ink, soft) = ("#ffffff", "#aeb9ea");
        let mut o = String::new();
        // The same stars every time.
        let mut n = 0x9e37_79b9u32; let mut some = || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n >> 8) as f32 / 16_777_216. };
        for _ in 0..70 { let (x, y, k) = (some() * WIDE, some() * 420., some().powi(3)); 
            // None behind the words.
            if x > 50. && (50. ..150.).contains(&y) || x > 60. && x < 1000. && (205. ..330.).contains(&y) || x < 620. && (380. ..440.).contains(&y) { continue }
            let _ = write!(o, r##"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="#ffffff" opacity="{:.2}"/>"##, 1. + 2.2 * k, 0.25 + 0.5 * k); }
        sign(&mut o, 96., 100., "#ff8a00");
        text(&mut o, 150., 98., 44., true, ink, "start", &self.name);
        text(&mut o, 150., 134., 26., false, soft, "start", &self.period);
        for (x, big, small) in [(80., &self.month, "Top month"), (580., &self.day, "Top day")] { text(&mut o, x, 270., 60., true, ink, "start", big); text(&mut o, x + 2., 312., 28., false, soft, "start", t(small)) }
        text(&mut o, 80., 420., 32., true, ink, "start", t("Travel calendar"));
        let (rows, across) = (self.rows.len().max(1), self.rows.iter().map(|r| r.1.len()).max().unwrap_or(1).max(1));
        let (left, top, wide, high) = (170., 460., 850., 940.);
        let cell = (wide / across as f32).min(high / rows as f32).min(74.);
        let (dx, dy) = (wide / across as f32, (high / rows as f32).min(cell * 2.4));
        for (r, (name, places)) in self.rows.iter().enumerate() {
            let y = top + dy * (r as f32 + 0.5);
            text(&mut o, 80., y + 8., 24f32.min(dy * 0.8), false, soft, "start", name);
            for (c, full) in places.iter().enumerate() {
                let Some(k) = full else { continue };
                let (x, r) = (left + dx * (c as f32 + 0.5), cell * 0.4);
                let _ = if *k > 0. { write!(o, r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="#ff8a00" fill-opacity="{:.2}"/>"##, 0.4 + 0.6 * k) } else { write!(o, r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="#ffffff" fill-opacity="0.09"/>"##) };
            }
        }
        text(&mut o, WIDE / 2., 1462., 24., false, soft, "middle", &say("TripView · made on {}", &[&self.made]));
        frame(("#1a2050", "#3b3fae"), &o)
    }
}

/// The pixels of a drawing, as PNG.
pub fn png(svg: &str) -> anyhow::Result<Vec<u8>> {
    // Reading the system's fonts takes a while: once is enough.
    static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(|| usvg::FontdbResolver::new(|| {
        let mut all = usvg::fontdb::Database::new();
        for f in crate::FONTS { all.load_font_data(f.to_vec()) }
        all.load_system_fonts();
        // On Android it knows of no fonts, and the card would have no words at all.
        if cfg!(target_os = "android") { all.load_fonts_dir("/system/fonts"); all.set_sans_serif_family("Roboto") }
        all
    }));
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers { font: &*FONTS, ..Default::default() })?;
    let size = tree.size().to_int_size();
    let mut pixels = tiny_skia::Pixmap::new(size.width(), size.height()).ok_or_else(|| anyhow::anyhow!("no room for the picture"))?;
    resvg::render(&tree, Default::default(), &mut pixels.as_mut());
    Ok(pixels.encode_png()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Card {
        Card { name: "Ann <Reed> & co".into(), period: "2030".into(), made: "1 Mar 2030".into(), flights: "12".into(), distance: "34 567 km".into(), time: "2 d 3 h".into(), airports: "9".into(), airlines: "4".into(), world: "3 %".into(),
            countries: ["NO", "JP", "IT"].map(String::from).to_vec(), month: "March".into(), day: "Friday".into(), ways: vec![((11.1, 60.2), (140.4, 35.8)), ((140.4, 35.8), (-122.4, 37.6))], rows: (1..=12).map(|m| (m.to_string(), (0..31).map(|d| (d < 30).then_some(if d == m { 1. } else { 0. })).collect())).collect() }
    }
    #[test]
    fn both_sides_can_be_drawn() {
        for side in [sample().front(), sample().back()] {
            let p = png(&side).unwrap(); assert!(p.starts_with(b"\x89PNG") && p.len() > 20_000, "{}", p.len());
            assert!(side.contains("&lt;Reed&gt; &amp; co"));
        }
        // To look at: `CARD=/tmp/card cargo test --lib both_sides`
        if let Ok(to) = std::env::var("CARD") { std::fs::write(format!("{to}-front.png"), png(&sample().front()).unwrap()).unwrap(); std::fs::write(format!("{to}-back.png"), png(&sample().back()).unwrap()).unwrap() }
    }
    #[test]
    fn the_land_is_whole() { assert!(LAND.lines().count() > 100 && LAND.lines().all(|l| l.split(' ').count() % 2 == 0 && l.split(' ').all(|n| n.parse::<f64>().is_ok()))) }
}
