//! Two fingers: move, zoom, turn and tilt the map, with the map's own recogniser.
use gpui_maps::{camera_control::{CameraIntent, RotateSamples, two_finger_intents}, touch_gesture::TwoFingerGesture};

type Pair = [(f32, f32); 2];
#[derive(Default)]
pub struct TwoFingers { gesture: Option<(TwoFingerGesture, Pair)>, turns: RotateSamples }

impl TwoFingers {
    pub fn moved(&mut self, now: Pair, ms: f64) -> Vec<CameraIntent> {
        let Some((gesture, before)) = &mut self.gesture else {
            self.gesture = Some((TwoFingerGesture::begin(now[0], now[1]), now));
            self.turns.clear();
            return vec![CameraIntent::GestureBegan];
        };
        let step = gesture.update(*before, now, ms);
        *before = now;
        if step.rotate_radians != 0. { self.turns.push(ms, step.rotate_radians) }
        two_finger_intents(&step)
    }
    pub fn ended(&mut self, ms: f64) -> Vec<CameraIntent> {
        if self.gesture.take().is_none() { return Vec::new() }
        vec![CameraIntent::GestureEnded { rotate_velocity: self.turns.velocity(ms) }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Plays a movement as Android reports it, one finger per event.
    fn play(path: impl Fn(f32) -> Pair) -> Vec<CameraIntent> {
        let mut two = TwoFingers::default();
        two.moved(path(0.), 0.);
        let mut all = Vec::new();
        for i in 1..=30 {
            let (old, new) = (path((i - 1) as f32 / 30.), path(i as f32 / 30.));
            all.extend(two.moved([new[0], old[1]], i as f64 * 8.));
            all.extend(two.moved(new, i as f64 * 8. + 1.));
        }
        all.extend(two.ended(250.));
        all
    }
    #[test]
    fn two_fingers_up_tilt_and_only_tilt() {
        let all = play(|t| [(120., 500. - 150. * t), (260., 505. - 150. * t)]);
        let tilt: f32 = all.iter().map(|i| if let CameraIntent::TiltBy { radians } = i { *radians } else { 0. }).sum();
        assert!(tilt > 0.5, "{tilt}");
        assert!(!all.iter().any(|i| matches!(i, CameraIntent::PinchZoomBy { .. } | CameraIntent::RotateBy { .. } | CameraIntent::PanBy { .. })));
    }
    #[test]
    fn turning_two_fingers_turns_the_map() {
        let all = play(|t| { let (s, c) = t.sin_cos(); [(200. - 90. * c, 400. - 90. * s), (200. + 90. * c, 400. + 90. * s)] });
        let turn: f32 = all.iter().map(|i| if let CameraIntent::RotateBy { radians, .. } = i { *radians } else { 0. }).sum();
        assert!(turn < -0.75 && turn > -1.05, "{turn}");
        assert!(matches!(all.last(), Some(CameraIntent::GestureEnded { .. })));
    }
}
