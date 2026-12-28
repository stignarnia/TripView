//! Springs for everything that moves in the interface.
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Level, Selected, Pin, Theme, Compass, Orbit, Sheet }

impl Kind {
    /// Stiffness and damping: below 2·√stiffness it overshoots a little.
    fn feel(self) -> (f32, f32) {
        match self {
            Kind::Level => (420., 24.),
            Kind::Selected => (260., 24.),
            Kind::Pin => (240., 15.),
            Kind::Theme => (120., 22.),
            Kind::Compass => (260., 22.),
            Kind::Orbit => (22., 7.5),
            Kind::Sheet => (240., 27.),
        }
    }
}

struct Spring { at: f32, speed: f32, to: f32 }
#[derive(Default)]
pub struct Springs(HashMap<(Kind, usize), Spring>);

impl Springs {
    /// Sends a spring towards `to` and says where it is. A new one starts there.
    pub fn to(&mut self, kind: Kind, id: usize, to: f32) -> f32 {
        let s = self.0.entry((kind, id)).or_insert(Spring { at: to, speed: 0., to });
        s.to = to;
        s.at
    }
    pub fn put(&mut self, kind: Kind, id: usize, at: f32) { self.0.insert((kind, id), Spring { at, speed: 0., to: at }); }
    pub fn forget(&mut self, kind: Kind, id: usize) { self.0.remove(&(kind, id)); }
    /// Moves them all on; true while any still moves. `still` jumps to the end instead.
    pub fn step(&mut self, seconds: f32, still: bool) -> bool {
        let mut moving = false;
        for ((kind, _), s) in &mut self.0 {
            let (k, c) = kind.feel();
            let steps = (seconds / 0.002).ceil().max(1.);
            let h = seconds / steps;
            for _ in 0..steps as u32 {
                s.speed += ((s.to - s.at) * k - s.speed * c) * h;
                s.at += s.speed * h;
            }
            if still || (s.to - s.at).abs() < 0.001 && s.speed.abs() < 0.01 { (s.at, s.speed) = (s.to, 0.) } else { moving = true }
        }
        moving
    }
}

pub fn ease(t: f32) -> f32 { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) }
pub fn ease_out(t: f32) -> f32 { 1. - (1. - t.clamp(0., 1.)).powi(3) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_spring_settles_where_it_was_sent() {
        for kind in [Kind::Level, Kind::Selected, Kind::Pin, Kind::Theme, Kind::Compass, Kind::Orbit, Kind::Sheet] {
            for frame in [1. / 120., 1. / 30.] {
                let mut s = Springs::default();
                s.put(kind, 1, 0.);
                s.to(kind, 1, 1.);
                let mut frames = 0;
                while s.step(frame, false) { frames += 1; assert!((frames as f32) * frame < 2., "{kind:?} never settles"); assert!((-0.1..1.35).contains(&s.to(kind, 1, 1.))) }
                assert_eq!(s.to(kind, 1, 1.), 1.);
            }
        }
    }
}
