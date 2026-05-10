use rand::{rngs::StdRng, SeedableRng};

use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::{branch_char_from_neighbors, compute_leaf_overlay, day_of_year_today};
use crate::turtle::{CellKind, Grid, TurtleConfig};

/// Characters chosen to suggest Monstera's large split/holed leaves.
const LEAF_CHARS: &[char] = &['O', 'o', '@', 'Q', '0', '*'];

pub struct MonsteraTheme;

impl Theme for MonsteraTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "monstera"
    }

    fn lsystem(&self) -> LSystem {
        let mut sys = LSystem::new("X");
        // Slightly higher weight for symmetric branching → wider, balanced canopy.
        sys.add_rule('X', "F[+X][-X]FX", 0.6);
        sys.add_rule('X', "F[+X]FX", 0.2);
        sys.add_rule('X', "F[-X]FX", 0.2);
        sys
    }

    /// Override generate() to cap at 3 iterations — Monstera is a bushy
    /// houseplant, not a fine-branched tree. The growth animation uses steps
    /// 0→1→2; steps 3 and 4 hold at the full 3-iteration form.
    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        let mut rng = StdRng::seed_from_u64(seed);
        let sys = self.lsystem();
        let iterations = (growth_step + 1).min(3);
        let lstring = sys.expand(iterations, &mut rng);
        let cfg = self.turtle_config(height);
        let grid = crate::turtle::interpret(&lstring, width, height, &cfg);
        self.render_grid(&grid, seed, mode)
    }

    fn turtle_config(&self, tree_height: usize) -> TurtleConfig {
        // 3 iterations × 3 F per path = 9 steps → wider step_len per branch
        let step_len = (tree_height as f64 * 0.85) / 9.0;
        TurtleConfig {
            step_len: step_len.max(1.0),
            angle_deg: 50.0, // wide tropical spread
        }
    }

    fn leaf_chars(&self) -> &'static [char] {
        LEAF_CHARS
    }

    fn render_grid(&self, grid: &Grid, seed: u64, mode: &Mode) -> Scene {
        let palette = palette_for_mode(mode);
        let mut scatter_rng = StdRng::seed_from_u64(seed);
        let overlay = compute_leaf_overlay(grid, &mut scatter_rng);

        let mut scene = Scene::new(grid.width, grid.height);
        #[allow(clippy::needless_range_loop)]
        for row in 0..grid.height {
            for col in 0..grid.width {
                if let Some(cell) = scene_cell(grid, &overlay, &palette, row, col) {
                    scene.set(row, col, cell);
                }
            }
        }
        scene
    }

    fn decoration(&self) -> Decoration {
        Decoration {
            // Wide, low modern planter — distinct from bonsai's tapered pot.
            pot_lines: &[
                "  ╔══════════════════════════╗",
                "  ╚══════════════════════════╝",
            ],
            pot_color: (160, 120, 80), // warm terracotta ceramic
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

fn palette_for_mode(mode: &Mode) -> Palette {
    match mode {
        Mode::Standard | Mode::Season => Palette {
            leaves: vec![
                (20, 80, 35),
                (40, 120, 55),
                (70, 160, 80),
                (100, 190, 100),
            ],
            trunk: vec![(100, 70, 40), (120, 90, 55), (140, 110, 70)],
        },
        Mode::Blossom => Palette {
            leaves: vec![
                (20, 80, 35),
                (40, 120, 55),
                (70, 160, 80),
                (240, 180, 200),
            ],
            trunk: vec![(100, 70, 40), (120, 90, 55)],
        },
        Mode::Autumn => Palette {
            leaves: vec![(80, 130, 40), (130, 150, 50), (170, 150, 30)],
            trunk: vec![(100, 70, 40), (120, 90, 55)],
        },
        Mode::Winter => Palette {
            leaves: vec![(35, 90, 45), (55, 120, 65)],
            trunk: vec![(80, 60, 40)],
        },
    }
}

fn scene_cell(
    grid: &Grid,
    overlay: &[Vec<Option<usize>>],
    palette: &Palette,
    row: usize,
    col: usize,
) -> Option<SceneCell> {
    if let Some(idx) = overlay[row][col] {
        let shade = (row + col) % palette.leaves.len();
        Some(SceneCell {
            ch: LEAF_CHARS[idx % LEAF_CHARS.len()],
            fg: palette.leaf_color(shade),
            layer: Layer::Leaf,
            variant_idx: idx,
        })
    } else {
        match grid.cells[row][col] {
            Some(CellKind::Trunk) => Some(SceneCell {
                ch: branch_char_from_neighbors(grid, row, col),
                fg: palette.trunk_color(row % palette.trunk.len()),
                layer: Layer::Trunk,
                variant_idx: 0,
            }),
            Some(CellKind::Branch) => {
                let shade = (row % 2) + 1;
                Some(SceneCell {
                    ch: branch_char_from_neighbors(grid, row, col),
                    fg: palette.trunk_color(shade % palette.trunk.len()),
                    layer: Layer::Branch,
                    variant_idx: 0,
                })
            }
            Some(CellKind::Leaf) => Some(SceneCell {
                ch: LEAF_CHARS[row % LEAF_CHARS.len()],
                fg: palette.leaf_color(row % palette.leaves.len()),
                layer: Layer::Leaf,
                variant_idx: row,
            }),
            None => None,
        }
    }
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
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let filled = scene.cells.iter().flatten().filter(|c| c.is_some()).count();
        assert!(filled > 0);
    }

    #[test]
    fn monstera_generate_caps_at_3_iterations() {
        // growth_step 2 and 4 should produce identical scenes (both use 3 iterations)
        let at_step2 = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 2);
        let at_step4 = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let chars2: Vec<_> = at_step2.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        let chars4: Vec<_> = at_step4.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        assert_eq!(chars2, chars4, "steps beyond 3 should not change the scene");
    }

    #[test]
    fn monstera_and_bonsai_produce_different_scenes() {
        let m = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let chars_m: Vec<_> = m.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        let chars_b: Vec<_> = b.cells.iter().flatten().map(|c| c.as_ref().map(|s| s.ch)).collect();
        assert_ne!(chars_m, chars_b, "Monstera and Bonsai must produce different scenes");
    }

    #[test]
    fn monstera_turtle_angle_is_wider_than_bonsai() {
        assert!(
            MonsteraTheme.turtle_config(40).angle_deg > BonsaiTheme.turtle_config(40).angle_deg,
            "Monstera should have a wider branching angle than Bonsai"
        );
    }

    #[test]
    fn monstera_different_modes_produce_different_leaf_colors() {
        let std_scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let blossom   = MonsteraTheme.generate(42, 100, 40, &Mode::Blossom, 4);
        let differs = std_scene.cells.iter().flatten()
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
}
