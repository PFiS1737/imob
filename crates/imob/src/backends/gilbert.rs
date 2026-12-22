use std::f64::consts::SQRT_5;

use anyhow::{Context as _, Result, anyhow, ensure};
use image::RgbaImage;

use crate::{backends::TransformBackend, types::TransformMode, vec2::Vec2};

// NOTE: Ref. https://github.com/jakubcerveny/gilbert/blob/master/gilbert2d.py
//            https://xfqtphx.netlify.app/

const GOLDEN_RATIO_OFFSET: f64 = (SQRT_5 - 1.) / 2.;

struct GilbertContext {
    width: u32,
    height: u32,
    offset: usize,
    curve: Vec<Vec2>,
}

pub enum GilbertOffset {
    Ratio(f64),
    Pixels(usize),
}

impl Default for GilbertOffset {
    fn default() -> Self {
        Self::Ratio(GOLDEN_RATIO_OFFSET)
    }
}

pub struct Gilbert {
    context: Option<GilbertContext>,
    offset: GilbertOffset,
}

impl Gilbert {
    pub fn new(offset: Option<GilbertOffset>) -> Self {
        Self {
            context: None,
            offset: offset.unwrap_or_default(),
        }
    }
}

impl TransformBackend for Gilbert {
    fn prepare(&mut self, width: u32, height: u32) -> Result<()> {
        if self
            .context
            .as_ref()
            .is_some_and(|ctx| ctx.width == width && ctx.height == height)
        {
            return Ok(());
        }

        ensure!(width > 0 && height > 0, "empty image");

        let count = width
            .checked_mul(height)
            .with_context(|| anyhow!("pixel count overflow: {width}x{height}"))?
            as usize;

        let offset = match self.offset {
            GilbertOffset::Ratio(ratio) => {
                ensure!(
                    ratio.is_finite() && (0.0..1.0).contains(&ratio),
                    "ratio must be between 0 (inclusive) and 1 (exclusive): {ratio}"
                );
                (ratio * count as f64).round() as usize
            },
            GilbertOffset::Pixels(pixels) => {
                ensure!(
                    pixels < count,
                    "offset must be less than the number of pixels: {pixels} >= {count}"
                );
                pixels
            },
        };

        self.context = Some(GilbertContext {
            width,
            height,
            offset,
            curve: gilbert_curve(count, width as i64, height as i64),
        });

        Ok(())
    }

    fn transform(&self, image: RgbaImage, mode: TransformMode) -> Result<RgbaImage> {
        let GilbertContext {
            width,
            height,
            offset,
            curve,
        } = self
            .context
            .as_ref()
            .with_context(|| anyhow!("context not prepared"))?;

        ensure!(
            image.dimensions() == (*width, *height),
            "image dimensions differ from prepared context"
        );

        let mut out = RgbaImage::new(*width, *height);

        let len = curve.len();
        for i in 0..len {
            let (src_coord, out_coord) = match mode {
                TransformMode::Encrypt => (curve[i], curve[(i + offset) % len]),
                TransformMode::Decrypt => (curve[(i + offset) % len], curve[i]),
            };

            let pixel = image.get_pixel(src_coord.x as u32, src_coord.y as u32);

            out.put_pixel(out_coord.x as u32, out_coord.y as u32, *pixel);
        }

        Ok(out)
    }
}

fn gilbert_curve(length: usize, width: i64, height: i64) -> Vec<Vec2> {
    let mut curve = Vec::with_capacity(length);

    if width >= height {
        generate2d(
            &mut curve,
            Vec2::new(0, 0),
            Vec2::new(width, 0),
            Vec2::new(0, height),
        );
    } else {
        generate2d(
            &mut curve,
            Vec2::new(0, 0),
            Vec2::new(0, height),
            Vec2::new(width, 0),
        );
    }

    curve
}

fn generate2d(out: &mut Vec<Vec2>, mut p: Vec2, a: Vec2, b: Vec2) {
    let w = a.abs_sum();
    let h = b.abs_sum();

    let da = a.signum();
    let db = b.signum();

    if h == 1 {
        for _ in 0..w {
            out.push(p);
            p += da;
        }
        return;
    }

    if w == 1 {
        for _ in 0..h {
            out.push(p);
            p += db;
        }
        return;
    }

    let mut a2 = a.div_euclid(2);
    let mut b2 = b.div_euclid(2);

    if 2 * w > 3 * h {
        if a2.abs_sum() % 2 != 0 && w > 2 {
            a2 += da;
        }
        generate2d(out, p, a2, b);
        generate2d(out, p + a2, a - a2, b);
    } else {
        if b2.abs_sum() % 2 != 0 && h > 2 {
            b2 += db;
        }
        generate2d(out, p, b2, a2);
        generate2d(out, p + b2, a, b - b2);
        generate2d(out, p + (a - da) + (b2 - db), -b2, -(a - a2));
    }
}
