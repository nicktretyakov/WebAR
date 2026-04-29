// src/core/mod.rs
pub mod types;

pub use types::*;

pub trait MarkerDetector: Send + Sync {
    fn detect(&self, frame: &FrameData) -> Vec<DetectedMarker>;
    fn update_intrinsics(&self, intrinsics: CameraIntrinsics);   // ← &self вместо &mut self
    fn reset(&self);
}