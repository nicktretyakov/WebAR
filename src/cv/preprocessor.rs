use std::simd::prelude::*;

pub fn preprocess_frame_simd(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let len = (width * height) as usize;
    let mut gray = Vec::with_capacity(len);

    // Используем portable SIMD
    let chunks = rgba.chunks_exact(16 * 4); // 16 пикселей за раз

    for chunk in chunks {
        let pixels = u8x64::from_slice(chunk); // 64 байта = 16 RGBA пикселей
        let r = pixels.rotate_elements_left::<0>(); // упрощённо
        let g = pixels.rotate_elements_left::<1>();
        let b = pixels.rotate_elements_left::<2>();

        let gray_vec = (r * Simd::splat(77) +
                        g * Simd::splat(150) +
                        b * Simd::splat(29)) >> Simd::splat(8);

        gray.extend_from_slice(bytemuck::cast_slice(&gray_vec.to_array()));
    }

    // Обработка остатка
    gray
}