//! Mount Fuji at dusk. Paint the distant shore first so the lake can sample
//! the finished landscape, then drop the gate into the shallow foreground.

use super::{Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

const INK: Rgb = (28, 27, 55);

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let channel = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t) as u8;
    (channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

pub(super) fn draw(canvas: &mut Canvas, seed: u64, mode: &Mode, growth_step: usize, tick: u64) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    if w == 0 || h == 0 {
        return;
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let shore = h * 2 / 3;
    let (light, snow) = match mode {
        Mode::Winter => (
            [
                (26, 28, 74),
                (83, 106, 175),
                (166, 230, 238),
                (235, 255, 255),
            ],
            0.53,
        ),
        Mode::Autumn => (
            [
                (90, 51, 107),
                (223, 87, 94),
                (255, 187, 83),
                (255, 246, 184),
            ],
            0.27,
        ),
        Mode::Blossom => (
            [
                (85, 68, 153),
                (226, 126, 181),
                (255, 184, 176),
                (255, 240, 222),
            ],
            0.38,
        ),
        _ => (
            [
                (52, 59, 129),
                (158, 125, 196),
                (255, 166, 115),
                (255, 244, 191),
            ],
            0.35,
        ),
    };
    let [zenith, _, _, sun] = light;
    let sun_x = w * 48 / 100;
    let radius = (w / 16).min(h / 8).max(1);
    draw_sky(canvas, shore, sun_x, radius, light, &mut rng);
    draw_ridges(canvas, shore, light, snow, growth_step, &mut rng);

    // Reflect the mountain across the lake and the gate across its own feet.
    let water = mix(zenith, (46, 96, 162), 0.54);
    let phase = (tick % 120) as f32 * std::f32::consts::TAU / 120.0;
    reflections(canvas, shore, sun_x, radius, sun, water, phase);
    let gate_size = (w * 36 / 100).min(h * 3 / 4);
    if gate_size >= 9 {
        torii(canvas, w * 21 / 100, h * 79 / 100, gate_size, phase);
    }
}

fn draw_sky(
    canvas: &mut Canvas,
    shore: i32,
    sun_x: i32,
    radius: i32,
    light: [Rgb; 4],
    rng: &mut StdRng,
) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let [zenith, sky, glow, sun] = light;
    let sun_y = h * 23 / 100;
    // Stepped ramps give solid horizontal bands even in truecolour.
    for y in 0..shore {
        let t = (y * 14 / shore) as f32 / 14.0;
        let color = if t < 0.4 {
            mix(zenith, sky, t / 0.4)
        } else if t < 0.7 {
            mix(sky, glow, (t - 0.4) / 0.3)
        } else {
            mix(glow, sun, (t - 0.7) / 0.3)
        };
        for x in 0..w {
            let pixel =
                if y < shore / 3 && rng.random_ratio(1, 160) && (x - sun_x).abs() > radius + 1 {
                    mix(sky, sun, 0.6)
                } else {
                    color
                };
            canvas.set(x, y, pixel);
        }
    }
    for dy in -radius..=radius {
        let half = ((radius * radius + radius / 2 - dy * dy) as f32).sqrt() as i32;
        for dx in -half..=half {
            canvas.set(sun_x + dx, sun_y + dy, sun);
        }
    }

    // Thin cloud banks catch light along their lower edge.
    for _ in 0..8 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(shore * 4 / 10..=shore * 3 / 4);
        let len = rng.random_range(w / 18..=w / 6);
        for dx in -len..=len {
            let edge = (dx * 2 + len / 2).abs() as f32 / len.max(1) as f32;
            let top = y - ((1.0 - edge).max(0.0).sqrt() * h as f32 / 22.0).round() as i32;
            for row in top..=y {
                if row != y && (x + dx - sun_x).abs() <= radius {
                    continue;
                }
                canvas.set(
                    x + dx,
                    row,
                    mix(sky, glow, if row == y { 0.83 } else { 0.57 }),
                );
            }
        }
    }
}

fn draw_ridges(
    canvas: &mut Canvas,
    shore: i32,
    light: [Rgb; 4],
    snow: f32,
    growth_step: usize,
    rng: &mut StdRng,
) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let [zenith, sky, glow, sun] = light;
    // The ridges widen down the slope. A fixed ray from the summit has
    // constant u, so the snow fingers and rock faces follow the same folds.
    let cx = w * 68 / 100;
    let mountain_h = (h / 2).min(w / 3) * (growth_step.min(4) as i32 + 1) / 5;
    let shadow = mix(INK, sky, 0.36);
    let granite = mix(zenith, sky, 0.46);
    let ice = mix(sun, (255, 255, 255), 0.5);
    for row in 0..mountain_h {
        let t = row as f32 / mountain_h as f32;
        let half = w as f32 * (0.034 + 0.42 * t.powf(1.55));
        for dx in -(half as i32)..=half as i32 {
            let u = dx as f32 / half;
            let ridge = (u * 16.0).sin() + 0.5 * (u * 31.0).cos();
            let lit = u + ridge * 0.42 < -0.02;
            let color = match (t < snow + ridge * 0.088, lit) {
                (true, true) => ice,
                (true, false) => mix(sky, ice, 0.46),
                (false, true) if ridge < -0.65 => mix(granite, glow, 0.39),
                (false, true) => granite,
                (false, false) => shadow,
            };
            canvas.set(cx + dx, shore - mountain_h + row, color);
        }
    }

    // Overlap three ridgelines, fading into the haze with distance.
    for (i, color) in [mix(sky, glow, 0.32), granite, mix(INK, zenith, 0.35)]
        .into_iter()
        .enumerate()
    {
        let phase = rng.random::<f32>() * std::f32::consts::TAU;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let wave = (u * 18.0 + phase).sin() + (u * 35.0 - phase).cos() * 0.45;
            let elevation = (2.0 - i as f32) * 0.056 + (u - 0.49).abs() * 0.22 + wave * 0.026;
            let rise = (elevation * h as f32).round() as i32 + rng.random_range(0..=1);
            for y in shore - rise.max(1)..shore {
                canvas.set(x, y, color);
            }
        }
    }
}

fn reflections(
    canvas: &mut Canvas,
    shore: i32,
    sun_x: i32,
    radius: i32,
    sun: Rgb,
    water: Rgb,
    phase: f32,
) {
    for y in shore..canvas.height as i32 {
        let depth = y - shore;
        let ripple = (y as f32 * 2.3 + phase).sin();
        for x in 0..canvas.width as i32 {
            let wave = (x as f32 * 0.64 + y as f32 * 3.9 - phase * 2.0).sin();
            let dx = ((wave + ripple) * 1.8).round() as i32;
            let source = canvas
                .get(
                    (x + dx).clamp(0, canvas.width as i32 - 1),
                    shore - 1 - depth * 3 / 2,
                )
                .unwrap_or(water);
            let pixel = if (x + dx - sun_x).abs() <= radius && wave + ripple > 0.25 {
                mix(sun, water, if wave > 0.75 { 0.10 } else { 0.46 })
            } else {
                mix(source, water, if wave > 0.80 { 0.8 } else { 0.54 })
            };
            canvas.set(x, y, pixel);
        }
    }
}

fn torii(canvas: &mut Canvas, cx: i32, base: i32, size: i32, phase: f32) {
    let red = (202, 53, 49);
    let bright = (255, 118, 63);
    let dark = (112, 34, 57);
    let half = size / 2;
    let top = base - size * 2 / 3;
    let beam = (size / 13).max(1);
    let post = (size / 9).max(1);
    for side in [-1, 1] {
        for y in top..=base {
            let center = cx + side * (size / 4 + (y - top) / 13);
            for dx in 0..post {
                let color = if y > base - beam * 2 {
                    INK
                } else if dx == post - 1 {
                    bright
                } else if dx == 0 {
                    dark
                } else {
                    red
                };
                canvas.set(center + dx - post / 2, y, color);
            }
        }
    }

    for x in -half..=half {
        let curve = ((x as f32 / half as f32).powi(4) * beam as f32).round() as i32;
        for y in -beam..=beam {
            let color = if y < 0 {
                INK
            } else if y == 0 {
                bright
            } else {
                red
            };
            if y < 0 || x.abs() < half - y {
                canvas.set(cx + x, top - curve + y, color);
            }
        }
        if x.abs() < half - beam * 2 {
            for dy in 0..beam {
                canvas.set(
                    cx + x,
                    top + beam * 4 + dy,
                    if dy == 0 { bright } else { red },
                );
            }
        }
        if x.abs() <= beam / 2 {
            for dy in beam + 1..beam * 4 {
                canvas.set(cx + x, top + dy, if x == 0 { (250, 188, 81) } else { INK });
            }
        }
    }
    for y in base + 1..canvas.height as i32 {
        let offset = ((y as f32 * 2.1 + phase).sin() * 1.7).round() as i32;
        for x in cx - half..=cx + half {
            if let Some(color) = canvas.get(x, 2 * base - y) {
                if [red, bright, dark, INK].contains(&color) {
                    canvas.set(x + offset, y, mix(color, INK, 0.54));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_water_moves_after_growth() {
        let frame = |tick| {
            let mut canvas = Canvas::new(80, 42);
            draw(&mut canvas, 42, &Mode::Standard, 4, tick);
            canvas.pixels
        };
        let still = frame(0);
        let ripple = frame(8);
        let shore = 80 * (42 * 2 / 3);
        assert_eq!(still[..shore], ripple[..shore]);
        assert_ne!(still[shore..], ripple[shore..]);
        assert_eq!(still, frame(120));
    }
}
