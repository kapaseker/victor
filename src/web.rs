use crate::model::Scenario;
use crate::ui::{Assets, Victor, register_fonts};
use gpui_kit::{
    web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
    *,
};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::*;

thread_local! {
    static APP: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
    static PREVIEW: RefCell<Option<(AsyncWindowContext, Entity<Victor>)>> = const { RefCell::new(None) };
}

#[wasm_bindgen]
pub fn ready() -> bool {
    PREVIEW.with_borrow(Option::is_some)
}

fn update_preview(
    f: impl FnOnce(&mut Victor, &mut Window, &mut Context<Victor>),
) -> Result<(), JsError> {
    PREVIEW.with_borrow_mut(|slot| {
        let (window, view) = slot.as_mut().ok_or_else(|| JsError::new("预览尚未启动"))?;
        window
            .update(|w, cx| view.update(cx, |v, cx| f(v, w, cx)))
            .map_err(|e| JsError::new(&e.to_string()))
    })
}

#[wasm_bindgen]
pub fn scenarios() -> Vec<String> {
    Scenario::ALL
        .iter()
        .map(|(_, _, label)| label.to_string())
        .collect()
}

#[wasm_bindgen]
pub fn scenario_groups() -> Vec<String> {
    Scenario::ALL
        .iter()
        .map(|(_, group, _)| group.to_string())
        .collect()
}

#[wasm_bindgen]
pub fn select_scenario(index: usize) -> Result<(), JsError> {
    let (scenario, _, _) = *Scenario::ALL
        .get(index)
        .ok_or_else(|| JsError::new("未知场景"))?;
    update_preview(|v, w, cx| v.scenario(scenario, w, cx))
}

#[wasm_bindgen]
pub fn set_simulation(running: bool) -> Result<(), JsError> {
    update_preview(|v, _, cx| v.set_simulation(running, cx))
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
                let view = cx.new(|cx| Victor::prototype(window, cx));
                PREVIEW.with_borrow_mut(|slot| *slot = Some((window.to_async(cx), view.clone())));
                view
            })
            .expect("open GPUI browser preview");
        });
    APP.with_borrow_mut(|slot| *slot = Some(app));
}
