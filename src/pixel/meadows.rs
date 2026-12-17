//! An alpine pasture in early summer. Low, sideways light picks out
//! the crest of each fold in the land, from the tree line to the flowers.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const FIR: Rgb = (24, 63, 69);
const CREAM: Rgb = (255, 247, 205);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let r = &mut rng;
    let (sky, light, sunlit, shade) = match mode {
        Mode::Autumn => (
            (79, 103, 156),
            (255, 176, 107),
            (245, 166, 45),
            (160, 65, 41),
        ),
        Mode::Blossom => (
            (118, 123, 196),
            (255, 191, 192),
            (210, 218, 101),
            (62, 143, 90),
        ),
        Mode::Winter => (
            (68, 109, 170),
            (216, 238, 237),
            (244, 249, 243),
            (96, 157, 191),
        ),
        _ => (
            (34, 121, 186),
            (255, 219, 154),
            (196, 221, 69),
            (46, 131, 84),
        ),
    };
    let mist = mix(sky, light, 0.65);
    let t = (tick % 180) as f32 * TAU / 180.;
    c.gradient(0, h / 3, sky, (166, 222, 230));
    c.gradient(h / 3, h / 2, (166, 222, 230), light);
    // Flat cloud bases and rounded sunlit tops, drifting slowly out of view.
    for (x, y, size) in [(10, 30, 9), (30, 14, 20), (90, 27, 11), (57, 29, 14)] {
        let span = h / size;
        let extent = w + span * 10;
        let x = (x * w / 100 + 5 * span + ((tick / 16) % extent as u64) as i32) % extent - 5 * span;
        let y = y * h / 100;
        for i in -3i32..=3 {
            let d = r.random_range(span..=span * 4 / 3) * (5 - i.abs()) / 5;
            let x = x + i * span;
            c.oval(x, y - d, d + 1, d, mix(light, CREAM, 0.72));
            c.oval(x + 1, y - d / 2, d + 1, d / 2, mix(sky, CREAM, 0.68));
        }
    }
    let base = h / 2;
    for x in 0..w {
        let crest = (h as f32 * (0.39 + 0.036 * (x as f32 * 0.19).cos())) as i32;
        c.rect(x, crest, x, base, mix(sky, mist, 0.5));
    }
    peaks(c, r, mode, sky, light);
    // Low morning haze catches in the hollow below the spires.
    c.glow((w / 4, base), (w * 2 / 3, h / 7), light, 0.82);
    for x in 0..w {
        let d = x as f32 / w as f32;
        let edge = base + ((d * 14.).sin() * h as f32 * 0.035) as i32;
        let top = edge - r.random_range(0..=h / 12);
        c.rect(x, top, x, base + h / 8, mix(FIR, sky, 0.33));
    }
    let house = w * 62 / 100;
    let ledge = h * 58 / 100;
    // Wide swathes of light, separated by the cooler lee sides of the hills.
    for x in 0..w {
        let u = x as f32 / w as f32;
        for (ridge, offset, pitch) in [
            (0.51, 0.1, 0.05),
            (0.59, 2.1, 0.054),
            (0.72, -0.65, 0.069),
            (0.87, 2.8, 0.085),
        ] {
            let wave = (u * 5.8 + offset).cos();
            let start = ((ridge + pitch * wave) * h as f32) as i32;
            for y in start..h {
                let band = (y - start) as f32 / h as f32;
                let lit = (1.04 - 6.1 * band - 0.21 * (u * 5.8 + offset).sin()
                    + r.random_range(-0.09..0.09))
                .clamp(0., 1.);
                let dark = mix(shade, FIR, (ridge - 0.5) * 1.8);
                c.set(x, y, mix(dark, sunlit, lit));
            }
        }
    }
    let s = (h / 9).max(4);
    // A ribbon of worn grass leads to the front door.
    for y in ledge..h {
        let (x, half, depth) = path_at(w, h, y);
        let path = mix((208, 145, 73), CREAM, 0.46 + 0.17 * (depth * 13.).cos());
        c.rect(x - half - 1, y, x + half, y, mix(path, shade, 0.3));
        c.rect(x - half, y, x + half - 1, y, path);
    }
    fir(c, r, w / 4, ledge + 1, s * 3, shade);
    for i in 0..7 {
        let size = r.random_range(s * 2..=s * 3);
        fir(c, r, w * 77 / 100 + i * w / 30, ledge - i / 2, size, shade);
    }
    chalet(c, house, ledge, s);
    c.glow((w / 14, base - h / 9), (w / 2, h / 2), light, 0.67);
    flowers(c, r, mode, t, shade);
    for i in [0, 1] {
        let t = t + i as f32 * 2.7;
        let x = w * (2 + i * 5) / 10 + (t.cos() * w as f32 * 0.085) as i32;
        let y = h * 7 / 10 + ((t * 3.).sin() * h as f32 * 0.065) as i32;
        let flap = ((tick / 2) % 2) as i32;
        c.set(x, y, FIR);
        for d in [-1, 1] {
            c.rect(x + d, y - 1 - flap, x + d, y - flap, (252, 94, 32));
            c.set(x + d * (2 - flap), y - 1 - flap, CREAM);
        }
    }
}

fn peaks(c: &mut Canvas, r: &mut StdRng, mode: &Mode, sky: Rgb, light: Rgb) {
    let (w, h) = (c.width as i32, c.height as i32);
    let dark = mix(sky, (76, 51, 95), 0.64);
    let face = mix((184, 139, 145), light, 0.34);
    let snow = if *mode == Mode::Winter { 0.52 } else { 0.17 };
    // Left faces are interrupted by the shadow of each ascending buttress.
    // The crags widen abruptly into long fans of scree near the foot.
    for (peak, head, spread) in [
        (92, 22, 17),
        (76, 16, 16),
        (33, 29, 13),
        (54, 22, 12),
        (69, 11, 17),
        (39, 16, 12),
        (45, 7, 17),
        (50, 13, 11),
        (61, 25, 11),
    ] {
        let start = head * h / 100;
        let cx = w * peak / 100;
        for y in start..=h / 2 {
            let t = (y - start) as f32 / (h / 2 - start) as f32;
            let half = (w / 33).max(2)
                + ((0.55 * t + 0.45 * t * t) * spread as f32 * w as f32 / 100.) as i32;
            let dx = r.random_range(-1..=0);
            for x in -half + dx..=half + dx {
                let ray = x as f32 / half as f32;
                let ridge = (ray * 13.).cos() * 0.32 + (ray * 7. + t * 4.).sin() * 0.21;
                let slope = ray + ridge;
                let color = if t < snow - 0.16 * slope || (slope < -0.65 && ridge > 0.1 && t > 0.67)
                {
                    if slope < 0. {
                        CREAM
                    } else {
                        (205, 201, 218)
                    }
                } else if slope < -0.82 {
                    face
                } else if slope < -0.24 {
                    mix(dark, face, 0.5)
                } else if ridge < -0.16 {
                    mix(dark, sky, 0.46)
                } else {
                    dark
                };
                c.set(cx + x, y, mix(color, (167, 195, 220), t * t * 0.55));
            }
        }
    }
}

fn fir(c: &mut Canvas, r: &mut StdRng, x: i32, y: i32, height: i32, leaf: Rgb) {
    c.line(x, y, x, y - height, (81, 59, 48));
    for d in 1..height - 1 {
        let span = (d + r.random_range(0..height / 3)) / 5;
        let y = y - height + d;
        c.rect(x - span, y, x + span, y, FIR);
        c.rect(
            x - span,
            y,
            x - span / 2,
            y,
            mix(FIR, leaf, r.random_range(0.35..=1.0)),
        );
    }
}

fn chalet(c: &mut Canvas, x: i32, y: i32, s: i32) {
    let wood = (109, 57, 51);
    let side = (69, 45, 57);
    c.rect(x - s, y - s, x + s * 2, y, side);
    c.rect(x + s, y - s * 2 - 2, x + s + 1, y - s * 2 + 1, side);
    c.rect(
        x + s,
        y - s * 2 - 3,
        x + s + 2,
        y - s * 2 - 3,
        (177, 90, 52),
    );
    c.rect(x - s, y - s, x + s, y, (236, 184, 111));
    for d in 0..=s {
        let row = y - 2 * s + d;
        c.rect(x - d - 1, row, x + s + d + 1, row, (166, 67, 44));
        c.rect(x - d, row, x + d, row, wood);
        c.set(x - d - 1, row, (255, 169, 72));
        if d % 2 == 0 {
            c.rect(x + d + 1, row, x + d + s, row, (224, 104, 51));
        }
    }
    c.rect(x - 1, y - s + 1, x, y, side);
    c.set(x, y - s - 1, CREAM);
    c.set(x - s + 1, y - 2, side);
    c.rect(x + 2, y - s + 1, x + 3, y - 2, side);
    c.set(x + 2, y - 2, CREAM);
    c.rect(x + s + 1, y - s + 1, x + s + 2, y - 2, (248, 155, 69));
    c.line(x + s, y, x + 4 * s, y + s / 2, (78, 106, 52));
    c.line(x - s, y, x + s * 2, y, (117, 72, 48));
    for i in 2..6 {
        let post = x - s * i;
        c.rect(post, y - 2, post, y, (156, 104, 72));
        c.rect(post, y - 1, post + s, y - 1, (220, 183, 99));
    }
}

fn path_at(w: i32, h: i32, y: i32) -> (i32, i32, f32) {
    let ledge = h * 58 / 100;
    let depth = (y - ledge) as f32 / (h - ledge) as f32;
    let bend = 0.15 * depth + (depth * 7.3).sin() * (depth * 0.063 + 0.04);
    let half = 1 + (depth * depth * w as f32 * 0.072).round() as i32;
    (w * 62 / 100 - (bend * w as f32) as i32, half, depth)
}

fn flowers(c: &mut Canvas, r: &mut StdRng, mode: &Mode, t: f32, grass: Rgb) {
    let (w, h) = (c.width as i32, c.height as i32);
    let pink = if *mode == Mode::Blossom {
        (249, 125, 155)
    } else {
        (233, 95, 67)
    };
    for _ in 0..w * 4 {
        let x = r.random_range(0..w);
        let y = r.random_range(h * 63 / 100..h);
        let tone = [CREAM, (255, 211, 45), pink, (172, 125, 236)][r.random_range(0..4)];
        let (path, half, _) = path_at(w, h, y);
        if (x - path).abs() < half + 2 {
            continue;
        }
        if y < h * 4 / 5 {
            if r.random_ratio(1, 3) {
                c.set(x, y, mix(tone, grass, 0.21));
            }
            continue;
        }
        let dx = ((t * 2. + x as f32 * 0.14).sin() * 1.35).round() as i32;
        let top = y - r.random_range(1..=h / 12);
        let blade = mix(FIR, grass, r.random_range(0.05..1.0));
        c.line(x, y, x + dx, top, blade);
        if r.random_ratio(1, 2) {
            c.set(x + dx, top, tone);
            if y > h * 9 / 10 && r.random_ratio(1, 3) {
                c.set(x + dx - 1, top, tone);
                c.set(x + dx + 1, top, tone);
                c.set(x + dx, top - 1, CREAM);
                c.set(x + dx, top, (255, 192, 60));
            }
        }
    }
}
