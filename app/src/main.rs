#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(target_os = "android"))]
fn main() {
    use gpui::*;
    gpui_platform::application().with_assets(gpui_trips::Icons).run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| if cx.windows().is_empty() { cx.quit() }).detach();
        // TRIPVIEW_DATA: another folder, to try things without touching the real one.
        let data = std::env::var_os("TRIPVIEW_DATA").map(Into::into).or_else(|| std::env::home_dir().map(|h| h.join(".local/share/tripview"))).expect("a home folder");
        let cache = std::env::home_dir().map(|h| h.join(".cache/tripview/tiles"));
        gpui_trips::open(WindowOptions {
            // Wayland finds the icon by this name: see linux/tripview.desktop.
            app_id: Some("tripview".into()),
            window_bounds: Some(WindowBounds::centered(None, size(px(1280.), px(860.)), cx)),
            titlebar: Some(TitlebarOptions { title: Some("TripView".into()), appears_transparent: true, ..Default::default() }),
            window_decorations: Some(WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Transparent,
            window_min_size: Some(size(px(420.), px(560.))),
            ..Default::default()
        }, data, cache, cx);
    });
}
