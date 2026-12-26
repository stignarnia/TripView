mod airlines;
mod card;
mod planes;
mod stats;
mod data;
mod dav;
mod edit;
mod frame;
mod fly;
mod icons;
mod live;
mod motion;
mod sync;
mod two;
mod ui;
mod taps;
mod track;
mod text;
mod words;
use gpui::{prelude::*, *};
use std::path::PathBuf;
use ui::App_;

pub use icons::Icons;

/// `data` is the folder that holds the user's records and files.
pub fn open(options: WindowOptions, data: PathBuf, cache: Option<PathBuf>, cx: &mut App) {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().expect("runtime");
    let handle = runtime.handle().clone();
    std::mem::forget(runtime); // lives as long as the process
    cx.open_window(options, move |window, cx| cx.new(|cx| App_::new(data, cache, handle, window, cx))).detach();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_mobile::android::jni;
    android_logger::init_once(android_logger::Config::default()
        .with_max_level(log::LevelFilter::Info).with_tag("gpui-trips"));
    jni::install_panic_hook();
    let cache = app.internal_data_path().map(|p| p.join("tiles"));
    let data = app.internal_data_path().unwrap_or_default().join("data");
    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else { return log::error!("no platform") };
    Application::with_platform(shared.into_rc()).with_assets(Icons).run(|cx: &mut App| open(WindowOptions::default(), data, cache, cx));
}
