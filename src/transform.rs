use std::f64::consts::SQRT_5;

use anyhow::{Result, anyhow, ensure};
use clap::ValueEnum;
use image::RgbaImage;

use crate::vec2::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TransformMode {
    #[value(aliases = ["enc", "e"])]
    Encrypt,
    #[value(aliases = ["dec", "d"])]
    Decrypt,
}

const GOLDEN_RATIO_OFFSET: f64 = (SQRT_5 - 1.) / 2.;

pub fn get_size(width: u32, height: u32) -> Result<usize> {
    let total = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| anyhow!("Pixel overflow: {width}x{height}"))?;

    ensure!(
        total > 0 && total <= u32::MAX as usize,
        "Pixel overflow: {width}x{height}"
    );

    Ok(total)
}

pub fn get_offset(
    width: u32,
    height: u32,
    offset: Option<usize>,
    ratio: Option<f64>,
) -> Result<usize> {
    let total = get_size(width, height)?;

    let offset = if let Some(offset) = offset {
        ensure!(
            offset <= total,
            "Offset must be less than total pixels ({total})."
        );
        offset
    } else {
        let ratio = ratio.unwrap_or(GOLDEN_RATIO_OFFSET);
        (ratio * total as f64).round() as usize
    };

    Ok(offset)
}

pub fn transform_rgba(
    curve: &[Vec2],
    src: RgbaImage,
    offset: usize,
    mode: TransformMode,
) -> Result<RgbaImage> {
    let (width, height) = src.dimensions();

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
