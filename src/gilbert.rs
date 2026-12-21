use anyhow::Result;

use crate::{transform::get_size, vec2::Vec2};

// Ref. https://github.com/jakubcerveny/gilbert/blob/master/gilbert2d.py

pub fn gilbert_curve(width: u32, height: u32) -> Result<Vec<Vec2>> {
    let total = get_size(width, height)?;

    let mut out = Vec::with_capacity(total);

    if width >= height {
        generate2d(
            &mut out,
            Vec2::new(0, 0),
            Vec2::new(width as i64, 0),
            Vec2::new(0, height as i64),
        );
    } else {
        generate2d(
            &mut out,
            Vec2::new(0, 0),
            Vec2::new(0, height as i64),
            Vec2::new(width as i64, 0),
        );
    }

    Ok(out)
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
