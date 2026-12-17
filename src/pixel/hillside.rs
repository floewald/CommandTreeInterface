//! A lone tree on a Tuscan ridge, silhouetted against the setting sun.
use super::{mix, Canvas, Rgb};
use crate::{
    app::App,
    cli::{Mode, Style},
};
use rand::{rngs::StdRng, RngExt, SeedableRng};

const DUSK: Rgb = (51, 39, 68);
const GOLD: Rgb = (255, 194, 81);
const BARK: Rgb = (66, 38, 47);
const SUN: Rgb = (255, 250, 184);

// Leave extra sky ahead of a crown that leans to the right.
fn root(w: i32, h: i32, style: Style) -> (i32, i32) {
    let percent = if style == Style::Windswept { 60 } else { 66 };
    (w * percent / 100, h * 64 / 100)
}

pub(super) fn draw(c: &mut Canvas, app: &App, mode: &Mode) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(app.seed);
    let root = root(w, h, app.style);
    let growth = 0.25 + 0.75 * app.growth_step as f32 / (crate::app::MAX_ITER - 1) as f32;
    let horizon = h * 69 / 100;
    let sun = (w / 5, horizon - h / 8);
    let (sky, grass) = match mode {
        Mode::Autumn => ((49, 63, 102), (185, 103, 34)),
        Mode::Winter => ((82, 88, 149), (156, 180, 209)),
        Mode::Blossom => ((83, 97, 163), (161, 183, 71)),
        _ => ((38, 83, 140), (138, 159, 55)),
    };
    c.gradient(0, horizon, sky, (255, 190, 115));
    // Broken cloud banks edged with the last light of day.
    for i in 0..15 {
        let cx = rng.random_range(0..w);
        let y = rng.random_range(0..h / 2);
        let len = rng.random_range(w / 14..w / 3);
        let light = y as f32 / horizon as f32;
        let tint = mix(DUSK, sky, 0.44 + light * 0.49);
        for x in -len..=len {
            let d = 1. - (x as f32 / len as f32).powi(2);
            let u = x as f32 / w as f32;
            let rise = (d * (2.0 + (u * 27. + i as f32).sin()) * h as f32 / 48.) as i32;
            let base = y + ((u * 19. + i as f32).sin() * h as f32 / 62.) as i32;
            if let Some(bg) = c.get(cx + x, base) {
                c.rect(
                    cx + x,
                    base - rise,
                    cx + x,
                    base,
                    mix(bg, tint, 0.21 + 0.52 * d),
                );
                if rise > 0 {
                    c.set(cx + x, base, mix(bg, GOLD, light));
                }
            }
        }
    }
    for i in 0..3 {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let swell = (u * 12. + i as f32 * 2.7).sin() + 0.48 * (u * 27.).cos();
            let y = horizon + (h as f32 * swell / 24.) as i32 + (i - 1) * h / 18;
            let col = mix((199, 115, 85), DUSK, 0.40 + i as f32 * 0.23);
            c.rect(x, y, x, h, col);
            if i == 2 && (x - w / 4).abs() < w / 7 && rng.random_ratio(1, 6) {
                c.oval(x, y - h / 22, w / 125, h / 16, col);
            }
        }
    }
    c.glow(sun, (w * 3 / 4, h * 2 / 3), (255, 145, 48), 0.57);
    c.glow(sun, (w / 3, h / 3), GOLD, 0.68);
    c.glow(sun, (h / 5, h / 5), SUN, 0.86);
    c.oval(sun.0, sun.1, h / 16, h / 16, (255, 255, 214));

    // The ridge bends away on the right, casting a long shadow down the slope.
    let shadow = mix(DUSK, grass, 0.25);
    for x in 0..w {
        let dx = (x - root.0) as f32 / w as f32;
        let y = root.1 + (h as f32 * dx * dx * 0.68).round() as i32;
        let penumbra = (0.008 + dx.abs() * 0.06) * h as f32;
        let edge = dx * h as f32 * (0.56 + 0.12 * (dx * 36.).sin()) * growth;
        for row in y..h {
            let depth = (row - y) as f32 / (h - y) as f32;
            let light = (0.8 - 1.6 * dx - depth * 0.95).clamp(0., 1.);
            let mut col = mix(shadow, grass, light);
            if row == y || rng.random_ratio(1, 9) {
                col = mix(col, SUN, light * 0.47);
            }
            if dx > 0. {
                let shade = (0.5 + (edge - (row - y) as f32) / penumbra).clamp(0., 1.);
                col = mix(col, shadow, shade * 0.8);
            }
            c.set(x, row, col);
        }
    }
    oak(c, app, mode, root, growth);
    // Longer grass catches the light on the side facing the sun.
    let phase = (app.tick % 90) as f32 * std::f32::consts::TAU / 90.;
    for _ in 0..w * 2 {
        let x = rng.random_range(0..w);
        let len = rng.random_range(h / 30..=h / 6);
        let sway = 0.36 * (x as f32 * 0.11 + phase).sin() + rng.random_range(-0.25..0.25);
        let col = if rng.random_ratio(1, 5) {
            mix(
                shadow,
                mix(grass, SUN, 0.51),
                1. - 0.84 * x as f32 / w as f32,
            )
        } else {
            mix(shadow, DUSK, 0.4)
        };
        c.line(x, h - 1, x + (sway * len as f32) as i32, h - len, col);
    }
}

// Height above the root flare, in hundredths of the mature tree's height.
// Each scaffold limb starts at a joint on an earlier limb. The low branches
// run outwards before turning up into the crown.
type Point = (i32, i32);
const LIMBS: &[(&[Point], f32)] = &[
    (
        &[
            (0, 3),
            (-3, 13),
            (0, 21),
            (-3, 30),
            (1, 39),
            (0, 53),
            (-5, 62),
            (-2, 77),
        ],
        4.4,
    ),
    (
        &[
            (0, 21),
            (-8, 28),
            (-20, 33),
            (-30, 32),
            (-41, 38),
            (-52, 33),
        ],
        2.8,
    ),
    (&[(-20, 33), (-24, 40), (-37, 46), (-43, 53)], 1.9),
    (&[(-3, 30), (-12, 39), (-15, 49), (-25, 56), (-32, 69)], 2.5),
    (&[(-15, 49), (-25, 48), (-33, 43)], 1.5),
    (&[(1, 39), (-6, 51), (-4, 58), (-13, 68), (-15, 78)], 2.2),
    (
        &[
            (-3, 30),
            (7, 32),
            (16, 40),
            (27, 38),
            (34, 44),
            (47, 42),
            (52, 49),
        ],
        3.3,
    ),
    (
        &[(0, 21), (9, 24), (17, 33), (26, 32), (36, 36), (45, 28)],
        2.1,
    ),
    (&[(27, 38), (30, 49), (38, 57), (36, 66)], 1.9),
    (&[(1, 39), (8, 42), (14, 54), (25, 62), (23, 71)], 2.7),
    (&[(14, 54), (11, 65), (17, 77)], 1.8),
    (&[(0, 53), (5, 63), (4, 76), (8, 84)], 1.7),
];

fn oak(c: &mut Canvas, app: &App, mode: &Mode, (cx, base): Point, growth: f32) {
    let mut rng = StdRng::seed_from_u64(app.seed);
    let (w, h) = (c.width as i32, c.height as i32);
    let (spread, vertical, lean) = match app.style {
        Style::Upright => (1.0, 1.0, 0.),
        Style::Wide => (1.33, 0.82, 0.),
        Style::Cascade => (1.10, 0.90, -0.13),
        Style::Windswept => (1.07, 0.86, 0.30),
    };
    let size = (h as f32 * 0.52).min(w as f32 * 0.40 / spread) * growth;
    let unit = size / 100.;
    let sway = rng.random_range(-0.06..0.06);
    // Shared branch joints get the same offset, so a change of seed bends
    // the whole limb without pulling its forks apart.
    let phase = rng.random_range(0.0..std::f32::consts::TAU);
    let project = |(u, v): Point| {
        let drop = if app.style == Style::Cascade && u < 0 && v > 0 {
            u * u / 125
        } else {
            0
        };
        let bend = (u as f32 * 0.17 + v as f32 * 0.11 + phase).sin();
        let dx = u as f32 * spread + (lean + sway + bend * 0.054) * v as f32;
        let rise = (v - drop) as f32 * vertical + bend * u.abs().min(v) as f32 * 0.09;
        (
            cx + (dx * unit).round() as i32,
            base - (rise * unit).round() as i32,
        )
    };
    let palette = match mode {
        Mode::Winter => [
            (35, 49, 78),
            (54, 78, 110),
            (81, 117, 148),
            (125, 158, 181),
            (186, 214, 222),
            (255, 241, 207),
        ],
        Mode::Blossom => [
            (77, 37, 63),
            (132, 50, 78),
            (184, 79, 103),
            (224, 117, 138),
            (255, 163, 165),
            (255, 221, 182),
        ],
        Mode::Autumn => [
            (76, 31, 43),
            (119, 41, 33),
            (175, 57, 25),
            (220, 93, 26),
            (251, 149, 37),
            (255, 222, 107),
        ],
        _ => [
            (28, 52, 49),
            (39, 75, 47),
            (63, 105, 47),
            (103, 140, 51),
            (162, 177, 64),
            (246, 206, 93),
        ],
    };
    let mut tips = Vec::new();
    // Roots splay along the ground. Branch widths taper continuously, even
    // when the distance between two projected joints spans many cells.
    c.polygon(
        &[project((-11, 0)), project((0, 10)), project((11, 0))],
        BARK,
    );
    for side in [-1, 1] {
        limb(c, project((0, 9)), project((side * 12, 0)), 3.6 * unit, 0.);
    }
    for &(path, thickness) in LIMBS {
        for (i, segment) in path.windows(2).enumerate() {
            let radius = |n: usize| thickness * unit * 0.86 * (1. - n as f32 / path.len() as f32);
            limb(
                c,
                project(segment[0]),
                project(segment[1]),
                radius(i),
                radius(i + 1),
            );
        }
        let &(u, v) = path.last().unwrap();
        for j in -2..=2 {
            let end = (
                u + j * 4 + rng.random_range(-2..=2),
                v + rng.random_range(2..=10),
            );
            let fork = (u + j * 2, v + 3);
            limb(c, project((u, v)), project(fork), unit, 0.);
            limb(c, project(fork), project(end), 0., 0.);
            tips.push((end, rng.random_range(7..=12)));
        }
    }
    // A few nearer boughs overlap the high forks but leave sky between the
    // lower limbs. Every tuft catches the same light from the left.
    tips.extend([
        ((-16, 48), 9),
        ((-10, 58), 12),
        ((3, 49), 9),
        ((10, 59), 14),
        ((24, 47), 8),
        ((30, 55), 11),
        ((-45, 64), 7),
        ((-36, 34), 6),
        ((-17, 34), 5),
        ((31, 35), 7),
        ((-25, 59), 11),
        ((14, 68), 9),
        ((5, 55), 8),
        ((-30, 76), 6),
        ((51, 41), 7),
        ((51, 29), 5),
    ]);
    for &((u, v), radius) in &tips {
        let r = (unit * radius as f32).round().max(1.) as i32;
        let (x, y) = project((u, v));
        let exposure = 0.34 - u as f32 * 0.0036 + (v as f32 - 50.) * 0.004;
        for dy in -r..=r {
            for dx in -r - 1..=r + 1 {
                let a = dx as f32 / (r as f32 * 1.17);
                let b = dy as f32 / r as f32;
                if a * a + b * b > rng.random_range(0.49..1.50) {
                    continue;
                }
                let light = exposure - 0.31 * a - 0.33 * b + rng.random_range(-0.26..0.27);
                c.set(
                    x + dx,
                    y + dy,
                    palette[(light * 5.).round().clamp(0., 5.) as usize],
                );
            }
        }
    }
    if *mode != Mode::Standard {
        for _ in 0..w / 14 {
            let (x, y) = project(tips[rng.random_range(0..tips.len())].0);
            let y = if *mode == Mode::Winter { 0 } else { y };
            let fall = (base - y).max(1) as u64;
            let age = (app.tick / 5 + rng.random_range(0..fall)) % fall;
            let drift = (age as f32 * 0.51).sin() * 2.0 + age as f32 * 0.34;
            c.set(x + drift as i32, y + age as i32, palette[5]);
        }
    }
}

fn limb(c: &mut Canvas, (x0, y0): Point, (x1, y1): Point, start: f32, end: f32) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + ((x1 - x0) as f32 * t).round() as i32;
        let y = y0 + ((y1 - y0) as f32 * t).round() as i32;
        let r = (start + (end - start) * t).round() as i32;
        c.oval(x, y, r, r, BARK);
        if r > 0 {
            c.set(x - r, y, (164, 86, 47));
            c.set(x + r, y, (45, 32, 45));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{Algorithm, Theme};
    use clap::ValueEnum;

    #[test]
    fn mature_oaks_stay_rooted_and_clear_of_the_frame() {
        for &style in Style::value_variants() {
            for seed in [4, 42, u64::MAX] {
                let app = App::new(seed, Mode::Standard, style, Algorithm::Sca, Theme::Tree);
                for (w, h) in [(64, 44), (80, 42), (160, 110), (320, 220)] {
                    let mut scene = Canvas::new(w, h);
                    let root = root(w as i32, h as i32, style);
                    oak(&mut scene, &app, &app.mode, root, 1.);
                    let empty = (0, 0, 0);
                    assert_ne!(scene.get(root.0, root.1), Some(empty));
                    for row in scene.pixels.chunks_exact(w) {
                        assert!(
                            row[0] == empty && row[w - 1] == empty,
                            "{style:?}, {seed}, {w}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_long_thin_limb_has_no_skipped_columns() {
        let mut scene = Canvas::new(210, 50);
        limb(&mut scene, (2, 46), (205, 2), 1.5, 0.);
        for x in 2..=205 {
            assert!((0..50).any(|y| scene.get(x, y) == Some(BARK)));
        }
    }
}
