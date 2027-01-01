//! What opens the app from outside. Files that another app on the phone shares (`Shared.java`), such as a ticket: they are read as if they had been chosen under +. And links: `tripview://share/…`, from the page of a shared trip. On Linux the desktop starts the program with the link (`linux/tripview.desktop`), on Android `TripActivity.java` hands it over.
//! What is in a link comes from anybody: it only ever opens a question to the user (`follow_page.rs`).
use std::{collections::VecDeque, sync::Mutex, task::{Poll, Waker}};

#[cfg(any(target_os = "android", test))]
use std::path::PathBuf;

pub(crate) enum Comes { Link(String), /** A folder with files, only for the app: it goes once they are read. */ #[cfg(target_os = "android")] Files(PathBuf), /** The data changed while the app was not on the screen. */ #[cfg(target_os = "android")] Changed }

static WAITING: Mutex<(VecDeque<Comes>, Option<Waker>)> = Mutex::new((VecDeque::new(), None));

/// A link was opened. The window takes it as soon as there is one.
pub fn opened(link: String) { put(Comes::Link(link)) }
fn put(c: Comes) {
    let mut w = WAITING.lock().unwrap();
    if w.0.len() < 8 { w.0.push_back(c) }
    if let Some(w) = w.1.take() { w.wake() }
}
#[cfg(target_os = "android")]
pub(crate) fn back() { put(Comes::Changed) }
/// Waits for the next one.
pub(crate) async fn comes() -> Comes {
    std::future::poll_fn(|cx| { let mut w = WAITING.lock().unwrap(); match w.0.pop_front() { Some(c) => Poll::Ready(c), None => { w.1 = Some(cx.waker().clone()); Poll::Pending } } }).await
}

/// The name under which the app that has this data open can be reached. It is no file, and goes with the program.
#[cfg(target_os = "linux")]
fn door(data: &std::path::Path) -> std::io::Result<std::os::unix::net::SocketAddr> {
    use sha2::{Digest, Sha256};
    use std::os::{linux::net::SocketAddrExt, unix::{ffi::OsStrExt, net::SocketAddr}};
    let whole = std::fs::canonicalize(data).unwrap_or(data.into());
    let print: String = Sha256::digest(whole.as_os_str().as_bytes()).iter().take(12).map(|b| format!("{b:02x}")).collect();
    SocketAddr::from_abstract_name(format!("tripview-{print}"))
}
/// Gives the link to the app that is open already. False: there is none.
#[cfg(target_os = "linux")]
pub fn hand_over(data: &std::path::Path, link: &str) -> bool {
    use std::io::Write;
    door(data).and_then(|d| std::os::unix::net::UnixStream::connect_addr(&d)).and_then(|mut s| s.write_all(link.as_bytes())).is_ok()
}
/// From now on others can hand links over to this one.
#[cfg(target_os = "linux")]
pub fn listen(data: &std::path::Path) {
    use std::io::Read;
    // It is taken: another one has the same data open, and gets the links.
    let Ok(ear) = door(data).and_then(|d| std::os::unix::net::UnixListener::bind_addr(&d)) else { return };
    std::thread::spawn(move || for s in ear.incoming().flatten() {
        let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
        let mut link = String::new();
        if s.take(4096).read_to_string(&mut link).is_ok() && !link.is_empty() { opened(link) }
    });
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "system" fn Java_xyz_stignarnia_tripview_TripActivity_nativeLink<'l>(mut env: jni::EnvUnowned<'l>, _class: jni::objects::JClass<'l>, link: jni::objects::JObject<'l>) {
    let link = env.with_env(|env| -> jni::errors::Result<String> { Ok(gpui_mobile::android::jni::get_string(env, &link)) }).resolve::<jni::errors::LogErrorAndDefault>();
    if !link.is_empty() { opened(link) }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "system" fn Java_xyz_stignarnia_tripview_Shared_nativeFiles<'l>(mut env: jni::EnvUnowned<'l>, _class: jni::objects::JClass<'l>, folder: jni::objects::JObject<'l>) {
    let folder = env.with_env(|env| -> jni::errors::Result<String> { Ok(gpui_mobile::android::jni::get_string(env, &folder)) }).resolve::<jni::errors::LogErrorAndDefault>();
    if !folder.is_empty() { put(Comes::Files(folder.into())) }
}
/// The files in it, each in a folder of its own, in the order they were shared.
#[cfg(any(target_os = "android", test))]
pub(crate) fn files(folder: &std::path::Path) -> Vec<PathBuf> {
    let within = |p: &std::path::Path| std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut each = within(folder); each.sort_by_key(|p| p.file_name().and_then(|n| n.to_str()?.parse::<u32>().ok()));
    each.iter().flat_map(|p| within(p)).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn a_link_reaches_the_app_that_is_open() {
        let f = std::env::temp_dir().join(format!("tripview-door-{}", std::process::id())); std::fs::create_dir_all(&f).unwrap();
        assert!(!super::hand_over(&f, "tripview://share/a")); super::listen(&f); assert!(super::hand_over(&f, "tripview://share/x/f/a/b.json"));
        let l = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async { tokio::time::timeout(std::time::Duration::from_secs(5), super::comes()).await.unwrap() });
        assert!(matches!(l, super::Comes::Link(l) if l == "tripview://share/x/f/a/b.json")); std::fs::remove_dir_all(f).unwrap();
    }
    #[test]
    fn shared_files_come_in_their_order() {
        let f = std::env::temp_dir().join(format!("tripview-shared-{}", std::process::id()));
        for (at, name) in [("10", "c.pdf"), ("0", "a.pdf"), ("2", "b.eml")] { std::fs::create_dir_all(f.join(at)).unwrap(); std::fs::write(f.join(at).join(name), "x").unwrap() }
        let names: Vec<_> = super::files(&f).iter().map(|p| p.file_name().unwrap().to_str().unwrap().to_string()).collect();
        assert_eq!(names, ["a.pdf", "b.eml", "c.pdf"]); std::fs::remove_dir_all(f).unwrap();
    }
}
