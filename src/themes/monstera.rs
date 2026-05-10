use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::day_of_year_today;
use crate::turtle::{Grid, TurtleConfig};

/// Dense chars suggesting large, smooth tropical foliage.
const LEAF_CHARS: &[char] = &['&', '#', '%', '@', '*'];

pub struct MonsteraTheme;

impl Theme for MonsteraTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "monstera"
    }

    // Monstera is NOT an L-system tree — it is a central stalk with large
    // elliptical leaves radiating left and right. Override generate() fully;
    // lsystem / turtle_config / render_grid are stubs never called at runtime.

    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        let palette = palette_for_mode(mode);

        // Growth: 2 leaves at step 0, up to 7 at step 5+.
        let max_leaves = 7usize;
        let num_leaves = (growth_step + 2).min(max_leaves);

        let stalk_x = width / 2;
        let stalk_bottom = height.saturating_sub(1);
        let stalk_top = height / 7;
        let stalk_height = stalk_bottom.saturating_sub(stalk_top);

        let mut scene = Scene::new(width, height);

        // Central stalk
        for row in stalk_top..=stalk_bottom {
            scene.set(
                row,
                stalk_x,
                SceneCell {
                    ch: '|',
                    fg: palette.trunk_color(row % palette.trunk.len()),
                    layer: Layer::Trunk,
                    variant_idx: 0,
                },
            );
        }

        if stalk_height == 0 || num_leaves == 0 {
            return scene;
        }

        let leaf_spacing = stalk_height / (num_leaves + 1);

        for i in 0..num_leaves {
            let node_row = stalk_bottom.saturating_sub(leaf_spacing * (i + 1));
            let goes_right = i % 2 == 0;

            // Bottom leaves are largest; each step toward top shrinks by 42 %.
            let t = i as f64 / (num_leaves as f64 - 1.0).max(1.0);
            let max_rx = ((width as f64 * 0.15) as usize).max(6);
            let rx = ((max_rx as f64 * (1.0 - t * 0.42)).round() as usize).max(4);
            // Terminal chars are ~2× taller than wide, so ry/rx ≈ 0.28 gives
            // a visually oval (2:1 wide) leaf on a standard terminal.
            let ry = ((rx as f64 * 0.28).round() as usize).max(2);

            let petiole_len = rx / 3 + 3;
            let d = rx + petiole_len; // distance from stalk to leaf centre

            let leaf_cx = if goes_right {
                (stalk_x + d).min(width.saturating_sub(rx + 1))
            } else {
                stalk_x.saturating_sub(d).max(rx + 1)
            };

            draw_petiole(&mut scene, stalk_x, node_row, leaf_cx, goes_right, &palette);
            draw_leaf(
                &mut scene,
                &LeafParams { cx: leaf_cx, cy: node_row, rx, ry, leaf_idx: i, seed },
                &palette,
            );
        }

        scene
    }

    // --- stubs (never called because generate() is overridden) ---

    fn lsystem(&self) -> LSystem {
        LSystem::new("F") // no rules → stays "F" forever
    }

    fn turtle_config(&self, _tree_height: usize) -> TurtleConfig {
        TurtleConfig {
            step_len: 1.0,
            angle_deg: 50.0,
        }
    }

    fn leaf_chars(&self) -> &'static [char] {
        LEAF_CHARS
    }

    fn render_grid(&self, _grid: &Grid, _seed: u64, _mode: &Mode) -> Scene {
        Scene::new(1, 1)
    }

    fn decoration(&self) -> Decoration {
        Decoration {
            pot_lines: &[
                "  ╔══════════════════════════╗",
                "  ╚══════════════════════════╝",
            ],
            pot_color: (160, 120, 80),
            ground_chars: &['.', ',', '~', ',', '.', '~', '.'],
            ground_colors: &[(55, 85, 30), (75, 55, 25)],
        }
    }

    fn info_fact(&self) -> &'static str {
        TROPICAL_FACTS[day_of_year_today() % TROPICAL_FACTS.len()]
    }

    fn info_title(&self) -> &'static str {
        "TROPICAL CORNER"
    }
}

// ---------------------------------------------------------------------------
// Rendering helpers
// ---------------------------------------------------------------------------

fn palette_for_mode(mode: &Mode) -> Palette {
    match mode {
        Mode::Standard | Mode::Season => Palette {
            leaves: vec![
                (20, 90, 35),
                (35, 120, 55),
                (55, 155, 75),
                (80, 185, 95),
            ],
            trunk: vec![(80, 55, 30), (100, 70, 40), (120, 90, 55)],
        },
        Mode::Blossom => Palette {
            leaves: vec![
                (25, 100, 45),
                (45, 130, 65),
                (65, 160, 85),
                (230, 170, 190),
            ],
            trunk: vec![(90, 65, 35), (110, 80, 50)],
        },
        Mode::Autumn => Palette {
            leaves: vec![(70, 120, 35), (120, 140, 45), (160, 140, 25)],
            trunk: vec![(90, 65, 35), (110, 80, 50)],
        },
        Mode::Winter => Palette {
            leaves: vec![(30, 80, 40), (50, 110, 60)],
            trunk: vec![(70, 50, 35)],
        },
    }
}

/// Draw the petiole (leaf stem) from the stalk to the leaf's inner edge.
fn draw_petiole(
    scene: &mut Scene,
    stalk_x: usize,
    row: usize,
    leaf_cx: usize,
    goes_right: bool,
    palette: &Palette,
) {
    let (x_from, x_to) = if goes_right {
        (stalk_x + 1, leaf_cx.saturating_sub(1))
    } else {
        (leaf_cx + 1, stalk_x.saturating_sub(1))
    };
    if x_from > x_to || x_from >= scene.width {
        return;
    }
    let fg = palette.trunk_color(1 % palette.trunk.len());
    for col in x_from..=x_to.min(scene.width - 1) {
        if scene.cells[row][col].is_none() {
            scene.set(
                row,
                col,
                SceneCell {
                    ch: '-',
                    fg,
                    layer: Layer::Branch,
                    variant_idx: 0,
                },
            );
        }
    }
}

struct LeafParams {
    cx: usize,
    cy: usize,
    rx: usize,
    ry: usize,
    leaf_idx: usize,
    seed: u64,
}

/// Fill an elliptical leaf centred at (cx, cy) with radii (rx, ry).
fn draw_leaf(scene: &mut Scene, p: &LeafParams, palette: &Palette) {
    let LeafParams { cx, cy, rx, ry, leaf_idx, seed } = *p;
    let rx_f = rx as f64;
    let ry_f = ry as f64;

    let row_lo = cy.saturating_sub(ry);
    let row_hi = (cy + ry).min(scene.height.saturating_sub(1));

    for row in row_lo..=row_hi {
        let dy_norm = (row as f64 - cy as f64) / ry_f;
        if dy_norm.abs() >= 1.0 {
            continue;
        }
        let dx_max = rx_f * (1.0 - dy_norm * dy_norm).sqrt();

        let col_lo = (cx as f64 - dx_max).ceil().max(0.0) as usize;
        let col_hi = ((cx as f64 + dx_max).floor() as usize).min(scene.width.saturating_sub(1));

        if col_lo > col_hi {
            continue;
        }

        for col in col_lo..=col_hi {
            let dx_norm = (col as f64 - cx as f64) / rx_f;

            // Fenestrations: skip ~18 % of cells in the inner 0.3–0.72 band.
            if is_fenestration(row, col, dx_norm, dy_norm, leaf_idx, seed) {
                continue;
            }

            let shade = (leaf_idx + row + col) % palette.leaves.len();
            // Central horizontal midrib
            let ch = if row == cy {
                '-'
            } else {
                let h = row
                    .wrapping_mul(7)
                    .wrapping_add(col.wrapping_mul(13))
                    .wrapping_add(leaf_idx.wrapping_mul(3))
                    .wrapping_add(seed as usize);
                LEAF_CHARS[h % LEAF_CHARS.len()]
            };

            scene.set(
                row,
                col,
                SceneCell {
                    ch,
                    fg: palette.leaf_color(shade),
                    layer: Layer::Leaf,
                    variant_idx: (row.wrapping_mul(7).wrapping_add(col.wrapping_mul(13)).wrapping_add(leaf_idx))
                        % LEAF_CHARS.len(),
                },
            );
        }
    }
}

/// Returns true for cells that should be left empty (fenestrations / holes).
fn is_fenestration(
    row: usize,
    col: usize,
    dx_norm: f64, // normalised distance from centre, x axis
    dy_norm: f64, // normalised distance from centre, y axis
    leaf_idx: usize,
    seed: u64,
) -> bool {
    let dist = (dx_norm * dx_norm + dy_norm * dy_norm).sqrt();
    // Only in the inner band (not the midrib row, not the outer edge)
    if !(0.30..=0.72).contains(&dist) {
        return false;
    }
    if dy_norm.abs() < 0.05 {
        return false; // preserve midrib
    }
    let h = row
        .wrapping_mul(2_654_435_761)
        ^ col.wrapping_mul(2_246_822_519)
        ^ leaf_idx.wrapping_mul(97)
        ^ (seed as usize).wrapping_mul(6_364_136_223);
    h % 100 < 18
}

static TROPICAL_FACTS: &[&str] = &[
    "Monstera deliciosa can grow over 20 metres tall in its native rainforest.",
    "The holes in Monstera leaves may help the plant survive tropical storms.",
    "Ripe Monstera fruit tastes like pineapple, banana, and passion fruit combined.",
    "Monstera roots climb upward toward dim light — a trait called skototropism.",
    "A single Pothos cutting placed in water will root within two weeks.",
    "Ficus trees drop their leaves when moved — they dislike changes in light.",
    "Bird of Paradise flowers mimic a tropical bird to attract pollinators.",
    "Peace Lilies are one of the few houseplants that flower in low light.",
    "Snake Plants (Sansevieria) convert CO₂ to oxygen even at night.",
    "Rubber plant leaves have a waxy coat that reflects light to maximise absorption.",
    "Philodendrons communicate stress via chemical signals released through their roots.",
    "Calathea leaves fold upward at night — a movement called nyctinasty.",
    "ZZ plants store water in their rhizomes, surviving months of drought.",
    "Tropical ferns have been on Earth for over 360 million years.",
    "Orchids are the largest flowering plant family, with over 28,000 species.",
    "Bromeliads collect rainwater in their central cup — micro-ecosystems for frogs.",
    "Hoya plants produce waxy, fragrant star-shaped flowers called porcelain flowers.",
    "Aroids (Monstera, Philodendron, Pothos) are all members of the Araceae family.",
    "A mature Monstera can produce a new leaf every four to six weeks.",
    "Tropical plants transpire water through their leaves to cool themselves.",
    "The Corpse Flower, an aroid, produces the world's largest unbranched inflorescence.",
    "Anthurium flowers are actually waxy spathes — the spike is the true flower.",
    "Swiss cheese plant (Monstera) holes develop only on mature leaves.",
    "Aerial roots on climbing plants can anchor to bark and absorb moisture from air.",
    "Bamboo (a grass, not a tree) can grow 91 cm in a single day.",
    "Pineapples are bromeliads — each fruit is composed of coalesced berries.",
    "Vanilla comes from an orchid vine that requires hand-pollination outside Mexico.",
    "Cacao trees only produce pods on their trunk and main branches, not on new shoots.",
    "Coffee originated in the Ethiopian highlands and was first cultivated in Yemen.",
    "Banana plants are herbs, not trees — their 'trunk' is a pseudostem of leaf sheaths.",
    "Mango trees can live for over 300 years and still bear fruit.",
    "The lotus flower closes at night and reopens at dawn, emerging from muddy water.",
    "Hibiscus flowers last only one day but the plant blooms continuously.",
    "Tropical soils are nutrient-poor — most nutrients are locked in the biomass.",
    "Epiphytic orchids grow on tree branches and absorb moisture from humid air.",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes::bonsai::BonsaiTheme;

    #[test]
    fn monstera_theme_name() {
        assert_eq!(MonsteraTheme.name(), "monstera");
    }

    #[test]
    fn monstera_info_title_is_tropical_corner() {
        assert_eq!(MonsteraTheme.info_title(), "TROPICAL CORNER");
    }

    #[test]
    fn monstera_leaf_chars_differ_from_bonsai() {
        assert_ne!(
            MonsteraTheme.leaf_chars(),
            BonsaiTheme.leaf_chars(),
            "Monstera should have distinct leaf characters"
        );
    }

    #[test]
    fn monstera_generate_returns_correct_dimensions() {
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert_eq!(scene.width, 100);
        assert_eq!(scene.height, 40);
    }

    #[test]
    fn monstera_generate_max_step_has_cells() {
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 5);
        let filled = scene.cells.iter().flatten().filter(|c| c.is_some()).count();
        assert!(filled > 0);
    }

    #[test]
    fn monstera_has_stalk_cells() {
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_trunk = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        assert!(has_trunk, "Monstera must have a central stalk (Trunk cells)");
    }

    #[test]
    fn monstera_has_leaf_cells() {
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_leaf, "Monstera must have leaf cells");
    }

    #[test]
    fn monstera_more_growth_produces_more_cells() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let small = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 5);
        assert!(
            count(&full) > count(&small),
            "more growth steps should fill more cells"
        );
    }

    #[test]
    fn monstera_and_bonsai_produce_different_scenes() {
        let m = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let chars_m: Vec<_> = m
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let chars_b: Vec<_> = b
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_ne!(chars_m, chars_b, "Monstera and Bonsai must produce different scenes");
    }

    #[test]
    fn monstera_turtle_config_angle_is_50() {
        assert_eq!(MonsteraTheme.turtle_config(40).angle_deg, 50.0);
    }

    #[test]
    fn monstera_different_modes_produce_different_leaf_colors() {
        let std_scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let blossom = MonsteraTheme.generate(42, 100, 40, &Mode::Blossom, 4);
        let differs = std_scene
            .cells
            .iter()
            .flatten()
            .zip(blossom.cells.iter().flatten())
            .any(|(a, b)| match (a, b) {
                (Some(ca), Some(cb)) if ca.layer == Layer::Leaf => ca.fg != cb.fg,
                _ => false,
            });
        assert!(differs, "modes should produce different leaf colours");
    }

    #[test]
    fn monstera_decoration_has_pot_and_ground() {
        let d = MonsteraTheme.decoration();
        assert!(!d.pot_lines.is_empty());
        assert!(!d.ground_chars.is_empty());
        assert!(!d.ground_colors.is_empty());
    }

    #[test]
    fn monstera_generate_is_deterministic() {
        let a = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let ca: Vec<_> = a.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        let cb: Vec<_> = b.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        assert_eq!(ca, cb, "generate() must be deterministic for the same seed");
    }
}
