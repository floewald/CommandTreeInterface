//! Autumn dawn on the lake. Frame the peak in maple branches and reflect
//! the far shore before adding the boat and the near torii.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

const INK: Rgb = (35, 25, 50);
const SUN: Rgb = (255, 247, 185);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, growth_step: usize, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let shore = h * 61 / 100;
    let (sky, haze, leaves, snow) = match mode {
        Mode::Winter => ((45, 71, 125), (176, 214, 238), (140, 184, 215), 0.64),
        Mode::Blossom => ((104, 108, 178), (255, 167, 174), (249, 145, 176), 0.42),
        Mode::Autumn => ((93, 68, 124), (255, 146, 69), (251, 153, 29), 0.24),
        _ => ((64, 88, 158), (255, 177, 114), (215, 48, 31), 0.38),
    };
    let sun = (w / 5, shore - h / 7);
    let radius = h / 15;
    c.gradient(0, sun.1, sky, mix(haze, (255, 231, 195), 0.55));
    c.gradient(sun.1, shore, mix(haze, (255, 231, 195), 0.55), haze);
    for _ in 0..12 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(h / 10..sun.1);
        let len = rng.random_range(w / 14..w / 4);
        let col = mix(c.get(x, y).unwrap(), haze, 0.27);
        c.oval(x, y, len / 2, rng.random_range(0..=h / 40), col);
        c.line(x - len, y + 1, x + len / 3, y + 1, mix(col, SUN, 0.26));
    }
    let peak = w * 57 / 100;
    let height = h * (growth_step.min(4) as i32 + 1) * 8 / 100;
    // The snow follows the same gullies as the long violet shadow on the east face.
    for row in 0..height {
        let t = row as f32 / height as f32;
        let half = (0.026 + 0.46 * t.powf(1.43)) * w as f32;
        for dx in -(half as i32)..=half as i32 {
            let u = dx as f32 / half;
            let ridge = (u * 19. + t).sin() + 0.53 * (u * 35.).cos();
            let light = (0.28 - u * 0.68 + 0.27 * ridge).clamp(0., 1.);
            let rock = mix(mix(INK, sky, 0.50), mix(sky, haze, 0.60), light);
            let ice = mix(mix(sky, (246, 214, 236), 0.43), (255, 240, 184), light);
            let col = if t < snow + 0.13 * ridge - 0.085 * u.abs() {
                ice
            } else {
                rock
            };
            c.set(peak + dx, shore - height + row, mix(col, haze, 0.5 * t * t));
        }
    }
    // A gap in the foothills below the sun opens onto the far village.
    for layer in 0..2 {
        let phase = rng.random_range(0.0..std::f32::consts::TAU);
        for x in 0..w {
            let u = x as f32 / w as f32;
            let wave = (u * 20. + phase).sin() + (u * 38. - phase).cos() * 0.43;
            let rise =
                h as f32 * (0.085 - 0.033 * layer as f32 + 0.47 * (u - 0.5).powi(2) + 0.024 * wave);
            let land = mix(INK, sky, 0.64 - 0.37 * layer as f32);
            c.rect(x, shore - rise.round() as i32, x, shore, land);
        }
    }
    for x in 0..w {
        let rise = rng.random_range(1..=h / 19);
        c.rect(x, shore - rise, x, shore, mix(INK, sky, 0.19));
        if rng.random_ratio(1, 5) {
            c.set(x, shore - 1, SUN);
        }
    }
    c.glow(sun, (w * 2 / 3, h / 2), haze, 0.67);
    c.glow(sun, (w / 3, h / 3), (255, 173, 54), 0.69);
    c.glow(sun, (h / 4, h / 4), SUN, 0.74);
    c.oval(sun.0, sun.1, radius, radius, (255, 253, 218));

    let phase = (tick % 120) as f32 * std::f32::consts::TAU / 120.;
    let water = mix(sky, (23, 91, 135), 0.43);
    for y in shore..h {
        let depth = (y - shore) as f32 / (h - shore) as f32;
        let ripple = (y as f32 * 2.3 + phase).sin();
        for x in 0..w {
            let wave = (x as f32 * 0.49 + y as f32 * 3.9 - phase * 2.).sin();
            let dx = ((wave + ripple) * (0.53 + 2.6 * depth)).round() as i32;
            let source = c
                .get((x + dx).clamp(0, w - 1), shore - 1 - ((y - shore) * 5 / 4))
                .unwrap_or(water);
            let reflection = mix(source, water, 0.16 + depth * 0.31);
            let glow = (1. - (x + dx - sun.0).abs() as f32 / (w as f32 * 0.27)).max(0.);
            let col = if (x + dx - sun.0).abs() <= radius && wave + ripple > 0.22 {
                SUN
            } else if wave > 0.90 {
                mix(reflection, (255, 213, 167), 0.35)
            } else {
                mix(reflection, haze, glow * 0.52)
            };
            c.set(x, y, col);
        }
    }
    skiff(c, w * 42 / 100, shore + h / 6, (w / 12).min(h / 6), phase);
    torii(c, w * 82 / 100, h * 85 / 100, (w / 4).min(h * 5 / 9), phase);
    canopy(c, leaves, &mut rng);
}

fn canopy(c: &mut Canvas, leaf: Rgb, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    let dark = mix(INK, leaf, 0.19);
    let lit = mix(leaf, SUN, 0.47);
    // One long branch and a shorter counterweight in the opposite corner.
    for (side, reach) in [(1, w * 53 / 100), (-1, w * 31 / 100)] {
        let at = |offset| if side > 0 { offset } else { w - 1 - offset };
        for row in 0..=h / 17 {
            c.line(at(0), h / 5 + row, at(reach * 2 / 3), row - h / 18, INK);
        }
        for i in 0..reach {
            let x = at(i);
            let t = 1. - i as f32 / reach as f32;
            let height = ((0.29 * t + 0.035 * (t * 13.).sin()) * h as f32) as i32;
            if i % 4 == 0 {
                c.line(x, 0, x + side * 3, height, dark);
            }
            let y = height + rng.random_range(-1..=h / 20);
            for j in 0..=y {
                let light = j as f32 / y.max(1) as f32 + rng.random_range(-0.49..0.49) - t * 0.3;
                let col = if light < 0.24 {
                    dark
                } else if light < 0.62 {
                    mix(leaf, INK, 0.44)
                } else if light < 1.0 {
                    leaf
                } else {
                    lit
                };
                c.set(x, j, col);
            }
            if rng.random_ratio(1, 3) {
                c.oval(x, y + 1, h / 45, h / 54, leaf);
                c.set(x + side, y + 2, lit);
            }
        }
    }
}

/// A low wooden hull with a raised prow. Light catches the gunwale, the
/// straw hat and the leading edges of the little wake.
fn skiff(c: &mut Canvas, x: i32, base: i32, half: i32, phase: f32) {
    let gold = (255, 200, 101);
    let wood = (147, 68, 42);
    let shadow = (69, 39, 55);
    let depth = (half / 4).max(2);
    let rim = base - depth + 1;
    let rise = (half / 6).max(1);
    let seam = half - depth;

    // Contact shadow and a narrow, broken reflection under the hull.
    c.glow((x, base + 1), (half + 3, depth + 2), shadow, 0.65);
    for d in 1..=depth + 1 {
        let wave = (phase * 2.0 + d as f32 * 2.5).sin();
        for dx in -seam..=seam {
            let px = x + dx + wave.round() as i32;
            if let Some(bg) = c.get(px, base + d) {
                let t = 1.0 - d as f32 / (depth + 2) as f32;
                c.set(px, base + d, mix(bg, wood, t * (0.39 + 0.21 * wave)));
            }
        }
    }
    for dx in -half..=half {
        let flare = (dx.abs() - seam).max(0);
        let y = rim - flare * rise / depth;
        let bottom = base - flare * (depth + rise - 1) / depth;
        c.rect(x + dx, y, x + dx, bottom, wood);
        c.set(x + dx, bottom, shadow);
        c.set(
            x + dx,
            y,
            mix(gold, wood, 0.42 * (dx + half) as f32 / (half * 2) as f32),
        );
    }

    // A seated figure in an indigo coat, slightly left of center.
    let seat = x - half / 5;
    let shoulders = depth / 2;
    let face = rim - depth - 1;
    let brim = face - (depth / 2).max(1);
    let coat = (45, 43, 76);
    c.oval(seat, face, shoulders / 2, shoulders, shadow);
    if shoulders > 1 {
        c.set(seat - shoulders / 2, face, (239, 144, 75));
    }
    c.polygon(
        &[
            (seat - shoulders, face + 1),
            (seat, face + 1),
            (seat + shoulders + 1, rim - 1),
            (seat - shoulders, rim - 1),
        ],
        coat,
    );
    c.line(
        seat - shoulders,
        face + 1,
        seat - shoulders,
        rim - 1,
        (196, 94, 50),
    );
    c.polygon(
        &[
            (seat - depth, brim),
            (seat, brim - shoulders),
            (seat + depth, brim),
        ],
        (225, 126, 56),
    );
    c.line(seat - depth, brim, seat, brim - shoulders, gold);
    let grip = (seat + depth, face + 1);
    c.line(seat, face + 1, grip.0, grip.1, coat);
    let blade = x + half + depth * 2;
    c.line(grip.0, grip.1, blade, base + 1, shadow);
    c.set(grip.0, grip.1, (231, 135, 78));
    c.line(blade - 1, base + 1, blade + 1, base + 1, wood);

    for (px, y) in [
        (x - half, base + 1),
        (blade, base + 2),
        (x - half * 2, base + depth),
    ] {
        let shimmer = (phase * 2.0 + px as f32).sin();
        for dx in -depth..=depth {
            if let Some(bg) = c.get(px + dx, y) {
                c.set(px + dx, y, mix(bg, SUN, 0.48 + 0.3 * shimmer));
            }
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
    // Each piece of the gate paints its own reflection. As the view moves
    // down the lake the ripples widen and more of the water shows through.
    let water_rows = canvas.height as i32 - base - 1;
    let mut paint = |x: i32, y: i32, color: Rgb| {
        canvas.set(x, y, color);
        let d = base - y;
        if d <= 0 || d > water_rows {
            return;
        }
        let depth = d as f32 / water_rows as f32;
        let wave = (d as f32 * 1.83 + phase).sin();
        let dx = (wave * (0.5 + depth * 1.6)).round() as i32;
        if let Some(water) = canvas.get(x + dx, base + d) {
            let opacity = 0.62 - 0.31 * depth + 0.12 * wave;
            canvas.set(x + dx, base + d, mix(water, color, opacity));
        }
    };

    for side in [-1, 1] {
        for y in top..=base {
            let center = cx + side * (size / 4 + (y - top) / 13);
            for dx in 0..post {
                let color = if y > base - beam * 2 {
                    // Warm stone on the sunward edge, cool violet in shade.
                    let t = dx as f32 / (post - 1).max(1) as f32;
                    let stone = mix((166, 91, 77), (54, 46, 74), t.sqrt());
                    if y == base {
                        mix(stone, (157, 165, 184), 0.38)
                    } else {
                        stone
                    }
                } else if dx == 0 {
                    bright
                } else if dx == post - 1 {
                    dark
                } else {
                    red
                };
                paint(center + dx - post / 2, y, color);
            }
        }
    }

    for x in -half..=half {
        let curve = ((x as f32 / half as f32).powi(4) * beam as f32).round() as i32;
        let shade = (x + half) as f32 / (2 * half) as f32;
        for y in -beam..=beam {
            let color = if y == -beam {
                mix((255, 164, 87), (123, 106, 151), shade)
            } else if y < 0 {
                mix((102, 56, 71), (48, 42, 73), shade)
            } else if y == 0 {
                bright
            } else {
                red
            };
            if y < 0 || x.abs() < half - y {
                paint(cx + x, top - curve + y, color);
            }
        }
        if x.abs() < half - beam * 2 {
            for dy in 0..beam {
                paint(
                    cx + x,
                    top + beam * 4 + dy,
                    if dy == 0 { bright } else { red },
                );
            }
        }
        if x.abs() <= beam / 2 {
            for dy in beam + 1..beam * 4 {
                paint(cx + x, top + dy, if x == 0 { (250, 188, 81) } else { dark });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_reflection_keeps_the_lake_colour_visible() {
        let reflection = |water| {
            let mut canvas = Canvas::new(80, 42);
            canvas.pixels.fill(water);
            torii(&mut canvas, 40, 35, 20, 0.0);
            canvas.pixels.split_off(80 * 36)
        };
        let lake = (60, 100, 160);
        let reflected = reflection(lake);
        assert!(reflected.iter().any(|&pixel| pixel != lake));
        let dawn = reflection((230, 160, 120));
        assert!(reflected.iter().zip(dawn).all(|(&a, b)| a != b));
    }

    #[test]
    fn only_the_water_moves_after_growth() {
        let frame = |tick| {
            let mut canvas = Canvas::new(80, 42);
            draw(&mut canvas, 42, &Mode::Standard, 4, tick);
            canvas.pixels
        };
        let still = frame(0);
        let ripple = frame(8);
        let shore = 80 * (42 * 61 / 100);
        assert_eq!(still[..shore], ripple[..shore]);
        assert_ne!(still[shore..], ripple[shore..]);
        assert_eq!(still, frame(120));
    }
}
