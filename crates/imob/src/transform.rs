use anyhow::Result;
use image::ImageFormat;

use crate::{
    backends::TransformBackend,
    image::{decode_image, encode_image},
    types::TransformMode,
};

pub fn transform<T: TransformBackend + ?Sized>(
    file_buf: &[u8],
    mode: TransformMode,
    format: ImageFormat,
    backend: &mut T,
) -> Result<Vec<u8>> {
    let image = decode_image(file_buf)?;
    let (width, height) = image.dimensions();
    backend.prepare(width, height)?;
    let image = backend.transform(image, mode)?;
    let buffer = encode_image(image, format)?;
    Ok(buffer)
}
