//! An Enoden-inspired electric railcar comes around the headland.
//! Tracks, bodywork, wires and the lines in the platform all share a horizon.
use super::{mix, Canvas, Rgb};
use crate::cli::Mode;
use rand::{rngs::StdRng, RngExt, SeedableRng};
use std::f32::consts::TAU;

const INK: Rgb = (33, 27, 54);
const BRASS: Rgb = (248, 145, 69);
const LAMP: Rgb = (255, 247, 174);

pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64) {
    let (w, h) = (c.width as i32, c.height as i32);
    let mut rng = StdRng::seed_from_u64(seed);
    let r = &mut rng;
    let (sky, glow, mist, paint) = match mode {
        Mode::Autumn => ((97, 44, 106), (244, 83, 56), (255, 170, 57), (162, 42, 46)),
        Mode::Winter => (
            (38, 34, 90),
            (102, 111, 200),
            (255, 168, 139),
            (48, 89, 145),
        ),
        Mode::Blossom => (
            (92, 56, 159),
            (229, 104, 161),
            (255, 167, 128),
            (144, 54, 104),
        ),
        _ => ((77, 59, 132), (239, 112, 83), (255, 192, 83), (21, 93, 90)),
    };
    let time = (tick % 180) as f32 * TAU / 180.;
    let (vx, vy) = (w * 35 / 100, h * 55 / 100);
    let sun = (w * 21 / 100, h * 31 / 100);
    c.gradient(0, h / 3, sky, glow);
    c.gradient(h / 3, vy, glow, mist);
    for _ in 0..28 {
        let x = r.random_range(0..w);
        let y = r.random_range(0..h / 3);
        let width = r.random_range(2..=w / 8);
        let col = mix(sky, glow, y as f32 / h as f32 * 2.7);
        c.oval(x, y, width / 2, h / 36, mix(col, INK, 0.22));
        c.rect(
            x - width / 3,
            y + h / 36,
            x + width,
            y + h / 36,
            mix(col, mist, 0.64),
        );
    }
    c.glow(sun, (w / 2, h * 3 / 4), mist, 0.93);
    c.glow(sun, (h / 3, h / 3), LAMP, 0.81);
    c.oval(sun.0, sun.1, h / 10, h / 10, (255, 254, 211));

    // Slivers of the coast recede into the haze over the water.
    for x in 0..w {
        let u = x as f32 / w as f32;
        let ridge = (h as f32 * (0.39 + 0.07 * (u * 11.).sin() + 0.015 * (u * 34.).sin())) as i32;
        c.rect(x, ridge, x, vy, mix(sky, glow, 0.57));
        let hill =
            (h as f32 * (0.47 + 0.05 * (u * 9. + 0.7).sin() + 0.016 * (u * 57.).cos())) as i32;
        c.rect(x, hill, x, vy, mix(sky, INK, 0.36));
    }
    c.gradient(vy, h - 1, mix(glow, mist, 0.6), sky);
    for y in vy..h {
        let wave = (y as f32 * 1.7 + time * 4.).sin();
        for _ in 0..4 {
            let x = r.random_range(0..w / 2);
            let col = mix(sky, glow, r.random_range(0.25..0.8));
            c.line(x, y, x + r.random_range(1..w / 12), y, col);
        }
        let x = sun.0 + r.random_range(-w / 20..=w / 20) + (wave * 2.).round() as i32;
        c.line(
            x - w / 23,
            y,
            x + w / 23,
            y,
            mix(mist, LAMP, wave * 0.5 + 0.5),
        );
    }
    c.glow((sun.0, vy), (w / 4, h / 3), mist, 0.68);

    // Eaves step up the steep road behind the poles. Leave clear sky
    // around the span wires and carry a few lit windows into the shadows.
    for x in (vx..w).step_by(5) {
        let rise = (x - vx) * h / w;
        let y = vy - rise / 4 - r.random_range(0..=rise / 3);
        c.rect(x, y, x + 6, h, mix(INK, sky, 0.42));
        c.line(x - 1, y, x + 7, y, INK);
        for j in (y + 2..vy).step_by(4) {
            if r.random_bool(0.55) {
                c.rect(x + 1, j, x + 3, j + 1, mix(BRASS, INK, 0.3));
            }
        }
        let edge = vy + r.random_range(-1..=1) + rise / 7;
        c.oval(x, edge, 4, 2, INK);
        c.rect(x, edge, x + 4, h, INK);
    }

    // Downhill perspective. z is distance to the car in units of track depth.
    let track = Track { vx, vy, w, h };
    c.polygon(&[(vx, vy), (w, h), (w * 43 / 100, h)], INK);
    // The fence on the hill side picks up the last light through the hedges.
    for i in 0..10 {
        let x = vx + (w - vx) * i * i / 81;
        let y = vy + (x - vx) * h / (w - vx) / 4;
        c.line(x, y - h / 10, x, y, mix(INK, glow, 0.33));
    }
    for dy in [0, h / 17] {
        c.line(
            vx,
            vy - h / 10 + dy,
            w,
            vy + h / 4 - h / 10 + dy,
            mix(INK, glow, 0.42),
        );
    }
    for i in 1..36 {
        let d = 10. / i as f32;
        c.line(
            track.x(0.19, d),
            track.y(0.28, d),
            track.x(0.43, d),
            track.y(0.28, d),
            mix(INK, glow, 0.29),
        );
    }
    for k in [0.295, 0.416] {
        c.line(vx, vy, track.x(k, 2.), track.y(0.28, 2.), BRASS);
    }
    for d in [0.14, 0.28, 0.49, 0.79, 1.12] {
        let mast = track.x(0.52, d);
        let top = track.y(-0.49, d);
        let wire = track.y(-0.32, d);
        c.rect(mast, top, mast + (d * 2.) as i32, track.y(0.28, d), INK);
        c.rect(track.x(0.29, d), wire, mast, wire, INK);
        c.line(mast, track.y(-0.23, d), track.x(0.42, d), wire, INK);
        c.line(mast - 2, top + 2, mast + 2, top + 2, INK);
    }
    for slope in [0.35, 0.413, 0.6] {
        c.line(vx, vy, track.x(slope, 2.), track.y(-0.32, 2.), INK);
    }
    // A second tram comes into view as the first one passes the viewer.
    let period = 3.1;
    let z = (1.0 - (tick % 240) as f32 / 240. * period).rem_euclid(period);
    for depth in [z, z - period] {
        if depth + 1.14 > 0.25 {
            car(c, &track, depth, paint);
        }
    }

    // The last sunlight catches a handrail and seed heads on the foreshore.
    c.polygon(
        &[
            (vx, vy),
            (track.x(0.13, 2.), track.y(0.28, 2.)),
            (0, h),
            (0, h * 4 / 5),
        ],
        mix(INK, glow, 0.2),
    );
    for i in 0..5 {
        let start = vy + (h - vy) * i * i / 25;
        let width = (start - vy) * w / h;
        c.rect(
            vx - width,
            start,
            vx + width / 2,
            start,
            mix(INK, glow, 0.13),
        );
    }
    // A lone passenger waits at the edge of the platform.
    let foot = h * 70 / 100;
    let x = w * 28 / 100;
    let u = (h / 37).max(1);
    c.line(0, h * 4 / 5 - u * 4, vx, vy, mix(INK, BRASS, 0.58));
    for d in [0.08, 0.21, 0.39, 0.62, 0.92] {
        let post = vx - (vx as f32 * d) as i32;
        c.rect(
            post,
            vy + ((h * 4 / 5 - u * 4 - vy) as f32 * d) as i32,
            post,
            vy + ((h * 4 / 5 - vy) as f32 * d) as i32,
            INK,
        );
    }
    c.line(x, foot, x + (h - foot) / 3, h, INK);
    c.oval(x, foot - 7 * u, u, u, INK);
    c.line(x - u, foot - 7 * u, x, foot - 8 * u, LAMP);
    c.rect(x - u, foot - 5 * u, x + u, foot - 2 * u, INK);
    c.line(x - u, foot - 2 * u, x - u, foot, INK);
    c.line(x + u, foot - 2 * u, x + u, foot, INK);
    c.rect(x - 2 * u, foot - 4 * u, x - u, foot - 3 * u, (176, 73, 55));
    c.line(x - u, foot - 5 * u, x, foot - 5 * u, BRASS);
    for d in [0.2, 0.31, 0.47, 0.73, 1.22, 1.78] {
        let x = track.x(0.12, d);
        c.rect(
            x,
            track.y(0.2, d),
            x + (d * 2.) as i32,
            track.y(0.31, d),
            INK,
        );
    }
    c.line(vx, vy, track.x(0.12, 2.), track.y(0.2, 2.), mist);
    c.line(vx, vy, track.x(0.12, 2.), track.y(0.2, 2.) + 2, INK);
    c.glow((vx, vy), (w / 6, h / 4), mist, 0.51);
    for i in 0..w {
        let x = r.random_range(0..w * 45 / 100);
        let tip = h - r.random_range(h / 10..=h / 3) + x * h / (2 * w);
        let bend = ((time * 2. + x as f32 * 0.16).sin() * 1.7).round() as i32;
        c.line(x, h, x + bend, tip, INK);
        if i % 3 == 0 {
            c.line(
                x + bend,
                tip,
                x + bend + 1,
                tip - 2,
                mix(glow, mist, r.random::<f32>()),
            );
        }
    }
}

struct Track {
    vx: i32,
    vy: i32,
    w: i32,
    h: i32,
}
impl Track {
    fn x(&self, a: f32, depth: f32) -> i32 {
        self.vx + (a * depth * self.w as f32).round() as i32
    }
    fn y(&self, b: f32, depth: f32) -> i32 {
        self.vy + (b * depth * self.h as f32).round() as i32
    }
}

fn car(c: &mut Canvas, rail: &Track, z: f32, paint: Rgb) {
    let front = 1. / z.max(0.11);
    let back = 1. / (z + 1.14);
    let left = rail.x(0.261, front);
    let right = rail.x(0.451, front);
    let center = (left + right) / 2;
    let top = rail.y(-0.17, front);
    let bottom = rail.y(0.245, front);
    let glass = mix(INK, paint, 0.4);
    let trim = (255, 194, 109);
    let strip = |c: &mut Canvas, a, b, color| {
        c.polygon(
            &[
                (rail.x(0.261, back), rail.y(a, back)),
                (left, rail.y(a, front)),
                (left, rail.y(b, front)),
                (rail.x(0.261, back), rail.y(b, back)),
            ],
            color,
        )
    };
    strip(c, -0.18, 0.272, INK);
    strip(c, -0.12, 0.23, paint);
    strip(c, -0.115, 0.11, trim);
    strip(c, -0.08, 0.07, BRASS);
    for i in 0..8 {
        let d = 1. / (z + 1.14 * i as f32 / 8.).max(0.11);
        let x = rail.x(0.261, d);
        c.rect(x, rail.y(-0.155, d), x, rail.y(0.233, d), glass);
        let edge = rail.x(0.261, 1. / (z + 1.14 * (i + 1) as f32 / 8.).max(0.11));
        if x - edge > 2 {
            c.line(x - 1, rail.y(-0.08, d), x - 1, rail.y(0.07, d), LAMP);
            c.line(
                edge + 1,
                rail.y(-0.08, d),
                edge + 1,
                rail.y(0.07, d),
                mix(INK, BRASS, 0.45),
            );
            if i % 2 == 0 {
                let face = (x + edge) / 2;
                let size = ((x - edge) / 6).max(1);
                c.oval(face, rail.y(0.042, d), size, size, (124, 61, 65));
                c.oval(face, rail.y(0.07, d), size + 1, size, (124, 52, 62));
            }
        }
    }
    c.line(
        rail.x(0.261, back),
        rail.y(0.127, back),
        left,
        rail.y(0.127, front),
        mix(paint, trim, 0.6),
    );
    c.line(rail.x(0.261, back), rail.y(-0.17, back), left, top, LAMP);

    // Pantograph, roof and a rounded green and cream cab.
    let pick = 1. / (z + 0.3).max(0.11);
    let wire = rail.y(-0.32, pick);
    let px = rail.x(0.35, pick);
    c.line(px - 2, wire, px + 2, wire, INK);
    c.line(px, wire, px - 4, wire + (top - wire) / 2, INK);
    c.line(px - 4, wire + (top - wire) / 2, px, top, INK);
    c.rect(left + 1, top, right - 1, bottom + 1, INK);
    c.rect(left + 1, top, right - 1, top, mix(INK, trim, 0.36));
    c.rect(left + 3, top - 1, right - 3, top, INK);
    c.rect(left, top + 2, right, bottom, paint);
    c.rect(left, top + 3, right, rail.y(0.11, front), trim);
    let sill = rail.y(0.08, front);
    c.rect(left + 1, top + 4, right - 1, sill, glass);
    for row in top + 4..=sill {
        let d = (row - top - 4) as f32 / (sill - top - 3) as f32;
        c.rect(left + 1, row, right - 1, row, mix((100, 84, 108), INK, d));
        let offset = (d * 5.) as i32;
        c.rect(
            left + 2 + offset,
            row,
            left + 3 + offset,
            row,
            mix((226, 144, 106), glass, d),
        );
    }
    c.rect(center - 1, top + 4, center + 1, sill, paint);
    c.line(center, top + 4, center, bottom, glass);
    c.line(left + 1, sill, right - 1, sill, INK);
    c.line(left + 1, bottom, right - 1, bottom, glass);
    c.line(left + 1, top + 4, left + 1, sill, BRASS);
    c.rect(center - 2, top + 1, center + 2, top + 2, INK);
    c.rect(center - 1, top + 1, center + 1, top + 1, BRASS);
    if front > 0.72 {
        let y = rail.y(0.16, front);
        c.line(center - 2, y, center + 2, y, trim);
        c.set(center, y - 1, trim);
        c.set(center, y + 1, trim);
    }
    for pos in [0.295, 0.416] {
        let x = rail.x(pos, front);
        let y = rail.y(0.17, front);
        let r = ((bottom - top) / 17).max(1);
        c.oval(x, y, r + 1, r + 1, INK);
        c.glow((x, y), (4 * r, 4 * r), BRASS, 0.8);
        c.oval(x, y, r, r, LAMP);
        c.set(x, y, (255, 255, 255));
    }
}
