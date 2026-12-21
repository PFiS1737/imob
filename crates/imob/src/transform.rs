use std::f64::consts::SQRT_5;

use anyhow::{Result, anyhow, ensure};
use image::{ImageFormat, RgbaImage};

use crate::{
    gilbert::gilbert_curve,
    image::{decode_image, encode_image},
    vec2::Vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformMode {
    Encrypt,
    Decrypt,
}

#[derive(Debug, Clone, Copy)]
pub struct TransformOptions {
    pub mode: TransformMode,
    pub format: ImageFormat,
    pub ratio: Option<f64>,
    pub offset: Option<u32>,
}

pub fn transform(file_buf: &[u8], options: TransformOptions) -> Result<(Vec<u8>, u32)> {
    let image = decode_image(file_buf)?;

    let (width, height) = image.dimensions();
    let size = check_size(width, height)?;
    let offset = get_offset(size, options.offset, options.ratio)?;
    let curve = gilbert_curve(width, height)?;

    let image = transform_rgba(&curve, image, offset, options.mode)?;

    let buffer = encode_image(image, options.format)?;

    Ok((buffer, offset))
}

fn transform_rgba(
    curve: &[Vec2],
    src: RgbaImage,
    offset: u32,
    mode: TransformMode,
) -> Result<RgbaImage> {
    let (width, height) = src.dimensions();
    let offset = offset as usize;

    let mut out = RgbaImage::new(width, height);

    let len = curve.len();
    for i in 0..len {
        let (src_coord, out_coord) = match mode {
            TransformMode::Encrypt => (curve[i], curve[(i + offset) % len]),
            TransformMode::Decrypt => (curve[(i + offset) % len], curve[i]),
        };

        let pixel = src.get_pixel(src_coord.x as u32, src_coord.y as u32);

        out.put_pixel(out_coord.x as u32, out_coord.y as u32, *pixel);
    }

    Ok(out)
}

fn check_size(width: u32, height: u32) -> Result<u32> {
    let size = width
        .checked_mul(height)
        .ok_or_else(|| anyhow!("Pixel overflow: {width}x{height}"))?;

    Ok(size)
}

const GOLDEN_RATIO_OFFSET: f64 = (SQRT_5 - 1.) / 2.;

fn get_offset(size: u32, offset: Option<u32>, ratio: Option<f64>) -> Result<u32> {
    let offset = if let Some(offset) = offset {
        ensure!(
            offset < size,
            "Offset must be less than total pixels ({size})."
        );
        offset
    } else {
        let ratio = ratio.unwrap_or(GOLDEN_RATIO_OFFSET);
        (ratio * size as f64).round() as u32
    };

    Ok(offset)
}
