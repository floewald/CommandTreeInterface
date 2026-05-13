//! Mt Fuji theme — a stratovolcano silhouette with a snow cap and
//! a band of water at the base.
//!
//! Geometry: for each row from the peak down, half-width grows as
//!   half_w = base_half * (t ^ taper)
//! where t ∈ [0, 1] is the row position and `taper` < 1.0 produces the
//! characteristic concave slope (narrow top, flaring base).
//!
//! Snow cap: rows where t < snow_frac use snow chars; below that, rock chars.
//! A jagged snow-line is achieved by perturbing the threshold per column.
//!
//! Decoration:
//!   pot_lines  = []                  (no pot — this is a landscape)
//!   ground_*   = water row (~)       (visual base / reflection)

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::cli::Mode;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, GroundCell, Layer, Scene, SceneCell, Theme};
use crate::tree::day_of_year_today;
use crate::turtle::{Grid, TurtleConfig};

pub struct FujiTheme;

// Chars used for the mountain body and the snow cap.
const ROCK_CHARS: &[char] = &['#', '%', '@', '&'];
const SNOW_CHARS: &[char] = &['\'', '`', '.', '^', '*'];
const SKY_LEAVES: &[char] = &['.', '*', '+']; // for animated leaves trait

impl Theme for FujiTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "fuji"
    }

    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        let mut scene = Scene::new(width, height);
        if width < 6 || height < 4 {
            return scene;
        }
        let mut rng = StdRng::seed_from_u64(seed);

        let cx = width / 2;
        // Peak sits a few rows down from the very top so there's room for sky.
        let peak_row = (height as f64 * 0.08) as usize;
        let base_row = height.saturating_sub(1);
        let mountain_height = (base_row - peak_row).max(1);

        // Base half-width: the mountain footprint covers ~70 % of the screen.
        let base_half = (width as f64 * 0.35).round() as usize;
        // Slope shape: 0.6 = concave (Fuji-like), 1.0 = straight triangle.
        let taper: f64 = 0.65;

        // Snow line altitude (fraction of mountain height from peak).
        let snow_frac: f64 = match mode {
            Mode::Winter => 0.55, // more snow
            Mode::Autumn => 0.25, // less snow, mostly rock
            _ => 0.35,
        };

        let rock_color = mountain_color(mode);
        let snow_color = snow_color(mode);

        // Growth animation: reveal the mountain from the bottom up.
        let reveal_frac = ((growth_step + 1) as f64 / 5.0).min(1.0);
        let reveal_rows = (mountain_height as f64 * reveal_frac).ceil() as usize;
        let topmost_visible = base_row.saturating_sub(reveal_rows);

        for row in peak_row..=base_row {
            if row < topmost_visible {
                continue;
            }
            let t = (row - peak_row) as f64 / mountain_height as f64;
            let half = (base_half as f64 * t.powf(taper)).round() as usize;
            let lo = cx.saturating_sub(half);
            let hi = (cx + half).min(width - 1);

            // Snow-line jitter per column → jagged snow edge.
            for col in lo..=hi {
                let jitter = (rng.random::<f64>() - 0.5) * 0.08;
                let snow_threshold = snow_frac + jitter;
                let is_snow = t < snow_threshold;

                let h = row.wrapping_mul(7).wrapping_add(col.wrapping_mul(13));
                let (ch, fg, layer) = if is_snow {
                    (SNOW_CHARS[h % SNOW_CHARS.len()], snow_color, Layer::Leaf)
                } else {
                    (ROCK_CHARS[h % ROCK_CHARS.len()], rock_color, Layer::Trunk)
                };

                scene.set(
                    row,
                    col,
                    SceneCell {
                        ch,
                        fg,
                        layer,
                        variant_idx: 0,
                    },
                );
            }
        }

        // A sun/moon disc in the upper-left sky for vibe.
        draw_celestial_body(&mut scene, mode, width, peak_row);

        scene
    }

    fn lsystem(&self) -> LSystem {
        LSystem::new("F")
    }

    fn turtle_config(&self, _h: usize) -> TurtleConfig {
        TurtleConfig::default()
    }

    fn render_grid(&self, _g: &Grid, _s: u64, _m: &Mode) -> Scene {
        Scene::new(1, 1)
    }

    fn leaf_chars(&self) -> &'static [char] {
        SKY_LEAVES
    }

    fn decoration(&self) -> Decoration {
        Decoration {
            // No pot — Fuji is a landscape, not a potted plant.
            pot_lines: &[],
            pot_color: (0, 0, 0),
            // Two rows of water at the base.
            ground_chars: &['~', ' ', '~', '~', ' ', '~'],
            ground_colors: &[(70, 120, 175), (50, 95, 150)],
        }
    }

    fn info_fact(&self) -> &'static str {
        FUJI_FACTS[day_of_year_today() % FUJI_FACTS.len()]
    }

    fn info_title(&self) -> &'static str {
        "MOUNT FUJI"
    }

    /// Birds / clouds drifting across the sky as ground-overlay-style extras.
    /// We piggyback on the ground row to provide a parallax cloud strip — but
    /// for now we keep ground simple and return empty.
    fn ground_overlay(&self, _seed: u64, _mode: &Mode, _width: usize) -> Vec<GroundCell> {
        vec![]
    }
}

fn mountain_color(mode: &Mode) -> (u8, u8, u8) {
    match mode {
        Mode::Winter => (95, 95, 110), // cool grey
        Mode::Autumn => (130, 95, 70), // warm brown rock
        Mode::Blossom => (110, 95, 105),
        _ => (85, 85, 100),
    }
}

fn snow_color(mode: &Mode) -> (u8, u8, u8) {
    match mode {
        Mode::Winter => (240, 245, 255), // brilliant
        Mode::Autumn => (220, 220, 230),
        Mode::Blossom => (250, 240, 245), // pinkish snow
        _ => (235, 240, 250),
    }
}

/// A small sun or moon disc in the upper-left of the sky.
fn draw_celestial_body(scene: &mut Scene, mode: &Mode, width: usize, peak_row: usize) {
    let cy = (peak_row as isize + 1).max(1) as usize;
    let cx_disc = (width as f64 * 0.18) as usize;
    let r = 2_isize;

    let (color, ch_centre, ch_edge) = match mode {
        Mode::Winter => ((220, 230, 255), '○', '·'), // pale moon
        Mode::Blossom => ((250, 200, 200), '◯', '·'),
        Mode::Autumn => ((240, 180, 90), '☉', '·'),
        _ => ((250, 220, 130), '◯', '·'),
    };

    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy > r * r {
                continue;
            }
            let row = cy as isize + dy;
            let col = cx_disc as isize + dx;
            if row < 0 || col < 0 || (row as usize) >= scene.height || (col as usize) >= scene.width
            {
                continue;
            }
            // Only draw on currently empty cells (don't overlap the mountain).
            let row = row as usize;
            let col = col as usize;
            if scene.cells[row][col].is_some() {
                continue;
            }
            let ch = if dx * dx + dy * dy <= 1 {
                ch_centre
            } else {
                ch_edge
            };
            scene.set(
                row,
                col,
                SceneCell {
                    ch,
                    fg: color,
                    layer: Layer::Leaf,
                    variant_idx: 0,
                },
            );
        }
    }
}

static FUJI_FACTS: &[&str] = &[
    "Mt Fuji last erupted in 1707 — the Hōei eruption created a new crater on the side.",
    "Mt Fuji rises to 3,776 m, Japan's highest peak.",
    "The mountain's near-perfect cone is a stratovolcano built up over 100,000 years.",
    "Climbing season is brief: only July and August are officially open.",
    "Hokusai's '36 Views of Mt Fuji' includes the iconic 'Great Wave' woodblock.",
    "Fuji is sacred in both Shinto and Buddhism; pilgrims have climbed it for over 1,000 years.",
    "The summit's air pressure is only about 60 % of sea level.",
    "On clear days, Fuji is visible from Tokyo, 100 km away.",
    "The five lakes around Fuji's base were formed by ancient lava flows.",
    "The Aokigahara forest at Fuji's base grew on lava from the 864 Jōgan eruption.",
    "Fuji's perfect symmetry is unusual — most stratovolcanoes are eroded asymmetrically.",
    "The first recorded ascent of Fuji was by a monk in 663 CE.",
    "Women were forbidden from climbing Fuji until 1872.",
    "Snow caps the summit for most of the year — only late July to early September is bare.",
    "Sengen shrines dedicated to Fuji's goddess sit at the summit and around the base.",
    "Lake Kawaguchi's reflection of Fuji is one of Japan's most photographed views.",
    "The 'shadow of Fuji' projects onto clouds at sunrise — called Goraikō.",
    "Fuji has been a UNESCO World Heritage Site (cultural) since 2013.",
    "Daiyū-zan, the mountain's nickname, means 'great patriarch'.",
    "Fuji last had a confirmed minor eruption in 1707; volcanologists rate it 'active'.",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Layer;

    #[test]
    fn fuji_theme_name() {
        assert_eq!(FujiTheme.name(), "fuji");
    }

    #[test]
    fn fuji_info_title_is_mount_fuji() {
        assert_eq!(FujiTheme.info_title(), "MOUNT FUJI");
    }

    #[test]
    fn fuji_decoration_has_no_pot() {
        let dec = FujiTheme.decoration();
        assert!(dec.pot_lines.is_empty(), "Fuji is a landscape, no pot");
    }

    #[test]
    fn fuji_decoration_has_water_ground() {
        let dec = FujiTheme.decoration();
        assert_eq!(dec.ground_colors.len(), 2, "two-row water reflection");
    }

    #[test]
    fn fuji_generate_correct_dimensions() {
        let s = FujiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert_eq!(s.width, 100);
        assert_eq!(s.height, 40);
    }

    #[test]
    fn fuji_generate_has_rock_and_snow_cells() {
        let s = FujiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_rock = s
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        let has_snow = s
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_rock, "must have rock (Trunk-layered) cells");
        assert!(has_snow, "must have snow / celestial (Leaf-layered) cells");
    }

    #[test]
    fn fuji_generate_is_deterministic() {
        let a = FujiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = FujiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let ca: Vec<_> = a
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let cb: Vec<_> = b
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_eq!(ca, cb);
    }

    #[test]
    fn fuji_growth_step_reveals_progressively() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let small = FujiTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = FujiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert!(
            count(&full) > count(&small),
            "more growth reveal → more cells"
        );
    }

    #[test]
    fn fuji_winter_has_more_snow_than_autumn() {
        // Winter snow_frac (0.55) > Autumn (0.25), so more rows count as snow.
        let count_snow = |s: &Scene| -> usize {
            s.cells
                .iter()
                .flatten()
                .filter(|c| matches!(c.as_ref(), Some(sc) if sc.layer == Layer::Leaf))
                .count()
        };
        let winter = FujiTheme.generate(42, 100, 40, &Mode::Winter, 4);
        let autumn = FujiTheme.generate(42, 100, 40, &Mode::Autumn, 4);
        assert!(
            count_snow(&winter) > count_snow(&autumn),
            "winter should have more snow cells than autumn"
        );
    }
}
