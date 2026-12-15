use crate::ui::{Assets, Victor, register_fonts};
use gpui_kit::{
    web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
    *,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::prelude::*;

thread_local! {
    static APP: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
    static READY: Cell<bool> = const { Cell::new(false) };
}

#[wasm_bindgen]
pub fn ready() -> bool {
    READY.with(Cell::get)
}

#[wasm_bindgen]
pub fn start() {
    console_error_panic_hook::set_once();
    gpui_kit::platform::web_init();
    log::set_max_level(log::LevelFilter::Warn);
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        false,
        // WebGL2 also works on desktops without a usable WebGPU adapter.
        WebBackendPreference::WebGl,
        CanvasFontFallback::EmojiAndCjk,
    );
    let app = Application::with_platform(Rc::new(platform))
        .with_assets(Assets)
        .run_embedded(|cx| {
            register_fonts(cx);
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| Victor::prototype(window, cx))
            })
            .expect("open GPUI browser preview");
            READY.with(|ready| ready.set(true));
        });
    APP.with_borrow_mut(|slot| *slot = Some(app));
}
