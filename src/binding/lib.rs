use wasm_bindgen::prelude::*;
use crate::core::*;
use crate::cv::ArUcoDetector;
use std::sync::OnceLock;

static DETECTOR: OnceLock<Arc<dyn MarkerDetector + Send + Sync>> = OnceLock::new();

#[wasm_bindgen]
pub async fn init_ar() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    DETECTOR.set(Arc::new(ArUcoDetector::new())).map_err(|_| JsValue::from_str("Already init"))?;
    Ok(())
}

#[wasm_bindgen]
pub fn process_frame(rgba: Vec<u8>, width: u32, height: u32) -> JsValue {
    if let Some(detector) = DETECTOR.get() {
        let markers = detector.detect(&rgba, width, height);
        serde_wasm_bindgen::to_value(&markers).unwrap()
    } else {
        JsValue::NULL
    }
}

// Экспорт Wgpu контекста + возможность передачи external texture из JS WebGPU
#[wasm_bindgen]
pub struct ARRenderer {
    ctx: WgpuARContext,
}

#[wasm_bindgen]
impl ARRenderer {
    #[wasm_bindgen(constructor)]
    pub async fn new(canvas: web_sys::HtmlCanvasElement) -> Result<ARRenderer, JsValue> {
        let ctx = WgpuARContext::new(canvas).await?;
        Ok(ARRenderer { ctx })
    }

    pub fn render(&self, markers_json: JsValue) {
        let markers: Vec<DetectedMarker> = serde_wasm_bindgen::from_value(markers_json).unwrap();
        self.ctx.render(&markers);
    }
}