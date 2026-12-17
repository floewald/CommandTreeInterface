//! Streetlights seen through a rain-streaked café window. The near cup and
//! water on the glass stay sharp while the lane beyond falls out of focus.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    // Work on a 56-pixel-high canvas to keep the porcelain and handle in
    // proportion. A wide terminal gets more of the view through the window.
    let width = ((c.width * 56 + c.height / 2) / c.height).max(86);
    let mut scene = Canvas::new(width, 56);
    let mut rng = StdRng::seed_from_u64(seed);
    let tint = match mode {
        Mode::Winter => (86, 149, 209),
        Mode::Autumn => (195, 99, 66),
        Mode::Blossom => (177, 87, 152),
        _ => (57, 141, 151),
    };
    let x = width as i32 / 2 - 50;
    window(&mut scene, &mut rng, tint, tick);
    table(&mut scene, &mut rng, x);
    leaves(&mut scene);
    beans(&mut scene, x);
    cup(&mut scene, &mut rng, x, tint);
    let phase = (tick % 52) as f32 * std::f32::consts::TAU / 52.0;
    steam(&mut scene, phase, x);
    *c = scene.fit(c.width, c.height);
}

const INK: Rgb = (33, 22, 44);
const FIREFLY: Rgb = (255, 200, 112);
const LIGHT: Rgb = (255, 245, 204);

fn wash(c: &mut Canvas, x: i32, y: i32, color: Rgb, alpha: f32) {
    if let Some(old) = c.get(x, y) {
        c.set(x, y, mix(old, color, alpha.clamp(0., 1.)))
    }
}

fn window(c: &mut Canvas, r: &mut StdRng, tint: Rgb, tick: u64) {
    let w = c.width as i32;
    let scale = |x: i32| x * w / 100;
    let sky = mix((8, 23, 47), tint, 0.12);
    let fog = mix((95, 134, 157), tint, 0.45);
    c.gradient(0, 34, sky, fog);
    c.glow((scale(34), 10), (w / 2, 24), tint, 0.40);
    // Stagger the roofs and the bokeh from the opposing storefronts.
    for (x, y, width) in [
        (0, 9, 23),
        (15, 17, 14),
        (25, 23, 10),
        (53, 26, 10),
        (59, 19, 10),
        (69, 16, 12),
        (83, 9, 17),
    ] {
        let x = scale(x);
        let width = scale(width) + 2;
        let y = y + r.random_range(-2..=2);
        let color = mix(sky, fog, ((y - 9) as f32 / 30.).clamp(0.0, 1.0));
        c.rect(x, y, x + width, 34, color);
        for k in -3..=width + 3 {
            let top = y - (width / 2 + 3 - (k - width / 2).abs()) / 2;
            c.line(x + k, top, x + k, y, mix(color, INK, 0.36));
        }
    }
    for (x, y, size) in [
        (6, 14, 2),
        (15, 14, 2),
        (12, 23, 1),
        (24, 24, 1),
        (28, 22, 1),
        (61, 25, 1),
        (70, 21, 2),
        (78, 21, 2),
        (91, 16, 3),
        (15, 31, 3),
        (54, 29, 1),
        (84, 29, 2),
        (94, 29, 2),
    ] {
        let x = scale(x) + r.random_range(-2..=2);
        let y = y + r.random_range(-2..=2);
        let col = mix(FIREFLY, (244, 118, 99), r.random_range(0.0..0.65));
        c.glow((x, y), (4 + size * 2, 4 + size * 2), col, 0.5);
        c.oval(x, y, size, size, col);
        c.oval(x, y, size - 1, size - 1, mix(LIGHT, col, 0.3));
    }
    // A small box blur takes the hard edges off distant lights and rooftops.
    let before = c.pixels.clone();
    for y in 0..34 {
        for x in 0..w {
            let [mut red, mut g, mut b] = [0u32; 3];
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let p = before[((y + dy).max(0) * w + (x + dx).clamp(0, w - 1)) as usize];
                    red += p.0 as u32;
                    g += p.1 as u32;
                    b += p.2 as u32;
                }
            }
            c.set(
                x,
                y,
                mix(((red / 9) as u8, (g / 9) as u8, (b / 9) as u8), fog, 0.12),
            );
        }
    }
    for i in 0..w {
        let x = r.random_range(0..w);
        let y = (r.random_range(0..34) + ((tick % 340) as i32 * (1 + i % 4) + i) / 10) % 34;
        let len = if i % 3 == 0 { r.random_range(2..7) } else { 0 };
        for j in 0..len {
            wash(c, x, y - j, (157, 198, 219), 0.22)
        }
        wash(c, x, y, (16, 27, 64), 0.48);
        wash(c, x, y + 1, (181, 234, 243), r.random_range(0.25..0.62));
        if i % 7 == 0 {
            wash(c, x - 1, y, (179, 222, 239), 0.55)
        }
    }
    for x in [3, scale(83), w - 2] {
        c.rect(x - 2, 0, x + 1, 36, INK);
        c.line(x - 2, 0, x - 2, 36, (85, 58, 66));
        c.line(x + 2, 0, x + 2, 36, (146, 85, 69));
    }
    c.rect(0, 34, w - 1, 36, INK);
    c.line(0, 34, w - 1, 34, (125, 76, 71));
}

fn table(c: &mut Canvas, r: &mut StdRng, offset: i32) {
    let width = c.width as i32;
    c.gradient(36, 55, (188, 101, 64), (64, 34, 46));
    for _ in 0..width {
        let x = r.random_range(-12..width);
        let y = r.random_range(36..56);
        let col = if r.random_bool(0.48) { INK } else { FIREFLY };
        for u in 0..r.random_range(4..23) {
            wash(c, x + u, y, col, 0.15);
        }
    }
    for y in [37, 45, 54] {
        c.line(0, y, width - 1, y, (49, 24, 42));
        for x in 0..width {
            wash(c, x, y + 1, (249, 141, 83), 0.4)
        }
    }
    c.glow((offset + 83, 40), (26, 13), (255, 167, 63), 0.58);
    c.glow((offset + 19, 43), (33, 12), (36, 18, 42), 0.72);
    c.oval(offset + 39, 47, 31, 6, (63, 29, 41));
    c.oval(offset + 42, 46, 30, 6, INK);
}

fn cup(c: &mut Canvas, r: &mut StdRng, offset: i32, tint: Rgb) {
    // Porcelain saucer.
    c.oval(offset + 46, 45, 29, 6, INK);
    c.oval(offset + 46, 44, 29, 6, (104, 72, 78));
    c.oval(offset + 46, 43, 29, 6, (248, 198, 130));
    c.oval(offset + 46, 43, 28, 5, (178, 127, 99));
    c.oval(offset + 47, 43, 26, 5, (243, 179, 111));
    c.oval(offset + 54, 43, 19, 4, (255, 224, 153));
    c.oval(offset + 65, 42, 7, 1, LIGHT);
    c.oval(offset + 41, 43, 21, 4, (114, 73, 71));
    c.oval(offset + 42, 43, 17, 3, (58, 34, 53));
    c.oval(offset + 45, 42, 12, 3, INK);
    c.oval(offset + 45, 41, 12, 3, (189, 128, 88));
    // Loop handle painted around the view through the middle.
    for y in 22..=42 {
        for x in 54..=77 {
            let u = (x - 64) as f32 / 8.;
            let v = (y - 32) as f32 / 7.;
            let d = u * u + (v + u * 0.22).powi(2);
            if (0.25..1.35).contains(&d) {
                let col = if d > 1.16 {
                    INK
                } else if v < -0.75 || u > 0.89 {
                    LIGHT
                } else if d < 0.44 || v > 0.65 {
                    (43, 52, 71)
                } else {
                    (104, 135, 143)
                };
                c.set(offset + x, y, col);
            }
        }
    }
    // Thick slip glaze with a pale amber reflection on the right.
    let tones = [
        (20, 20, 36),
        (29, 32, 49),
        mix((27, 50, 73), tint, 0.12),
        mix((52, 92, 104), tint, 0.23),
        mix((83, 125, 133), tint, 0.32),
        (156, 160, 139),
        (223, 195, 152),
    ];
    for j in 0..=17 {
        let w = 18 - ((j as f32 / 17.).powf(2.5) * 7.0) as i32;
        for i in -w..=w {
            let u = i as f32 / w as f32;
            let y = 25 + j + ((1. - u * u).max(0.).sqrt() * 3.).round() as i32;
            let value = (3.9 + u * 3.1 - (j as f32 / 17.).powi(3) * 2.5).clamp(0., 6.) as usize;
            let col = if i.abs() == w || j == 17 {
                INK
            } else if j == 16 {
                (30, 30, 46)
            } else {
                tones[value]
            };
            c.set(offset + 45 + i, y, col);
            c.set(offset + 45 + i, y - 1, col);
        }
    }
    for _ in 0..24 {
        let x = r.random_range(32..58);
        let y = r.random_range(31..41);
        wash(c, offset + x, y, (8, 20, 24), r.random_range(0.16..0.31));
    }
    // Painted gold leaves on the cup.
    for (x, y, d) in [(37, 37, -1), (46, 38, 1), (54, 37, 1)] {
        let paint = if x < 40 {
            (217, 171, 111)
        } else {
            (255, 230, 167)
        };
        let x = x + offset;
        c.line(x - d, y + 3, x + d, y - 2, paint);
        c.line(x - d, y, x - 3 * d, y - 1, paint);
        c.line(x, y + 1, x + 2 * d, y, paint);
        c.oval(x + d, y - 3, 1, 1, paint);
        c.set(x + d, y - 3, LIGHT);
        c.set(x - 2 * d, y, paint);
    }
    c.line(offset + 59, 30, offset + 58, 35, LIGHT);
    c.line(offset + 60, 30, offset + 60, 31, LIGHT);
    // Glazed lip, coffee and floating crema.
    c.oval(offset + 45, 25, 18, 5, LIGHT);
    c.oval(offset + 45, 25, 16, 4, (157, 87, 62));
    c.oval(offset + 45, 25, 15, 3, (82, 40, 46));
    c.oval(offset + 45, 26, 14, 2, (154, 73, 46));
    c.oval(offset + 46, 26, 11, 2, (203, 111, 59));
    c.oval(offset + 46, 26, 9, 1, (171, 77, 46));
    c.oval(offset + 43, 25, 3, 1, (255, 219, 152));
    c.oval(offset + 49, 25, 3, 1, (255, 219, 152));
    c.oval(offset + 46, 26, 3, 1, LIGHT);
    c.line(offset + 47, 27, offset + 45, 28, LIGHT);
    c.line(offset + 32, 25, offset + 35, 24, (255, 199, 123));
    c.line(offset + 55, 27, offset + 58, 26, (255, 198, 117));
    // Bubbles in the crema catch a pinpoint reflection from the window.
    for (x, y) in [(37, 25), (54, 24), (52, 27)] {
        c.set(offset + x, y, (52, 30, 31));
        c.set(offset + x + 1, y, (248, 174, 103));
    }
}

fn steam(c: &mut Canvas, t: f32, offset: i32) {
    for (x, h, phase) in [(38, 12, 0.), (44, 20, 1.), (50, 14, 1.8)] {
        for j in 0..h {
            let a = (j as f32 * 0.54 - t + phase + 1.6).sin();
            let u = offset + x + (a * (1.4 + j as f32 * 0.095)).round() as i32 - j / 3;
            let alpha = 0.70 * (1. - j as f32 / h as f32);
            for (dx, v) in [(-1, 0.33), (0, 1.0), (1, 0.61)] {
                wash(c, u + dx, 22 - j, LIGHT, alpha * v);
            }
        }
    }
}

fn leaves(c: &mut Canvas) {
    // Sweet potato vine next to the window.
    let vine = (26, 30, 44);
    for &(ax, ay, bx, by) in &[
        (4, 0, 10, 5),
        (10, 5, 20, 7),
        (20, 7, 23, 11),
        (10, 5, 13, 16),
        (13, 16, 11, 26),
        (21, 0, 20, 7),
        (26, 0, 29, 4),
    ] {
        c.line(ax, ay, bx, by, vine);
    }
    for &(ax, ay, bx, by, w) in &[
        (5, 0, 3, 11, 4),
        (12, 1, 16, 9, 3),
        (20, 0, 14, 4, 3),
        (26, 0, 33, 4, 2),
        (11, 6, 6, 14, 3),
        (18, 7, 15, 13, 2),
        (23, 10, 23, 17, 3),
        (13, 14, 8, 21, 3),
        (13, 17, 16, 21, 2),
        (11, 24, 7, 28, 2),
        (20, 2, 24, 7, 2),
    ] {
        for j in 0..=by - ay {
            let frac = j as f32 / (by - ay) as f32;
            let x = ax + (frac * (bx - ax) as f32).round() as i32;
            let span = (((frac.powf(0.7)) * std::f32::consts::PI).sin() * w as f32).round() as i32;
            c.rect(x - span, ay + j, x + span, ay + j, vine);
            if span > 0 {
                c.rect(x, ay + j, x + span, ay + j, (23, 68, 68));
                c.set(x + span, ay + j, (55, 115, 98));
                if j % 3 == 0 {
                    c.set(x + span, ay + j, (106, 151, 108));
                }
            }
        }
    }
}

fn beans(c: &mut Canvas, offset: i32) {
    for (x, y) in [(81, 47), (86, 44), (87, 49)] {
        let x = x + offset;
        c.oval(x - 1, y + 1, 3, 1, (77, 33, 39));
        c.oval(x, y, 2, 1, INK);
        c.line(x - 1, y - 1, x + 1, y - 1, (167, 79, 47));
        c.line(x, y + 1, x + 2, y, (124, 52, 37));
        c.set(x + 1, y - 1, (238, 153, 85));
    }
}
