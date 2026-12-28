//! The runways of an airport as a little drawing: where they lie and how long they are is true, how wide they are and all around them is not.
use std::fmt::Write;
use tripview_core::airports::Runway;

/// How wide the drawing is; how high depends on the airport. It is drawn at three times that.
pub const WIDE: f32 = 360.;
pub struct Drawing { pub svg: String, pub high: f32 }

/// Where one points, in degrees from the north, taking off from the end of its first name.
pub fn heading(r: &Runway) -> Option<u32> { let [a, b, c, d] = r.ends?; Some(((c - a).atan2(d - b).to_degrees().round() as i32).rem_euclid(360) as u32) }
/// From 1 to 360, as pilots say it.
pub fn degrees(h: u32) -> String { format!("{:03}°", (h + 359) % 360 + 1) }

type Spot = (f32, f32);
/// How far a spot is from a line.
fn away(p: Spot, a: Spot, b: Spot) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0., 1.);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// None if it is not known where they lie. `long` says a length in words.
pub fn draw(all: &[Runway], night: bool, long: impl Fn(u32) -> String) -> Option<Drawing> {
    let mut lines: Vec<(&Runway, [f32; 4])> = all.iter().filter_map(|r| Some((r, r.ends?))).collect();
    // The only one lies in the middle, and its name says how it is turned.
    if let ([r], true) = (all, lines.is_empty()) {
        let h = (r.name.get(..2)?.parse::<f32>().ok()? * 10.).to_radians(); let (x, y) = (h.sin() * r.metres as f32 / 2., h.cos() * r.metres as f32 / 2.);
        lines.push((r, [-x, -y, x, y]));
    }
    if lines.is_empty() { return None }
    let of = |i: usize, most: bool| { let v = lines.iter().flat_map(|l| [l.1[i], l.1[i + 2]]); if most { v.fold(f32::MIN, f32::max) } else { v.fold(f32::MAX, f32::min) } };
    let (x0, x1, y0, y1) = (of(0, false), of(0, true), of(1, false), of(1, true));
    let edge = 44.;
    let scale = ((WIDE - 2. * edge) / (x1 - x0).max(1.)).min(200. / (y1 - y0).max(1.));
    let high = ((y1 - y0) * scale + 2. * edge).max(150.);
    let at = |x: f32, y: f32| (WIDE / 2. + (x - (x0 + x1) / 2.) * scale, high / 2. - (y - (y0 + y1) / 2.) * scale);
    let ways: Vec<(&Runway, Spot, Spot)> = lines.iter().map(|(r, e)| (*r, at(e[0], e[1]), at(e[2], e[3]))).collect();
    // As wide as is pretty, but two beside each other stay apart.
    let mut wide: f32 = if ways.len() > 4 { 10. } else { 15. };
    for (i, a) in ways.iter().enumerate() { for b in &ways[i + 1..] {
        let turn = |w: &(&Runway, Spot, Spot)| (w.2.1 - w.1.1).atan2(w.2.0 - w.1.0);
        if (turn(a) - turn(b)).sin().abs() < 0.1 { wide = wide.min((away(b.1, a.1, a.2).min(away(b.2, a.1, a.2)).min(away(a.1, b.1, b.2)).min(away(a.2, b.1, b.2)) * 0.7).max(5.)) }
    } }
    let (grass, mown, tree, leaf, road, paint, ink, soft) = if night { ("#1c3a2c", "#20422f", "#142a20", "#2b5a40", "#39414f", "#e8edf5", "#f2f6ff", "#9fc0ac") } else { ("#cfe8bf", "#c5e2b3", "#8fbf7f", "#a9d398", "#566072", "#ffffff", "#18202b", "#4d6b45") };
    let mut o = String::new();
    let _ = write!(o, r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {WIDE} {high}" font-family="Inter, sans-serif" font-weight="700"><defs><clipPath id="c"><rect width="{WIDE}" height="{high}" rx="12"/></clipPath></defs><g clip-path="url(#c)"><rect width="{WIDE}" height="{high}" fill="{grass}"/>"##, WIDE * 3., (high * 3.).round());
    for i in (0..(WIDE as i32 + high as i32) / 44 + 1).step_by(2) { let x = i as f32 * 44.; let _ = write!(o, r#"<path d="M{x} 0h44L{} {high}h-44z" fill="{mown}"/>"#, x + 44. - high * 0.35); }
    // The signs at the ends: further out, or beside, until they stand on nothing.
    let headings = lines.len() <= 4;
    let (sw, sh) = (15., if headings { 14. } else { 8. });
    let mut signs: Vec<(Spot, &str, Option<String>)> = vec![];
    let compass = (WIDE - 22., 26.);
    for (r, a, b) in &ways {
        let mut names = r.name.split('/');
        let h = heading(r).filter(|_| headings);
        for (from, to, turned) in [(*a, *b, 0), (*b, *a, 180)] {
            let Some(name) = names.next() else { continue };
            let l = (from.0 - to.0).hypot(from.1 - to.1).max(1.); let (dx, dy) = ((from.0 - to.0) / l, (from.1 - to.1) / l);
            let tries = [0., 9., -9., 18., -18., 27., -27., 36., -36., 46., -46., 58., -58.].into_iter().flat_map(|side| [0., 8., 16.].map(|out| (out, side)));
            let near = sw * dx.abs() + sh * dy.abs() + 4.;
            let spot = |(out, side): (f32, f32)| ((from.0 + dx * (near + out) - dy * side).clamp(sw + 3., WIDE - sw - 3.), (from.1 + dy * (near + out) + dx * side).clamp(sh + 3., high - sh - 3.));
            let bad = |p: Spot| {
                let on_road = ways.iter().any(|w| (-1..=1).any(|i| (-1..=1).any(|k| away((p.0 + i as f32 * sw, p.1 + k as f32 * sh), w.1, w.2) < wide / 2. + 1.)));
                let on_sign = signs.iter().filter(|s| (s.0.0 - p.0).abs() < 2. * sw + 2. && (s.0.1 - p.1).abs() < 2. * sh + 2.).count();
                2 * on_road as usize + 3 * on_sign + ((p.0 - compass.0).abs() < sw + 14. && (p.1 - compass.1).abs() < sh + 20.) as usize
            };
            let p = tries.map(spot).min_by_key(|p| bad(*p)).unwrap();
            signs.push((p, name, h.map(|h| degrees(h + turned))));
        }
    }
    // A few trees, always the same, where there is room.
    let mut seed = all.iter().map(|r| r.metres).sum::<u32>().wrapping_mul(2_654_435_761) | 1;
    let mut next = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; (seed % 1000) as f32 / 1000. };
    let mut grown: Vec<Spot> = vec![];
    for _ in 0..60 {
        let p = (8. + next() * (WIDE - 16.), 8. + next() * (high - 16.)); let r = 3.5 + next() * 3.;
        if grown.len() >= 14 || ways.iter().any(|w| away(p, w.1, w.2) < wide / 2. + 14.) || signs.iter().any(|s| (s.0.0 - p.0).abs() < sw + 9. && (s.0.1 - p.1).abs() < sh + 9.) || (p.0 - compass.0).hypot(p.1 - compass.1) < 34. || grown.iter().any(|g| (g.0 - p.0).hypot(g.1 - p.1) < 11.) { continue }
        let _ = write!(o, r#"<circle cx="{}" cy="{}" r="{r}" fill="{tree}"/><circle cx="{}" cy="{}" r="{}" fill="{leaf}"/>"#, p.0, p.1, p.0 - r * 0.2, p.1 - r * 0.25, r * 0.62);
        grown.push(p);
    }
    // All the ground first, so that where two cross neither lies over the paint of the other.
    for (_, a, b) in &ways { let _ = write!(o, r#"<path d="M{} {}L{} {}" stroke="{road}" stroke-width="{wide}"/>"#, a.0, a.1, b.0, b.1); }
    for (i, (r, a, b)) in ways.iter().enumerate() {
        // Laid flat from left to right, so that its words are never upside down.
        let (a, b) = if (a.0, a.1) <= (b.0, b.1) { (a, b) } else { (b, a) };
        let (l, turn) = ((b.0 - a.0).hypot(b.1 - a.1), (b.1 - a.1).atan2(b.0 - a.0).to_degrees());
        let _ = write!(o, r#"<g transform="translate({} {}) rotate({turn})">"#, a.0, a.1);
        let keys = (wide * 0.5).min(l * 0.08);
        for k in 0..4 { let y = (k as f32 - 1.5) * wide * 0.22; for x in [2., l - 2. - keys] { let _ = write!(o, r#"<rect x="{x}" y="{}" width="{keys}" height="{}" fill="{paint}"/>"#, y - wide * 0.055, wide * 0.11); } }
        let words = long(r.metres); let size = wide * 0.72;
        // The words stand clear of where another one crosses it, if there is such a place.
        let half = words.chars().count() as f32 * size * 0.31 + 3.;
        let on = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let free = |t: f32| ways.iter().enumerate().filter(|w| w.0 != i).all(|(_, w)| [-1., -0.66, -0.33, 0., 0.33, 0.66, 1.].iter().all(|s| away(on(t + s * half / l), w.1, w.2) > wide * 0.5 + 3.));
        let plane = i == 0 && wide >= 9.;
        let fits = |t: f32| t * l - half > keys + 6. + if plane { 24. } else { 0. } && (1. - t) * l - half > keys + 6.;
        let t = if size >= 7. { [0.5, 0.56, 0.44, 0.62, 0.38, 0.68, 0.32, 0.74, 0.26, 0.8, 0.2].into_iter().find(|t| fits(*t) && free(*t)) } else { None };
        let mut x = keys + 8.;
        while x < l - keys - 8. {
            let end = (x + 7.).min(l - keys - 8.);
            if t.is_none_or(|t| end < t * l - half || x > t * l + half) && !(plane && x < keys + 26.) { let _ = write!(o, r#"<rect x="{x}" y="-0.6" width="{}" height="1.2" fill="{paint}" opacity="0.85"/>"#, end - x); }
            x += 12.;
        }
        if let Some(t) = t { let _ = write!(o, r#"<text x="{}" y="{}" font-size="{size}" fill="{paint}" text-anchor="middle">{words}</text>"#, t * l, size * 0.36); }
        // One is about to leave on the longest.
        if plane { let _ = write!(o, r##"<g transform="translate({} 0) rotate(90) scale(0.95) translate(-12 -12)"><path d="M21 16v-2l-8-5V3.5c0-.83-.67-1.5-1.5-1.5S10 2.67 10 3.5V9l-8 5v2l8-2.5V19l-2 1.5V22l3.5-1 3.5 1v-1.5L13 19v-5.5l8 2.5z" fill="#ffb648" stroke="{road}" stroke-width="0.8"/></g>"##, keys + 15.); }
        o.push_str("</g>");
    }
    for ((x, y), name, h) in &signs {
        let top = y - sh;
        let _ = write!(o, r##"<rect x="{}" y="{top}" width="{}" height="16" rx="4" fill="#d43c3c" stroke="#ffffff" stroke-width="1.2"/><text x="{x}" y="{}" font-size="10.5" fill="#ffffff" text-anchor="middle">{name}</text>"##, x - sw + 1., 2. * sw - 2., top + 11.8);
        if let Some(h) = h { let _ = write!(o, r#"<text x="{x}" y="{}" font-size="8.5" fill="{ink}" text-anchor="middle">{h}</text>"#, top + 26.); }
    }
    let _ = write!(o, r##"<g transform="translate({} {})"><path d="M0 -8L4.6 6 0 3z" fill="#d43c3c"/><path d="M0 -8L-4.6 6 0 3z" fill="{soft}"/><text y="-11" font-size="9" fill="{ink}" text-anchor="middle">N</text></g></g></svg>"##, compass.0, compass.1 + 3.);
    Some(Drawing { svg: o, high })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tripview_core::airports::about;
    #[test]
    fn every_airport_can_be_drawn() {
        let (mut n, mut none) = (0, 0);
        for l in include_str!("../../core/data/about.tsv").lines() {
            let a = about(l.split('\t').next().unwrap()).unwrap();
            if a.runways.is_empty() { continue }
            match draw(&a.runways, false, |m| format!("{m} m")) { Some(d) => { n += 1; assert!((150. ..=290.).contains(&d.high) && !d.svg.contains("NaN") && !d.svg.contains("inf"), "{l}") } None => none += 1 }
        }
        assert!(n > 4800 && none < 400, "{n} {none}");
        let r = &about("LIN").unwrap().runways[0]; assert_eq!((heading(r).map(degrees), degrees(0), degrees(360)), (Some("176°".into()), "360°".into(), "360°".into()));
    }
    /// `TRIP_RUNWAYS=folder TRIP_CODES=LIN,ORD cargo test --lib runways_to_look_at -- --ignored`
    #[test]
    #[ignore = "writes pictures"]
    fn runways_to_look_at() {
        for c in std::env::var("TRIP_CODES").unwrap().split(',') { for night in [false, true] {
            let d = draw(&about(c).unwrap().runways, night, |m| format!("{m} m")).unwrap();
            std::fs::write(format!("{}/{c}-{night}.png", std::env::var("TRIP_RUNWAYS").unwrap()), crate::card::png(&d.svg).unwrap()).unwrap();
        } }
    }
}
