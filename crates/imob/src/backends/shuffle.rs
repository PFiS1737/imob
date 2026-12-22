use anyhow::{Context as _, Result, anyhow, ensure};
use image::{GenericImage as _, GenericImageView as _, Rgba, RgbaImage};

use crate::{backends::TransformBackend, types::TransformMode};

// NOTE: Ref. https://miosleet.github.io/img-shuffler/

struct ShuffleContext {
    width: u32,
    height: u32,
    padded_width: u32,
    padded_height: u32,
    blocks_x: usize,
    mapping: Vec<usize>,
}

pub struct Shuffle {
    password: String,
    block_size: u32,
    context: Option<ShuffleContext>,
}

impl Shuffle {
    pub fn new(password: String, block_size: Option<u32>) -> Self {
        Self {
            password,
            block_size: block_size.unwrap_or(8),
            context: None,
        }
    }
}

impl TransformBackend for Shuffle {
    fn prepare(&mut self, width: u32, height: u32) -> Result<()> {
        if self
            .context
            .as_ref()
            .is_some_and(|ctx| ctx.width == width && ctx.height == height)
        {
            return Ok(());
        }

        ensure!(width > 0 && height > 0, "empty image");

        ensure!(self.block_size > 0, "block_size must be greater than zero");

        let blocks_x = width.div_ceil(self.block_size);
        let blocks_y = height.div_ceil(self.block_size);

        let padded_width = blocks_x
            .checked_mul(self.block_size)
            .with_context(|| anyhow!("padded width overflow: {blocks_x}x{}", self.block_size))?;

        let padded_height = blocks_y
            .checked_mul(self.block_size)
            .with_context(|| anyhow!("padded height overflow: {blocks_y}x{}", self.block_size))?;

        let block_count = (blocks_x as usize)
            .checked_mul(blocks_y as usize)
            .with_context(|| anyhow!("block count overflow: {blocks_x}x{blocks_y}"))?;

        self.context = Some(ShuffleContext {
            width,
            height,
            padded_width,
            padded_height,
            blocks_x: blocks_x as usize,
            mapping: shuffled_mapping(block_count, &self.password),
        });

        Ok(())
    }

    fn transform(&self, image: RgbaImage, mode: TransformMode) -> Result<RgbaImage> {
        let ctx = self
            .context
            .as_ref()
            .with_context(|| anyhow!("context not prepared"))?;

        ensure!(
            image.dimensions() == (ctx.width, ctx.height),
            "image dimensions differ from prepared context"
        );

        let mut padded =
            RgbaImage::from_pixel(ctx.padded_width, ctx.padded_height, Rgba([0, 0, 0, 255]));

        padded.copy_from(&image, 0, 0)?;

        let size = self.block_size as usize;

        let mut output = RgbaImage::new(ctx.padded_width, ctx.padded_height);

        for (i, &mapped) in ctx.mapping.iter().enumerate() {
            let (source, target) = match mode {
                TransformMode::Encrypt => (i, mapped),
                TransformMode::Decrypt => (mapped, i),
            };

            let source_x = (source % ctx.blocks_x * size) as u32;
            let source_y = (source / ctx.blocks_x * size) as u32;

            let target_x = (target % ctx.blocks_x * size) as u32;
            let target_y = (target / ctx.blocks_x * size) as u32;

            output.copy_from(
                &*padded.view(source_x, source_y, self.block_size, self.block_size),
                target_x,
                target_y,
            )?;
        }

        Ok(output)
    }
}

fn shuffled_mapping(length: usize, password: &str) -> Vec<usize> {
    let seed = cyrb128(password);
    let mut rng = Sfc32::new(seed);

    let mut mapping: Vec<usize> = (0..length).collect();

    for i in (1..length).rev() {
        let j = (rng.next() as f64 / 4_294_967_296.0 * (i + 1) as f64) as usize;

        mapping.swap(i, j);
    }

    mapping
}

fn cyrb128(value: &str) -> [u32; 4] {
    let mut h1 = 1779033703_u32;
    let mut h2 = 3144134277_u32;
    let mut h3 = 1013904242_u32;
    let mut h4 = 2773480762_u32;

    for unit in value.encode_utf16() {
        let k = unit as u32;

        h1 = h2 ^ (h1 ^ k).wrapping_mul(597399067);
        h2 = h3 ^ (h2 ^ k).wrapping_mul(2869860233);
        h3 = h4 ^ (h3 ^ k).wrapping_mul(951274213);
        h4 = h1 ^ (h4 ^ k).wrapping_mul(2716044179);
    }

    h1 = (h3 ^ (h1 >> 18)).wrapping_mul(597399067);
    h2 = (h4 ^ (h2 >> 22)).wrapping_mul(2869860233);
    h3 = (h1 ^ (h3 >> 17)).wrapping_mul(951274213);
    h4 = (h2 ^ (h4 >> 19)).wrapping_mul(2716044179);

    [h1, h2, h3, h4]
}

struct Sfc32 {
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

impl Sfc32 {
    fn new([a, b, c, d]: [u32; 4]) -> Self {
        Self { a, b, c, d }
    }

    fn next(&mut self) -> u32 {
        let t = self.a.wrapping_add(self.b).wrapping_add(self.d);

        self.d = self.d.wrapping_add(1);
        self.a = self.b ^ (self.b >> 9);
        self.b = self.c.wrapping_add(self.c << 3);
        self.c = self.c.rotate_left(21).wrapping_add(t);

        t
    }
}
