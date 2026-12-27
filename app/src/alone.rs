//! Who is at work on the trips: the app itself, or a short round that looks after them while it is closed (`gpui-trips round`).
//! The app holds a lock on a file as long as it runs, and the system lets go of it however the app ends.
use std::{fs::File, path::Path, sync::Mutex};

static HELD: Mutex<Option<File>> = Mutex::new(None);
fn file(folder: &Path) -> std::io::Result<File> { File::options().create(true).truncate(false).write(true).open(folder.join("running")) }

/// The app is open now, until it ends.
pub fn hold(folder: &Path) {
    let Ok(f) = file(folder) else { return };
    // Somebody may be looking at that very moment.
    for _ in 0..20 { if f.try_lock().is_ok() { *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some(f); return } std::thread::sleep(std::time::Duration::from_millis(5)) }
}
/// Whether the app is open.
pub fn is_open(folder: &Path) -> bool { file(folder).is_ok_and(|f| matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock))) }

/// Minutes from one round to the next: often while a journey is near or under way, else now and then.
pub fn every(minutes_ahead: Option<i64>) -> u64 { if minutes_ahead.is_some_and(|m| m < 24 * 60) { 5 } else { 30 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_is_known_whether_the_app_is_open() {
        let folder = std::env::temp_dir().join(format!("tripview-alone-{}", std::process::id())); std::fs::create_dir_all(&folder).unwrap();
        assert!(!is_open(&folder));
        hold(&folder); assert!(is_open(&folder));
        *HELD.lock().unwrap() = None; assert!(!is_open(&folder));
        assert_eq!([every(None), every(Some(-20)), every(Some(60)), every(Some(3000))], [30, 5, 5, 30]);
    }
}
