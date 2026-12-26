//! One journey as a ticket to share: its way on a map, and below it from where to where, when and with whom.
//! Never the booking code, the seat or a name: whoever has the code and the name can change the booking.
use crate::{card::{LAND, frame, sign, text}, fly::along, words::{say, t}};
use std::fmt::Write;

#[derive(Clone, Default, PartialEq)]
pub struct Side { /** "LIN", or nothing for a station. */ pub code: String, pub town: String, pub date: String, pub time: String }
#[derive(Clone, Default, PartialEq)]
pub struct Pass { pub name: String, pub from: Side, pub to: Side, pub took: String, pub far: String, pub plane: String, pub made: String, pub way: Option<((f64, f64), (f64, f64))>, pub air: bool }

/// The part of the card with the map.
const MAP: (f64, f64, f64, f64) = (50., 180., 980., 640.);

impl Pass {
    /// The same in words, to send as a message.
    pub fn words(&self) -> String {
        let end = |s: &Side| { let place = if s.code.is_empty() { s.town.clone() } else { format!("{} ({})", s.town, s.code) }; [place, s.date.clone(), s.time.clone()].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ") };
        let more = [&self.took, &self.far, &self.plane].into_iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>().join(" · ");
        [self.name.clone(), end(&self.from), format!("→ {}", end(&self.to)), more].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("\n")
    }
    pub fn drawing(&self) -> String {
        let (ink, soft) = ("#1b2559", "#7480a8");
        let mut o = String::new();
        sign(&mut o, 96., 92., "#ff8a00");
        text(&mut o, 150., 107., fit(&self.name, 44., 850.), true, ink, "start", &self.name);
        self.map(&mut o);
        for (s, x, anchor) in [(&self.from, 80., "start"), (&self.to, 1000., "end")] {
            // A station has no code: its name is the large word.
            let (big, small) = if s.code.is_empty() { (&s.town, String::new()) } else { (&s.code, s.town.clone()) };
            text(&mut o, x, 960., fit(big, 120., 440.), true, ink, anchor, big);
            text(&mut o, x, 1010., fit(&small, 32., 440.), false, soft, anchor, &small);
            text(&mut o, x, 1110., 72., true, ink, anchor, &s.time);
            text(&mut o, x, 1156., fit(&s.date, 30., 440.), false, soft, anchor, &s.date);
        }
        let _ = write!(o, r##"<line x1="80" y1="1210" x2="1000" y2="1210" stroke="#c9d3ef" stroke-width="3" stroke-dasharray="4 12" stroke-linecap="round"/>"##);
        let facts: Vec<_> = [(&self.took, if self.air { t("in the air") } else { t("on the way") }), (&self.far, t("distance")), (&self.plane, t("plane"))].into_iter().filter(|f| !f.0.is_empty()).collect();
        for (i, (big, small)) in facts.iter().enumerate() {
            let (x, anchor) = if facts.len() == 1 { (540., "middle") } else { [(80., "start"), (540., "middle"), (1000., "end")][if i + 1 == facts.len() { 2 } else { i }] };
            text(&mut o, x, 1300., fit(big, 48., 290.), true, ink, anchor, big); text(&mut o, x, 1342., 26., false, soft, anchor, small);
        }
        text(&mut o, 540., 1462., 24., false, soft, "middle", &say("TripView · made on {}", &[&self.made]));
        frame(("#ffffff", "#e8eefc"), &o)
    }
    fn map(&self, o: &mut String) {
        let (left, top, wide, high) = MAP;
        let _ = write!(o, r##"<clipPath id="map"><rect x="{left}" y="{top}" width="{wide}" height="{high}" rx="36"/></clipPath><g clip-path="url(#map)"><rect x="{left}" y="{top}" width="{wide}" height="{high}" fill="#dfe8fd"/>"##);
        // The way, unrolled: past the edge of the world it goes on.
        let mut way: Vec<(f64, f64)> = vec![];
        if let Some((a, b)) = self.way { for i in 0..=60 { let mut p = along(a, b, i as f64 / 60.); if let Some(l) = way.last() { while p.0 - l.0 > 180. { p.0 -= 360. } while p.0 - l.0 < -180. { p.0 += 360. } } way.push(p) } }
        let y_of = |lat: f64| (lat.clamp(-84., 84.).to_radians().tan() + 1. / lat.clamp(-84., 84.).to_radians().cos()).ln().to_degrees();
        let ends = |f: &dyn Fn(&(f64, f64)) -> f64| way.iter().map(f).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
        let ((x0, x1), (y0, y1)) = if way.is_empty() { ((-120., 120.), (-40., 70.)) } else { (ends(&|p| p.0), ends(&|p| y_of(p.1))) };
        // Never so near that the coasts, which are coarse, look wrong. How large a degree is:
        let k = (wide * 0.74 / (x1 - x0).max(1e-6)).min(high * 0.62 / (y1 - y0).max(1e-6)).min(wide / 36.).max(wide / 360.);
        let (cx, cy) = ((x0 + x1) / 2., (y0 + y1) / 2.);
        let at = |lon: f64, lat: f64| (left + wide / 2. + (lon - cx) * k, top + high / 2. - (y_of(lat) - cy) * k);
        for turn in [-360., 0., 360.] {
            let mut d = String::new();
            for line in LAND.lines() {
                let n: Vec<f64> = line.split(' ').filter_map(|x| x.parse().ok()).collect();
                let points: Vec<_> = n.chunks_exact(2).map(|p| at(p[0] + turn, p[1])).collect();
                // What lies wholly beside the map is not drawn.
                if points.iter().all(|p| p.0 < left) || points.iter().all(|p| p.0 > left + wide) || points.iter().all(|p| p.1 < top) || points.iter().all(|p| p.1 > top + high) { continue }
                for (i, (x, y)) in points.iter().enumerate() { let _ = write!(d, "{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' }); }
                d.push('Z');
            }
            if !d.is_empty() { let _ = write!(o, r##"<path fill="#8fb0fb" stroke="#ffffff" stroke-width="1.5" d="{d}"/>"##); }
        }
        let mut d = String::new();
        for (i, p) in way.iter().enumerate() { let (x, y) = at(p.0, p.1); let _ = write!(d, "{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' }); }
        if let (Some(a), Some(z)) = (way.first(), way.last()) {
            let _ = write!(o, r##"<path d="{d}" fill="none" stroke="#ff8a00" stroke-width="7" stroke-linecap="round"{}/>"##, if self.air { "" } else { r#" stroke-dasharray="2 14""# });
            for (p, next, s) in [(a, way[1], &self.from), (z, way[way.len() - 2], &self.to)] {
                let (x, y) = at(p.0, p.1);
                let _ = write!(o, r##"<circle cx="{x:.1}" cy="{y:.1}" r="12" fill="#1b2559" stroke="#ffffff" stroke-width="5"/>"##);
                // On the side the line does not leave by.
                let up = next.1 < p.1;
                let name = if s.code.is_empty() { &s.town } else { &s.code };
                let side = if x < left + 130. { "start" } else if x > left + wide - 130. { "end" } else { "middle" };
                text(o, x as f32, (if up { y - 26. } else { y + 52. }) as f32, 34., true, "#1b2559", side, name);
            }
        }
        o.push_str("</g>");
    }
}
/// The size at which words are not wider than there is room: a bold letter is some 0.6 as wide as high.
fn fit(words: &str, size: f32, room: f32) -> f32 { size.min(room / (words.chars().count().max(1) as f32 * 0.6)) }

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Pass {
        let side = |code: &str, town: &str, date: &str, time: &str| Side { code: code.into(), town: town.into(), date: date.into(), time: time.into() };
        Pass { name: "XX 1 · Reed & Co".into(), from: side("OSL", "Oslo", "1 Mar 2030", "12:00"), to: side("NRT", "Tokyo Narita", "2 Mar 2030", "08:00"), took: "12 h".into(), far: "8 400 km".into(), plane: "Airbus A350-900".into(), made: "1 Mar 2030".into(), way: Some(((11.1, 60.2), (140.4, 35.8))), air: true }
    }
    #[test]
    fn a_ticket_is_drawn_and_told() {
        assert_eq!(sample().words(), "XX 1 · Reed & Co\nOslo (OSL) · 1 Mar 2030 · 12:00\n→ Tokyo Narita (NRT) · 2 Mar 2030 · 08:00\n12 h · 8 400 km · Airbus A350-900");
        // Over the edge of the world, a short way by train, and places nobody knows the spot of.
        let over = Pass { way: Some(((140.4, 35.8), (-122.4, 37.6))), ..sample() };
        let short = Pass { from: Side { code: String::new(), town: "Oslo Central".into(), ..sample().from }, to: Side { code: String::new(), town: "Bergen".into(), ..sample().to }, way: Some(((10.75, 59.9), (5.3, 60.4))), plane: String::new(), air: false, ..sample() };
        for (name, p) in [("long", sample()), ("over", over), ("short", short), ("nowhere", Pass { way: None, ..sample() })] {
            let svg = p.drawing(); assert!(svg.contains("Reed &amp; Co") && !svg.contains("NaN") && !svg.contains("inf"));
            let png = crate::card::png(&svg).unwrap(); assert!(png.len() > 20_000);
            // To look at: `CARD=/tmp/card cargo test --lib a_ticket_is`
            if let Ok(to) = std::env::var("CARD") { std::fs::write(format!("{to}-{name}.png"), png).unwrap() }
        }
    }
}
