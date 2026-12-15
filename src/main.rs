use gpui_kit::{AppContext, Bounds, WindowBounds, WindowOptions, point, px, size};
use victor::ui::{Assets, Victor};

fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        victor::ui::register_fonts(cx);
        gpui_kit::init(cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(80.), px(60.)),
                    size(px(1280.), px(820.)),
                ))),
                window_min_size: Some(size(px(1000.), px(680.))),
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("Victor · 视频下载工作台".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Victor::new(window, cx)),
        )
        .expect("open Victor window");
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
