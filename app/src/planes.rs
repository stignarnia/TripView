//! Planes seen from the side, drawn from a few measures of each type and the colours of each airline.
use crate::airlines::Livery;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq)]
enum Engines { Wing, Four, Rear, Props, Rotor }
/// Length and height of the body in metres, engines, and whether the tailplane sits on top of the fin.
struct Shape { long: f64, high: f64, engines: Engines, t_tail: bool, hump: bool }

/// The type as four letters, out of "Airbus A320 (A320)", "A320" or "Airbus A320-214".
pub fn code(text: &str) -> &str {
    let inside = text.rsplit_once('(').and_then(|x| x.1.strip_suffix(')')).map(str::trim);
    if let Some(c) = inside.filter(|c| (3..=4).contains(&c.len())) { return c }
    let up = |w: &str| text.contains(w);
    for (word, code) in [("A318", "A318"), ("A319", "A319"), ("A320", "A320"), ("A321", "A321"), ("A220", "BCS3"), ("A330", "A333"), ("A340", "A343"), ("A350", "A359"), ("A380", "A388"), ("737", "B738"), ("747", "B744"), ("757", "B752"), ("767", "B763"), ("777", "B77W"), ("787", "B789"), ("ATR", "AT76"), ("Dash 8", "DH8D"), ("CRJ", "CRJ9"), ("190", "E190"), ("195", "E195"), ("175", "E75L"), ("MD-8", "MD82"), ("AW139", "H139")] { if up(word) { return code } }
    text
}

fn shape(code: &str) -> Shape {
    use Engines::*;
    let s = |long, high, engines, t_tail| Shape { long, high, engines, t_tail, hump: false };
    match code {
        "A318" => s(31.4, 4., Wing, false), "A319" | "A19N" => s(33.8, 4., Wing, false), "A321" | "A21N" => s(44.5, 4., Wing, false),
        "B737" | "B37M" => s(33.6, 3.85, Wing, false), "B733" | "B734" | "B735" | "B736" => s(33.4, 3.85, Wing, false), "B738" | "B38M" => s(39.5, 3.85, Wing, false), "B739" | "B39M" => s(42.1, 3.85, Wing, false),
        "BCS1" => s(35., 3.7, Wing, false), "BCS3" => s(38.7, 3.7, Wing, false), "B752" | "B753" => s(47.3, 4., Wing, false),
        "E170" | "E75L" | "E75S" => s(31.7, 3.2, Wing, false), "E190" | "E290" => s(36.2, 3.2, Wing, false), "E195" | "E295" => s(38.7, 3.2, Wing, false),
        "CRJ2" | "CRJ7" | "CRJ9" | "CRJX" => s(36.2, 2.9, Rear, true), "E135" | "E145" => s(29.9, 2.4, Rear, true), "F70" | "F100" => s(35.5, 3.3, Rear, true),
        "MD81" | "MD82" | "MD83" | "MD88" | "MD90" | "B712" => s(45., 3.6, Rear, true),
        "AT43" | "AT45" | "AT46" | "AT72" | "AT75" | "AT76" => s(27.2, 2.9, Props, true), "DH8A" | "DH8B" | "DH8C" | "DH8D" => s(32.8, 2.8, Props, true), "SB20" | "SF34" => s(27.3, 2.7, Props, false),
        "B762" | "B763" | "B764" => s(54.9, 5.2, Wing, false), "A306" | "A310" => s(50., 5.6, Wing, false), "A332" | "A338" => s(58.8, 5.7, Wing, false), "A333" | "A339" => s(63.7, 5.7, Wing, false),
        "A359" => s(66.8, 6., Wing, false), "A35K" => s(73.8, 6., Wing, false), "B788" => s(56.7, 5.8, Wing, false), "B789" => s(62.8, 5.8, Wing, false), "B78X" => s(68.3, 5.8, Wing, false),
        "B772" | "B77L" => s(63.7, 6.2, Wing, false), "B773" | "B77W" | "B779" => s(73.9, 6.2, Wing, false),
        "A342" | "A343" | "A345" | "A346" => s(63.7, 5.7, Four, false), "RJ85" | "RJ1H" | "B461" | "B462" | "B463" => s(28.6, 3.5, Four, true),
        "A388" => s(72.7, 8.4, Four, false), "B742" | "B743" | "B744" | "B748" => Shape { long: 70.7, high: 6.6, engines: Four, t_tail: false, hump: true },
        "H139" | "A139" | "A109" | "A169" | "A189" | "S76" => s(13.5, 3., Rotor, false),
        _ => s(37.6, 4., Wing, false),
    }
}

/// Whether a colour is dark, so that what is written on it can be seen.
fn dark(c: &str) -> bool {
    let h = c.trim_start_matches('#'); let n = |i: usize| u32::from_str_radix(&if h.len() == 3 { h[i..=i].repeat(2) } else { h[2 * i..2 * i + 2].into() }, 16).unwrap_or(255);
    n(0) * 3 + n(1) * 6 + n(2) < 1300
}
fn safe(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;") }

/// Just the fin's colours, on a tile: stands in for a logo.
pub fn tile(l: &Livery) -> String { format!("<svg xmlns='http://www.w3.org/2000/svg' width='128' height='128' viewBox='-12 0 100 100'><rect x='-12' width='100' height='100' fill='{}'/>{}</svg>", l.fin, l.art) }

/// The whole plane, 1000 wide and 300 high, flying to the right.
pub fn draw(l: &Livery, code: &str, registration: &str) -> String {
    let s = shape(code);
    if s.engines == Engines::Rotor { return rotor(l, registration) }
    // Small ones are drawn smaller, but not as small as they are.
    let long = 560. + 380. * ((s.long - 26.) / 48.).clamp(0., 1.);
    let h = long * s.high / s.long;
    let (x, y) = ((1000. - long) / 2., 178.);
    let (px, py) = (|f: f64| x + f * long, |f: f64| y + f * h);
    let p = |a: f64, b: f64| format!("{:.1} {:.1}", px(a), py(b));
    let mut o = String::with_capacity(9000);
    let body = format!("M{}C{} {} {}L{}C{} {} {}C{} {} {}L{}C{} {} {}Z", p(0., -0.3), p(0.06, -0.42), p(0.12, -0.5), p(0.2, -0.5), p(0.885, -0.5), p(0.94, -0.5), p(0.985, -0.2), p(1., 0.1), p(0.998, 0.32), p(0.96, 0.5), p(0.9, 0.5), p(0.36, 0.5), p(0.22, 0.5), p(0.1, 0.02), p(0., -0.16));
    let hump = if s.hump { format!("M{}C{} {} {}L{}C{} {} {}Z", p(0.62, -0.49), p(0.66, -0.52), p(0.67, -0.74), p(0.71, -0.74), p(0.88, -0.74), p(0.93, -0.72), p(0.95, -0.5), p(0.97, -0.2)) } else { String::new() };
    let fin_h = if s.t_tail { 1.5 } else { 1.35 } * if s.engines == Engines::Props { 1.25 } else { 1. };
    let (fx, fy, fw, fh) = (px(-0.005), py(-0.5 - fin_h), 0.21 * long, fin_h * h);
    let fin = format!("M{}L{}L{}L{}Z", p(0.205, -0.47), p(0.055, -0.5 - fin_h), p(-0.002, -0.5 - fin_h), p(0.035, -0.36));
    let _ = write!(o, "<svg xmlns='http://www.w3.org/2000/svg' width='1000' height='300' viewBox='0 0 1000 300'><defs>\
<clipPath id='b'><path d='{body}'/></clipPath><clipPath id='f'><path d='{fin}'/></clipPath>\
<linearGradient id='s' x2='0' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='.35'/><stop offset='.3' stop-color='#fff' stop-opacity='0'/><stop offset='.62' stop-color='#0b1530' stop-opacity='.05'/><stop offset='1' stop-color='#0b1530' stop-opacity='.42'/></linearGradient>\
<linearGradient id='w' x1='1' x2='0'><stop offset='0' stop-color='#8d99a8'/><stop offset='1' stop-color='#d5dbe3'/></linearGradient>\
<linearGradient id='e' x2='0' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='.4'/><stop offset='.45' stop-color='#fff' stop-opacity='0'/><stop offset='1' stop-color='#0b1530' stop-opacity='.45'/></linearGradient></defs>");
    // The far wing and tailplane, behind.
    if s.engines != Engines::Props { let _ = write!(o, "<path d='M{}L{}L{}L{}Z' fill='#7b8796'/>", p(0.56, 0.1), p(0.45, -0.62), p(0.425, -0.62), p(0.44, 0.1)); }
    // Fin, then body.
    let _ = write!(o, "<path d='{fin}' fill='{}'/><g clip-path='url(#f)'><g transform='translate({fx:.1} {fy:.1}) scale({:.3} {:.3})'>{}</g><path d='M{}L{}' stroke='#0b1530' stroke-opacity='.25' stroke-width='1.5'/></g>", l.fin, fw / 100., fh / 100., l.art, p(0.075, -0.4), p(0.018, -0.5 - fin_h));
    if s.t_tail { let _ = write!(o, "<path d='M{}L{}L{}L{}Z' fill='#c3cad4'/>", p(0.075, -0.5 - fin_h), p(0.02, -0.62 - fin_h), p(-0.05, -0.58 - fin_h), p(-0.02, -0.47 - fin_h)); }
    if s.hump { let _ = write!(o, "<path d='{hump}' fill='{}'/>", l.body); }
    let _ = write!(o, "<path d='{body}' fill='{}'/><g clip-path='url(#b)'>", l.body);
    if !l.belly.is_empty() { let _ = write!(o, "<path d='M{}C{} {} {}V{:.1}H{:.1}Z' fill='{}'/>", p(0., 0.05), p(0.3, 0.3), p(0.7, 0.2), p(1.01, 0.22), py(0.6), px(0.), l.belly); }
    if !l.rear.is_empty() { let _ = write!(o, "<path d='M{}L{}C{} {} {}H{:.1}Z' fill='{}'/>", p(-0.01, -0.6), p(0.245, -0.6), p(0.24, -0.1), p(0.2, 0.3), p(0.13, 0.6), px(-0.01), l.rear); }
    // Windows, doors, the pilots' window.
    let over = if dark(l.body) { "#dfe8f5" } else { "#26354d" };
    let gap = (long / s.long * 0.62).max(5.5); let (a, z) = (px(0.225), px(0.875)); let n = ((z - a) / gap) as usize;
    let rows: &[f64] = if s.high > 8. { &[-0.27, -0.02] } else { &[-0.12] };
    for r in rows { for i in 0..n { let at = a + i as f64 * gap; if [0.36, 0.62].iter().any(|d| (at - px(*d)).abs() < gap * 0.9) { continue } let _ = write!(o, "<rect x='{at:.1}' y='{:.1}' width='{:.1}' height='{:.1}' rx='{:.1}' fill='{over}' fill-opacity='.8'/>", py(*r), gap * 0.42, (h * 0.1).clamp(4.5, 8.), gap * 0.2); } }
    for d in [0.215, 0.36, 0.62, 0.885] { let _ = write!(o, "<rect x='{:.1}' y='{:.1}' width='{:.1}' height='{:.1}' rx='2.5' fill='none' stroke='{over}' stroke-opacity='.45' stroke-width='1.2'/>", px(d) - 4., py(-0.22), (h * 0.12).max(7.), h * 0.42); }
    let _ = write!(o, "<path d='M{}L{}L{}L{}Z' fill='#1b2740'/><path d='M{}L{}' stroke='#fff' stroke-opacity='.55' stroke-width='1.5'/>", p(0.94, -0.22), p(0.958, -0.23), p(0.98, -0.02), p(0.948, -0.02), p(0.958, -0.24), p(0.962, -0.02));
    let _ = write!(o, "<rect x='{x:.1}' y='{:.1}' width='{long:.1}' height='{h:.1}' fill='url(#s)'/></g>", py(-0.5));
    if s.hump { let _ = write!(o, "<path d='M{}H{:.1}' stroke='{over}' stroke-width='6' stroke-dasharray='4 6' stroke-opacity='.8'/>", p(0.71, -0.6), px(0.88)); }
    // Its name, over the windows; its number by the tail.
    let size = if s.high > 8. { 0.2 } else { 0.27 } * h * (12. / l.title.chars().count().max(9) as f64).clamp(0.72, 1.15);
    let ink = if s.hump || !dark(l.body) || dark(l.ink) != dark(l.body) { l.ink } else { "#fff" };
    let _ = write!(o, "<text x='{:.1}' y='{:.1}' font-family='Inter,Noto Sans,sans-serif' font-weight='bold' font-size='{size:.1}' text-anchor='middle' fill='{ink}'>{}</text>", px(0.68), py(if s.high > 8. { -0.31 } else { -0.19 }), safe(l.title));
    if !registration.is_empty() {
        let _ = write!(o, "<text x='{:.1}' y='{:.1}' font-family='Inter,Noto Sans,sans-serif' font-weight='bold' font-size='{:.1}' fill='{}'>{}</text>", px(0.435), py(0.15), (h * 0.15).max(10.), if dark(l.body) { "#fff" } else { "#33415c" }, safe(registration));
    }
    // Tailplane, wing and engines, in front.
    if !s.t_tail { let _ = write!(o, "<path d='M{}L{}L{}L{}Z' fill='url(#w)'/>", p(0.135, -0.2), p(0.03, -0.06), p(-0.015, -0.06), p(0.045, -0.2)); }
    let nacelle = |o: &mut String, at: f64, top: f64, len: f64, tall: f64| {
        let (x, y, w, t) = (px(at), py(top), len * long, tall * h);
        let shape = format!("M{:.1} {:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}V{:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}Z", x, y + 0.3 * t, x + 0.3 * w, y, x + 0.7 * w, y, x + w, y + 0.06 * t, y + 0.94 * t, x + 0.7 * w, y + t, x + 0.3 * w, y + t, x, y + 0.72 * t);
        let _ = write!(o, "<path d='M{:.1} {:.1}L{:.1} {:.1}V{:.1}Z' fill='#5b6675'/><path d='{shape}' fill='{}'/><path d='{shape}' fill='url(#e)'/><path d='M{:.1} {:.1}V{:.1}' stroke='#cfd6df' stroke-width='{:.1}' stroke-linecap='round'/>", x - 0.16 * w, y + 0.5 * t, x + 0.06 * w, y + 0.3 * t, y + 0.72 * t, l.engine, x + w, y + 0.1 * t, y + 0.9 * t, (0.08 * w).max(3.));
    };
    let big = s.high > 5.;
    match s.engines {
        Engines::Wing => nacelle(&mut o, 0.535, 0.4, if big { 0.095 } else { 0.115 }, if big { 0.62 } else { 0.56 }),
        Engines::Four => { nacelle(&mut o, 0.4, 0.26, 0.075, 0.4); nacelle(&mut o, 0.55, 0.42, 0.075, 0.42) }
        Engines::Rear => nacelle(&mut o, 0.19, -0.4, 0.14, 0.52),
        _ => {}
    }
    if s.engines == Engines::Props {
        // A high wing seen from its end, the engine under it, and the turning blades.
        let _ = write!(o, "<path d='M{}L{}C{} {} {}C{} {} {}Z' fill='url(#w)'/>", p(0.44, -0.46), p(0.62, -0.5), p(0.64, -0.62), p(0.58, -0.7), p(0.52, -0.66), p(0.48, -0.64), p(0.45, -0.56), p(0.43, -0.48));
        nacelle(&mut o, 0.5, -0.56, 0.19, 0.42);
        let _ = write!(o, "<ellipse cx='{:.1}' cy='{:.1}' rx='{:.1}' ry='{:.1}' fill='#33415c' fill-opacity='.22'/><path d='M{}L{}L{}Z' fill='#33415c'/>", px(0.7), py(-0.35), 0.008 * long, 0.95 * h, p(0.69, -0.44), p(0.72, -0.35), p(0.69, -0.26));
    } else {
        // The wing comes towards us and back, with its tip turned up.
        let _ = write!(o, "<path d='M{}C{} {} {}L{}C{} {} {}Z' fill='url(#w)'/><path d='M{}L{}L{}L{}Z' fill='{}'/>", p(0.615, 0.34), p(0.55, 0.3), p(0.42, 0.2), p(0.325, 0.12), p(0.295, 0.12), p(0.34, 0.26), p(0.39, 0.4), p(0.46, 0.42), p(0.325, 0.13), p(0.295, -0.3), p(0.278, -0.3), p(0.295, 0.13), if l.fin == "#fff" { "#c3cad4" } else { l.fin });
    }
    o.push_str("</svg>");
    o
}

fn rotor(l: &Livery, registration: &str) -> String {
    let stripe = if l.rear.is_empty() { l.fin } else { l.rear };
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='1000' height='300' viewBox='0 0 1000 300'><defs>\
<clipPath id='b'><path d='M150 128L420 118C450 92 520 84 610 86C700 88 770 130 800 176C806 204 780 226 730 230H500C440 230 420 190 380 168L150 146z'/></clipPath>\
<linearGradient id='s' x2='0' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='.35'/><stop offset='.4' stop-color='#fff' stop-opacity='0'/><stop offset='1' stop-color='#0b1530' stop-opacity='.4'/></linearGradient></defs>\
<path d='M120 60L160 62L196 134L150 146z' fill='{fin}'/><circle cx='140' cy='82' r='40' fill='#33415c' fill-opacity='.16'/><path d='M140 46V118M104 82H176' stroke='#33415c' stroke-width='4'/>\
<path d='M470 100C480 70 520 60 570 60H620C650 62 660 80 664 98z' fill='{stripe}'/><path d='M566 62V40H584V62z' fill='#33415c'/>\
<g clip-path='url(#b)'><rect x='100' y='60' width='760' height='200' fill='{body}'/><path d='M100 150C400 150 560 210 860 190V260H100z' fill='{belly}'/><path d='M100 142C400 142 560 202 860 182V192C560 212 400 152 100 152z' fill='{stripe}'/>\
<path d='M700 100C750 116 780 146 796 172H706z' fill='#1b2740'/><rect x='630' y='112' width='58' height='52' rx='8' fill='#1b2740'/><rect x='560' y='112' width='54' height='46' rx='8' fill='#1b2740'/><rect x='494' y='112' width='50' height='42' rx='8' fill='#1b2740'/>\
<rect x='100' y='80' width='760' height='160' fill='url(#s)'/></g>\
<path d='M540 230V250M690 230V252' stroke='#5b6675' stroke-width='6'/><circle cx='540' cy='256' r='10' fill='#26354d'/><circle cx='690' cy='258' r='10' fill='#26354d'/>\
<ellipse cx='575' cy='38' rx='330' ry='7' fill='#33415c' fill-opacity='.22'/><path d='M250 38H900' stroke='#33415c' stroke-width='3'/>\
<text x='300' y='140' font-family='Inter,Noto Sans,sans-serif' font-weight='bold' font-size='17' text-anchor='middle' fill='{ink}'>{title}</text><text x='600' y='216' font-family='Inter,Noto Sans,sans-serif' font-weight='bold' font-size='18' text-anchor='middle' fill='#fff'>{registration}</text></svg>",
        fin = l.fin, body = l.body, belly = if l.belly.is_empty() { l.body } else { l.belly }, ink = l.ink, title = safe(l.title), registration = safe(registration))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::airlines::{PLAIN, all};
    #[test]
    fn types_are_understood() {
        for (text, is) in [("Airbus A320neo (A20N)", "A20N"), ("Boeing 737-800", "B738"), ("ATR 72-600", "AT76"), ("B77W", "B77W")] { assert_eq!(code(text), is) }
    }
    /// `PLANES=folder cargo test --lib every_plane` leaves the drawings there, to be looked at.
    #[test]
    fn every_plane_is_drawn_whole() {
        let dir = std::env::var_os("PLANES").map(std::path::PathBuf::from);
        let mut n = 0;
        let mut see = |name: String, svg: String| {
            assert!(svg.starts_with("<svg") && svg.ends_with("</svg>") && !svg.contains("NaN"), "{name}");
            assert_eq!(svg.matches("<g").count(), svg.matches("</g").count(), "{name}");
            if let Some(d) = &dir { std::fs::write(d.join(format!("{name}.svg")), svg).unwrap() }
            n += 1;
        };
        for a in all() { see(format!("a-{}", a.code), draw(&a.livery, a.short, "XX-ABC")); see(format!("t-{}", a.code), tile(&a.livery)) }
        for t in ["A319", "A321", "B738", "BCS3", "E190", "CRJ9", "MD82", "AT76", "DH8D", "A333", "A359", "B763", "B77W", "B789", "A343", "A388", "B744", "H139", "????"] { see(format!("s-{}", t.replace('?', "x")), draw(&PLAIN, t, "XX-ABC")) }
        assert!(n > 150);
    }
}
