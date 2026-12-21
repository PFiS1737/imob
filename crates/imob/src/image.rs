use std::io::Cursor;

use anyhow::Result;
use image::{DynamicImage, ImageFormat, ImageReader, RgbaImage};

pub fn decode_image(file_buf: &[u8]) -> Result<RgbaImage> {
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

pub fn encode_image(image: RgbaImage, format: ImageFormat) -> Result<Vec<u8>> {
    let mut out = Vec::new();

    DynamicImage::ImageRgba8(image).write_to(&mut Cursor::new(&mut out), format)?;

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
