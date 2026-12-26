//! The window's own frame: round corners, a shadow, edges to pull, and the title bar with its little planet.
//! The map lies under the interface, so the frame is painted around it and leaves a hole for it.
use crate::ui::dot;
use gpui::{prelude::*, *};

pub const BAR: f32 = 46.;
const SHADOW: f32 = 14.;
const ROUND: f32 = 16.;
/// Between the map and the edge of the window, and how round the map is.
pub const GAP: f32 = 8.;
const INNER: f32 = 14.;

/// How much of the window is shadow: top, right, bottom, left. None where it touches the edge of the screen.
pub fn margins(window: &Window) -> Edges<Pixels> {
    match window.window_decorations() {
        Decorations::Server => Edges::default(),
        Decorations::Client { tiling: k, .. } => { let m = |tiled| if tiled { px(0.) } else { px(SHADOW) }; Edges { top: m(k.top), right: m(k.right), bottom: m(k.bottom), left: m(k.left) } }
    }
}
/// Whether the title bar is ours to draw.
pub fn ours(window: &Window) -> bool { cfg!(not(target_os = "android")) && matches!(window.window_decorations(), Decorations::Client { .. }) }

fn edge(at: Point<Pixels>, m: &Edges<Pixels>, s: Size<Pixels>) -> Option<ResizeEdge> {
    // Corners are easier to catch than edges.
    let near = |far: f32| (at.y < m.top + px(far) && m.top > px(0.), at.y > s.height - m.bottom - px(far) && m.bottom > px(0.), at.x < m.left + px(far) && m.left > px(0.), at.x > s.width - m.right - px(far) && m.right > px(0.));
    let (top, bottom, left, right) = near(0.);
    if !(top || bottom || left || right) { return None }
    let (t, b, l, r) = near(ROUND);
    Some(match (t, b, l, r) { (true, _, true, _) => ResizeEdge::TopLeft, (true, _, _, true) => ResizeEdge::TopRight, (_, true, true, _) => ResizeEdge::BottomLeft, (_, true, _, true) => ResizeEdge::BottomRight, _ if top => ResizeEdge::Top, _ if bottom => ResizeEdge::Bottom, _ if left => ResizeEdge::Left, _ => ResizeEdge::Right })
}

/// The shadow, and the edges one can pull. Goes under everything else.
pub fn outside(margins: Edges<Pixels>) -> impl IntoElement {
    canvas(|b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal), move |b, hitbox, window, _| {
        let m = margins;
        let inner = Bounds::from_corners(b.origin + point(m.left, m.top), b.bottom_right() - point(m.right, m.bottom));
        let shadow = [BoxShadow::new(px(0.), px(2.), hsla(0., 0., 0., 0.30)).blur_radius(px(10.)), BoxShadow::new(px(0.), px(0.), hsla(0., 0., 0., 0.25)).blur_radius(px(2.))];
        // Only outside: it would darken the map, which lies below. The corners are covered by the frame.
        let r = px(ROUND);
        for part in [Bounds::from_corners(b.origin, point(b.right(), inner.top() + r)), Bounds::from_corners(point(b.left(), inner.bottom()), b.bottom_right()), Bounds::from_corners(b.origin, point(inner.left(), b.bottom())), Bounds::from_corners(point(inner.right(), b.top()), b.bottom_right()),
            Bounds::new(point(inner.left(), inner.bottom() - r), size(r, r)), Bounds::new(point(inner.right() - px(GAP), inner.bottom() - r), size(px(GAP), r)), Bounds::new(point(inner.right() - r, inner.bottom() - px(GAP)), size(r, px(GAP)))] {
            window.with_content_mask(Some(ContentMask { bounds: part }), |w| w.paint_drop_shadows(inner, Corners::all(r), &shadow));
        }
        let whole = b.size;
        if let Some(e) = edge(window.mouse_position(), &m, whole) {
            window.set_cursor_style(match e { ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown, ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight, ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight, _ => CursorStyle::ResizeUpRightDownLeft }, &hitbox);
        }
        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| if phase == DispatchPhase::Capture && e.button == MouseButton::Left { if let Some(e) = edge(e.position, &m, whole) { window.start_window_resize(e); cx.stop_propagation() } });
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, _| if phase == DispatchPhase::Bubble && edge(e.position, &m, whole).is_some() { window.refresh() });
    }).absolute().size_full()
}

/// Fills everything but the map: the bar above, the panel's side, and a thin edge around.
pub fn around(margins: Edges<Pixels>, map: Bounds<Pixels>, back: Hsla) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, window, _| {
        let round = |a: Pixels, z: Pixels| if a > px(0.) && z > px(0.) { px(ROUND) } else { px(0.) };
        let c = Corners { top_left: round(margins.top, margins.left), top_right: round(margins.top, margins.right), bottom_right: round(margins.bottom, margins.right), bottom_left: round(margins.bottom, margins.left) };
        if map.size.width <= px(0.) { return window.paint_quad(fill(b, back).corner_radii(c)) }
        let none = Corners::all(px(0.));
        let mut part = |x0: Pixels, y0: Pixels, x1: Pixels, y1: Pixels, k: Corners<Pixels>| if x1 > x0 && y1 > y0 { window.paint_quad(fill(Bounds::from_corners(point(x0, y0), point(x1, y1)), back).corner_radii(k)) };
        part(b.left(), b.top(), b.right(), map.top(), Corners { bottom_left: px(0.), bottom_right: px(0.), ..c });
        // Beside the map: the panel, or a thin edge.
        let low = |r: Pixels, thin: bool| if thin { r } else { px(0.) };
        let (left_thin, right_thin, below_thin) = (map.left() - b.left() < px(ROUND * 2.), b.right() - map.right() < px(ROUND * 2.), b.bottom() - map.bottom() < px(ROUND * 2.));
        let foot = |thin: bool, r: Pixels| if below_thin { b.bottom() - low(r, thin) } else { map.bottom() };
        part(b.left(), map.top(), map.left(), foot(left_thin, c.bottom_left), Corners { bottom_left: if below_thin && !left_thin { c.bottom_left } else { px(0.) }, ..none });
        part(map.right(), map.top(), b.right(), foot(right_thin, c.bottom_right), Corners { bottom_right: if below_thin && !right_thin { c.bottom_right } else { px(0.) }, ..none });
        if below_thin { part(if left_thin { b.left() + c.bottom_left } else { map.left() }, map.bottom(), if right_thin { b.right() - c.bottom_right } else { map.right() }, b.bottom(), none) }
        else { part(b.left(), map.bottom(), b.right(), b.bottom(), Corners { bottom_left: c.bottom_left, bottom_right: c.bottom_right, ..none }) }
        // The window's corner beside a thin edge is rounder than the edge is wide.
        let mut shape = |points: &[Point<Pixels>], corner: Point<Pixels>| {
            let mut p = PathBuilder::fill();
            p.move_to(points[0]); p.curve_to(points[1], corner); for q in &points[2..] { p.line_to(*q) } p.close();
            if let Ok(p) = p.build() { window.paint_path(p, back) }
        };
        if below_thin && right_thin && c.bottom_right > px(0.) {
            let (r, x, y) = (c.bottom_right, b.right(), b.bottom());
            shape(&[point(x - r, y), point(x, y - r), point(map.right(), y - r), point(map.right(), map.bottom()), point(x - r, map.bottom())], point(x, y));
        }
        // The map's own round corners.
        let i = px(INNER);
        for (x, y, sx, sy) in [(map.left(), map.top(), 1., 1.), (map.right(), map.top(), -1., 1.), (map.left(), map.bottom(), 1., -1.), (map.right(), map.bottom(), -1., -1.)] {
            // A hair over the edge, so that no line of map shows between.
            let (x, y) = (x - px(0.5 * sx), y - px(0.5 * sy));
            shape(&[point(x + i * sx, y), point(x, y + i * sy), point(x, y)], point(x, y));
        }
    }).absolute().size_full()
}

/// The planet, and a plane that goes round it: once for every page turned, and when pointed at.
pub fn planet(turns: f32, night: f32) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, window, _| {
        let c = b.center();
        let angle = turns * std::f32::consts::TAU - 0.7;
        let at = |a: f32| { let (x, y) = (a.cos() * 15., a.sin() * 5.); let (s, k) = (-0.42f32).sin_cos(); c + point(px(x * k - y * s), px(x * s + y * k)) };
        let ink: Hsla = if night > 0.5 { rgb(0xa3b1c6).into() } else { rgb(0x9aa7b8).into() };
        let half = |window: &mut Window, front: bool| for i in 0..14 { let a = (i as f32 + 0.5) / 14. * std::f32::consts::PI + if front { 0. } else { std::f32::consts::PI }; dot(window, at(a), 0.8, ink) };
        let plane = |window: &mut Window| {
            let (p, q) = (at(angle), at(angle + 0.05));
            let d = q - p; let long = d.magnitude() as f32; let (ux, uy) = (f32::from(d.x) / long, f32::from(d.y) / long);
            let w = |x: f32, y: f32| p + point(px(x * ux - y * uy), px(x * uy + y * ux));
            let mut s = PathBuilder::fill();
            s.move_to(w(6.5, 0.)); for (x, y) in [(1.5, 1.3), (-2., 5.5), (-3.2, 5.5), (-1.2, 1.2), (-4., 1.), (-5.2, 2.6), (-6., 2.6), (-5.2, 0.), (-6., -2.6), (-5.2, -2.6), (-4., -1.), (-1.2, -1.2), (-3.2, -5.5), (-2., -5.5), (1.5, -1.3)] { s.line_to(w(x, y)) } s.close();
            if let Ok(s) = s.build() { window.paint_path(s, rgb(0xff8a00)) }
        };
        let behind = angle.sin() < 0.;
        half(window, false);
        if behind { plane(window) }
        dot(window, c, 9., rgb(0x3b82f6).into());
        for (x, y, r) in [(-3.4, -3., 3.2), (-1., -4.6, 2.2), (3.6, 2., 3.), (1.8, 4.2, 2.2), (-4.6, 3.6, 1.6)] { dot(window, c + point(px(x), px(y)), r, rgb(0x4ade80).into()) }
        dot(window, c + point(px(-3.), px(-4.)), 1.6, hsla(0., 0., 1., 0.5));
        half(window, true);
        if !behind { plane(window) }
    }).size(px(36.))
}

#[derive(Clone, Copy, PartialEq, Hash, Debug)]
pub enum Control { Small, Large, Close }
/// A coloured button of the title bar. Its sign comes out when one gets near.
pub fn control(which: Control, level: f32, near: f32, maximized: bool) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, window, _| {
        let c = b.center();
        let colour: Hsla = rgb(match which { Control::Small => 0xfbbf24, Control::Large => 0x34d399, Control::Close => 0xfb7185 }).into();
        dot(window, c, 7.5 + 1.8 * level, colour);
        if near < 0.02 { return }
        let ink = hsla(0., 0., 0., 0.6 * near.min(1.));
        let mut line = |a: (f32, f32), z: (f32, f32)| { let mut p = PathBuilder::stroke(px(1.5)); p.move_to(c + point(px(a.0), px(a.1))); p.line_to(c + point(px(z.0), px(z.1))); if let Ok(p) = p.build() { window.paint_path(p, ink) } };
        match which {
            Control::Small => line((-3.2, 0.), (3.2, 0.)),
            Control::Close => { line((-2.6, -2.6), (2.6, 2.6)); line((-2.6, 2.6), (2.6, -2.6)) }
            Control::Large => { line((-3.2, 0.), (3.2, 0.)); if !maximized { line((0., -3.2), (0., 3.2)) } }
        }
    }).size(px(24.))
}

#[cfg(test)]
mod tests {
    use super::edge;
    use gpui::{Edges, ResizeEdge, point, px, size};
    #[test]
    fn the_window_is_pulled_by_its_shadow_and_not_by_an_edge_of_the_screen() {
        let (all, s) = (Edges::all(px(14.)), size(px(1000.), px(800.)));
        let at = |x, y, m| edge(point(px(x), px(y)), m, s);
        assert_eq!((at(500., 5., &all), at(5., 20., &all), at(995., 400., &all), at(990., 790., &all), at(500., 400., &all)), (Some(ResizeEdge::Top), Some(ResizeEdge::TopLeft), Some(ResizeEdge::Right), Some(ResizeEdge::BottomRight), None));
        assert_eq!((at(0., 0., &Edges::default()), at(999., 799., &Edges::default())), (None, None));
    }
}
