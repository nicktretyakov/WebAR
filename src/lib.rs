// src/lib.rs
#![allow(dead_code)]

use wasm_bindgen::prelude::*;
use std::sync::Arc;
use parking_lot::RwLock;
use once_cell::sync::Lazy;

mod core;
mod cv;
mod render;
mod threading;
mod binding;

// Public exports
pub use crate::core::{DetectedMarker, CameraIntrinsics, FrameData};
pub use crate::cv::detector::aruco_simd::ArUcoSimdDetector;
pub use crate::render::wgpu_manager::WgpuARRenderer;
pub use crate::binding::api::WebARProductionApp;

// ====================== GLOBAL STATE ======================
static GLOBAL_STATE: Lazy<Arc<RwLock<AppState>>> = Lazy::new(|| {
    Arc::new(RwLock::new(AppState::new()))
});

struct AppState {
    detector: Option<Arc<dyn core::MarkerDetector + Send + Sync>>,
    renderer: Option<Arc<RwLock<WgpuARRenderer>>>,
    worker_pool: Option<Arc<threading::CVWorkerPool>>,
    initialized: bool,
}

impl AppState {
    fn new() -> Self {
        Self {
            detector: None,
            renderer: None,
            worker_pool: None,
            initialized: false,
        }
    }
}

// ====================== WASM START ======================

#[wasm_bindgen(start)]
pub fn wasm_start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    web_sys::console::log_1(&"🚀 WebAR Rust Production Engine started".into());
    Ok(())
}

// ====================== MAIN API ======================

#[wasm_bindgen]
pub struct WebARApp;

#[wasm_bindgen]
impl WebARApp {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self { Self }

    #[wasm_bindgen]
    pub async fn initialize(
        &self,
        canvas: web_sys::HtmlCanvasElement,
        video_width: u32,
        video_height: u32,
    ) -> Result<(), JsValue> {
        binding::api::WebARProductionApp::initialize_static(canvas, video_width, video_height).await
    }

    #[wasm_bindgen]
    pub fn process_frame(&self, rgba: Vec<u8>, width: u32, height: u32) -> JsValue {
        binding::api::WebARProductionApp::process_frame_static(rgba, width, height)
    }

    #[wasm_bindgen]
    pub fn render(&self, delta_time: f32) {
        binding::api::WebARProductionApp::render_static(delta_time);
    }
}