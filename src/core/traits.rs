use nalgebra::Isometry3;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub trait MarkerDetector: Send + Sync + 'static {
    fn detect(&self, frame: &FrameData) -> Vec<DetectedMarker>;
    fn update_intrinsics(&mut self, intrinsics: CameraIntrinsics);
    fn reset(&mut self);
}

#[wasm_bindgen]
pub trait ARRenderer: Send + Sync {
    fn render(&mut self, markers: &[DetectedMarker], delta_time: f32);
    fn resize(&mut self, width: u32, height: u32);
    fn set_camera_texture(&mut self, texture_id: u32); // external texture
}

pub struct FrameData {
    pub data: Vec<u8>,        // RGBA
    pub width: u32,
    pub height: u32,
    pub timestamp: f64,
}