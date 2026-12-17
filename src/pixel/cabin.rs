//! Dusk from inside a log cabin. A peaked picture window and a hearth of
//! irregular fieldstones sit side by side, with the fire lighting the room.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const BEAM: Rgb = (43, 22, 38);
const AMBER: Rgb = (235, 120, 45);
const PINE: Rgb = (19, 39, 72);
const SNOW: Rgb = (224, 242, 255);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let floor = h * 4 / 5;
    let fire = w / 4;
    let half = (w / 5).min(h * 2 / 5);
    // Warm planks recede towards the window. Their highlights reflect the hearth.
    c.gradient(floor, h - 1, (132, 59, 45), (56, 27, 42));
    for row in floor..h {
        let span = half + row - floor;
        for x in fire - span..=fire + span {
            let shine = 1.0 - (x - fire).abs() as f32 / span as f32;
            let col = mix(
                (112, 45, 38),
                (254, 163, 72),
                shine * (h - row) as f32 / (h - floor) as f32,
            );
            c.set(x, row, col);
        }
        for _ in 0..w / 15 {
            let x = rng.random_range(0..w);
            let col = mix(c.get(x, row).unwrap(), AMBER, 0.44);
            c.line(x, row, x + rng.random_range(1..=w / 9), row, col);
        }
    }
    for i in -5..=5 {
        c.line(
            w / 2 + i * w / 9,
            floor,
            w / 2 + i * w / 7,
            h - 1,
            (76, 31, 34),
        );
    }
    window(c, mode, &mut rng, tick);
    stonework(c, fire, half, floor, &mut rng);
    hearth(c, fire, h * 42 / 100, floor - h / 14, half * 2 / 3, tick);
    // Stack split wood beside the hearth.
    let log = (h / 24).max(1);
    for j in 0..4 {
        for k in 0..4 - j / 2 {
            let x = fire - half - (k * 2 - 1) * log - j % 2 * log;
            let y = floor - j * 2 * log;
            c.oval(x, y, log + 1, log, BEAM);
            c.oval(
                x,
                y,
                log - 1,
                log - 1,
                mix((138, 65, 41), AMBER, rng.random_range(0.0..0.69)),
            );
            if log > 1 {
                c.set(x, y, (104, 51, 48));
            }
        }
    }
    armchair(c, w * 77 / 100, floor + h / 10);
}

fn window(c: &mut Canvas, mode: &Mode, rng: &mut StdRng, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mid = w * 69 / 100;
    let half = w * 22 / 100;
    let sill = h * 69 / 100;
    let snowline = h * 57 / 100;
    let (dusk, horizon) = match mode {
        Mode::Winter => ((16, 33, 78), (92, 198, 219)),
        Mode::Autumn => ((79, 44, 104), (255, 170, 95)),
        Mode::Blossom => ((66, 48, 119), (251, 149, 181)),
        _ => ((24, 35, 89), (131, 149, 221)),
    };
    c.gradient(0, snowline, dusk, horizon);
    c.gradient(snowline, sill, SNOW, horizon);
    let moon = (mid - half / 14, h * 22 / 100);
    c.glow(moon, (h / 5, h / 5), SNOW, 0.38);
    c.oval(moon.0, moon.1, h / 15, h / 15, (255, 245, 210));
    for layer in 0..2 {
        let ridge = mix(dusk, horizon, 0.57 - layer as f32 * 0.19);
        let mut y = h * (34 + layer * 11) / 100;
        for x in mid - half..=mid + half {
            y = (y + rng.random_range(-1..=1))
                .clamp(h * (29 + layer * 11) / 100, h * (47 + layer * 6) / 100);
            c.rect(x, y, x, snowline, ridge);
        }
    }
    for _ in 0..w / 4 {
        let x = rng.random_range(mid - half..mid + half);
        pine(
            c,
            x,
            snowline,
            rng.random_range(h / 10..h / 4),
            mix(PINE, horizon, 0.33),
            horizon,
        );
    }
    for (x, rise) in [(-83, 33), (-60, 23), (24, 31), (54, 47), (90, 38)] {
        pine(
            c,
            mid + half * x / 100,
            snowline + h / 22,
            h * rise / 100,
            PINE,
            mix(SNOW, horizon, 0.43),
        );
    }
    for _ in 0..w * h / 60 {
        let start = rng.random_range(0..sill);
        let y = (start + (tick / 2 % sill as u64) as i32) % sill;
        let x = rng.random_range(mid - half..=mid + half)
            + ((start as f32 + (tick % 48) as f32 * TAU / 48.).sin() * 2.) as i32;
        c.set(x, y, SNOW);
    }
    // Clip the view to the sloping roof and its timber jambs.
    let beam = (h / 24).max(1);
    for x in 0..w {
        let dx = (x - mid).abs();
        let top = h / 16 + dx * h / half / 5;
        let stud = dx >= half || dx.abs_diff(half / 3) < beam as u32;
        for y in 0..h * 4 / 5 {
            if stud || y >= sill || y <= top || (y - h / 3).abs() < beam {
                let edge = y == top
                    || y == sill
                    || y == h / 3 - beam + 1
                    || x == mid - half
                    || x == mid + half / 3 - beam + 1;
                let wood = if dx > half + beam || y + beam < top || y > sill + beam {
                    match y % (h / 12) {
                        0 => BEAM,
                        1 => (119, 61, 44),
                        _ => (87, 38, 35),
                    }
                } else {
                    BEAM
                };
                c.set(x, y, if edge { (160, 79, 47) } else { wood });
            }
        }
    }
}

fn pine(c: &mut Canvas, x: i32, base: i32, height: i32, dark: Rgb, light: Rgb) {
    for dy in 0..height {
        let r = (dy + (dy * 5 % height) * 2 / 3) / 4;
        for dx in -r..=r {
            let y = base - height + dy + dx.abs() / 2;
            let col = if dy * 5 % height < height / 3 {
                light
            } else {
                dark
            };
            c.set(x + dx, y, col);
        }
    }
}

fn stonework(c: &mut Canvas, x: i32, half: i32, bottom: i32, rng: &mut StdRng) {
    let step = (bottom / 11).max(3);
    let shelf = bottom * 43 / 100;
    c.rect(x - half, 0, x + half, bottom, BEAM);
    for y in (0..bottom).step_by(step as usize) {
        let mut left = x - half + rng.random_range(-1..=1);
        while left < x + half {
            let right = (left + rng.random_range(step..3 * step)).min(x + half);
            let col = mix((58, 35, 50), (136, 81, 69), rng.random::<f32>());
            c.rect(left, y, left.max(right - 1), y + step - 2, col);
            c.line(left + 1, y, right - 1, y, mix(col, AMBER, 0.34));
            c.set(left, y, BEAM);
            c.set(right - 1, y + step - 2, BEAM);
            left = right + 1;
        }
    }
    c.rect(x - half - 1, shelf, x + half + 1, shelf + step, BEAM);
    c.rect(
        x - half - 2,
        shelf,
        x + half + 2,
        shelf + step / 2,
        (127, 54, 34),
    );
    c.line(x - half - 2, shelf, x + half + 2, shelf, AMBER);
    // A sprig of pine and beeswax candles on the mantel.
    for i in -half / 5..half - 1 {
        let h = rng.random_range(1..=step);
        c.line(
            x + i,
            shelf - h,
            x + i,
            shelf - 1,
            if i % 3 == 0 {
                (69, 88, 49)
            } else {
                (27, 45, 38)
            },
        );
        if i % 5 == 1 {
            c.set(x + i, shelf - 2, (248, 102, 47));
        }
    }
    for (offset, height) in [(-7, 6), (-4, 4), (7, 5)] {
        let cx = x + half * offset / 10;
        let tip = shelf - height * step / 4 - 1;
        c.rect(
            cx - step / 4,
            tip + 1,
            cx + step / 4,
            shelf - 1,
            (250, 167, 84),
        );
        c.glow((cx, tip), (step * 2, step * 2), (255, 132, 34), 0.73);
        c.oval(cx, tip - 1, 0, step / 4, (255, 245, 169));
    }
    c.rect(x - half - 2, bottom - step + 1, x + half + 2, bottom, BEAM);
    c.rect(
        x - half - 3,
        bottom - step,
        x + half + 3,
        bottom - step + 1,
        (177, 94, 56),
    );
}

fn hearth(c: &mut Canvas, x: i32, top: i32, bottom: i32, r: i32, tick: u64) {
    let high = bottom - top;
    let pulse = (tick % 120) as f32 * TAU / 120.;
    c.glow((x, bottom - 3), (r * 2, high * 3 / 2), AMBER, 0.89);
    // Vaulted firebox with a darker edge and a bed of hot embers.
    for dx in -r..=r {
        let y = top + dx * dx * high / (r * r * 5);
        c.rect(x + dx, y - 1, x + dx, bottom, BEAM);
        c.rect(x + dx, y, x + dx, bottom - 1, (48, 16, 30));
    }
    c.glow((x, bottom), (r + 2, high), (252, 66, 8), 1.0);
    for (i, col) in [(203, 40, 25), (255, 97, 9), (255, 182, 32), (255, 244, 146)]
        .into_iter()
        .enumerate()
    {
        for dx in -r + 1..r {
            let u = dx as f32 / r as f32;
            let flicker = (pulse * 10. + u * 9.).sin() * 0.10 + (pulse * 7. - u * 14.).cos() * 0.10;
            let size = (0.77 - u.abs() * 0.50 + flicker - i as f32 * 0.16).max(0.);
            let rise = (size * high as f32).round() as i32;
            for dy in 0..rise {
                let drift =
                    (dy as f32 * 0.12 * (pulse * 8. + dy as f32 * 0.37).sin()).round() as i32;
                c.set(x + dx + drift, bottom - 1 - dy, col);
            }
        }
    }
    for dir in [-1, 1] {
        let px = x + dir * (r - 1);
        let end = x - dir * r / 2;
        for j in 0..=(high / 9).max(1) {
            c.line(
                px,
                bottom - high / 5 + j,
                end,
                bottom - 2 + j,
                if j == 0 { (249, 78, 17) } else { BEAM },
            );
        }
    }
    c.line(x - r / 2, bottom - 1, x + r / 2, bottom - 1, (255, 128, 22));
}

fn armchair(c: &mut Canvas, x: i32, y: i32) {
    let w = c.width as i32;
    let h = c.height as i32;
    let r = (w / 8).min(h / 4);
    let back = y - h * 37 / 100;
    let seat = y - h / 7;
    let leather = (139, 54, 35);
    let edge = (238, 131, 57);
    c.oval(x - 1, y, r + r / 2, h / 18, (49, 24, 39));
    for side in [-1, 1] {
        let leg = x + side * (r - 1);
        c.line(leg, seat, leg + side, y, BEAM);
        c.line(leg - 1, seat, leg + side - 1, y, (185, 85, 36));
    }
    c.oval(x + 2, back + 3, r, 3, BEAM);
    c.rect(x - r + 2, back + 3, x + r + 2, seat, BEAM);
    c.oval(x + 2, back + 4, r - 1, 3, edge);
    c.rect(x - r + 3, back + 4, x + r + 1, seat, leather);
    c.oval(x + 2, back + 4, r - 1, 2, leather);
    c.rect(x - r, seat - 1, x + r + 1, seat + 3, BEAM);
    c.rect(x - r, seat - 3, x + r, seat, edge);
    c.line(x - r, seat - 4, x + r, seat - 4, (94, 40, 37));
    c.line(x - r, seat - 1, x + r, seat - 1, (255, 172, 78));
    c.rect(x - r, seat + 1, x + r, seat + 2, leather);
    // Blanket folded over the back with a woven red stripe.
    for u in 0..r {
        let px = x - r / 2 + u;
        let tip = seat - 3 - u / 2;
        let shade = if u % 4 == 0 {
            (218, 142, 86)
        } else {
            (255, 215, 146)
        };
        c.line(px, back, px - 2, tip, shade);
        c.set(px - 2, tip - 1, (174, 51, 38));
    }
    for px in [x - r, x + r] {
        let a = (r / 4).max(1);
        c.rect(px - a, seat - a, px + a, seat + 3, BEAM);
        c.oval(px, seat - a, a, a, edge);
        c.oval(px, seat - a + 1, a - 1, a - 1, leather);
    }
}
