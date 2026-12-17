//! Pontocho after rain. Paper lanterns and streetlights leave broken streaks
//! of gold and scarlet on the wet paving between the dark wooden facades.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const INK: Rgb = (16, 11, 24);
const GOLD: Rgb = (255, 184, 84);
const LIGHT: Rgb = (255, 240, 178);
const WOOD: Rgb = (116, 49, 39);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let [mist, lantern] = match mode {
        Mode::Winter => [(118, 211, 242), (253, 49, 61)],
        Mode::Autumn => [(241, 120, 67), (255, 85, 29)],
        Mode::Blossom => [(227, 123, 200), (250, 54, 102)],
        _ => [(92, 165, 208), (255, 31, 31)],
    };
    let mid = w * 51 / 100;
    let horizon = h * 52 / 100;
    let phase = (tick % 60) as f32 * TAU / 60.0;
    c.gradient(0, horizon, INK, mix(INK, mist, 0.6));
    c.gradient(horizon, h - 1, mix(INK, mist, 0.39), INK);
    // Stagger the skyline, with only a sliver of night sky above the cables.
    for i in -5..=5 {
        let x = mid + i * w / 20;
        let y = rng.random_range(h / 10..h * 3 / 10);
        let shade = mix(INK, mist, rng.random_range(0.08..0.24));
        c.rect(x, y, x + w / 20, horizon, shade);
        c.line(x, y, x, y - 3, shade);
        for j in (y + 2..horizon).step_by(4) {
            if rng.random_bool(0.5) {
                c.set(x + 1, j, mix(mist, GOLD, rng.random_range(0.4..0.8)));
            }
        }
    }
    for i in 0..3 {
        for x in mid - w / 4..mid + w / 4 {
            let u = (x - mid) as f32 / w as f32;
            let y = h * (14 + 6 * i) / 100
                - (h as f32 * (u * u * 5.0 + u * (0.6 - i as f32 * 0.52))) as i32;
            c.set(x, y, INK);
        }
    }
    let lights = [
        (0.23, lantern),
        (0.37, GOLD),
        (0.455, mist),
        (0.52, LIGHT),
        (0.59, lantern),
        (0.72, GOLD),
    ];
    // Small highlights on wet stones run towards the vanishing point.
    for y in horizon..h {
        let d = (y - horizon) as f32 / (h - horizon) as f32;
        let joint = ((1.0 + d * 5.0).ln() * 6.0).fract() < 0.18;
        for x in 0..w {
            let u = (x - mid) as f32 / w as f32;
            let mut color = mix(INK, mist, 0.07 + (1.0 - d) * 0.22);
            let grain = rng.random_range(0.18..1.0);
            let ripple = (phase * 2.0 + (y * 197 + x / 3) as f32).sin();
            for (position, light) in lights {
                let v = u - (position - 0.51) * (d + 0.12) - 0.011 * ripple;
                let falloff = (1.0 - v.abs() / (0.017 + d * 0.057)).max(0.0);
                let shine = falloff * grain * (0.95 + 0.12 * ripple);
                color = mix(color, light, shine.clamp(0.0, 1.0));
            }
            c.set(x, y, if joint { mix(color, INK, 0.58) } else { color });
        }
    }

    for side in [-1, 1] {
        facade(c, mid, horizon, side, mist, &mut rng);
    }
    // Suspended light at the end of the lane.
    c.glow((mid, horizon - 1), (w / 9, h / 6), GOLD, 0.57);
    c.glow((mid, h / 4), (w / 12, h / 7), GOLD, 0.54);
    c.oval(mid, h / 4, h / 40, h / 40, LIGHT);
    // Keep the closest lantern high on the right, and some quiet shadow
    // around it. The foreshortened repeats lead the eye down the alley.
    for (offset, level, scale) in [
        (5, 47, 2),
        (-7, 43, 3),
        (10, 39, 4),
        (-16, 32, 5),
        (18, 32, 6),
        (-32, 22, 8),
        (31, 19, 12),
    ] {
        let x = mid + offset * w / 100;
        let y = h * level / 100;
        let r = (h * scale / 100).max(1);
        let theta = phase + rng.random_range(0.0..TAU);
        let shift = (theta.sin() * r as f32 * 0.32).round() as i32;
        let hook = y - r * 2 - 2;
        c.line(x, hook, x + offset.signum() * r * 2, hook, INK);
        c.line(x, hook, x + shift, y, INK);
        let color = mix(lantern, GOLD, 0.06 + 0.06 * theta.cos());
        paper_shade(c, x + shift, y, r, color);
    }

    umbrella(c, mid, h * 73 / 100, (h + 4) / 11);
    for (x, y, r) in [
        (w / 12, h * 90 / 100, h / 6),
        (w * 81 / 100, h * 75 / 100, h / 7),
        (w * 93 / 100, h * 83 / 100, h / 5),
    ] {
        bamboo(c, x, y, r, &mut rng);
    }
    sushi_sign(c, w * 21 / 100, h * 86 / 100);
    let base = h - h / 14;
    let platform = (174, 85, 49);
    c.rect(w * 63 / 100, base - 1, w - 1, base + 1, (95, 42, 44));
    c.rect(w * 63 / 100, base + 2, w - 1, h - 1, INK);
    c.line(w * 63 / 100, base, w - 1, base, platform);
    c.glow((w * 78 / 100, base), (w / 5, h / 5), GOLD, 0.19);
    cat(c, w * 78 / 100, base, ((h + 8) / 42).max(1).min(w / 58));
}

fn facade(c: &mut Canvas, mid: i32, horizon: i32, side: i32, mist: Rgb, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    for x in w / 26..=mid {
        let px = mid + side * x;
        let u = x as f32 / w as f32;
        let depth = (u * h as f32).round() as i32;
        let y = horizon + depth;
        let eave = horizon - depth + side * depth / 8;
        let screen = horizon - depth / 3;
        let beam = mix(WOOD, INK, rng.random_range(0.4..0.88));
        let haze = (0.24 - u).max(0.0);
        let shade = mix(INK, mist, haze);
        let roof = (horizon - depth * 4).max(0);
        c.line(px, roof, px, y, shade);
        // Uneven beams, narrow plaster reveals and the lip of the tiled roof.
        if x % 4 != 0 {
            c.rect(px, roof, px, eave, beam);
        }
        c.line(px, eave - depth / 3, px, eave, shade);
        c.set(px, eave - depth / 3, mix(mist, INK, 0.6));
        c.line(px, eave + 1, px, screen, beam);
        c.set(px, eave + 1, mix(WOOD, GOLD, rng.random_range(0.02..0.42)));
        if x % 4 == 0 {
            c.line(px, eave + 1, px, screen, shade);
        }
        let panel = (u.ln() * 8.0).abs() as i32;
        let lit = if side > 0 {
            panel % 3 == 0
        } else {
            panel % 4 != 0
        };
        if panel % 5 != 0 && x % 3 != 0 {
            let lamp = if lit {
                mix((188, 61, 24), GOLD, rng.random_range(0.1..0.7))
            } else {
                beam
            };
            let end = y - depth / 5;
            for row in screen + 1..end {
                let t = (row - screen) as f32 / (end - screen) as f32;
                let light = (1.0 - (t - 0.52).abs() * 1.8).max(0.10);
                c.set(px, row, mix(shade, lamp, light));
            }
            c.set(px, screen + depth / 3, shade);
            c.set(px, horizon + depth / 2, shade);
        }
        // Raised wooden thresholds and narrow stone gutters.
        let foot = mix(beam, mist, rng.random_range(0.02..0.28));
        c.line(px, y, px, y + depth / 4, foot);
        c.set(px, y + depth / 4, shade);
        c.set(px, y + depth / 3, mix(foot, GOLD, 0.26));
    }
}

fn paper_shade(c: &mut Canvas, x: i32, y: i32, r: i32, red: Rgb) {
    let ry = r + r / 4;
    c.glow((x, y), (r * 3 + 2, r * 3 + 2), red, 0.48);
    for dy in -ry..=ry {
        let v = dy as f32 / (ry as f32 + 0.35);
        let span = (r as f32 * (1.0 - v.powi(4)).sqrt()).round() as i32;
        for dx in -span..=span {
            let u = dx as f32 / (r as f32 + 0.5);
            let distance = (u + 0.18).powi(2) + v * v;
            let light = (1.0 - distance * 1.6).max(0.0);
            let paper = mix(red, GOLD, light * 0.89);
            let rib = if (dy + ry) % 3 == 0 { 0.17 } else { 0.0 };
            c.set(
                x + dx,
                y + dy,
                mix(paper, (82, 9, 33), (distance * 0.21 + rib).min(1.0)),
            );
        }
    }
    for y in [y - ry, y + ry] {
        c.line(x - r / 2, y, x + r / 2, y, INK);
    }
    if r > 2 {
        c.line(x, y + ry + 1, x, y + ry + r / 2, red);
        c.line(x - r + 1, y - ry / 2, x - r + 1, y, (255, 149, 73));
    }
}

fn umbrella(c: &mut Canvas, x: i32, y: i32, r: i32) {
    let edge = y - r * 2;
    let hem = y - (r * 3 / 5).max(2);
    let shoulder = edge + (r * 3 / 5).max(2);
    let coat = (43, 47, 86);
    let shade = (37, 25, 52);
    let rim = (241, 130, 73);
    let width = ((r + 1) / 3).max(1);

    // Reflected indigo between the pools of lantern light. A lifted heel
    // and a sliver of light between the legs keep the stride legible.
    c.glow((x, y), (r, 3), shade, 0.79);
    for d in 1..=r {
        let px = x + d % 3 - 1;
        c.glow(
            (px, y + d),
            (width + 1, 1),
            coat,
            0.65 - d as f32 * 0.5 / r as f32,
        );
    }
    for side in [-1, 1] {
        let foot = x + side * (r / 5).max(1);
        let heel = y - if side > 0 { (r / 7).max(1) } else { 0 };
        let thigh = x + side * (r / 8).max(1);
        for i in 0..=r / 10 {
            c.line(thigh + side * i, hem, foot + side * i, heel, shade);
        }
        c.line(foot, heel, foot + side * (r / 7), heel, (105, 61, 65));
    }

    // Flared raincoat, a lit sleeve and a vermilion scarf below the hair.
    let sleeve = (r / 4).max(1);
    let collar = (r / 6).max(1);
    let elbow = shoulder + r / 3;
    c.polygon(
        &[
            (x - collar, shoulder),
            (x + collar, shoulder),
            (x + sleeve, elbow),
            (x + width, hem),
            (x - width, hem),
            (x - sleeve, elbow),
        ],
        coat,
    );
    c.line(x - collar, shoulder, x - width, elbow, rim);
    c.line(x - width, elbow, x - width, hem, (186, 91, 62));
    c.line(x + sleeve, elbow, x + width, hem, shade);
    c.oval(x, shoulder - collar - 1, (r + 1) / 6, collar, shade);
    c.rect(
        x - collar,
        shoulder,
        x + collar,
        shoulder + r / 14,
        (209, 54, 41),
    );
    c.set(x - collar, shoulder, GOLD);
    if r >= 7 {
        let strap = (126, 62, 51);
        c.line(x - collar, shoulder + 1, x + sleeve, hem - r / 4, strap);
        c.rect(x + sleeve - 1, hem - r / 3, x + width + 1, hem - 1, strap);
        c.set(x + sleeve, hem - r / 3, GOLD);
    }

    // The shaft passes just to one side of the head.
    let x = x - sleeve;
    c.line(x, edge, x, elbow, shade);
    // Lit panels meet at the ferrule. The scallops break up the lower rim.
    let top = edge - (r * 2 / 3).max(2);
    for dx in -r..=r {
        let u = dx as f32 / r as f32;
        let arc = ((edge - top) as f32 * (1. - u * u).sqrt()).round() as i32;
        let seam = (u.abs() * 3.).fract();
        let bottom = edge - i32::from(r >= 7 && (0.25..0.75).contains(&seam));
        let color = mix((177, 27, 47), (255, 104, 49), 0.32 - u * 0.22 + seam * 0.38);
        c.rect(x + dx, edge - arc, x + dx, bottom, color);
        c.set(x + dx, bottom, (104, 24, 49));
        c.set(x + dx, edge - arc, mix(LIGHT, rim, 0.45 + 0.45 * u));
    }
    c.set(x, top - 1, WOOD);
}

// Vertical すし (sushi). Paint both kana onto the paper so the terminal's
// CJK font and double-width character handling never affect alignment.
fn sushi_sign(c: &mut Canvas, x: i32, base: i32) {
    #[rustfmt::skip]
    const KANA: &[&str] = &[
        "....#..",
        "#######",
        "....#..",
        "..###..",
        ".#..#..",
        "..###..",
        "....#..",
        "..##...",
        ".......",
        ".......",
        ".#.....",
        ".#.....",
        ".#.....",
        ".#.....",
        ".#....#",
        ".#...#.",
        "..###..",
    ];
    #[rustfmt::skip]
    const SMALL: &[&str] = &[
        "...#.",
        "#####",
        "...#.",
        ".###.",
        ".#.#.",
        ".###.",
        "..#..",
        ".....",
        ".#...",
        ".#...",
        ".#...",
        ".#..#",
        "..##.",
    ];
    let h = c.height as i32;
    let kana = if h < 46 { SMALL } else { KANA };
    let s = ((h + 17) / 60).max(1);
    let pad = (h / 31).max(1);
    let width = kana[0].len() as i32 * s;
    let left = x - width / 2;
    let right = left + width - 1;
    let top = base - kana.len() as i32 * s - pad * 2 - 1;
    let l = left - pad - 1;
    let r = right + pad + 1;
    c.glow((x, base), (r - l, h / 5), GOLD, 0.46);
    c.rect(l, top, r, base, WOOD);
    c.rect(l - 1, top, r + 1, top, INK);
    c.rect(l - 1, base, r + 1, base, INK);
    for post in [l, r] {
        c.rect(post, base, post + s - 1, base + pad, WOOD);
    }
    for px in l + 1..r {
        let light = 1. - ((px - x) as f32 / (r - x) as f32).powi(2);
        c.rect(
            px,
            top + 1,
            px,
            base - 1,
            mix((248, 103, 39), (255, 222, 152), light),
        );
    }
    for (dy, row) in kana.iter().enumerate() {
        for (dx, pixel) in row.bytes().enumerate() {
            if pixel == b'#' {
                let px = left + dx as i32 * s;
                let py = top + pad + 1 + dy as i32 * s;
                c.rect(px, py, px + s - 1, py + s - 1, (127, 30, 30));
            }
        }
    }
}

fn bamboo(c: &mut Canvas, x: i32, y: i32, r: i32, rng: &mut StdRng) {
    c.rect(x - r / 2, y - r / 2, x + r / 2, y, INK);
    c.line(x - r / 2, y - r / 2, x + r / 2, y - r / 2, WOOD);
    for i in -2..=2 {
        let left = x + i * r / 3;
        let top = y - r - rng.random_range(1..=r);
        c.line(x, y - r / 2, left, top, (56, 68, 57));
        for j in 0..3 {
            let px = left + (x - left) * j / 4;
            let py = top + (y - r / 2 - top) * j / 4;
            let side = if j % 2 == 0 { 1 } else { -1 };
            let leaf = if i >= 0 { (74, 104, 64) } else { (27, 54, 57) };
            c.polygon(
                &[(px, py), (px + side * r / 2, py + r / 3), (px, py + 1)],
                leaf,
            );
            c.set(px, py, (134, 146, 69));
        }
    }
}

fn cat(c: &mut Canvas, x: i32, y: i32, s: i32) {
    // A curled tail, two pointed ears and a cream muzzle.
    let rows = [
        ".a.....a.........",
        ".aa...aa..aaaaa..",
        ".aaaaaaa.aaaooaa.",
        "aaaoaoaaaaoaaoaaa",
        "axxcccxxoaoaaaooa",
        ".cccxcccoooooooaa",
        "..ccccccaacaaaaa.",
        "...cccxxcccoooo..",
    ];
    c.oval(x, y, 9 * s, s - 1, (54, 25, 30));
    for (dy, row) in rows.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let color = match ch {
                b'x' => INK,
                b'a' => (245, 135, 58),
                b'o' => (180, 66, 34),
                b'c' => (255, 223, 151),
                _ => continue,
            };
            let px = x + (dx as i32 - 8) * s;
            let py = y + (dy as i32 - 8) * s;
            c.rect(px, py, px + s - 1, py + s - 1, color);
        }
    }
}
