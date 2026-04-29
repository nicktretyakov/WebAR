use nalgebra::{Isometry3, Point3, UnitQuaternion};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub trait MarkerDetector: Send + Sync {
    fn detect(&self, rgba_data: &[u8], width: u32, height: u32) -> Vec<DetectedMarker>;
    fn get_camera_intrinsics(&self) -> CameraIntrinsics;
}

#[derive(Serialize, Debug)]
pub struct DetectedMarker {
    pub id: u32,
    pub pose: Isometry3<f32>,        // rotation + translation
    pub confidence: f32,
    pub corners: Vec<Point3<f32>>,
}

pub struct CameraIntrinsics {
    pub fx: f32, fy: f32,
    pub cx: f32, cy: f32,
    pub width: u32,
    pub height: u32,
}