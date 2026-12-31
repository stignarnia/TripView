//! Tells a double tap from two touches that merely follow each other.
use gpui::{Pixels, Point, TouchPhase};
use crate::system::Instant;
use std::time::Duration;

#[derive(Default)]
pub struct Taps { last: Option<(Instant, Point<Pixels>)> }

impl Taps {
    /// A finger came down: is this the second tap of a double tap?
    pub fn down(&mut self, at: Point<Pixels>, now: Instant) -> bool {
        self.last.take().is_some_and(|(t, p)| now - t < Duration::from_millis(320) && (p - at).magnitude() < 30.)
    }
    /// It left. Only a touch that really ended where it began is a tap: the Android layer
    /// sends a cancelled one before every swipe that soon follows another.
    pub fn up(&mut self, phase: TouchPhase, from: Point<Pixels>, at: Point<Pixels>, now: Instant) {
        self.last = (phase == TouchPhase::Ended && (from - at).magnitude() < 10.).then_some((now, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};
    #[test]
    fn a_swipe_after_a_swipe_is_not_a_double_tap() {
        let (mut taps, now, a, b) = (Taps::default(), Instant::now(), point(px(100.), px(100.)), point(px(200.), px(100.)));
        assert!(!taps.down(a, now));
        taps.up(TouchPhase::Ended, a, b, now);
        assert!(!taps.down(a, now)); // the layer's cancelled touch
        taps.up(TouchPhase::Cancelled, a, a, now);
        assert!(!taps.down(a, now)); // the real swipe
    }
    #[test]
    fn two_quick_taps_are_a_double_tap() {
        let (mut taps, now, a) = (Taps::default(), Instant::now(), point(px(100.), px(100.)));
        assert!(!taps.down(a, now));
        taps.up(TouchPhase::Ended, a, a, now);
        assert!(taps.down(a, now + Duration::from_millis(150)));
        taps.up(TouchPhase::Ended, a, a, now);
        assert!(!taps.down(a, now + Duration::from_millis(500)));
    }
}
