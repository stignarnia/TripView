#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(target_os = "android"))]
fn main() {
    use gpui::*;
    gpui_platform::application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| if cx.windows().is_empty() { cx.quit() }).detach();
        let cache = std::env::home_dir().map(|h| h.join(".cache/tripview/tiles"));
        gpui_trips::open(WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(440.), px(860.)), cx)),
            titlebar: Some(TitlebarOptions { title: Some("TripView map test".into()), ..Default::default() }),
            window_decorations: Some(WindowDecorations::Server),
            ..Default::default()
        }, cache, cx);
    });
}
