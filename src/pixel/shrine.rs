//! Looking uphill between two receding rows of vermilion lanterns.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const INK: Rgb = (35, 29, 52);
const TILE: Rgb = (38, 51, 72);
const MOSS: Rgb = (26, 73, 65);
const GOLD: Rgb = (255, 164, 52);
const LIGHT: Rgb = (255, 241, 161);
const RED: Rgb = (202, 44, 27);
const WOOD: Rgb = (118, 31, 31);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let (sun, petal, leaf) = match mode {
        Mode::Autumn => ((255, 206, 117), (249, 86, 45), (222, 90, 29)),
        Mode::Winter => ((197, 234, 255), (237, 247, 255), (135, 186, 212)),
        Mode::Blossom => ((255, 217, 180), (255, 151, 185), (239, 117, 153)),
        _ => ((255, 236, 146), (255, 149, 173), (127, 163, 53)),
    };
    let top = h * 48 / 100;
    let cx = w * 54 / 100;
    c.gradient(0, top, mix(leaf, sun, 0.64), sun);
    c.gradient(top, h - 1, MOSS, INK);

    // Silhouettes of hinoki behind sunlit branches and the shrine.
    for _ in 0..w / 3 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(top..=h);
        let color = mix(sun, MOSS, rng.random_range(0.1..0.48));
        let shift = rng.random_range(-4..=4);
        for i in 0..rng.random_range(1..=w / 24) {
            c.line(x + i, 0, x + i + shift, y, color);
        }
    }
    for side in [-1, 1] {
        let left = if side < 0 { 0 } else { w - 1 };
        let inward = |x: i32| left - side * x * w / 100;
        for (root, bend, size) in [(31, 24, 2), (18, 26, 3), (10, 13, 4), (1, 4, 8)] {
            let shade = mix(INK, MOSS, root as f32 / 42.0);
            let root_y = h * (87 - root) / 100;
            let r = size * h / 56;
            for i in -r..=r {
                let x = inward(root) + i;
                c.line(x, root_y, inward(bend) + i, 0, shade);
                c.line(
                    x,
                    root_y,
                    inward(root + size * 2) + i,
                    root_y + h / 9,
                    shade,
                );
            }
            c.line(inward(bend), h / 4, inward(bend + 15), h / 9, shade);
            c.line(inward(bend + 12), h / 7, inward(bend + 22), 0, shade);
        }
    }
    // Dabs of foliage cluster along the branches. Leave a gap in the canopy
    // above the ridge, where the afternoon sun reaches the path.
    for _ in 0..w * 4 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(0..h);
        let dist = (x - cx).abs() as f32 / w as f32;
        let edge = dist * 1.6 - y as f32 / h as f32 * 0.53;
        if edge < rng.random_range(0.0..0.28) && y > h / 12 {
            continue;
        }
        let size = rng.random_range(1..=h / 9);
        let shade = (1.03 - edge - y as f32 / h as f32 * 0.56 + rng.random_range(-0.19..0.19))
            .clamp(0.0, 1.0);
        let base = if shade < 0.44 {
            mix(INK, MOSS, shade * 2.2)
        } else {
            mix(MOSS, leaf, (shade - 0.44) * 1.78)
        };
        c.oval(x, y, size, size / 2, base);
        let light = mix(base, sun, shade.powi(2) * 0.82);
        for _ in 0..size * 2 {
            let dx = rng.random_range(-size..=size);
            let dy = rng.random_range(-size / 2..=size / 2);
            c.set(x + dx, y + dy, light);
        }
    }
    for side in [-1, 1] {
        let start = if side < 0 { 0 } else { w - 1 };
        for _ in 0..5 {
            let from = start - side * rng.random_range(0..w / 3);
            let bend = from - side * w / 9;
            c.line(from, 0, bend, h / 9, TILE);
            c.line(bend, h / 9, bend - side * w / 10, h / 13, TILE);
            c.line(bend, h / 9, bend - side * w / 8, h / 6, MOSS);
        }
    }
    brook(c, top, tick, &mut rng);
    steps(c, cx, top, &mut rng);
    sanctuary(c, cx, top, (h / 4).min(w / 6));
    c.glow((cx + h / 12, top - h / 4), (w / 4, h / 3), sun, 0.38);

    // The projected gap between one pair and the next grows towards us.
    for (i, t) in [0.05, 0.14, 0.27, 0.47, 0.72, 1.05].into_iter().enumerate() {
        let y = top + ((h - top) as f32 * t) as i32;
        let half = (w as f32 * (0.104 + 0.29 * t)) as i32;
        let center = cx - ((w as f32 * 0.082) * t) as i32;
        let r = (h as f32 * (0.012 + 0.080 * t)).round() as i32;
        for side in [-1, 1] {
            let x = center + side * half;
            let post = (h as f32 * (0.136 + 0.56 * t)).round() as i32;
            let flicker = ((tick % 60) as f32 * TAU / 60.0 + i as f32).sin();
            lantern(c, x, y, post, r.max(1), flicker);
        }
    }

    // Dappled light along the posts and foliage at their feet.
    for side in [-1, 1] {
        for _ in 0..w / 2 {
            let x = if side < 0 {
                rng.random_range(0..w / 6)
            } else {
                rng.random_range(w * 4 / 5..w)
            };
            let y = rng.random_range(h * 2 / 3..h);
            if side < 0 && y > h * 4 / 5 || side > 0 && x < w * 9 / 10 && y > h * 5 / 6 {
                c.line(
                    x,
                    y,
                    x + side * 2,
                    y - 2,
                    mix(MOSS, leaf, rng.random_range(0.0..0.71)),
                );
            }
        }
        c.glow((cx + side * w / 4, h * 2 / 5), (w / 5, h / 3), GOLD, 0.12);
    }
    // Pink blossoms nearest the viewer, with loose petals crossing the staircase.
    for _ in 0..w / 2 {
        let x = rng.random_range(0..w);
        let y = rng.random_range(0..=h / 7);
        if (x - cx).abs() < w / 3 && y > h / 20 {
            continue;
        }
        let size = rng.random_range(1..=h / 14);
        c.oval(x, y, size, size / 2, mix(petal, WOOD, 0.55));
        for _ in 0..size * 3 {
            let dx = rng.random_range(-size..=size);
            let dy = rng.random_range(-size..=size / 2);
            c.set(
                x + dx,
                y + dy,
                mix(petal, LIGHT, rng.random_range(0.0..0.55)),
            );
        }
    }
    for _ in 0..w / 3 {
        let origin = rng.random_range(0..w);
        let t = (rng.random_range(0..180) + (tick % 180) as i32) % 180;
        let wave = (t as f32 * TAU / 45.0 + origin as f32).sin();
        let x = (origin - t / 9 + (wave * 2.0) as i32).rem_euclid(w);
        let y = h * t / 180;
        c.set(x, y, mix(petal, LIGHT, 0.37));
        if wave > 0.6 {
            c.set(x + 1, y, petal);
        }
    }
}

fn steps(c: &mut Canvas, cx: i32, top: i32, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut y = top;
    while y < h {
        let t = (y - top) as f32 / (h - top) as f32;
        let center = cx - (w as f32 * t * 0.08) as i32;
        let r = (w as f32 * (0.08 + t * 0.29)) as i32;
        let rise = 2 + (t * t * h as f32 * 0.105) as i32;
        let mut x = center - r;
        while x <= center + r {
            let end = (x + rng.random_range(2..=r)).min(center + r);
            let lit = mix((181, 172, 140), (239, 208, 156), rng.random_range(0.0..1.0));
            let sky = 1.0 - ((x - center) as f32 / r as f32).abs();
            let stone = mix(TILE, lit, 0.18 + sky * 0.58);
            let lip = y + rng.random_range(0..=rise / 4);
            c.rect(x, y, end, y + rise - 1, INK);
            c.rect(x, lip, end - 1, y + rise - 1, mix(TILE, stone, 0.20));
            c.rect(x, lip, end, lip + rise / 3, stone);
            for _ in 0..(end - x) / 2 {
                let dx = rng.random_range(x..=end);
                c.set(dx, lip, mix(stone, LIGHT, rng.random_range(0.12..0.5)));
            }
            x = end + 1;
        }
        y += rise;
    }
}

fn brook(c: &mut Canvas, top: i32, tick: u64, rng: &mut StdRng) {
    let (w, h) = (c.width as i32, c.height as i32);
    for y in top..h {
        let t = (y - top) as f32 / (h - top) as f32;
        let phase = (tick % 90) as f32 * TAU / 90.0 + y as f32;
        let x = (w as f32 * (0.76 + 0.26 * t + (t * 11.0).sin() * 0.03)) as i32;
        let r = (w as f32 * (0.02 + t * 0.065)) as i32;
        let tint = mix((121, 201, 187), (34, 80, 121), t);
        c.rect(x - r, y, x + r, y, tint);
        let glint = x + (phase.sin() * r as f32 * 0.6) as i32;
        c.rect(
            glint,
            y,
            glint + rng.random_range(0..=r / 2),
            y,
            (200, 232, 206),
        );
        if y % 3 == 0 {
            c.oval(x - r, y, rng.random_range(1..=3), 1, MOSS);
        }
    }
}

fn sanctuary(c: &mut Canvas, x: i32, base: i32, r: i32) {
    let wall = r * 2 / 3;
    let lip = base - r / 2;
    c.rect(x - wall, lip, x + wall, base, WOOD);
    c.rect(x - wall / 3, lip, x + wall / 3, base, INK);
    for side in [-1, 1] {
        let beam = x + side * wall;
        c.rect(beam - 1, lip, beam + 1, base, RED);
        let pane = x + side * wall * 2 / 3;
        c.rect(pane - 1, lip + 1, pane + 1, base - 1, GOLD);
        c.line(pane, lip + 1, pane, base - 1, WOOD);
        c.line(x + side * wall / 3, lip, x + side * wall / 3, base, RED);
    }
    for dx in -r..=r {
        let t = dx.abs() as f32 / r as f32;
        let edge = lip - (t.powi(4) * r as f32 * 0.23) as i32;
        let roof = edge - ((1.0 - t).min(0.8) * r as f32 * 0.59) as i32;
        c.rect(x + dx, roof, x + dx, edge, TILE);
        c.set(x + dx, edge - 1, INK);
        c.set(x + dx, edge, RED);
    }
    let peak = lip - (r as f32 * 0.47) as i32;
    c.line(x - r / 4, peak - 1, x + r / 4, peak - 1, TILE);
    c.set(x, lip, GOLD);
    c.line(x - r / 2, lip + 1, x + r / 2, lip + 1, WOOD);
    c.line(x - r * 2 / 3, base - 1, x + r * 2 / 3, base - 1, INK);
    c.line(x - r * 2 / 3, base, x + r * 2 / 3, base, (116, 94, 83));
}

fn lantern(c: &mut Canvas, x: i32, base: i32, height: i32, r: i32, flicker: f32) {
    let top = base - height;
    let half = (r - 1) / 2;
    c.rect(x - half, top, x + half, base, WOOD);
    c.rect(x - half, top, x, base, RED);
    if half > 0 {
        c.line(x - half, top, x - half, base, (255, 97, 51));
    }
    c.rect(x - r / 2 - 1, base - 1, x + r / 2 + 1, base, TILE);
    c.rect(x - r, top - r, x + r, top + r, WOOD);
    c.rect(x - r, top + r, x + r, top + r, RED);
    let light = mix(GOLD, LIGHT, 0.75 + 0.15 * flicker);
    let pane = (r - 1).max(0);
    c.rect(x - pane, top - pane, x + pane, top + pane, GOLD);
    c.rect(x - pane, top - pane, x + pane / 2, top + pane, light);
    if r >= 3 {
        c.line(x + pane / 2, top - pane, x + pane / 2, top + pane, WOOD);
        c.line(x - pane, top - r / 2, x + pane, top - r / 2, WOOD);
        c.line(x - pane, top + r / 2, x + pane, top + r / 2, WOOD);
    }
    if r >= 3 {
        for offset in [-1, 1] {
            c.line(
                x + offset * (r - 1),
                top + r,
                x + offset * half,
                top + r * 2,
                WOOD,
            );
            c.line(x + offset * r, top + r, x + offset * half, top + r * 2, RED);
        }
        c.line(x - r - 1, top + r, x + r + 1, top + r, RED);
        c.line(x - half, base - r, x + half, base - r, WOOD);
        c.line(x - half, base - r - 1, x + half, base - r - 1, GOLD);
    }
    let eave = top - r;
    c.rect(x - r - 1, eave, x + r + 1, eave, INK);
    if r > 1 {
        c.rect(x - r, eave + 1, x + r, eave + 1, RED);
    }
    for dy in 1..=r / 2 + 1 {
        let len = r + 1 - dy;
        c.line(x - len, eave - dy, x + len, eave - dy, TILE);
        c.set(x - len, eave - dy, (104, 104, 121));
    }
    if r >= 3 {
        for i in [-1, 0, 1] {
            c.line(
                x + i * r / 3,
                eave - r / 2 - 1,
                x + i * r / 2,
                eave - 1,
                (73, 76, 88),
            );
        }
        c.line(
            x - r / 2,
            eave - r / 2 - 1,
            x + r / 2,
            eave - r / 2 - 1,
            (131, 115, 105),
        );
    }
    c.glow((x, top), (r * 3, r * 3), GOLD, 0.19 + 0.04 * flicker);
}
