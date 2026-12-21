use anyhow::Result;

use crate::{transform::get_size, vec2::Vec2};

struct Context<'a> {
    width: u32,
    height: u32,
    coordinates: &'a mut Vec<u32>,
}

/// The returned array maps curve order -> row-major pixel index.
pub fn gilbert_curve(width: u32, height: u32) -> Result<Vec<u32>> {
    let total = get_size(width, height)?;

    let mut coordinates = Vec::with_capacity(total);
    let mut ctx = Context {
        width,
        height,
        coordinates: &mut coordinates,
    };

    if width >= height {
        generate2d(
            Vec2::new(0, 0),
            Vec2::new(width as i64, 0),
            Vec2::new(0, height as i64),
            &mut ctx,
        )?;
    } else {
        generate2d(
            Vec2::new(0, 0),
            Vec2::new(0, height as i64),
            Vec2::new(width as i64, 0),
            &mut ctx,
        )?;
    }

    assert!(
        ctx.coordinates.len() == total,
        "Gilbert Curve coordinate count mismatch: expected {total}, got {}",
        ctx.coordinates.len()
    );

    Ok(coordinates)
}

fn generate2d(pos: Vec2, a: Vec2, b: Vec2, ctx: &mut Context) -> Result<()> {
    let w = a.abs_sum();
    let h = b.abs_sum();
    let da = a.signum();
    let db = b.signum();

    if h == 1 {
        let mut p = pos;
        for _ in 0..w {
            emit(p, ctx);
            p += da;
        }
        return Ok(());
    }

    if w == 1 {
        let mut p = pos;
        for _ in 0..h {
            emit(p, ctx);
            p += db;
        }
        return Ok(());
    }

    // div_euclid matches JavaScript Math.floor for negative odd values.
    let mut a2 = a.div_euclid(2);
    let mut b2 = b.div_euclid(2);

    if 2 * w > 3 * h {
        if a2.abs_sum() % 2 != 0 && w > 2 {
            a2 += da;
        }
        generate2d(pos, a2, b, ctx)?;
        generate2d(pos + a2, a - a2, b, ctx)?;
    } else {
        if b2.abs_sum() % 2 != 0 && h > 2 {
            b2 += db;
        }
        generate2d(pos, b2, a2, ctx)?;
        generate2d(pos + b2, a, b - b2, ctx)?;
        generate2d(pos + (a - da) + (b2 - db), -b2, -(a - a2), ctx)?;
    }

    Ok(())
}

fn emit(pos: Vec2, ctx: &mut Context) {
    assert!(
        pos.x >= 0 && pos.y >= 0 && pos.x < ctx.width as i64 && pos.y < ctx.height as i64,
        "Gilbert Curve generated out-of-bounds coordinate: ({}, {})",
        pos.x,
        pos.y
    );

    ctx.coordinates
        .push((pos.y as u32) * ctx.width + pos.x as u32);
}
