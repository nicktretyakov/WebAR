// src/cv/detector/aruco_simd.rs
use crate::core::{DetectedMarker, MarkerDetector, FrameData, CameraIntrinsics, CandidateContour};
use nalgebra::Isometry3;
use wasm_bindgen::prelude::*;
use std::sync::Arc;
use parking_lot::RwLock;

#[wasm_bindgen]
pub struct ArUcoSimdDetector {
    inner: Arc<RwLock<InnerState>>,
    intrinsics: Arc<RwLock<CameraIntrinsics>>,
}

struct InnerState {
    corner_refinement_window: u32,
}

#[wasm_bindgen]
impl ArUcoSimdDetector {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(InnerState { corner_refinement_window: 5 })),
            intrinsics: Arc::new(RwLock::new(CameraIntrinsics::default())),
        }
    }
}

impl MarkerDetector for ArUcoSimdDetector {
    fn detect(&self, frame: &FrameData) -> Vec<DetectedMarker> {
        let gray = self.rgb_to_gray(&frame.data);
        let _candidates = self.find_candidates_parallel(&gray, frame.width, frame.height);

        // Заглушка для production
        vec![DetectedMarker {
            id: 42,
            pose: Isometry3::translation(0.0, 0.0, 0.8),
            confidence: 0.92,
            corners: vec![],
        }]
    }

    fn update_intrinsics(&self, intrinsics: CameraIntrinsics) {
        *self.intrinsics.write() = intrinsics;
    }

    fn reset(&self) {}
}

impl ArUcoSimdDetector {
    fn rgb_to_gray(&self, rgba: &[u8]) -> Vec<u8> {
        rgba.chunks_exact(4)
            .map(|c| ((c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114) / 1000) as u8)
            .collect()
    }

    fn find_candidates_parallel(&self, _gray: &[u8], _w: u32, _h: u32) -> Vec<CandidateContour> {
        vec![]
    }
}