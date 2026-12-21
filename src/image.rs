use std::{io::Cursor, path::Path};

use anyhow::{Result, anyhow};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage};

pub fn decode_image(buffer: &[u8]) -> Result<RgbaImage> {
    let reader = ImageReader::new(Cursor::new(buffer)).with_guessed_format()?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;

    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);

    let rgba = image.to_rgba8();

    Ok(rgba)
}

pub fn encode_png(rgba: Vec<u8>, width: u32, height: u32, save_path: &Path) -> Result<Vec<u8>> {
    let image = RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| anyhow!("Failed to construct RGBA image buffer"))?;

    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image).write_to(&mut output, ImageFormat::from_path(save_path)?)?;

    Ok(output.into_inner())
}
