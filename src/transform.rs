use std::f64::consts::SQRT_5;

use anyhow::{Result, anyhow, ensure};
use clap::ValueEnum;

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
    source: &[u8],
    curve: &[u32],
    offset: usize,
    mode: TransformMode,
) -> Result<Vec<u8>> {
    let total = curve.len();

    let mut output = vec![0_u8; source.len()];

    // Encrypt: source[curve[i]] -> output[curve[i + offset]].
    // Decrypt: source[curve[i + offset]] -> output[curve[i]].
    for i in 0..total {
        let source_pixel = curve[match mode {
            TransformMode::Encrypt => i,
            TransformMode::Decrypt => (i + offset) % total,
        }] as usize
            * 4;

        let target_pixel = curve[match mode {
            TransformMode::Encrypt => (i + offset) % total,
            TransformMode::Decrypt => i,
        }] as usize
            * 4;

        output[target_pixel..target_pixel + 4]
            .copy_from_slice(&source[source_pixel..source_pixel + 4]);
    }

    Ok(output)
}
