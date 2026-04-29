// src/binding/api.rs
use wasm_bindgen::prelude::*;
use std::sync::Arc;
use parking_lot::RwLock;

use crate::{GLOBAL_STATE, AppState};
use crate::core::{CameraIntrinsics, FrameData};
use crate::cv::detector::aruco_simd::ArUcoSimdDetector;
use crate::render::wgpu_manager::WgpuARRenderer;
use crate::threading::{CVWorkerPool, CVTask};

#[wasm_bindgen]
pub struct WebARProductionApp;

#[wasm_bindgen]
impl WebARProductionApp {
    pub async fn initialize_static(
        canvas: web_sys::HtmlCanvasElement,
        video_width: u32,
        video_height: u32,
    ) -> Result<(), JsValue> {
        let mut state = GLOBAL_STATE.write();

        if state.initialized {
            return Err(JsValue::from_str("WebAR already initialized"));
        }

        let detector = Arc::new(ArUcoSimdDetector::new()) 
            as Arc<dyn crate::core::MarkerDetector + Send + Sync>;

        // Теперь работает, потому что update_intrinsics принимает &self
        detector.update_intrinsics(CameraIntrinsics {
            fx: 850.0,
            fy: 850.0,
            cx: video_width as f32 / 2.0,
            cy: video_height as f32 / 2.0,
            width: video_width,
            height: video_height,
        });

        let worker_pool = Arc::new(CVWorkerPool::new(4));
        let renderer = Arc::new(RwLock::new(WgpuARRenderer::new(canvas).await?));

        state.detector = Some(detector);
        state.worker_pool = Some(worker_pool);
        state.renderer = Some(renderer);
        state.initialized = true;

        web_sys::console::log_1(&"✅ WebAR Production Engine initialized (SOLID + Rayon + wgpu)".into());
        Ok(())
    }

    pub fn process_frame_static(rgba: Vec<u8>, width: u32, height: u32) -> JsValue {
        let state = GLOBAL_STATE.read();
        if !state.initialized {
            return JsValue::NULL;
        }

        let frame = FrameData {
            data: rgba,
            width,
            height,
            timestamp: js_sys::Date::now(),
        };

        if let Some(pool) = &state.worker_pool {
            pool.submit(CVTask::Detect(frame));
        }

        JsValue::NULL
    }

    pub fn render_static(delta_time: f32) {
        let state = GLOBAL_STATE.read();
        if let Some(r) = &state.renderer {
            r.write().render(delta_time);
        }
    }
}