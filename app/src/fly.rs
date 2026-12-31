//! The path a camera takes between two places: it rises, travels and comes down
//! (van Wijk and Nuij, "Smooth and efficient zooming and panning", as Mapbox's flyTo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub lon: f64, pub lat: f64, pub zoom: f64, pub pitch: f32, pub bearing: f32 }

const RHO: f64 = 1.42;

pub fn mercator(lat: f64) -> f64 { let s = lat.to_radians().sin(); 0.5 - ((1. + s) / (1. - s)).ln() / (4. * std::f64::consts::PI) }
pub fn latitude(y: f64) -> f64 { (std::f64::consts::PI * (1. - 2. * y)).sinh().atan().to_degrees() }

pub struct Flight { from: Pose, to: Pose, w0: f64, u1: f64, dx: f64, r0: f64, length: f64, size: f64, pub seconds: f64 }

impl Flight {
    /// `size` is the larger side of the view, in logical pixels.
    pub fn new(from: Pose, to: Pose, size: f64) -> Self {
        // A window that has no size yet. Else the flight would have no end.
        let size = size.max(1.);
        let dx = (to.lon - from.lon + 540.).rem_euclid(360.) / 360. - 0.5;
        let dy = mercator(to.lat) - mercator(from.lat);
        // Turn the short way round.
        let half = std::f32::consts::PI;
        let to = Pose { bearing: from.bearing + (to.bearing - from.bearing + half).rem_euclid(2. * half) - half, ..to };
        let width = |zoom: f64| size / (512. * zoom.exp2());
        let (w0, w1, u1) = (width(from.zoom), width(to.zoom), dx.hypot(dy).max(1e-12));
        let near = u1 < 1e-7;
        let b = |w: f64, sign: f64, other: f64| (w1 * w1 - w0 * w0 + sign * RHO.powi(4) * u1 * u1) / (2. * w * RHO * RHO * u1 * other);
        let r = |b: f64| ((b * b + 1.).sqrt() - b).ln();
        let r0 = if near { 0. } else { r(b(w0, 1., 1.)) };
        let length = if near { (w1 / w0).ln().abs() / RHO } else { (r(b(w1, -1., 1.)) - r0) / RHO };
        let seconds = if near && length < 0.01 { 0.6 } else { (length / 1.9).clamp(0.7, 4.5) };
        Self { from, to, w0, u1: if near { 0. } else { u1 }, dx, r0, length, size, seconds }
    }

    pub fn at(&self, seconds: f64) -> (Pose, bool) {
        let t = (seconds / self.seconds).clamp(0., 1.);
        if t >= 1. { return (self.to, true) }
        let e = t * t * t * (t * (t * 6. - 15.) + 10.);
        let s = e * self.length;
        let (w, u) = if self.u1 == 0. {
            let sign = if self.to.zoom > self.from.zoom { -1. } else { 1. };
            (self.w0 * (sign * RHO * s).exp(), e)
        } else {
            let r = self.r0 + RHO * s;
            (self.w0 * self.r0.cosh() / r.cosh(),
             self.w0 * (self.r0.cosh() * r.tanh() - self.r0.sinh()) / (RHO * RHO) / self.u1)
        };
        let y = mercator(self.from.lat) + (mercator(self.to.lat) - mercator(self.from.lat)) * u;
        (Pose {
            lon: (self.from.lon + self.dx * 360. * u + 540.).rem_euclid(360.) - 180.,
            lat: latitude(y),
            zoom: (self.size / (512. * w)).log2(),
            pitch: self.from.pitch + (self.to.pitch - self.from.pitch) * e as f32,
            bearing: self.from.bearing + (self.to.bearing - self.from.bearing) * e as f32,
        }, false)
    }
}

/// The place a part `t` of the way along the shortest line over the planet.
pub fn along(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    let v = |(lon, lat): (f64, f64)| { let (lon, lat) = (lon.to_radians(), lat.to_radians()); [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()] };
    let (p, q) = (v(a), v(b));
    let angle = (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]).clamp(-1., 1.).acos();
    if angle < 1e-9 { return b }
    let (k, l) = (((1. - t) * angle).sin() / angle.sin(), (t * angle).sin() / angle.sin());
    let r = [k * p[0] + l * q[0], k * p[1] + l * q[1], k * p[2] + l * q[2]];
    (r[1].atan2(r[0]).to_degrees(), r[2].asin().to_degrees())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_flight_ends_even_in_a_window_without_a_size() {
        let (a, b) = (Pose { lon: 9., lat: 45., zoom: 1.2, pitch: 0., bearing: 0. }, Pose { lon: 105., lat: 21., zoom: 2., pitch: 0., bearing: 0. });
        for size in [-420., 0., 800.] { let f = Flight::new(a, b, size); assert!(f.seconds.is_finite() && f.at(f.seconds).1 && f.at(f.seconds / 2.).0.zoom.is_finite(), "{size}") }
    }
    #[test]
    fn the_line_over_the_planet_joins_both_ends() {
        let (a, b) = ((12.2, 41.8), (139.8, 35.5));
        for (t, want) in [(0., a), (1., b)] { let p = along(a, b, t); assert!((p.0 - want.0).abs() < 1e-6 && (p.1 - want.1).abs() < 1e-6) }
        assert!(along(a, b, 0.5).1 > 55.); // it passes far to the north
    }
    const ROME: Pose = Pose { lon: 12.5, lat: 41.9, zoom: 15., pitch: 0.8, bearing: 0. };
    #[test]
    fn starts_and_lands_where_asked() {
        for to in [Pose { lon: 139.7, lat: 35.7, zoom: 11., ..ROME }, Pose { lon: 12.51, lat: 41.91, zoom: 16.5, ..ROME }, Pose { zoom: 3., ..ROME }] {
            let f = Flight::new(ROME, to, 900.);
            let a = f.at(0.).0;
            assert!((a.lon - ROME.lon).abs() < 1e-6 && (a.lat - ROME.lat).abs() < 1e-6 && (a.zoom - ROME.zoom).abs() < 1e-6, "{a:?}");
            let b = f.at(f.seconds * 0.99999).0;
            assert!((b.lon - to.lon).abs() < 1e-3 && (b.lat - to.lat).abs() < 1e-3 && (b.zoom - to.zoom).abs() < 1e-3, "{b:?} {to:?}");
        }
    }
    #[test]
    fn long_trips_rise_and_cross_the_date_line() {
        let f = Flight::new(Pose { lon: 170., ..ROME }, Pose { lon: -170., ..ROME }, 900.);
        let m = f.at(f.seconds / 2.).0;
        assert!(m.zoom < 7. && m.lon.abs() > 175., "{m:?}");
    }
}
