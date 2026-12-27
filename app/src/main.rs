#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(target_os = "android"))]
fn main() {
    use gpui::*;
    // `gpui-trips mcp`: no window, only answers for an assistant on this computer.
    if std::env::args().nth(1).as_deref() == Some("mcp") { return gpui_trips::mcp::serve(&folders().1) }
    // `gpui-trips widget [top-left]`: only a card on the desktop.
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("widget") {
        let place = std::env::args().nth(2).unwrap_or_default();
        return gpui_platform::application().with_assets(gpui_trips::Icons).run(move |cx: &mut App| gpui_trips::widget::open(folders().1, &place, cx));
    }
    // `gpui-trips round`: what the app does by itself, once, while it is closed. The card starts it.
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("round") {
        return gpui_platform::application().with_assets(gpui_trips::Icons).run(|cx: &mut App| { let (home, data) = folders(); gpui_trips::widget::round(data, Some(home.join("cache/tiles")), cx) });
    }
    gpui_platform::application().with_assets(gpui_trips::Icons).run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| if cx.windows().is_empty() { cx.quit() }).detach();
        let (home, data) = folders();
        let cache = Some(home.join("cache/tiles"));
        // TRIP_SIZE=420x900: to see it as narrow as on a phone.
        let room = std::env::var("TRIP_SIZE").ok().and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((1280., 860.));
        gpui_trips::open(WindowOptions {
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

/// Portable: everything is kept in the folder above the program that has the data, or beside the program. Nothing goes in the user's home.
#[cfg(not(target_os = "android"))]
fn folders() -> (std::path::PathBuf, std::path::PathBuf) {
    let exe = std::env::current_exe().expect("the program's own path");
    let home = exe.ancestors().skip(1).find(|f| f.join("data/tripview.db").exists()).or(exe.parent()).expect("a folder").to_path_buf();
    // TRIPVIEW_DATA: another folder, to try things without touching the real one.
    let data = std::env::var_os("TRIPVIEW_DATA").map(Into::into).unwrap_or_else(|| home.join("data"));
    (home, data)
}
