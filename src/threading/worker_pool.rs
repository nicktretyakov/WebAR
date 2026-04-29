// src/threading/worker_pool.rs
use crate::core::FrameData;

pub enum CVTask {
    Detect(FrameData),
}

pub struct CVWorkerPool {
    pool: rayon::ThreadPool,
}

impl CVWorkerPool {
    pub fn new(num_threads: usize) -> Self {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build()
            .unwrap();

        Self { pool }
    }

    pub fn submit(&self, task: CVTask) {
        self.pool.spawn(move || {
            match task {
                CVTask::Detect(frame) => {
                    web_sys::console::log_1(
                        &format!("CV Worker processed frame {}×{}", frame.width, frame.height).into()
                    );
                }
            }
        });
    }
}