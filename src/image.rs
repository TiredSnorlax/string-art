use std::error::Error;

use image::{GenericImageView, ImageReader};
use macroquad::{
    color::BLACK,
    texture::{FilterMode, Texture2D, draw_texture},
};

pub fn get_residual(path: &str, dim: u32) -> Result<Vec<f32>, Box<dyn Error>> {
    let img = ImageReader::open(path)?.decode()?;

    // Downscale so the smaller of width and height is `dim`.
    let scale = dim as f64 / img.width().min(img.height()) as f64;
    let scaled = img.resize(
        (img.width() as f64 * scale) as u32,
        (img.height() as f64 * scale) as u32,
        image::imageops::FilterType::Lanczos3,
    );

    // Center-crop to a `dim` x `dim` image.
    let crop_x = (scaled.width().saturating_sub(dim)) / 2;
    let crop_y = (scaled.height().saturating_sub(dim)) / 2;
    let cropped = scaled.crop_imm(crop_x, crop_y, dim, dim);

    let grey = cropped.to_luma8();
    let pixels = grey.pixels();

    // this residual is the inverse of the image.
    // higher number means more lines needs to go through it => darker.
    let residual = pixels
        .map(|p| 1. - (p[0] as f32 / 255.0))
        .collect::<Vec<_>>();

    Ok(residual)
}

pub fn apply_mask(buffer: &mut [f32], side: u32) {
    // this will be a float since most dimensions are even numbers
    let center = (side - 1) as f32 / 2.0;
    let radius = side as f32 / 2.0;
    let r2 = radius * radius;

    // just uses distance for the circular mask
    for y in 0..side {
        let dy = y as f32 - center;
        for x in 0..side {
            let dx = x as f32 - center;
            if dx * dx + dy * dy > r2 {
                buffer[(y * side + x) as usize] = 0.0;
            }
        }
    }
}

pub fn load_image(path: &str, dim: u32) -> Vec<f32> {
    let mut residual = get_residual(path, dim).unwrap();
    apply_mask(&mut residual, dim);
    residual
}

/// Convert a residual `Vec<f32>` into a grayscale texture that can be drawn.
/// The residual is the inverse of the image, so residual values (closer to 1.0)
/// are rendered as opaque black; near-zero values are transparent. This is a
/// standalone helper meant for visual debugging and does not touch the main
/// loop's state.
pub fn residual_to_texture(residual: &[f32], dim: usize) -> Texture2D {
    let mut rgba = vec![0u8; dim * dim * 4];
    for (i, &value) in residual.iter().enumerate() {
        let intensity = (value.clamp(0.0, 1.0) * 255.0) as u8;
        rgba[i * 4] = 0; // R
        rgba[i * 4 + 1] = 0; // G
        rgba[i * 4 + 2] = 0; // B
        rgba[i * 4 + 3] = intensity; // A -> dark residual shows as black
    }

    let texture = Texture2D::from_rgba8(dim as u16, dim as u16, &rgba);
    texture.set_filter(FilterMode::Nearest);
    texture
}

/// Displays the residual image using the given texture. This is a build-time
/// toggle for testing: pass `true` to show the residual, `false` to skip it.
/// It only draws to the current render target and mutates no game state.
pub fn draw_residual(texture: &Texture2D, show: bool) {
    if !show {
        return;
    }
    draw_texture(texture, 0.0, 0.0, BLACK);
}
