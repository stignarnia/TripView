#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(target_os = "android"))]
fn main() {
    use gpui::*;
    gpui_platform::application().with_assets(gpui_trips::Icons).run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| if cx.windows().is_empty() { cx.quit() }).detach();
        // Portable: everything is kept in the folder above the program that has the data, or beside the program. Nothing goes in the user's home.
        let exe = std::env::current_exe().expect("the program's own path");
        let home = exe.ancestors().skip(1).find(|f| f.join("data/tripview.db").exists()).or(exe.parent()).expect("a folder").to_path_buf();
        // TRIPVIEW_DATA: another folder, to try things without touching the real one.
        let data = std::env::var_os("TRIPVIEW_DATA").map(Into::into).unwrap_or_else(|| home.join("data"));
        let cache = Some(home.join("cache/tiles"));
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
