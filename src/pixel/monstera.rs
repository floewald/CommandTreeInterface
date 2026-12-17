//! Split leaves seen face-on, tilted around the point where the stalk meets the blade.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

pub(super) fn draw(canvas: &mut Canvas, seed: u64, mode: &Mode, growth_step: usize, tick: u64) {
    let greens = match mode {
        Mode::Autumn => [
            (83, 39, 62),
            (161, 52, 45),
            (222, 92, 48),
            (255, 159, 49),
            (255, 217, 115),
        ],
        Mode::Blossom => [
            (81, 34, 79),
            (159, 54, 100),
            (222, 85, 136),
            (255, 152, 163),
            (255, 214, 174),
        ],
        Mode::Winter => [
            (29, 55, 87),
            (57, 110, 142),
            (95, 169, 191),
            (172, 221, 225),
            (233, 255, 247),
        ],
        _ => [
            (19, 53, 51),
            (30, 88, 53),
            (72, 137, 57),
            (143, 184, 59),
            (214, 228, 104),
        ],
    };
    let mut rng = StdRng::seed_from_u64(seed);
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let center = w * 46 / 100;
    let rim = h * 69 / 100;
    let scale = (w as f32 * 0.52).min(h as f32 * 0.90) * (0.56 + 0.11 * growth_step.min(4) as f32);
    window(canvas, &mut rng, tick);
    planter(canvas, center, rim);

    // High heart-shaped blade catches most of the sun. The smaller blades
    // tilt outward to clear the long petioles below the window.
    for (dx, dy, len, angle) in [
        (0.25, 0.53, 0.50, 0.14),
        (-0.23, 0.46, 0.43, -0.65),
        (0.56, 0.21, 0.31, 0.86),
        (-0.48, 0.18, 0.29, -1.07),
        (0.0, 0.31, 0.31, -0.22),
    ]
    .into_iter()
    .take(growth_step + 1)
    {
        let x = center as f32 + (dx + rng.random_range(-0.027..0.027)) * scale;
        let rise = (dy + rng.random_range(-0.033..0.033)) * scale;
        let len = (len + rng.random_range(-0.02..0.02)) * scale;
        let tilt = angle + rng.random_range(-0.10..0.10);
        let steps = (scale * 1.6) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let px = (center as f32 + (0.13 + 0.87 * t) * (x - center as f32)).round() as i32;
            let py = rim - (rise * t * (2.14 - 1.14 * t)).round() as i32;
            canvas.set(px - 1, py, greens[0]);
            canvas.set(px, py, greens[2]);
        }
        blade(canvas, rim, (x, rim as f32 - rise), len, tilt, &greens);
    }
}

fn window(c: &mut Canvas, rng: &mut StdRng, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let sill = h * 80 / 100;
    let frame = w * 68 / 100;
    c.gradient(0, sill, (195, 163, 137), (246, 206, 151));
    // Parallel shafts of light from the blinds run across the wall.
    for y in 0..sill {
        for x in 0..frame {
            let stripe = (x * 3 + 4 * y) % (h / 2);
            let col = c.get(x, y).unwrap();
            let strength = if stripe < h / 5 { 0.47 } else { 0.08 };
            c.set(x, y, mix(col, (255, 249, 207), strength));
        }
    }
    for x in frame..w {
        let glass = mix(
            (161, 211, 213),
            (255, 237, 182),
            (x - frame) as f32 / (w - frame) as f32,
        );
        c.rect(x, 0, x, sill, glass);
    }
    for _ in 0..w / 3 {
        let x = rng.random_range(frame..w);
        let y = rng.random_range(0..sill);
        let r = rng.random_range(2..=h / 4);
        let light = if x < w * 9 / 10 {
            (255, 255, 209)
        } else {
            (146, 189, 129)
        };
        c.glow((x, y), (r, r), light, 0.63);
    }
    c.rect(frame - h / 10, 0, frame, sill, (255, 245, 206));
    c.rect(frame - h / 10, 0, frame - h / 12, sill, (160, 109, 77));
    c.rect(frame, 0, frame + 1, sill, (187, 150, 106));
    c.line(frame, sill / 2, w, sill / 2, (255, 251, 218));
    c.rect(0, sill - 1, w, sill, (130, 79, 56));
    c.gradient(sill + 1, h - 1, (253, 193, 118), (167, 88, 54));
    for _ in 0..w / 2 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(sill + 1..h);
        let col = mix(c.get(x, y).unwrap(), (255, 224, 145), 0.38);
        c.line(x, y, x + rng.random_range(1..w / 5), y, col);
    }
    c.glow((w * 8 / 10, sill), (w / 3, h / 2), (255, 255, 214), 0.80);
    for _ in 0..w / 9 {
        let x = rng.random_range(0..w);
        let y = (rng.random_range(0..sill) + (tick / 5 % sill as u64) as i32) % sill;
        c.set(x, y, (255, 255, 225));
    }
}

fn planter(c: &mut Canvas, x: i32, rim: i32) {
    let (w, h) = (c.width as i32, c.height as i32);
    let foot = h * 91 / 100;
    let r = (h / 5).min(w / 8);
    c.oval(x - r, foot, 2 * r, h / 19, (151, 83, 56));
    c.oval(x - r / 2, foot, r + r / 2, h / 28, (94, 55, 46));
    for y in (rim..=foot).rev() {
        let half = r - (y - rim) / 5;
        for dx in -half..=half {
            let u = dx as f32 / half as f32;
            let bright = 1. - (u - 0.64).abs() * 0.61;
            let mut col = mix((114, 56, 41), (255, 230, 161), bright);
            if dx % 3 == 0 {
                col = mix(col, (155, 85, 54), 0.24);
            }
            if y >= foot - 1 || y == rim + 2 {
                col = mix(col, (85, 41, 38), 0.44);
            }
            c.set(x + dx, y - (u * u * h as f32 / 28.).round() as i32, col);
        }
    }
    c.oval(x, rim, r + 1, h / 17, (248, 182, 117));
    c.oval(x, rim - 1, r + 1, h / 20, (255, 225, 172));
    c.oval(x, rim - 1, r - 1, h / 26, (87, 59, 46));
}

fn blade(
    canvas: &mut Canvas,
    rim: i32,
    (cx, cy): (f32, f32),
    len: f32,
    tilt: f32,
    greens: &[Rgb; 5],
) {
    let (sin, cos) = tilt.sin_cos();
    let radius = len.ceil() as i32;
    for y in (cy as i32 - radius).max(0)..=(cy as i32 + radius).min(rim - 1) {
        for x in (cx as i32 - radius..=cx as i32 + radius).rev() {
            // Rotate back into leaf coordinates. v points down the midrib.
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let u = (dx * cos - dy * sin) / len;
            let v = (dx * sin + dy * cos) / len;
            let d = u.abs();
            if d > 0.46 {
                continue;
            }
            // The heart contour has two elliptical lobes and a tapered tip.
            let top = 0.11 - 0.3 * (1.0 - ((d - 0.22) / 0.24).powi(2)).sqrt();
            let bottom = 0.11 + 0.74 * (1.0 - d / 0.46).powf(0.58);
            if v < top || v > bottom {
                continue;
            }
            // Fan the splits and veins toward the tip. Leave a narrow strip
            // of tissue between the interior holes and the open slits.
            let along = v - 0.72 * d + 0.48 * d * d + 0.09 * u;
            let band = (along * 4.0 + 0.56).rem_euclid(1.0);
            let gap = (band - 0.5).abs();
            let slit = d > 0.16 && gap < (d - 0.09) * 0.73;
            let hole = (d - 0.095).abs() < 0.039 && gap < 0.18;
            if along > -0.12 && (slit || hole) {
                continue;
            }
            let shade = if d * len < 0.42 || (v - top) * len < 0.68 || (band < 0.08 && u > 0.) {
                4
            } else {
                1 + (u > 0.0) as usize + (v < 0.13 || band < 0.2) as usize
            };
            canvas.set(x - 1, y, greens[0]);
            let reflection = if u > 0. && band > 0.68 { 0.30 } else { 0.0 };
            canvas.set(x, y, mix(greens[shade], greens[4], reflection));
        }
    }
}
