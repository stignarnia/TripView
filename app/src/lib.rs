mod add;
mod format;
mod codes;
mod correct;
mod mail;
mod pass;
mod pdf;
mod pkpass;
mod places;
mod rides;
mod same;
mod stays;
mod airlines;
mod archive;
mod card;
mod runways;
mod pick;
mod seats;
mod planes;
mod stats;
mod data;
mod dav;
mod edit;
mod frame;
mod fly;
mod icons;
mod lacking;
mod days;
mod legs;
mod licences;
mod live;
mod board;
mod years;
mod above;
mod logos;
mod maps;
mod motion;
mod export;
mod sync;
mod cloud;
mod connect;
mod system;
pub mod guest;
#[cfg(target_family = "wasm")]
mod web;
mod camera;
mod links;
mod changes;
mod follow;
mod compare;
pub mod door;
mod two;
mod ui;
mod taps;
mod delays;
mod notices;
mod routes;
mod track;
mod text;
mod floors;
mod signs;
mod gates;
#[cfg(any(target_os = "android", test))]
mod background;
mod bags;
mod notify;
mod remind;
mod sites;
mod money;
mod owed;
mod weather;
mod words;
/// Inter, brought along: not every system has it, and GPUI draws the variable one in a single weight.
pub(crate) const FONTS: [&[u8]; 2] = [include_bytes!("../fonts/Inter-Regular.otf"), include_bytes!("../fonts/Inter-Bold.otf")];
use gpui::{prelude::*, *};
use std::path::PathBuf;
use ui::App_;

pub use follow::SCHEME;
pub use icons::Icons;

/// Where `planes/` and `logos/` were unpacked to: on Android there is nothing beside the app.
#[cfg(target_os = "android")]
static UNPACKED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
/// A folder of the repo that comes with the app: beside it, or above it. `proof` is a file in it.
#[cfg(target_family = "wasm")]
fn beside(name: &str, proof: &str) -> Option<PathBuf> { Some(PathBuf::from(name)).filter(|p| system::there(&p.join(proof))) }
#[cfg(not(target_family = "wasm"))]
fn beside(name: &str, proof: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().unwrap_or_default();
    #[cfg(target_os = "android")]
    let unpacked = UNPACKED.get().map(PathBuf::as_path);
    #[cfg(not(target_os = "android"))]
    let unpacked = None;
    unpacked.into_iter().chain(exe.ancestors()).map(|a| a.join(name)).find(|p| p.join(proof).exists())
}
/// Takes `planes/`, `logos/` and `seats/` out of the package, where only Android can read. Files that are there already stay.
#[cfg(target_os = "android")]
fn unpack(app: &android_activity::AndroidApp, to: PathBuf) -> std::io::Result<()> {
    use std::{ffi::CString, io::Read};
    let packed = app.asset_manager();
    for folder in ["planes", "logos", "seats"] {
        std::fs::create_dir_all(to.join(folder))?;
        let Some(files) = packed.open_dir(&CString::new(folder)?) else { continue };
        for name in files {
            let Some(mut file) = packed.open(&CString::new(format!("{folder}/{}", name.to_string_lossy()))?) else { continue };
            let path = to.join(folder).join(&*name.to_string_lossy());
            let mut b = vec![]; file.read_to_end(&mut b)?;
            if std::fs::read(&path).ok().as_ref() != Some(&b) { std::fs::write(path, b)? }
        }
    }
    let _ = UNPACKED.set(to);
    Ok(())
}

#[cfg(target_family = "wasm")]
fn runtime() -> system::Runtime { system::Runtime }
#[cfg(not(target_family = "wasm"))]
fn runtime() -> system::Runtime {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().expect("runtime");
    let handle = runtime.handle().clone();
    std::mem::forget(runtime); // lives as long as the process
    handle
}
/// `data` is the folder that holds the user's records and files.
pub fn open(options: WindowOptions, data: PathBuf, cache: Option<PathBuf>, cx: &mut App) { open_in(options, data, cache, cx).detach(); }
/// The same, for who has something to do with the window later.
fn open_in(options: WindowOptions, data: PathBuf, cache: Option<PathBuf>, cx: &mut App) -> Task<Result<WindowHandle<App_>>> {
    let handle = runtime();
    if let Err(e) = cx.text_system().add_fonts(FONTS.map(std::borrow::Cow::Borrowed).to_vec()) { log::error!("the fonts: {e:#}") }
    cx.open_window(options, move |window, cx| cx.new(|cx| { let mut a = App_::new(data, cache, handle, window, cx); if guest::is() { a.show_guest(window, cx) } a }))
}

/// Certificates are checked by Android itself, which has to be told who asks. Without this the first connection ends the app.
/// How much of the window the keyboard of the phone covers, in its own pixels.
static KEYBOARD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static KEYBOARD_WAITS: std::sync::Mutex<Option<std::task::Waker>> = std::sync::Mutex::new(None);
/// When it was closed last.
static KEYBOARD_GONE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
/// Whether the back button was meant for the keyboard. Android closes it by itself and tells the app too, sometimes only once it is gone.
pub(crate) fn back_is_for_keyboard() -> bool { keyboard() > 0 || KEYBOARD_GONE.lock().unwrap().is_some_and(|t| t.elapsed().as_millis() < 400) }
pub(crate) fn keyboard() -> u32 { KEYBOARD.load(std::sync::atomic::Ordering::Acquire) }
/// Waits until it is no longer `known`.
pub(crate) async fn keyboard_moves(known: u32) -> u32 {
    std::future::poll_fn(|cx| {
        *KEYBOARD_WAITS.lock().unwrap() = Some(cx.waker().clone());
        let now = keyboard();
        if now == known { std::task::Poll::Pending } else { std::task::Poll::Ready(now) }
    }).await
}
/// Called by `GpuiInputActivity`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "C" fn Java_xyz_stignarnia_tripview_TripActivity_nativeKeyboard(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, high: i32) {
    let before = KEYBOARD.swap(high.max(0) as u32, std::sync::atomic::Ordering::AcqRel);
    if before > 0 && high <= 0 { *KEYBOARD_GONE.lock().unwrap() = Some(std::time::Instant::now()) }
    if let Some(w) = KEYBOARD_WAITS.lock().unwrap().take() { w.wake() }
}

/// Whether Android lets the app into the local network: from 17 on that is a permission of its own.
#[cfg(target_os = "android")]
pub(crate) fn home_allowed() -> bool {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.TripActivity")?;
        let activity = activity(env)?;
        env.call_static_method(&class, jni_str!("homeAllowed"), jni_sig!("(Landroid/content/Context;)Z"), &[(&activity).into()]).and_then(|v| v.z()).map_err(|e| { env.exception_clear(); e.to_string() })
    }).unwrap_or_else(|e| { log::error!("the local network: {e}"); true })
}
#[cfg(not(target_os = "android"))]
pub(crate) fn home_allowed() -> bool { true }

/// Who waits for what the user says to `ask_for_home`.
#[cfg(target_os = "android")]
static HOME_WAITS: std::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>> = std::sync::Mutex::new(None);
/// Android asks the user for the local network. Ends once they have answered, or at once if they refused for good.
#[cfg(target_os = "android")]
pub(crate) async fn ask_for_home() {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    let (said, waits) = tokio::sync::oneshot::channel();
    *HOME_WAITS.lock().unwrap() = Some(said);
    let asked = with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.TripActivity")?;
        let activity = activity(env)?;
        env.call_static_method(&class, jni_str!("askForHome"), jni_sig!("(Landroid/app/Activity;)V"), &[(&activity).into()]).map(|_| ()).map_err(|e| { env.exception_clear(); e.to_string() })
    });
    match asked { Ok(()) => { let _ = waits.await; } Err(e) => log::error!("the local network: {e}") }
}
#[cfg(not(target_os = "android"))]
pub(crate) async fn ask_for_home() {}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "C" fn Java_xyz_stignarnia_tripview_TripActivity_nativeHomeSaid(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) {
    if let Some(s) = HOME_WAITS.lock().unwrap().take() { let _ = s.send(()); }
}

/// Hands a picture to `Pictures.java`: to share it, or to keep it among the pictures of the phone.
#[cfg(target_os = "android")]
pub(crate) fn picture(path: &std::path::Path, share: bool) -> Result<(), String> { call("Pictures", if share { jni::jni_str!("share") } else { jni::jni_str!("keep") }, &path.to_string_lossy()) }
/// Android asks which app gets the text.
#[cfg(target_os = "android")]
pub(crate) fn share_text(text: &str) -> Result<(), String> { call("Pictures", jni::jni_str!("shareText"), text) }
/// A function of our Java that takes the app and a text.
#[cfg(target_os = "android")]
pub(crate) fn call(class: &str, to: &jni::strings::JNIStr, what: &str) -> Result<(), String> {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::jni_sig;
    with_env(|env| {
        let class = find_app_class(env, &format!("xyz.stignarnia.tripview.{class}"))?;
        let activity = activity(env)?;
        let what = env.new_string(what).map_err(|e| e.to_string())?;
        env.call_static_method(&class, to, jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"), &[(&activity).into(), (&what).into()])
            .map(|_| ()).map_err(|e| { env.exception_clear(); e.to_string() })
    })
}

/// Puts a file among the downloads of the phone. False: this Android is too old for that, and it was offered to other apps, which still have to read it.
#[cfg(target_os = "android")]
pub(crate) fn download(path: &std::path::Path) -> Result<bool, String> {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.Pictures")?;
        let activity = activity(env)?;
        let path = env.new_string(path.to_string_lossy()).map_err(|e| e.to_string())?;
        env.call_static_method(&class, jni_str!("download"), jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"), &[(&activity).into(), (&path).into()])
            .and_then(|v| v.z()).map_err(|e| { env.exception_clear(); e.to_string() })
    })
}

#[cfg(target_os = "android")]
fn trust(app: &android_activity::AndroidApp) -> jni::errors::Result<()> {
    use jni::{JavaVM, jni_sig, jni_str, objects::JObject};
    // Safe: both pointers are Android's own, and live as long as `app`.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        let activity = std::mem::ManuallyDrop::new(unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) });
        // The app's own context, for the activity may go before the process does.
        let context = env.call_method(&*activity, jni_str!("getApplicationContext"), jni_sig!("()Landroid/content/Context;"), &[])?.l()?;
        rustls_platform_verifier::android::init_with_env(env, context)
    })
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_mobile::android::jni;
    android_logger::init_once(android_logger::Config::default()
        .with_max_level(log::LevelFilter::Info).with_tag("tripview"));
    jni::install_panic_hook();
    // To look at one page without touching the phone: `adb shell setprop debug.tripview.script planes`, and `.down`. Only adb can set these.
    for (of, name) in [("script", "TRIP_SCRIPT"), ("down", "TRIP_DOWN")] {
        let said = std::process::Command::new("/system/bin/getprop").arg(format!("debug.tripview.{of}")).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        // Nothing else of the app runs yet.
        if !said.is_empty() { unsafe { std::env::set_var(name, said) } }
    }
    let cache = app.internal_data_path().map(|p| p.join("tiles"));
    let data = app.internal_data_path().unwrap_or_default().join("data");
    if let Err(e) = unpack(&app, app.internal_data_path().unwrap_or_default().join("packed")) { log::error!("planes and logos: {e}") }
    if let Err(e) = trust(&app) { return log::error!("no way to check certificates: {e}") }
    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else { return log::error!("no platform") };
    Application::with_platform(shared.into_rc()).with_assets(Icons).run(|cx: &mut App| open(WindowOptions::default(), data, cache, cx));
    // The activity is gone, but Android may keep the process and start another activity in it, on another thread.
    // GPUI and its platform belong to the first thread, so the process ends too. Everything is saved when it is changed.
    unsafe extern "C" { fn _exit(code: i32) -> !; }
    unsafe { _exit(0) }
}
