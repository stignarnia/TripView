//! Looks for the secret of another device (`connect.rs`) with the camera. On the PC the webcam, whose picture is on the page; on the phone a window of its own (`Scan.java`).
//! No picture is kept, and none leaves the device.

/// The camera goes off when this goes.
#[cfg(target_os = "linux")]
pub struct Eye { stop: std::sync::Arc<std::sync::atomic::AtomicBool> }
#[cfg(target_os = "linux")]
impl Drop for Eye { fn drop(&mut self) { self.stop.store(true, std::sync::atomic::Ordering::Relaxed) } }
/// What the webcam sees, blue, green, red and opacity for each point, as in a mirror; and the secret, once it is in it.
#[cfg(target_os = "linux")]
pub enum Seen { Picture(image::RgbaImage), Secret(String), Failed(String) }

#[cfg(target_os = "linux")]
pub fn look(on: impl Fn(Seen) + Send + 'static) -> Eye {
    use std::sync::{Arc, atomic::{AtomicBool, Ordering::Relaxed}};
    let stop = Arc::new(AtomicBool::new(false)); let eye = Eye { stop: stop.clone() };
    std::thread::spawn(move || if let Err(e) = see(&stop, &on) { if !stop.load(Relaxed) { on(Seen::Failed(e.to_string())) } });
    eye
}
/// No other system has one here yet.
#[cfg(target_os = "linux")]
fn see(stop: &std::sync::atomic::AtomicBool, on: &impl Fn(Seen)) -> anyhow::Result<()> {
    use anyhow::{Context, bail};
    use v4l::{Device, FourCC, buffer::Type, capability::Flags, io::{mmap::Stream, traits::CaptureStream}, video::Capture};
    // A webcam has several devices, and some see only warmth or tell only about the others. The first that gives colours is it.
    const PLAIN: &[u8; 4] = b"YUYV"; const PACKED: &[u8; 4] = b"MJPG";
    let mut found = None;
    for n in v4l::context::enum_devices() {
        let Ok(d) = Device::with_path(n.path()) else { continue };
        if !d.query_caps().is_ok_and(|c| c.capabilities.contains(Flags::VIDEO_CAPTURE)) { continue }
        let kinds: Vec<FourCC> = d.enum_formats().unwrap_or_default().into_iter().map(|f| f.fourcc).collect();
        if let Some(k) = [PLAIN, PACKED].into_iter().find(|k| kinds.iter().any(|f| f.repr == **k)) { found = Some((n.index(), d, FourCC::new(k))); if n.index() == 0 { break } }
    }
    let (_, d, kind) = found.context("no camera")?;
    let mut f = d.format()?; (f.width, f.height, f.fourcc) = (640, 480, kind);
    let f = d.set_format(&f)?; let (w, h) = (f.width as usize, f.height as usize);
    if f.fourcc != kind || w == 0 || h == 0 { bail!("the camera gives {}", f.fourcc) }
    let line = (f.stride as usize).max(w * 2);
    let mut s = Stream::with_buffers(&d, Type::VideoCapture, 4)?;
    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        let (b, about) = s.next()?;
        let (grey, colours) = if &kind.repr == PLAIN {
            if b.len() < line * h { continue }
            let at = |x: usize, y: usize| b[y * line + x * 2];
            let part = |x: usize, y: usize, i: usize| b[y * line + (x / 2) * 4 + i] as f32 - 128.;
            let grey: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
            let p = image::RgbaImage::from_fn(w as u32, h as u32, |x, y| { let (x, y) = (w - 1 - x as usize, y as usize); let (l, u, v) = (at(x, y) as f32, part(x, y, 1), part(x, y, 3)); image::Rgba([(l + 1.772 * u) as u8, (l - 0.344 * u - 0.714 * v) as u8, (l + 1.402 * v) as u8, 255]) });
            (grey, p)
        } else {
            // The first ones may be cut short.
            let Ok(p) = image::load_from_memory_with_format(&b[..(about.bytesused as usize).min(b.len())], image::ImageFormat::Jpeg) else { continue };
            let mut c = image::imageops::flip_horizontal(&p.to_rgba8()); for x in c.pixels_mut() { x.0.swap(0, 2) }
            (p.to_luma8().into_raw(), c)
        };
        let secret = crate::codes::secret(colours.width(), colours.height(), &grey);
        on(Seen::Picture(colours));
        if let Some(t) = secret { on(Seen::Secret(t)); return Ok(()) }
    }
    Ok(())
}

/// The window with the camera, on the phone. None: it was closed, or the user did not allow the camera.
#[cfg(target_os = "android")]
static WAITS: std::sync::Mutex<Option<tokio::sync::oneshot::Sender<Option<String>>>> = std::sync::Mutex::new(None);
/// What starts the camera is only there from Android 9 on. Before that the key is pasted.
#[cfg(target_os = "android")]
pub fn can_scan() -> bool { android_activity::AndroidApp::sdk_version() >= 28 }
#[cfg(not(target_os = "android"))]
pub fn can_scan() -> bool { true }
#[cfg(target_os = "android")]
pub async fn scan(title: &str) -> Option<String> {
    use gpui_mobile::android::jni::{activity, find_app_class, with_env};
    use jni::{jni_sig, jni_str};
    let (to, from) = tokio::sync::oneshot::channel();
    *WAITS.lock().unwrap() = Some(to);
    let opened = with_env(|env| {
        let class = find_app_class(env, "xyz.stignarnia.tripview.Scan")?;
        let activity = activity(env)?;
        let title = env.new_string(title).map_err(|e| e.to_string())?;
        env.call_static_method(&class, jni_str!("open"), jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)V"), &[(&activity).into(), (&title).into()]).map(|_| ()).map_err(|e| { env.exception_clear(); e.to_string() })
    });
    match opened { Ok(()) => from.await.ok().flatten(), Err(e) => { log::error!("the camera: {e}"); None } }
}
/// One picture, in shades of grey. True: the secret is in it, and the window can close.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "system" fn Java_xyz_stignarnia_tripview_Scan_nativeRead<'l>(mut env: jni::EnvUnowned<'l>, _class: jni::objects::JClass<'l>, all: jni::objects::JByteArray<'l>, wide: i32, high: i32) -> jni::sys::jboolean {
    let found = env.with_env(|env| -> jni::errors::Result<Option<String>> { let b: Vec<u8> = env.convert_byte_array(&all)?; Ok(crate::codes::secret(wide as u32, high as u32, &b)) }).resolve::<jni::errors::LogErrorAndDefault>();
    let Some(t) = found else { return false };
    if let Some(w) = WAITS.lock().unwrap().take() { let _ = w.send(Some(t)); }
    true
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
extern "system" fn Java_xyz_stignarnia_tripview_Scan_nativeClosed(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) { if let Some(w) = WAITS.lock().unwrap().take() { let _ = w.send(None); } }
