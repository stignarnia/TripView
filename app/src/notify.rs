//! Notifications of the system: of what changed, at once, and of what to be reminded of, later.
//! On Android `Notices.java` keeps the list of reminders and says each at its hour, with the app closed and after the phone was off. On Linux the app says them, while it runs.
//! Pressing one opens what it is about, by a link of our own (`door.rs`).
#[cfg(any(target_os = "android", test))]
use crate::remind::Reminder;

/// `key`: a later one with the same takes its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice { pub key: String, pub title: String, pub text: String, pub link: String }
impl Notice {
    pub fn of(item: &str, title: String, text: String) -> Self { Self { key: format!("{item} news"), title, text, link: link(item) } }
    #[cfg(target_os = "android")]
    pub fn json(&self) -> serde_json::Value { serde_json::json!({ "key": self.key, "title": self.title, "text": self.text, "link": self.link }) }
}
pub const ITEM: &str = "tripview://item/";
fn link(item: &str) -> String { format!("{ITEM}{item}") }

#[cfg(target_os = "linux")]
pub fn tell(n: Notice) {
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new().appname("TripView").summary(&n.title).body(&n.text).action("default", "default").show();
        match shown { Ok(h) => h.wait_for_action(|a| if a == "default" && !n.link.is_empty() { crate::door::opened(n.link.clone()) }), Err(e) => log::warn!("a notification: {e}") }
    });
}
#[cfg(target_os = "android")]
pub fn tell(n: Notice) { if let Err(e) = crate::call("Notices", jni::jni_str!("tell"), &n.json().to_string()) { log::warn!("a notification: {e}") } }
#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub fn tell(_: Notice) {}

/// The list as Android gets it.
#[cfg(any(target_os = "android", test))]
pub fn list(all: &[Reminder]) -> String {
    serde_json::Value::from_iter(all.iter().map(|r| serde_json::json!({ "key": r.key, "title": r.title, "text": r.text, "link": link(&r.item), "at": r.at.as_millisecond(), "until": r.until.as_millisecond() }))).to_string()
}
/// From now on the phone knows of these, and of no others. Told again only if something in it changed.
#[cfg(target_os = "android")]
pub fn plan(all: &[Reminder]) {
    static TOLD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let (new, mut told) = (list(all), TOLD.lock().unwrap());
    if *told == new { return }
    match crate::call("Notices", jni::jni_str!("plan"), &new) { Ok(()) => *told = new, Err(e) => log::warn!("the reminders: {e}") }
}
/// Whether the user lets the app show any.
#[cfg(target_os = "android")]
pub fn allowed() -> bool {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.Notices")?;
        let activity = activity(env)?;
        env.call_static_method(&class, jni_str!("allowed"), jni_sig!("(Landroid/content/Context;)Z"), &[(&activity).into()]).and_then(|v| v.z()).map_err(|e| { env.exception_clear(); e.to_string() })
    }).unwrap_or_else(|e| { log::error!("notifications: {e}"); false })
}
/// Android asks the user (`ask`), or shows its page where they are turned on and off (`settings`).
#[cfg(target_os = "android")]
pub fn open(ask: bool) {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    let done = with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.Notices")?;
        let activity = activity(env)?;
        env.call_static_method(&class, if ask { jni_str!("ask") } else { jni_str!("settings") }, jni_sig!("(Landroid/app/Activity;)V"), &[(&activity).into()]).map(|_| ()).map_err(|e| { env.exception_clear(); e.to_string() })
    });
    if let Err(e) = done { log::error!("notifications: {e}") }
}

/// Whether the app is on the screen. If not, `background.rs` does the looking.
static SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn on_screen() -> bool { SHOWN.load(std::sync::atomic::Ordering::Acquire) }
/// The data changed while the app was not on the screen.
#[cfg(target_os = "android")]
pub static CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "C" fn Java_xyz_stignarnia_tripview_TripActivity_nativeShown(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, shown: jni::sys::jboolean) {
    use std::sync::atomic::Ordering::AcqRel;
    SHOWN.swap(shown, AcqRel);
    if shown && CHANGED.swap(false, AcqRel) { crate::door::back() }
}
