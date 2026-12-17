//! A brass telescope, a faint arch of stars, and villages in the valley mist.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const INK: Rgb = (12, 12, 31);
const GOLD: Rgb = (255, 208, 124);
const STARS: Rgb = (234, 248, 255);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let [zenith, dusk, glow] = match mode {
        Mode::Winter => [(8, 19, 49), (39, 109, 155), (132, 232, 223)],
        Mode::Blossom => [(19, 10, 57), (110, 70, 169), (255, 169, 198)],
        Mode::Autumn => [(20, 15, 51), (119, 52, 111), (255, 154, 73)],
        _ => [(6, 11, 45), (35, 80, 155), (255, 158, 168)],
    };
    let time = (tick % 120) as f32 * TAU / 120.0;
    c.gradient(0, h * 2 / 5, zenith, dusk);
    c.gradient(h * 2 / 5, h * 2 / 3, dusk, glow);
    c.rect(0, h * 2 / 3 + 1, w - 1, h - 1, glow);
    milky_way(c, &mut rng, time);
    meteor(c, tick);
    valley(c, &mut rng, [zenith, dusk, glow], time);
    terrace(c, &mut rng, glow);
    telescope(c, w * 37 / 100, h * 94 / 100, h / 5);
}

fn milky_way(c: &mut Canvas, rng: &mut StdRng, time: f32) {
    let (w, h) = (c.width as i32, c.height as i32);
    let tilt = rng.random_range(-0.15..0.15);
    let phase = rng.random_range(0.0..TAU);
    for x in 0..w {
        let u = 2.0 * x as f32 / w as f32 - 1.0;
        let y0 = 0.15 + u * u * 0.31 + u * tilt;
        let core = 0.45 + 0.45 * ((u - 0.65) * 2.1).cos();
        let cloud = mix((111, 177, 244), (251, 199, 211), core);
        for y in 0..h * 3 / 5 {
            // Thin dust lanes run along the broken, brighter band of stars.
            let v = y as f32 / h as f32 - y0;
            let density =
                ((u * 13.0 + v * 22.0 + phase).sin() + (v * 61.0 - u * 25.0).cos()) * 0.22;
            let lane =
                (v + 0.024 * (u * 11.0 + phase).sin() + 0.014 * (u * 25.0 + v * 32.0).sin()).abs();
            let haze = (1.0 - (v / 0.18).abs()).max(0.0);
            let dust = (1.0 - lane / 0.027).max(0.0);
            let noise = rng.random_range(0.0..1.0);
            let light =
                (haze * (0.43 + density + 0.46 * noise) - dust * 0.65) * (0.26 + core * 0.42);
            let bg = c.get(x, y).unwrap_or(INK);
            let mut color = mix(bg, cloud, light.clamp(0.0, 0.72));
            // Twinkling stars cluster along the arc.
            if noise > 0.981 - 0.084 * haze * haze || rng.random_ratio(1, 90) {
                let twinkle = (time * 2.0 + phase + (x * 19 + y * 13) as f32).sin();
                let brightness = rng.random_range(0.19..0.88) + 0.12 * twinkle;
                color = mix(color, STARS, brightness);
            }
            c.set(x, y, color);
        }
    }
    for _ in 0..5 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(1..h / 2);
        let light = 0.5 + 0.2 * (time + x as f32).sin();
        c.glow((x, y), (3, 3), STARS, light);
        c.set(x, y, STARS);
    }
    let (x, y, r) = (w * 15 / 100, h / 7, (h / 16).max(2));
    c.glow((x, y), (3 * r, 3 * r), GOLD, 0.34);
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r + r / 2
                && (dx - r / 2).pow(2) + (dy + r / 3 + 1).pow(2) > r * r
            {
                c.set(x + dx, y + dy, (255, 239, 177));
            }
        }
    }
}

fn meteor(c: &mut Canvas, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let meteor = tick.wrapping_add(8);
    let frame = (meteor % 90) as i32;
    if frame >= 24 {
        return;
    }
    let origin = 4 * w / 5 + ((meteor / 90 % 3) as i32 - 1) * w / 14;
    let x = origin - frame * w / 68;
    let y = h / 4 + frame * h / 80;
    let strength = ((24 - frame).min(frame) as f32 / 6.0).min(1.0);
    let tail = w / 7;
    for i in 0..=tail {
        let px = x + i;
        let py = y - i * h / w;
        if let Some(bg) = c.get(px, py) {
            c.set(
                px,
                py,
                mix(bg, STARS, strength * (1.0 - i as f32 / tail as f32)),
            );
        }
    }
    c.glow((x, y), (3, 3), STARS, 0.72 * strength);
}

fn valley(c: &mut Canvas, rng: &mut StdRng, [zenith, dusk, glow]: [Rgb; 3], time: f32) {
    let (w, h) = (c.width as i32, c.height as i32);
    // Offset ridges catch progressively less of the light in the valley.
    for layer in 0..3 {
        let phase = rng.random_range(0.0..TAU);
        let peak = rng.random_range(0.55..0.85);
        let depth = layer as f32;
        let shade = mix(dusk, INK, 0.46 + depth * 0.23);
        let fog = mix(glow, dusk, 0.3 + depth * 0.21);
        for x in 0..w {
            let u = x as f32 / w as f32;
            let ridge = (u * 12.0 + phase).sin() * 0.03
                + (u * 24.0 + phase).cos() * 0.013
                + rng.random_range(-0.012..0.012);
            let summit = if layer == 1 {
                0.17 * (1.0 - (u - peak).abs() * 3.8).max(0.0)
            } else {
                0.0
            };
            let top =
                ((0.62 + 0.11 * depth - (u - 0.5).abs() * 0.11 + ridge - summit) * h as f32) as i32;
            for y in top..h {
                let d = (y - top) as f32 / h as f32;
                let mist = (d * 5.0).min(1.0) * (0.67 - depth * 0.16);
                c.set(x, y, mix(shade, fog, mist));
            }
        }
    }
    // Lights follow the valleys and hillsides in little uneven ribbons.
    for _ in 0..w / 10 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(h * 68 / 100..h * 80 / 100);
        let tint = if rng.random_ratio(1, 3) { STARS } else { GOLD };
        c.glow((x, y), (w / 9, h / 12), tint, 0.25);
        let grade = rng.random_range(-0.32..0.32);
        for dx in -w / 11..w / 11 {
            if rng.random_ratio(3, 5) {
                let dy = (dx as f32 * grade) as i32 + rng.random_range(-1..=1);
                let a = (time + rng.random_range(0.0..TAU)).cos();
                c.set(x + dx, y + dy, mix(dusk, tint, 0.70 + 0.28 * a));
            }
        }
    }
    let mut x = -2;
    while x < w {
        let size = rng.random_range(h / 10..=h / 5);
        let y = h - rng.random_range(h / 9..=h / 6);
        let wall = mix(zenith, glow, 0.25);
        let roof = mix(zenith, glow, 0.14);
        c.rect(x, y, x + size, h - 1, wall);
        c.polygon(
            &[
                (x - 1, y),
                (x + size / 3, y - size / 3),
                (x + size - 2, y - size / 3),
                (x + size + 1, y),
            ],
            roof,
        );
        if rng.random_bool(0.5) {
            c.rect(x + 1, y - size / 3 - 2, x + 2, y, roof);
        }
        for col in (x + 1..x + size - 1).step_by(3) {
            c.rect(
                col,
                y + 1,
                col + 1,
                y + 2,
                if rng.random_bool(0.35) { GOLD } else { roof },
            );
        }
        x += size;
    }
}

fn terrace(c: &mut Canvas, rng: &mut StdRng, glow: Rgb) {
    let (w, h) = (c.width as i32, c.height as i32);
    let base = h * 93 / 100;
    c.rect(0, base, w - 1, h - 1, INK);
    c.line(0, base, w - 1, base, mix(glow, INK, 0.36));
    c.line(0, base + 2, w - 1, base + 2, mix(glow, INK, 0.72));
    for (x, r) in [
        (w / 15, h / 8),
        (w * 94 / 100, h / 7),
        (w * 81 / 100, h / 11),
    ] {
        c.rect(x - r / 2, base - r / 2, x + r / 2, base, INK);
        c.line(
            x - r / 2 - 1,
            base - r / 2,
            x + r / 2 + 1,
            base - r / 2,
            INK,
        );
        for side in [-1, 1] {
            for i in 0..=3 {
                let xf = x + side * i * r / 3;
                let yf = base - r - rng.random_range(1..=r * 2);
                c.line(x, base, xf, yf, INK);
                for j in 0..3 {
                    let p = xf + (x - xf) * j / 4;
                    let q = yf + (base - yf) * j / 4;
                    let dx = if j % 2 == 0 { side } else { -side };
                    c.polygon(
                        &[(p, q), (p + dx * r / 2, q - r / 3), (p + dx * r / 3, q)],
                        INK,
                    );
                }
            }
        }
    }
}

fn telescope(c: &mut Canvas, x: i32, base: i32, size: i32) {
    let joint = base - size * 3 / 2;
    let brass = (169, 102, 62);
    let rim = (250, 184, 99);
    for leg in [-1, 0, 1] {
        let end = x + leg * size * 3 / 4;
        c.line(x, joint, end, base, INK);
        c.line(x + 1, joint, end + 1, base, INK);
        c.line(
            x + 1,
            joint + 1,
            end - leg * size / 3 + 1,
            base - size / 2,
            brass,
        );
    }
    let mount = (size / 7).max(2);
    c.oval(x, joint, mount, mount, INK);
    c.set(x, joint, brass);
    let y = joint - size / 3;
    // Rotate into the scope's frame so both rims are square to the tube.
    let length = size as f32;
    let radius = (length * 0.21).max(1.7);
    for dy in -2 * size..=size {
        for dx in -2 * size..=2 * size {
            let along = (-dx * 4 + dy * 3) as f32 / 5.0;
            let across = (dy * 4 + dx * 3) as f32 / 5.0;
            if along < -1.25 * length || along > length {
                continue;
            }
            let band = along < -length || (along.abs() - length * 0.46).abs() < 0.75;
            let r = if band {
                radius + 0.9
            } else if along > length * 0.68 {
                (length * 0.08).max(0.8)
            } else if along > length * 0.34 {
                radius - 0.65
            } else {
                radius
            };
            if across.abs() <= r {
                let color = if across < -r + 0.91 || along < -1.165 * length {
                    rim
                } else if band || across > r - 0.9 || along > length * 0.68 {
                    INK
                } else {
                    mix(brass, INK, 0.35 + 0.5 * (across / r).max(0.0))
                };
                c.set(x + dx, y + dy, color);
            }
        }
    }
}
