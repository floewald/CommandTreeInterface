//! Split leaves seen face-on, tilted around the point where the stalk meets the blade.
use super::{Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

pub(super) fn draw(canvas: &mut Canvas, rim: i32, seed: u64, mode: &Mode, growth_step: usize) {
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
            (11, 51, 57),
            (12, 97, 78),
            (35, 155, 94),
            (102, 202, 97),
            (210, 233, 123),
        ],
    };
    let mut rng = StdRng::seed_from_u64(seed);
    let center = (canvas.width / 2) as f32;
    let scale = (rim as f32).min(center * 1.1) * (0.52 + growth_step.min(4) as f32 * 0.12);
    // Petiole attachment, blade length and tilt. The lower leaves grow in front.
    let leaves = [
        (-0.11, 0.82, 0.41, -0.51),
        (0.23, 0.71, 0.43, 0.71),
        (-0.44, 0.59, 0.47, -0.93),
        (0.35, 0.44, 0.44, 0.43),
        (-0.12, 0.48, 0.44, -0.22),
    ];
    for (dx, dy, len, angle) in leaves.into_iter().take(growth_step.saturating_add(1)) {
        let x = center + (dx + rng.random_range(-0.04..0.04)) * scale;
        let rise = (dy + rng.random_range(-0.03..0.03)) * scale;
        let len = (len + rng.random_range(-0.025..0.025)) * scale;
        let tilt = angle + rng.random_range(-0.19..0.19);
        // A shallow parabolic arch bends down at the attachment.
        let steps = (rise * 3.0).ceil() as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let px = (center + (0.17 + 0.83 * t) * (x - center)).round() as i32;
            let py = rim - (rise * t * (2.3 - 1.3 * t)).round().max(1.0) as i32;
            canvas.set(px - 1, py, greens[0]);
            canvas.set(px, py, greens[2]);
        }
        blade(canvas, rim, (x, rim as f32 - rise), len, tilt, &greens);
    }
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
            let slit = d > 0.16 && gap < d * 0.46;
            let hole = (d - 0.095).abs() < 0.039 && gap < 0.18;
            if along > -0.12 && (slit || hole) {
                continue;
            }
            let shade = if d * len < 0.42 || (v - top) * len < 0.68 {
                4
            } else {
                1 + (u > 0.0) as usize + (v < 0.13 || band < 0.2) as usize
            };
            canvas.set(x - 1, y, greens[0]);
            canvas.set(x, y, greens[shade]);
        }
    }
}
