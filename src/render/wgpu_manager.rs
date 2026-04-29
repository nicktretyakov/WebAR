// src/render/wgpu_manager.rs
use wasm_bindgen::prelude::*;

pub struct WgpuARRenderer;

impl WgpuARRenderer {
    pub async fn new(_canvas: web_sys::HtmlCanvasElement) -> Result<Self, JsValue> {
        Ok(Self)
    }

    pub fn render(&mut self, _delta_time: f32) {}
    pub fn resize(&mut self, _width: u32, _height: u32) {}
}