// Changed for TripView: see vendor/README.md. Apache-2.0, see LICENSE-APACHE.
//! Where the fingers are now, for a view that wants more from two of them than a pinch.
use std::sync::Mutex;
static DOWN: Mutex<Vec<(i32, f32, f32)>> = Mutex::new(Vec::new());

/// The fingers on the screen, in logical pixels, first one down first.
pub fn down() -> Vec<(f32, f32)> {
    DOWN.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|f| (f.1, f.2)).collect()
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn note(id: i32, gone: bool, x: f32, y: f32) {
    let mut down = DOWN.lock().unwrap_or_else(|e| e.into_inner());
    if gone { down.retain(|f| f.0 != id) }
    else if let Some(f) = down.iter_mut().find(|f| f.0 == id) { *f = (id, x, y) }
    else { down.push((id, x, y)) }
}
