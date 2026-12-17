//! A flowering bonsai on a mossy island in a shallow oval water tray.
//! Branches and flower masses share a 100 × 56 design grid. Texture and
//! highlights are painted directly at the display resolution.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

const BARK: Rgb = (57, 34, 46);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let sx = (w as f32 / 100.0).min(h as f32 / 48.0);
    let sy = h as f32 / 56.0;
    let x = |p: i32| w / 2 + ((p - 50) as f32 * sx).round() as i32;
    let y = |p: i32| (p as f32 * sy).round() as i32;
    let (wall, flowers) = match mode {
        Mode::Autumn => (
            (212, 182, 155),
            [
                (127, 39, 43),
                (190, 59, 43),
                (236, 103, 49),
                (252, 155, 59),
                (255, 219, 135),
            ],
        ),
        Mode::Winter => (
            (146, 171, 198),
            [
                (80, 65, 112),
                (110, 99, 150),
                (159, 164, 203),
                (211, 233, 248),
                (255, 253, 248),
            ],
        ),
        Mode::Blossom => (
            (229, 194, 184),
            [
                (122, 30, 69),
                (176, 45, 94),
                (228, 85, 134),
                (251, 143, 168),
                (255, 224, 208),
            ],
        ),
        _ => (
            (192, 181, 173),
            [
                (126, 51, 70),
                (171, 73, 93),
                (220, 119, 135),
                (249, 169, 177),
                (255, 227, 217),
            ],
        ),
    };
    c.gradient(
        0,
        y(43),
        mix(wall, (255, 239, 213), 0.38),
        mix(wall, (91, 77, 82), 0.22),
    );
    c.gradient(y(43), h - 1, (239, 222, 205), (255, 248, 237));
    c.oval(x(45), y(51), x(83) - x(50), y(3), (215, 194, 185));
    c.oval(x(48), y(51), x(80) - x(50), y(2), (166, 142, 146));

    // Glazed porcelain with a dark rim and a narrow foot.
    let rim = y(45);
    let half = x(80) - x(50);
    let depth = y(3).max(2);
    for row in (0..=y(5)).rev() {
        let color = match row {
            0 => BARK,
            1 => (195, 224, 228),
            r if r == y(5) => (41, 61, 83),
            r if r == y(5) - 1 => (48, 92, 122),
            _ => mix((76, 134, 168), (151, 204, 220), row as f32 / y(5) as f32),
        };
        c.oval(x(50), rim + row, half - row / 2, depth, color);
    }
    c.oval(x(72), y(49), y(2), 0, (210, 235, 236));
    c.set(x(75), y(49) - 1, (255, 246, 232));
    c.oval(x(50), rim, half - 2, depth - 1, (61, 151, 154));
    for n in 0..half {
        let px = rng.random_range(x(25)..x(51));
        let py = rim + rng.random_range(1 - depth..depth);
        if c.get(px, py) == Some((61, 151, 154)) {
            let glint = (n + (tick / 3 % 13) as i32) % 13 == 0;
            c.set(
                px,
                py,
                if glint {
                    (230, 248, 214)
                } else {
                    (89, 183, 181)
                },
            );
        }
    }
    let heap = x(69) - x(50);
    for dx in -heap..=heap {
        let edge = dx as f32 / heap as f32;
        let rise = ((1.0 - edge * edge).sqrt() * sy * 8.0) as i32;
        let top = rim - rise + rng.random_range(-1..=1);
        for row in top..=rim + depth - 2 {
            let green = [(39, 64, 46), (63, 100, 49), (101, 139, 51), (159, 181, 76)];
            let value = rng.random_range(0..=1) + (row - top <= 2) as usize + (dx > 0) as usize;
            c.set(x(57) + dx, row, green[value]);
        }
    }
    for (px, py, r) in [(47, 42, 3), (64, 43, 3), (70, 44, 2), (43, 45, 1)] {
        let (px, py, r) = (x(px), y(py), y(r));
        c.oval(px, py, r + 1, r, (70, 66, 66));
        c.oval(px + 1, py - 1, r, r - 1, (128, 120, 108));
        c.oval(px + 1, py - r / 2, r / 2, r / 2, (182, 170, 143));
        c.oval(px + 1, py - r, r / 2, 0, (233, 222, 191));
        c.oval(px - r / 2, py + r - 1, r / 2, r / 3, (87, 124, 54));
    }

    // The trunk bends sharply to the right, with a much longer left bough.
    let limbs: &[(&[(i32, i32)], i32)] = &[
        (
            &[
                (56, 39),
                (56, 36),
                (57, 34),
                (59, 32),
                (61, 32),
                (64, 33),
                (67, 32),
                (67, 30),
                (64, 27),
                (63, 24),
                (62, 20),
            ],
            4,
        ),
        (
            &[
                (64, 26),
                (61, 24),
                (56, 25),
                (53, 23),
                (49, 24),
                (45, 23),
                (39, 25),
                (31, 26),
                (24, 30),
            ],
            2,
        ),
        (&[(63, 25), (67, 23), (70, 23), (74, 21), (83, 21)], 2),
        (&[(64, 23), (63, 19), (59, 17), (58, 12)], 2),
        (&[(69, 23), (71, 25), (75, 29), (81, 27)], 1),
        (&[(55, 25), (57, 20), (50, 16), (40, 16)], 1),
        (&[(37, 25), (37, 21), (32, 19)], 1),
        (&[(50, 24), (47, 27), (39, 28), (34, 31)], 1),
        (&[(62, 18), (67, 16), (76, 17), (82, 14)], 1),
        (&[(31, 26), (26, 26), (22, 29)], 1),
    ];
    for &(path, size) in limbs {
        for (i, pair) in path.windows(2).enumerate() {
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            let taper = 1.0 - 0.48 * i as f32 / (path.len() - 1) as f32;
            let width = ((size as f32 * sy * taper).round() as i32).max(1);
            for offset in 0..width {
                let col = mix(BARK, (123, 86, 76), offset as f32 / width as f32);
                let off = offset - width / 2;
                let (ox, oy) = if (bx - ax).abs() > (by - ay).abs() {
                    (0, -off)
                } else {
                    (off, 0)
                };
                c.line(x(ax) + ox, y(ay) + oy, x(bx) + ox, y(by) + oy, col);
            }
            if width > 1 {
                c.oval(x(bx), y(by), (width - 1) / 2, (width - 1) / 2, (77, 51, 56));
            }
        }
    }

    // Offset clusters leave windows through the canopy to the smaller branches.
    let clusters = [
        (21, 29, 10, 4),
        (29, 25, 9, 5),
        (36, 29, 6, 3),
        (26, 31, 3, 3),
        (39, 20, 9, 6),
        (45, 22, 6, 4),
        (51, 25, 5, 3),
        (48, 16, 10, 5),
        (58, 18, 8, 4),
        (73, 20, 8, 5),
        (82, 24, 7, 5),
        (82, 28, 4, 3),
        (85, 18, 8, 5),
        (76, 14, 9, 5),
        (67, 11, 9, 6),
        (56, 13, 7, 4),
        (60, 10, 6, 4),
    ];
    for (cx, cy, rx, ry) in clusters {
        let r = (sx * rx as f32).round() as i32;
        let v = y(ry);
        let px = x(cx) + rng.random_range(-1..=1);
        let py = y(cy) + rng.random_range(-1..=1);
        for dy in -v..=v {
            for dx in -r..=r {
                let u = dx as f32 / r as f32;
                let z = dy as f32 / v as f32;
                let border = u * u + z * z;
                if border > rng.random_range(0.65..1.26) {
                    continue;
                }
                let light = (2.05 + 0.9 * u - 1.6 * z + rng.random_range(-1.3..1.4)).round() as i32;
                c.set(px + dx, py + dy, flowers[light.clamp(0, 4) as usize]);
            }
        }
    }
    for _ in 0..10 {
        let start = rng.random_range(x(22)..x(85));
        let age = (tick / 4 + rng.random_range(0..rim as u64)) % rim as u64;
        let py = y(17) + age as i32;
        let px = start - age as i32 / 4 + (2.0 * (age as f32 * 0.51).sin()) as i32;
        if py <= rim + 1 {
            c.set(px, py, flowers[3]);
            c.set(px + 1, py, flowers[4]);
        }
    }
}
