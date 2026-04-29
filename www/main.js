import init, { init_ar, process_frame, ARRenderer } from '../pkg/webar_rust_pro.js';

async function main() {
    await init();
    await init_ar();

    const video = document.createElement('video');
    video.srcObject = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" } });
    await video.play();

    const canvas = document.getElementById('webgpu-canvas');
    const renderer = await new ARRenderer(canvas);

    // Web Worker для тяжёлой обработки кадров (чтобы не блокировать main thread)
    const worker = new Worker(new URL('./cv_worker.js', import.meta.url));

    function loop() {
        // Захват кадра → RGBA → отправка в Worker или напрямую в Rust
        // Rust возвращает позы → обновление Three.js объектов или wgpu uniform'ов
        requestAnimationFrame(loop);
    }

    // Дополнительно: deviceorientation + sensor_fusion в Rust
    window.addEventListener('deviceorientation', e => {
        // передача в Rust для fusion с visual odometry
    });

    loop();
}