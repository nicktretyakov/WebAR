// src/core/types.rs
use nalgebra::Isometry3;
use serde::Serialize;

#[derive(Serialize, Debug, Clone)]
pub struct DetectedMarker {
    pub id: u32,
    pub pose: Isometry3<f32>,
    pub confidence: f32,
    pub corners: Vec<nalgebra::Point3<f32>>,
}

#[derive(Debug, Clone)]
pub struct CameraIntrinsics {
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
    pub width: u32,
    pub height: u32,
}

impl Default for CameraIntrinsics {
    fn default() -> Self {
        Self {
            fx: 800.0, fy: 800.0, cx: 640.0, cy: 360.0,
            width: 1280, height: 720,
        }
    }
}

#[derive(Debug)]
pub struct FrameData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub timestamp: f64,
}

#[derive(Debug, Clone)]
pub struct CandidateContour {
    pub corners: [nalgebra::Point2<f32>; 4],
    pub area: f32,
    pub confidence: f32,
}