//! A potted plant on a wooden sill. Keep the procedural branch geometry,
//! but shade the silhouette on a square grid instead of painting glyphs.
use super::{Canvas, Rgb};
use crate::app::App;
use crate::cli::{Mode, Theme};
use crate::theme::{Layer, Scene};
use rand::{rngs::StdRng, RngExt, SeedableRng};

const INK: Rgb = (25, 21, 43);

pub(super) fn draw(canvas: &mut Canvas, app: &App, mode: &Mode) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let tropical = app.theme == Theme::Monstera;
    let base = h - (h / 14).max(2);
    let pot_h = (h / if tropical { 5 } else { 7 }).clamp(4, 13);
    let rim = base - pot_h;
    let mut rng = StdRng::seed_from_u64(app.seed);
    backdrop(canvas, base, app.tick, &mut rng);
    let half = (h / if tropical { 5 } else { 3 }).clamp(5, w.max(24) / 4);
    pot(canvas, base, rim, half, tropical, &mut rng);

    if w < 6 || rim < 6 {
        return;
    }
    if tropical {
        super::monstera::draw(canvas, rim, app.seed, mode, app.growth_step);
    } else {
        let margin = (rim / 12).max(2);
        let width = canvas.width.min(120);
        // The L-system takes shorter steps and uses only about two thirds
        // of the vertical grid. Give its branches room to spread.
        let height = (rim - margin) as usize;
        let height = if app.theme == Theme::Tree {
            height * 4 / 3
        } else {
            height
        };
        let scene = crate::render::scene(app, width, height, mode);
        paint_plant(canvas, &scene, rim, mode, app.tick, &mut rng);
    }
}

fn backdrop(canvas: &mut Canvas, base: i32, tick: u64, rng: &mut StdRng) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let sky = [
        (21, 21, 53),
        (27, 28, 64),
        (35, 37, 79),
        (43, 45, 93),
        (56, 53, 105),
        (76, 62, 117),
        (107, 75, 130),
        (153, 94, 139),
        (202, 117, 143),
        (245, 152, 140),
    ];
    let horizon = (h * 4 / 5).max(1);
    let radius = (h / 12).min(w / 12).max(1);
    let (mx, my) = (w * 7 / 8, h / 6);
    for y in 0..base {
        for x in 0..w {
            let dx = x - mx;
            let dy = y - my;
            let d = i64::from(dx).pow(2) + i64::from(dy).pow(2);
            let phase = rng.random_range(0..180);
            let mut color = sky[((y * 10 / horizon) as usize).min(9)];
            if d <= (radius * radius + radius / 2) as i64 {
                if (dx - radius / 2 - 1).pow(2) + (dy + radius / 2).pow(2) > radius * radius {
                    color = (255, 242, 188);
                }
            } else if phase == 0 && y < horizon * 3 / 4 && d > (radius + 2).pow(2) as i64 {
                let twinkle = (x + y + (tick / 5 % 7) as i32) % 7;
                color = if twinkle == 0 {
                    (255, 230, 177)
                } else {
                    (136, 152, 201)
                };
            }
            canvas.set(x, y, color);
        }
    }

    // Two distant hills, then the wood grain on the ledge.
    for (i, color) in [(76, 56, 99), (38, 34, 69)].into_iter().enumerate() {
        let phase = rng.random_range(0.0..6.0);
        for x in 0..w {
            let u = (x as f32 / w as f32) * 11.0 + phase;
            let slope = (u.sin() + 0.6 * (u * 1.8).cos()) * 0.042;
            let top = (h as f32 * (0.72 + i as f32 * 0.095 + slope)) as i32;
            for y in top..base {
                canvas.set(x, y, color);
            }
        }
    }
    for y in (base - 1)..h {
        let mut x = 0;
        while x < w {
            let color = match y - base {
                -1 => (190, 113, 90),
                0 => (136, 74, 73),
                _ if rng.random_ratio(1, 4) => (105, 56, 64),
                _ => (78, 44, 58),
            };
            for _ in 0..rng.random_range(2..=10) {
                canvas.set(x, y, color);
                x += 1;
            }
        }
    }
}

fn pot(canvas: &mut Canvas, base: i32, rim: i32, half: i32, tropical: bool, rng: &mut StdRng) {
    let cx = canvas.width as i32 / 2;
    let glaze = if tropical {
        [(87, 42, 59), (170, 72, 60), (220, 108, 72), (255, 180, 110)]
    } else {
        [(25, 44, 66), (37, 79, 98), (55, 121, 138), (135, 205, 190)]
    };
    for x in -half - 3..=half + 1 {
        canvas.set(cx + x, base, INK);
    }
    for x in -half..=half {
        let u = x.abs();
        for y in rim..base {
            let bevel = (y - rim) / 3;
            let shade = if x < -half / 2 {
                1
            } else if x == half / 2 {
                3
            } else {
                2
            };
            let color = match y - rim {
                0 if u == half => INK,
                0 => glaze[3],
                1 => glaze[shade],
                2 => glaze[0],
                _ if u > half - 1 - bevel => continue,
                _ if y == base - 1 || u == half - 1 - bevel => INK,
                _ if y == base - 2 => glaze[0],
                _ => glaze[shade],
            };
            canvas.set(cx + x, y, color);
        }
        if u < half - 1 {
            canvas.set(cx + x, rim - 1, (70, 40, 44));
            if rng.random_ratio(4, 5) {
                canvas.set(cx + x, rim - 1, (77, 114, 63));
                if rng.random_ratio(1, 3) {
                    canvas.set(cx + x, rim - 2, (154, 181, 74));
                }
            }
        }
    }
}

fn paint_plant(
    canvas: &mut Canvas,
    scene: &Scene,
    rim: i32,
    mode: &Mode,
    tick: u64,
    rng: &mut StdRng,
) {
    let left = (canvas.width - scene.width) as i32 / 2;
    let top = rim - scene.height as i32;
    let leaves = match mode {
        Mode::Blossom => [
            (111, 42, 90),
            (190, 60, 106),
            (241, 100, 141),
            (255, 160, 169),
            (255, 222, 198),
        ],
        Mode::Autumn => [
            (121, 45, 56),
            (189, 56, 39),
            (243, 96, 31),
            (255, 166, 45),
            (255, 226, 101),
        ],
        Mode::Winter => [
            (48, 79, 115),
            (75, 124, 165),
            (118, 183, 208),
            (183, 227, 233),
            (249, 250, 242),
        ],
        _ => [
            (17, 66, 63),
            (24, 108, 76),
            (46, 155, 83),
            (114, 196, 84),
            (204, 226, 105),
        ],
    };
    let bark = [(64, 35, 47), (114, 59, 48), (177, 94, 58), (232, 157, 91)];
    let mut tips = Vec::new();
    for (y, row) in scene.cells.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let Some(cell) = cell else { continue };
            let (px, py) = (left + x as i32, top + y as i32);
            if cell.layer == Layer::Leaf {
                tips.push((px, py));
                continue;
            }
            let edge = row.get(x + 1).is_none_or(Option::is_none);
            let lit = y == 0 || scene.cells[y - 1][x].is_none();
            let shade = edge as usize + lit as usize + rng.random_range(0..=1);
            if x == 0 || row[x - 1].is_none() {
                canvas.set(px - 1, py, INK);
            }
            if py + 1 < rim {
                canvas.set(px, py + 1, INK);
            }
            canvas.set(px, py, bark[shade]);
        }
    }

    // Overlapping tufts with the brightest pixels on the moon-facing edge.
    let radius = (scene.height as i32 / 18).clamp(2, 4);
    for &(x, y) in tips.iter().rev() {
        let r = rng.random_range(1..=radius);
        let shade = rng.random_range(0..=1);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r + r / 2 {
                    continue;
                }
                let light = (dx - 2 * dy + r) / r + shade + rng.random_range(0..=1);
                canvas.set(x + dx, y + dy, leaves[light.clamp(0, 4) as usize]);
            }
        }
    }

    // Pick fixed starting points on the canopy. Derive positions from time so
    // switching renderers doesn't disturb the tree or reset the falling leaves.
    if !tips.is_empty() && matches!(mode, Mode::Blossom | Mode::Autumn | Mode::Winter) {
        for _ in 0..scene.width.div_ceil(16) {
            let (x, y) = tips[rng.random_range(0..tips.len())];
            let y = if *mode == Mode::Winter { 0 } else { y };
            let distance = (rim - y) as u64;
            let age = (tick / 5 + rng.random_range(0..distance)) % distance;
            let drift = (age as f32 * 0.39).sin() * 2.0 + age as f32 * 0.38;
            let x = x + drift.round() as i32;
            let y = y + age as i32;
            canvas.set(x, y, leaves[4]);
            if *mode != Mode::Winter && !age.is_multiple_of(3) {
                canvas.set(x - 1, y, leaves[2]);
            }
        }
    }
}
