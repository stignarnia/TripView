mod fly;
mod motion;
mod two;
mod ui;
mod taps;
use gpui::{prelude::*, *};
use std::path::PathBuf;
use ui::App_;

pub(crate) struct Stop { pub time: &'static str,  pub name: &'static str,  pub kind: &'static str,  pub at: (f64, f64),  pub bearing: f32 }
pub(crate) struct Trip { pub city: &'static str,  pub dates: &'static str,  pub codes: (&'static str, &'static str),  pub home: (f64, f64),  pub view: (f64, f64, f64),  pub stops: &'static [Stop] }
const fn stop(time: &'static str, name: &'static str, kind: &'static str, lon: f64, lat: f64, bearing: f32) -> Stop { Stop { time, name, kind, at: (lon, lat), bearing } }

/// Invented trips to real places.
pub(crate) static TRIPS: [Trip; 3] = [
    Trip { city: "Lisbon", dates: "12 – 16 Mar", codes: ("MXP", "LIS"), home: (8.7231, 45.6301), view: (-9.163, 38.722, 11.4), stops: &[
        stop("11:35", "Lisbon Airport", "Flight XX 101 lands", -9.1286, 38.7700, 20.),
        stop("13:00", "Rossio Square", "Hotel check-in", -9.1393, 38.7139, -20.),
        stop("15:30", "Castelo de São Jorge", "Visit", -9.1335, 38.7139, 30.),
        stop("17:30", "Belém Tower", "Visit", -9.2160, 38.6916, 0.),
        stop("20:30", "Time Out Market", "Dinner", -9.1459, 38.7069, 15.),
    ] },
    Trip { city: "Tokyo", dates: "3 – 17 Apr", codes: ("FCO", "HND"), home: (12.2389, 41.8003), view: (139.745, 35.655, 10.7), stops: &[
        stop("10:50", "Haneda Airport", "Flight XX 220 lands", 139.7860, 35.5494, 40.),
        stop("13:00", "Shinjuku", "Hotel check-in", 139.6950, 35.6896, 30.),
        stop("16:00", "Shibuya Crossing", "Walk", 139.7005, 35.6595, -30.),
        stop("18:00", "Tokyo Tower", "Visit", 139.7454, 35.6586, 20.),
        stop("20:00", "Sensō-ji", "Dinner in Asakusa", 139.7967, 35.7148, 0.),
    ] },
    Trip { city: "New York", dates: "20 – 28 Jun", codes: ("MXP", "JFK"), home: (8.7231, 45.6301), view: (-73.925, 40.715, 10.4), stops: &[
        stop("13:05", "JFK Airport", "Flight XX 604 lands", -73.7822, 40.6437, 0.),
        stop("15:30", "Bryant Park", "Hotel check-in", -73.9832, 40.7536, 29.),
        stop("17:00", "Empire State Building", "Visit", -73.9857, 40.7484, 29.),
        stop("19:00", "Brooklyn Bridge", "Walk", -73.9969, 40.7061, -40.),
        stop("21:00", "Times Square", "Theatre", -73.9855, 40.7580, 29.),
    ] },
];

pub fn open(options: WindowOptions, cache: Option<PathBuf>, cx: &mut App) {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().expect("runtime");
    let handle = runtime.handle().clone();
    std::mem::forget(runtime); // lives as long as the process
    cx.open_window(options, move |_, cx| cx.new(|cx| App_::new(cache, handle, cx))).detach();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_mobile::android::jni;
    android_logger::init_once(android_logger::Config::default()
        .with_max_level(log::LevelFilter::Info).with_tag("gpui-trips"));
    jni::install_panic_hook();
    let cache = app.internal_data_path().map(|p| p.join("tiles"));
    let _platform = jni::init_platform(&app);
    let Some(shared) = jni::shared_platform() else { return log::error!("no platform") };
    Application::with_platform(shared.into_rc()).run(|cx: &mut App| open(WindowOptions::default(), cache, cx));
}
