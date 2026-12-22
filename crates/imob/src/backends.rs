mod gilbert;
mod shuffle;

use anyhow::Result;
use image::RgbaImage;

pub use self::{gilbert::*, shuffle::*};
use crate::types::TransformMode;

pub trait TransformBackend {
    fn prepare(&mut self, width: u32, height: u32) -> Result<()>;

    fn transform(&self, image: RgbaImage, mode: TransformMode) -> Result<RgbaImage>;
}
