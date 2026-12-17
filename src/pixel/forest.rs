//! A low view upstream. The rocks overlap in depth and leave little stepped
//! gaps for the water, with a window of sunlight beyond the arching trees.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const NIGHT: Rgb = (12, 24, 39);
const COLD: Rgb = (18, 60, 62);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let (leaves, sun, cap) = match mode {
        Mode::Autumn => ((224, 105, 38), (255, 219, 144), (255, 100, 39)),
        Mode::Winter => ((148, 194, 215), (231, 252, 255), (73, 198, 250)),
        Mode::Blossom => ((206, 119, 164), (255, 232, 200), (255, 105, 163)),
        _ => ((113, 172, 65), (255, 252, 168), (255, 133, 34)),
    };
    let mist = mix(leaves, sun, 0.6);
    c.gradient(0, h - 1, mist, COLD);
    for _ in 0..w / 3 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(h / 4..=h / 2);
        let d = rng.random_range(-w / 8..w / 8);
        let color = mix(mist, COLD, rng.random_range(0.18..0.6));
        for i in 0..rng.random_range(1..=w / 25) {
            c.line(x + d + i, 0, x + i, y, color);
        }
        c.line(x + d / 2, y / 2, x - d, y / 5, color);
    }
    // Sunlight breaks up into narrow slanted bands in the mist.
    for y in 0..h / 2 {
        for x in 0..w {
            let d = (x + y / 2 - w * 62 / 100).abs();
            let glow = (1.0 - d as f32 * 4.0 / w as f32).max(0.0);
            let shaft = if d < h / 10 || (d - h / 6).abs() <= 1 {
                0.32
            } else {
                0.0
            };
            c.set(x, y, mix(c.get(x, y).unwrap(), sun, glow * 0.54 + shaft));
        }
    }

    cascade(c, tick, &mut rng);
    // Small stones at the head of the brook.
    for i in 0..w {
        let x = rng.random_range(0..w);
        let y = h / 3 + i * h / w / 3;
        let size = rng.random_range(2..=h / 7);
        if (x - w * 56 / 100).abs() > size + i / 11 {
            boulder(c, x, y, size, size / 2, leaves, &mut rng);
        }
    }
    woods(c, leaves, sun, &mut rng);
    // Principal rocks are placed individually to control the water's silhouette.
    let x = |v| v * w / 100;
    let y = |v| v * h / 56;
    for (cx, cy, r, depth) in [
        (50, 19, 6, 3),
        (61, 18, 4, 2),
        (43, 21, 10, 5),
        (72, 22, 10, 6),
        (64, 24, 5, 3),
        (15, 29, 15, 11),
        (34, 30, 12, 7),
        (50, 28, 4, 3),
        (82, 30, 15, 9),
        (67, 32, 9, 6),
        (42, 34, 6, 4),
        (27, 38, 13, 8),
        (92, 40, 17, 14),
        (3, 42, 13, 9),
        (58, 42, 7, 5),
        (36, 43, 7, 5),
        (73, 48, 9, 7),
        (19, 49, 19, 13),
        (89, 55, 22, 13),
        (32, 56, 9, 5),
    ] {
        boulder(c, x(cx), y(cy), x(r), y(depth), leaves, &mut rng);
    }

    c.glow((x(56), y(16)), (x(24), y(10)), sun, 0.54);
    for side in [0, 1] {
        for _ in 0..w / 3 {
            let px = rng.random_range(0..w / 3);
            let x = if side == 0 { px } else { w - px - 1 };
            let y = h - rng.random_range(0..h / 8);
            let tip = y - rng.random_range(1..=h / 9);
            let green = mix(leaves, COLD, rng.random_range(0.0..0.8));
            c.line(x, y, x + rng.random_range(-3..4), tip, green);
        }
    }
    // Warm translucent fungi under the overhanging roots.
    for (cx, cy, size) in [
        (16, 43, 6),
        (24, 46, 4),
        (9, 46, 3),
        (79, 52, 4),
        (87, 50, 3),
    ] {
        let (px, base, r) = (x(cx), y(cy), y(size).max(2));
        let py = base - r;
        c.glow((px, py), (r * 2, r * 2), cap, 0.44);
        let milk = (255, 249, 167);
        c.line(px - 1, base, px, py, (213, 122, 60));
        c.line(px, base, px + 1, py, milk);
        let slant = if cx % 2 == 0 { 1 } else { -1 };
        for dx in -r..=r {
            let t = dx as f32 / r as f32;
            let rise = (r as f32 * (1. - t * t).sqrt() * 0.76) as i32;
            let edge = py + slant * dx / (r - 1);
            let tint = mix(cap, NIGHT, 0.29 - t * 0.23);
            c.rect(px + dx, edge - rise, px + dx, edge, tint);
            if rise > 0 {
                c.set(px + dx, edge - rise, cap);
            }
            c.set(px + dx, edge, milk);
            if rise > 1 && dx % 4 == 1 {
                c.set(px + dx, edge - rise + 1, milk);
            }
        }
    }
    for i in 0..w / 5 {
        let t = (tick % 140) as f32 * TAU / 140.0 + i as f32 * 2.3;
        let x = rng.random_range(0..w) + (3.0 * t.cos()).round() as i32;
        let y = rng.random_range(h / 5..h * 4 / 5) + (2.0 * (t * 2.0).sin()).round() as i32;
        let pulse = 0.62 + 0.38 * (t * 3.0).sin();
        c.glow((x, y), (4, 4), (222, 255, 84), pulse * 0.42);
        if let Some(bg) = c.get(x, y) {
            c.set(x, y, mix(bg, (255, 255, 145), pulse));
        }
    }
}

fn cascade(c: &mut Canvas, tick: u64, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    for y in h / 3..h {
        let t = y as f32 / h as f32;
        let d = (t * 3.0 - 1.0).max(0.0);
        let mid = (w as f32 * (0.56 - 0.05 * d + (t * 24.0).sin() * 0.03)) as i32;
        let water = mix((174, 231, 206), (17, 56, 85), t);
        for x in 0..w {
            let offset = (x - mid) as f32 / w as f32;
            let sun = 1.0 - (offset * 3.0).abs().min(1.0);
            let foam = (t * 31.0).sin() + 0.3 * (x as f32).cos();
            let falling = foam > 0.03 && offset.abs() < (0.035 + d * 0.045);
            let sparkle = (tick % 10) as i32 == (y + x * x) % 10;
            let light = if falling {
                rng.random_range(0.68..1.0)
            } else {
                sun * rng.random_range(0.0..0.32)
            };
            let water = mix(water, (231, 255, 247), light);
            c.set(
                x,
                y,
                if sparkle && sun > 0.45 {
                    (219, 250, 242)
                } else {
                    water
                },
            );
        }
    }
}

fn woods(c: &mut Canvas, leaves: Rgb, sun: Rgb, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    // Forks, bent trunks and roots seen from the riverbed.
    let boughs: &[&[(i32, i32, i32)]] = &[
        &[
            (0, 28, 8),
            (12, 20, 6),
            (26, 16, 4),
            (40, 12, 2),
            (48, 6, 2),
            (56, -2, 1),
        ],
        &[(13, 21, 5), (21, 14, 4), (27, 3, 2), (34, -3, 1)],
        &[(24, 11, 2), (19, 7, 1), (14, -1, 1)],
        &[(32, 16, 2), (36, 9, 1), (34, 4, 0)],
        &[(42, 10, 1), (51, 9, 1), (57, 6, 0)],
        &[(26, 18, 2), (17, 22, 1), (13, 28, 0)],
        &[(11, 23, 2), (18, 23, 1), (24, 27, 0)],
        &[
            (100, 31, 9),
            (89, 21, 6),
            (84, 12, 4),
            (74, 7, 2),
            (68, -3, 1),
        ],
        &[(91, 22, 3), (93, 9, 3), (98, -2, 1)],
        &[(80, 11, 2), (72, 12, 1), (67, 9, 0)],
        &[(90, 23, 3), (81, 20, 1), (73, 24, 0)],
        &[(86, 18, 1), (78, 16, 0), (75, 14, 0)],
        &[(20, 1, 1), (32, 5, 0), (50, 4, 0), (71, 1, 1)],
    ];
    for path in boughs {
        for segment in path.windows(2) {
            let [(a, b, ra), (x, y, rb)] = [segment[0], segment[1]];
            let n = ((x - a).abs() * w / 100 + (y - b).abs() * h / 56).max(1);
            for k in 0..=n {
                let px = (a * n + k * (x - a)) * w / (100 * n);
                let py = (b * n + k * (y - b)) * h / (56 * n);
                let r = (ra * n + k * (rb - ra)) * h / (56 * n);
                c.oval(px, py, r, r, NIGHT);
                if r > 0 {
                    c.oval(px, py - r / 2, r, r / 2, (39, 63, 54));
                    c.set(px, py - r, mix(leaves, COLD, rng.random_range(0.2..0.8)));
                }
            }
        }
    }
    for _ in 0..w * 2 {
        let x = rng.random_range(0..w);
        let side = ((x - w * 57 / 100).abs() as f32 / w as f32 * 2.0).min(1.0);
        let y = (rng.random_range(-0.10..0.23) * h as f32 * side) as i32;
        let size = rng.random_range(1..=h / 12);
        let base = mix(leaves, NIGHT, rng.random_range(0.28..0.88));
        c.oval(x, y, size, size * 2 / 3, base);
        for _ in 0..size * 2 {
            let dx = rng.random_range(-size..=size);
            let dy = rng.random_range(-size / 2..=size / 2);
            let gleam = mix(leaves, sun, rng.random_range(0.0..0.7));
            c.set(
                x + dx,
                y + dy,
                mix(gleam, base, side * rng.random_range(0.3..=1.0)),
            );
        }
    }
}

fn boulder(c: &mut Canvas, x: i32, y: i32, r: i32, ry: i32, leaves: Rgb, rng: &mut StdRng) {
    let light = mix(leaves, (233, 244, 103), 0.38);
    let tilt = rng.random_range(-0.36..0.36);
    let mut bump = 0.0;
    for dx in -r..=r {
        let t = dx as f32 / r as f32;
        bump = bump * 0.68 + rng.random_range(-0.7..0.7);
        let arc = (1.0 - t * t).sqrt();
        let top = y - ((arc + t * tilt) * ry as f32 + bump).round() as i32;
        let base = y + (arc * ry as f32 * 0.45) as i32;
        let moss = top + rng.random_range(0..=ry * 2 / 3);
        for py in top..=base {
            let u = (py - top) as f32 / ry as f32;
            let slope = if x < c.width as i32 / 2 { t } else { -t };
            let shade =
                (0.83 - u * 0.69 + slope * 0.28 + rng.random_range(-0.25..0.23)).clamp(0.0, 1.0);
            let rock = mix(NIGHT, (90, 110, 108), shade);
            let green = mix(COLD, light, shade * 0.85);
            let rgb = if py <= moss {
                green
            } else if u < 0.7 && rng.random_ratio(1, 3) {
                mix(green, rock, 0.65)
            } else {
                rock
            };
            c.set(x + dx, py, rgb);
        }
    }
}
