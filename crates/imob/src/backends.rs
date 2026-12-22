mod gilbert;

use anyhow::Result;
use image::RgbaImage;

pub use crate::backends::gilbert::*;
use crate::types::TransformMode;

pub trait TransformBackend {
    fn prepare(&mut self, width: u32, height: u32) -> Result<()>;

    fn transform(&self, image: RgbaImage, mode: TransformMode) -> Result<RgbaImage>;
}
