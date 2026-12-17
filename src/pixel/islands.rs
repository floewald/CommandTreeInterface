//! An island mill, its little ferry and a river spilling into the cloud sea.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const INK: Rgb = (46, 45, 80);
const CREAM: Rgb = (255, 242, 189);
const RED: Rgb = (204, 61, 58);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let (blue, dawn, grass) = match mode {
        Mode::Autumn => ((127, 91, 158), (255, 169, 97), (249, 167, 47)),
        Mode::Winter => ((81, 130, 176), (207, 240, 253), (226, 242, 255)),
        Mode::Blossom => ((132, 117, 184), (255, 191, 170), (255, 165, 181)),
        _ => ((52, 124, 188), (255, 202, 136), (174, 193, 69)),
    };
    let mist = mix(blue, (255, 234, 216), 0.76);
    c.gradient(0, h / 3, blue, mist);
    c.gradient(h / 3, h - 1, mist, blue);
    c.glow((w * 4 / 5, h / 4), (w * 4 / 5, h), dawn, 0.93);
    c.glow((w * 4 / 5, h / 4), (w / 3, h / 3), CREAM, 0.95);
    for _ in 0..w / 3 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(0..h / 4);
        let shade = mix(c.get(x, y).unwrap(), dawn, 0.34);
        let len = rng.random_range(2..=w / 6);
        c.rect(x, y, x + len, y, shade);
    }
    // Hazy blue ridgelines beyond the spires.
    for i in 0..3 {
        let phase = rng.random_range(0.0..TAU);
        for x in 0..w {
            let t = x as f32 / w as f32;
            let y = (h as f32
                * (0.30
                    + i as f32 * 0.075
                    + 0.07 * (t * 9.0 + phase).sin()
                    + 0.027 * (t * 32.0).sin())) as i32
                + rng.random_range(0..=1);
            let tint = mix(blue, dawn, t.powf(1.6));
            let color = mix(mist, tint, 0.46 + i as f32 * 0.21);
            c.rect(x, y, x, h - 1, color);
        }
    }
    for i in 0..3 {
        let mut x = 0;
        while x < w {
            let r = rng.random_range(2..=h / 11) + i;
            let top = rng.random_range(h / 3..=h * 3 / 5) + i * h / 11;
            let shadow = mix(blue, INK, i as f32 * 0.32);
            let light = mix(dawn, shadow, 0.28);
            for dx in -r..=r {
                let peak = top + dx.abs() + rng.random_range(-1..=1);
                let face = if dx > 0 && rng.random_ratio(2, 3) {
                    light
                } else {
                    shadow
                };
                for y in peak..h {
                    let opacity =
                        (0.54 + i as f32 * 0.18 - (y - peak) as f32 / h as f32 * 1.65).max(0.0);
                    let color = if y - peak < 2 {
                        mix(shadow, (30, 74, 60), 0.38)
                    } else {
                        face
                    };
                    c.set(x + dx, y, mix(mist, color, opacity));
                }
            }
            x += rng.random_range(r..=r * 4);
        }
    }
    c.glow((w * 4 / 5, h / 4), (w / 2, h / 2), dawn, 0.35);
    // A few closer pinnacles interrupt the mist. Fine shelves catch the light.
    for (column, summit, r) in [
        (0, 28, 5),
        (11, 36, 3),
        (43, 38, 2),
        (61, 28, 3),
        (66, 34, 2),
        (94, 26, 3),
        (99, 32, 5),
    ] {
        let summit = summit * h / 56;
        let r = (r * w / 100).max(2);
        for dx in -r..=r {
            let px = column * w / 100 + dx;
            let peak = summit + dx.abs() + rng.random_range(0..=2);
            let tint = if dx > 0 {
                mix((126, 114, 106), dawn, rng.random_range(0.0..0.8))
            } else {
                mix(INK, blue, 0.22)
            };
            for py in peak..h {
                let fade = ((py - peak) as f32 / (h as f32 * 0.42)).min(1.0);
                let cliff = if py - peak < 2 || rng.random_ratio(1, 9) {
                    (55, 85, 79)
                } else {
                    tint
                };
                c.set(px, py, mix(cliff, mist, fade));
            }
        }
    }
    c.glow(
        (w / 3, h * 4 / 5),
        (w * 2 / 5, h / 3),
        (253, 239, 222),
        0.72,
    );
    let phase = (tick % 180) as f32 * TAU / 180.0;
    let ferry_x = w * 69 / 100 + (phase.cos() * w as f32 * 0.045).round() as i32;
    let ferry_y = h / 5 + ((phase * 2.0).sin() * h as f32 * 0.035).round() as i32;
    airship(c, ferry_x, ferry_y, h / 6);

    // Distant orchard in the morning haze and a much nearer mill.
    island(
        c,
        (w * 82 / 100, h * 65 / 100),
        w / 8,
        mix(grass, blue, 0.24),
        tick,
        &mut rng,
    );
    c.glow((w * 87 / 100, h * 65 / 100), (w / 3, h / 2), dawn, 0.22);
    let center = (w * 32 / 100, h * 53 / 100);
    let radius = w * 26 / 100;
    island(c, center, radius, grass, tick, &mut rng);
    windmill(c, center.0 - radius / 6, center.1 + 1, h / 4, phase);

    // Clouds spill around the lower shelves and catch the early light.
    for i in 0..3 {
        let mut x = 0;
        while x < w {
            let r = rng.random_range(h / 16..=h / 6);
            let y = h + i * h / 18 + rng.random_range(-h / 20..=h / 20);
            let tint = mix(mist, blue, 0.14 + i as f32 * 0.18);
            c.oval(x, y, r * 2, r, mix(tint, (255, 255, 242), 0.89));
            c.oval(x - r / 3, y + r / 4, r * 2, r, tint);
            let side = x + r;
            c.oval(side, y - r / 4, r, r * 2 / 3, mix(tint, CREAM, 0.65));
            c.oval(side - 1, y, r, r * 2 / 3, tint);
            x += r * 2;
        }
    }
}

fn island(
    c: &mut Canvas,
    (cx, y): (i32, i32),
    radius: i32,
    grass: Rgb,
    tick: u64,
    rng: &mut StdRng,
) {
    let h = c.height as i32;
    let depth = (radius * 3 / 4).min(h * 27 / 100);
    let moss = mix(grass, (7, 42, 48), 0.84);
    let light = mix(grass, CREAM, 0.48);
    // Warm faces on the right, dark fissures in the sandstone on the left.
    let mut drop = 0.0;
    let mut lip = y;
    for dx in -radius..=radius {
        let x = cx + dx;
        let t = dx as f32 / radius as f32;
        let surface = y + (t.abs().powi(2) * depth as f32 * 0.12) as i32 + rng.random_range(-1..=1);
        drop = drop * 0.77 + rng.random_range(-0.2..0.2);
        let taper = (1.0 - (t + 0.12).abs() * 0.79 + drop).max(0.15);
        let end = surface + (depth as f32 * taper) as i32;
        let face =
            (0.23 + t * 0.17 + (dx as f32 * 1.35).sin() * 0.18 + rng.random_range(-0.25..0.32))
                .clamp(0.03, 0.87);
        let tuft = rng.random_range(1..=depth / 3 + 1);
        for row in surface..=end {
            let distance = (row - surface) as f32 / depth as f32;
            let shade = (face * (1.0 - distance) + rng.random_range(-0.08..0.12)).clamp(0.0, 1.0);
            let rgb = if row - surface < tuft {
                mix(moss, grass, (shade * 1.6).min(1.0))
            } else {
                mix(INK, (232, 159, 99), shade)
            };
            c.set(x, row, rgb);
        }
        c.set(x, surface, light);
        c.set(x, surface + 1, grass);
        if dx == radius * 4 / 10 {
            lip = surface;
        }
    }

    // Windswept pines cling to the shoulders and shelter the mill.
    for i in [-9, -7, -8, -6, 9, 7, 6] {
        let x = cx + i * radius / 10;
        let base = y + depth / 5;
        let size = rng.random_range(depth / 3..=depth * 4 / 5);
        let top = base - size;
        c.line(x, base, x - 1, top, INK);
        for dy in 0..size {
            let width = (dy / 3 + rng.random_range(0..=1)).max(1);
            let edge = x + width;
            for dx in -width..=width {
                let brightness = (dx as f32 / width as f32 * 0.38 + rng.random_range(0.02..0.66))
                    .clamp(0.0, 1.0);
                c.set(x + dx, top + dy, mix(moss, grass, brightness));
            }
            if rng.random_ratio(1, 2) {
                c.set(edge, top + dy, light);
            }
        }
    }
    for _ in 0..radius {
        let x = cx + rng.random_range(-radius..=radius);
        let shade = mix(grass, CREAM, rng.random_range(0.1..0.8));
        let p = y + rng.random_range(-1..=depth / 4);
        c.set(x, p, shade);
    }
    let width = (radius / 7).max(2);
    for i in 0..width {
        let x = cx + radius * 4 / 10 + i;
        let blue = if i == 0 {
            (66, 146, 179)
        } else {
            (164, 222, 222)
        };
        for dy in 0..h - lip {
            let streak = (dy + i * 5 - (tick % 11) as i32).rem_euclid(11);
            let color = if dy == 0 || streak < 2 {
                (242, 255, 245)
            } else {
                blue
            };
            let drift = (dy as f32 / h as f32).powi(2) * h as f32 * 0.32;
            c.set(x + drift as i32, lip + dy, color);
        }
    }
}

fn windmill(c: &mut Canvas, cx: i32, base: i32, size: i32, phase: f32) {
    let hub = base - size;
    let half = size / 3;
    for y in hub..=base {
        let r = half - (base - y) / 5;
        c.rect(cx - r, y, cx + r, y, (185, 116, 87));
        c.rect(cx - r / 2, y, cx + r, y, CREAM);
    }
    for i in 0..=half + 1 {
        c.rect(cx - i, hub - half - 1 + i, cx + i, hub - half - 1 + i, RED);
    }
    c.line(cx - half - 1, hub, cx + half + 1, hub, (121, 51, 50));
    c.rect(cx - 1, base - size / 4, cx + 1, base, INK);
    c.set(cx, hub + size / 3, INK);
    c.rect(cx - half, base - 1, cx + half, base, (115, 72, 56));
    c.line(
        cx - half - 1,
        base - size / 3,
        cx + half + 1,
        base - size / 3,
        INK,
    );
    for i in [-half, 0, half] {
        c.set(cx + i, base - size / 3 - 1, INK);
    }
    c.line(cx, hub - half - 3, cx, hub - half - 1, INK);
    let radius = size * 4 / 5;
    // Inverse rotation keeps the cloth solid even at diagonal angles.
    let (sin, cos) = (phase + 0.62).sin_cos();
    for y in -radius..=radius {
        for x in -radius..=radius {
            let (dx, dy) = (x as f32, y as f32);
            let u = (dx * cos + dy * sin).round() as i32;
            let v = (dy * cos - dx * sin).round() as i32;
            let (d, offset) = if u.abs() > v.abs() {
                (u.abs(), v * u.signum())
            } else {
                (v.abs(), -u * v.signum())
            };
            if offset == 0 && d <= radius {
                c.set(cx + x, hub + y, INK);
            } else if d >= radius / 3 && d <= radius && (1..=size / 5).contains(&offset) {
                c.set(
                    cx + x,
                    hub + y,
                    if d == radius { (255, 164, 71) } else { CREAM },
                );
            }
        }
    }
    c.oval(cx, hub, 1, 1, INK);
    c.set(cx, hub, (255, 158, 53));
}

fn airship(c: &mut Canvas, x: i32, y: i32, r: i32) {
    let half = r / 2;
    let cabin = y + half + 2;
    for side in [-1, 1] {
        c.line(x + side * half, y, x + side * r / 3, cabin, INK);
        c.rect(
            x + r - 2,
            y + side * half - 1,
            x + r + 1,
            y + side * half,
            RED,
        );
    }
    c.rect(x - r / 3, cabin, x + r / 3, cabin + 1, INK);
    c.line(x - 1, cabin, x, cabin, CREAM);
    c.oval(x, y, r, half, (144, 48, 69));
    c.oval(x, y - 1, r, half - 1, RED);
    for dy in -half..half {
        let width = (r as f32 * (1.0 - (dy as f32 / half as f32).powi(2)).sqrt()) as i32;
        let shade = (dy + half) as f32 / (2 * half) as f32;
        for dx in -width..=width {
            let stripe = (dx as f32 / width.max(1) as f32).abs();
            let base = if stripe < 0.24 || (0.55..0.75).contains(&stripe) {
                CREAM
            } else {
                (209, 66, 42)
            };
            c.set(x + dx, y + dy, mix(base, (112, 45, 57), shade.powi(2)));
        }
    }
    c.line(x - half, y - half + 1, x, y - half + 1, (255, 250, 198));
}
