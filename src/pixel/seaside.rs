//! Across the cove from a cliffside village. The sun sets between two
//! headlands, leaving the steps and the cottage façade in raking light.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const CREAM: Rgb = (255, 243, 201);
const INK: Rgb = (38, 43, 70);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let mut rng = StdRng::seed_from_u64(seed);
    let r = &mut rng;
    let (w, h) = (c.width as i32, c.height as i32);
    let x = |n: i32| (w * n + 50) / 100;
    let y = |n: i32| (h * n + 28) / 56;
    let t = (tick % 240) as f32 * TAU / 240.0;
    let (high, dusk, light, sea, petals) = match mode {
        Mode::Winter => (
            (48, 65, 136),
            (144, 161, 205),
            (255, 212, 177),
            (99, 163, 195),
            (146, 151, 241),
        ),
        Mode::Autumn => (
            (88, 61, 125),
            (229, 103, 103),
            (255, 175, 59),
            (58, 145, 163),
            (238, 76, 45),
        ),
        Mode::Blossom => (
            (104, 76, 171),
            (234, 144, 177),
            (255, 188, 144),
            (74, 181, 198),
            (255, 118, 175),
        ),
        _ => (
            (54, 93, 171),
            (226, 145, 159),
            (255, 195, 118),
            (47, 193, 188),
            (229, 66, 100),
        ),
    };
    let horizon = y(25);
    let sx = x(30);
    let sy = y(17);
    let radius = (h / 10).max(3);
    c.gradient(0, y(17), high, dusk);
    c.gradient(y(17), horizon, dusk, light);
    for j in 0..horizon {
        for i in 0..w {
            let d = ((i - sx).pow(2) + (j - sy).pow(2)) as f32 / (radius * radius) as f32;
            c.set(
                i,
                j,
                mix(c.get(i, j).unwrap(), light, 0.87 * (-0.15 * d).exp()),
            );
        }
    }
    for (cx, cy, width) in [
        (0, 13, 16),
        (55, 16, 14),
        (51, 6, 9),
        (72, 9, 13),
        (2, 6, 7),
        (19, 5, 6),
    ] {
        for _ in 0..12 {
            let dx: i32 = r.random_range(-width..=width);
            let dy = r.random_range(0..=(width - dx.abs()) / 3);
            let len = x(r.random_range(2..7));
            let (a, b) = (x(cx + dx), y(cy - dy));
            c.oval(a, b, len, y(1), mix(dusk, high, 0.26 + dy as f32 * 0.06));
            c.line(a - len, b + y(1), a + len, b + y(1), mix(light, dusk, 0.3));
        }
    }
    c.oval(sx, sy, radius, radius, (255, 248, 198));
    c.rect(
        sx - radius - 1,
        sy + radius / 2,
        sx - radius / 2,
        sy + radius / 2,
        light,
    );
    c.polygon(
        &[
            (x(32), horizon),
            (x(44), y(20)),
            (x(48), y(20)),
            (x(54), y(15)),
            (x(85), horizon),
        ],
        mix(high, dusk, 0.6),
    );
    c.polygon(
        &[(x(40), horizon), (x(53), y(18)), (x(68), horizon)],
        mix(high, dusk, 0.3),
    );

    c.gradient(horizon, h - 1, (47, 91, 155), sea);
    for row in horizon..h {
        let wave = (row as f32 * 1.6 + t * 3.).sin();
        for col in 0..x(65) {
            let g = (-((col - sx).abs() as f32) / (w as f32 * 0.13)).exp() * (h - row) as f32
                / h as f32;
            c.set(col, row, mix(c.get(col, row).unwrap(), light, g));
        }
        for _ in 0..7 {
            let col = r.random_range(0..x(65));
            let tint = if r.random_bool(0.5) {
                INK
            } else {
                (155, 226, 207)
            };
            let color = mix(c.get(col, row).unwrap(), tint, 0.31 + 0.12 * wave);
            let shift = (wave * (col % 4) as f32).round() as i32;
            c.rect(
                col + shift,
                row,
                col + shift + r.random_range(1..=w / 20),
                row,
                color,
            );
        }
        let d = radius / 2 + (row - horizon) / 4;
        for _ in 0..r.random_range(1..=3) {
            let i = sx + r.random_range(-d..d) + (2. * wave).round() as i32;
            let glow = mix(light, CREAM, 0.5 + 0.5 * (t * 5. + (i + row) as f32).sin());
            c.line(i, row, i + r.random_range(0..=w / 25), row, glow);
        }
    }

    // Stacked houses cling to the sun-facing side of the distant rocks.
    c.polygon(
        &[
            (0, y(13)),
            (x(8), y(16)),
            (x(17), y(22)),
            (x(23), y(29)),
            (0, y(31)),
        ],
        (67, 63, 101),
    );
    for n in 0..26 {
        let i = r.random_range(0..x(18));
        let j = y(17) + i * h / (3 * w) + n / 7;
        let width = r.random_range(1..=x(3));
        c.rect(
            i,
            j,
            i + width,
            j + y(3),
            mix(dusk, light, r.random::<f32>()),
        );
        c.rect(i, j, i, j + y(3), mix(high, dusk, 0.2));
        c.set(i + 1, j + 1, INK);
    }
    for i in 0..x(23) {
        let j = y(28) + (i as f32 * 0.42).sin().round() as i32;
        c.rect(i, j - r.random_range(0..=y(4)), i, j, INK);
        c.set(i, j + 1, (130, 176, 194));
    }
    let mast = x(14) + (t.sin() * x(6) as f32).round() as i32;
    let base = y(39) + (t * 4.).sin().round() as i32;
    c.line(mast, base - y(9), mast, base, INK);
    c.polygon(
        &[
            (mast - 1, base - y(9)),
            (mast - 1, base - 1),
            (mast - y(5), base - 1),
        ],
        CREAM,
    );
    c.polygon(
        &[
            (mast + 1, base - y(7)),
            (mast + 1, base - 1),
            (mast + y(4), base - 1),
        ],
        (239, 110, 66),
    );
    c.rect(mast - y(5), base, mast + y(4), base, INK);
    c.rect(mast - y(4), base + 1, mast + y(3), base + 1, INK);
    c.line(
        mast - 1,
        base + 2,
        mast + y(8),
        base + 2,
        mix(sea, CREAM, 0.53),
    );
    for (i, j) in [(32, 8), (38, 6), (41, 10)] {
        let px = x(i) + (t.sin() * x(7) as f32) as i32;
        let py = y(j) + ((t * 2. + j as f32).sin() * 2.).round() as i32;
        c.line(px - 2, py - 1, px, py, INK);
        c.line(px, py, px + 2, py - 2, INK);
    }
    // Broken pale surf rims the foot of the near headland.
    for j in y(33)..h {
        let i = x(55) - (j - y(33)) * w / (h * 2) + r.random_range(-1..=1);
        let surge = (t * 4. + j as f32 * 0.4).sin();
        c.rect(
            i - 3 - surge.round() as i32,
            j,
            w,
            j,
            mix(sea, CREAM, 0.53 + 0.24 * surge),
        );
        c.rect(i, j, w, j, INK);
    }
    for i in (x(54)..w).step_by(4) {
        let top = y(34);
        let d = r.random_range(y(5)..=y(16));
        c.polygon(
            &[
                (i, top),
                (i + 6, top),
                (i - 4, top + d),
                (i - 8, top + d + 1),
            ],
            (142, 82, 96),
        );
        c.polygon(&[(i, top), (i + 5, top), (i - 7, top + d)], (234, 145, 96));
        c.line(i, top, i - 4, top + d / 2, light);
    }
    for (i, j, s) in [(51, 26, 4), (58, 23, 5), (95, 22, 6), (58, 28, 5)] {
        foliage(c, r, x(i), y(j), y(s), None);
    }
    cottage(c, r, x(70), y(34), (w / 10).min(h / 5), t);
    for i in 0..11 {
        let px = x(69 + i * i / 6);
        let py = y(35 + 2 * i);
        c.rect(
            px - x(3 + i / 2),
            py,
            px + x(3 + i / 2),
            py + y(2),
            (160, 86, 80),
        );
        c.rect(
            px - x(3 + i / 2),
            py,
            px + x(3 + i / 2),
            py + y(1) - 1,
            (246, 169, 96),
        );
    }
    c.polygon(
        &[
            (w, y(34)),
            (x(94), y(25)),
            (x(88), y(6)),
            (x(91), y(6)),
            (w, y(21)),
        ],
        INK,
    );
    c.line(x(94), y(17), x(80), y(4), INK);
    for (i, j, s) in [
        (100, 3, 11),
        (85, 3, 8),
        (73, 2, 6),
        (97, 10, 5),
        (94, 31, 6),
        (82, 36, 6),
        (88, 44, 10),
        (98, 52, 10),
        (59, 35, 3),
        (55, 34, 4),
        (60, 43, 5),
        (52, 48, 4),
        (48, 54, 9),
        (64, 52, 6),
        (1, 55, 8),
        (11, 56, 4),
    ] {
        foliage(c, r, x(i), y(j), y(s), None);
    }
    for (i, j, s) in [
        (80, 22, 3),
        (81, 25, 2),
        (80, 29, 2),
        (61, 33, 3),
        (54, 35, 3),
        (86, 38, 5),
        (92, 41, 5),
        (61, 46, 3),
        (52, 51, 3),
        (2, 53, 4),
    ] {
        foliage(c, r, x(i), y(j), y(s), Some(petals));
    }
}

fn foliage(c: &mut Canvas, r: &mut StdRng, x: i32, y: i32, s: i32, petals: Option<Rgb>) {
    let cl = if let Some(accent) = petals {
        [
            (86, 37, 69),
            mix(INK, accent, 0.72),
            accent,
            mix(accent, CREAM, 0.38),
            mix(accent, CREAM, 0.7),
        ]
    } else {
        [
            (20, 43, 64),
            (29, 72, 81),
            (41, 96, 82),
            (113, 165, 84),
            (247, 203, 103),
        ]
    };
    for _ in 0..3 * s {
        let dx = r.random_range(-s..=s);
        let dy = r.random_range(-s / 2..=s / 2);
        let l = ((-(dx + dy) * 2 / s) + r.random_range(0..=1) + 1).clamp(0, 3) as usize;
        c.oval(x + dx, y + dy, s / 3 + 1, s / 4, cl[l]);
        c.set(x + dx - 1, y + dy - 1, cl[l + 1]);
    }
}

fn cottage(c: &mut Canvas, r: &mut StdRng, x: i32, base: i32, s: i32, t: f32) {
    let y = base - s - 2;
    let peak = y - s;
    let cream = (255, 222, 162);
    c.rect(x - s, y, x + s, base, cream);
    c.rect(x + s, y, x + 2 * s, base, (159, 100, 114));
    c.rect(x + s * 3 / 2, peak - 2, x + s * 3 / 2 + 2, y, (178, 98, 78));
    c.line(x + s * 3 / 2, peak - 2, x + s * 3 / 2, y, CREAM);
    c.rect(
        x + s * 3 / 2 - 1,
        peak - 3,
        x + s * 3 / 2 + 3,
        peak - 2,
        (179, 51, 52),
    );
    for j in 0..=s {
        c.rect(x - j, peak + j, x + j, peak + j, cream);
        c.rect(x + j, peak + j, x + s + j + 1, peak + j, (227, 88, 56));
        for _ in 0..s / 3 {
            let dx = x + j + r.random_range(1..=s);
            c.set(
                dx,
                peak + j,
                if dx % 2 == 0 {
                    (176, 58, 52)
                } else {
                    (248, 148, 80)
                },
            );
        }
        c.set(x - j - 1, peak + j, (255, 149, 88));
        c.set(x - j, peak + j, (176, 55, 51));
        c.set(x + j, peak + j, (126, 46, 68));
    }
    c.oval(x, peak + s * 2 / 3, s / 5, s / 5, (165, 94, 83));
    c.oval(x, peak + s * 2 / 3, s / 6, s / 6, INK);
    let door = (31, 96, 111);
    c.rect(x - s / 4, y + s / 3, x + s / 4, base, door);
    c.oval(x, y + s / 3, s / 4, s / 4, door);
    c.set(x + s / 4, base - 3, CREAM);
    for dx in [-2 * s / 3, 2 * s / 3, 4 * s / 3, 2 * s - 2] {
        let a = x + dx;
        c.rect(a - s / 5, y + 2, a + s / 5, base - 4, INK);
        c.rect(a - 1, y + 2, a + 1, base - 5, (255, 214, 105));
        c.line(a, y + 2, a, base - 5, (121, 66, 59));
        c.line(a - 1, y + 3, a + 1, y + 3, (183, 87, 46));
    }
    let post = x - s * 2 - 2;
    c.line(post, y + 2, post, base, INK);
    c.line(post, y + 3, x - s, y + 3, INK);
    for (i, col) in [CREAM, (240, 94, 69), CREAM].into_iter().enumerate() {
        let a = post + 1 + (s + 1) * i as i32 / 3;
        for row in 0..s / 2 {
            let d =
                ((t * 5. + i as f32 + row as f32 * 0.65).sin() * row as f32 * 0.54).round() as i32;
            c.rect(a + d, y + 4 + row, a + d + s / 3 - 1, y + 4 + row, col);
        }
    }
}
