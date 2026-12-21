use std::{io::Cursor, path::Path};

use anyhow::Result;
use image::{DynamicImage, ImageFormat, ImageReader, RgbaImage};

pub fn decode_image(file_buf: Vec<u8>) -> Result<RgbaImage> {
    let img = ImageReader::new(Cursor::new(file_buf))
        .with_guessed_format()?
        .decode()?;

    if is_16bit(&img) {
        eprintln!(
            "warning: 16-bit image downgraded to 8-bit (format: {:?})",
            img.color()
        );
    }

    Ok(img.to_rgba8())
}

pub fn encode_png(img: RgbaImage, save_path: &Path) -> Result<Vec<u8>> {
    let mut out = Vec::new();

    DynamicImage::ImageRgba8(img).write_to(
        &mut Cursor::new(&mut out),
        ImageFormat::from_path(save_path)?,
    )?;

    Ok(out)
}

fn is_16bit(img: &DynamicImage) -> bool {
    matches!(
        img,
        DynamicImage::ImageLuma16(_)
            | DynamicImage::ImageLumaA16(_)
            | DynamicImage::ImageRgb16(_)
            | DynamicImage::ImageRgba16(_)
    )
}
