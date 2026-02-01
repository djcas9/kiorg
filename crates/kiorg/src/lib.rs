pub mod app;
pub mod config;
#[cfg(not(target_arch = "wasm32"))]
pub mod font;
pub mod input;
pub mod models;
pub mod open_wrap;
pub mod plugins;
pub mod startup_error;
pub mod theme;
pub mod ui;
pub mod utils;
pub mod visit_history;

pub use app::Kiorg;
use eframe::wasm_bindgen::{self, prelude::*};
use eframe::web_sys; // Use eframe's re-export

use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Response, window};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    #[wasm_bindgen]
    pub async fn start(&self, canvas_id: &str) -> Result<(), JsValue> {
        console_error_panic_hook::set_once();

        let font_bytes = load_web_font().await;

        let document = web_sys::window().unwrap().document().unwrap();
        let canvas = document
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str("Canvas not found"))?
            .dyn_into::<web_sys::HtmlCanvasElement>()?;

        self.runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    let app = Kiorg::new(cc, None, None, Some(font_bytes.clone()))
                        .expect("Failed to init app");
                    Ok(Box::new(app))
                }),
            )
            .await
    }
}

async fn load_web_font() -> Vec<u8> {
    let window = web_sys::window().expect("no global window instance found");
    let resp_value =
        wasm_bindgen_futures::JsFuture::from(window.fetch_with_str("/assets/fonts/font.ttf"))
            .await
            .expect("fetch failed");

    let resp: web_sys::Response = resp_value.dyn_into().expect("result not a Response");

    let array_buffer_value = wasm_bindgen_futures::JsFuture::from(
        resp.array_buffer().expect("could not get array_buffer"),
    )
    .await
    .expect("array_buffer promise failed");

    js_sys::Uint8Array::new(&array_buffer_value).to_vec()
}
