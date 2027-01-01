#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(target_os = "android"))]
fn main() {
    use gpui::*;
    // `TRIP_GUEST=file`: a shared trip, as those it was sent to see it.
    if let Some(f) = std::env::var_os("TRIP_GUEST") { std::fs::read(f).map_err(anyhow::Error::from).and_then(tripview::guest::begin).expect("a shared trip") }
    let link = std::env::args().nth(1).filter(|a| a.starts_with(tripview::SCHEME)).or_else(|| std::env::var("TRIP_FOLLOW").ok());
    #[cfg(target_os = "linux")]
    {
        // It is open already: that one gets the link.
        if link.as_ref().is_some_and(|l| tripview::door::hand_over(&folders().1, l)) { return }
        tripview::door::listen(&folders().1);
    }
    if let Some(l) = link { tripview::door::opened(l) }
    gpui_platform::application().with_assets(tripview::Icons).run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| if cx.windows().is_empty() { cx.quit() }).detach();
        let (home, data) = folders();
        let cache = Some(home.join("cache/tiles"));
        // TRIP_SIZE=420x900: to see it as narrow as on a phone.
        let room = std::env::var("TRIP_SIZE").ok().and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((1280., 860.));
        tripview::open(WindowOptions {
            // Wayland finds the icon by this name: see linux/tripview.desktop.
            app_id: Some("tripview".into()),
            window_bounds: Some(WindowBounds::centered(None, size(px(room.0), px(room.1)), cx)),
            titlebar: Some(TitlebarOptions { title: Some("TripView".into()), appears_transparent: true, ..Default::default() }),
            window_decorations: Some(WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Transparent,
            window_min_size: Some(size(px(420.), px(560.))),
            ..Default::default()
        }, data, cache, cx);
    });
}

/// Where the program lies. Of an AppImage it is the file itself: what is in it can only be read, in a folder that is gone once it closes.
#[cfg(not(target_os = "android"))]
fn program() -> std::path::PathBuf {
    let exe = std::env::current_exe().expect("the program's own path");
    // Whatever another AppImage starts inherits these two from it.
    let inside = std::env::var_os("APPDIR").is_some_and(|d| std::fs::canonicalize(d).is_ok_and(|d| exe.starts_with(d)));
    std::env::var_os("APPIMAGE").filter(|_| inside).map(Into::into).unwrap_or(exe)
}

/// Portable: everything is kept in the folder above the program that has the data, or beside the program. Nothing goes in the user's home.
#[cfg(not(target_os = "android"))]
fn folders() -> (std::path::PathBuf, std::path::PathBuf) {
    let exe = program();
    let home = exe.ancestors().skip(1).find(|f| f.join("data/tripview.db").exists()).or(exe.parent()).expect("a folder").to_path_buf();
    // TRIPVIEW_DATA: another folder, to try things without touching the real one.
    let data = std::env::var_os("TRIPVIEW_DATA").map(Into::into).unwrap_or_else(|| home.join("data"));
    (home, data)
}
