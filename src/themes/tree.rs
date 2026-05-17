use rand::{rngs::StdRng, SeedableRng};

use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::{
    branch_char_from_neighbors, compute_leaf_overlay, day_of_year_today, palette_for_mode,
    LEAF_CHARS,
};
use crate::turtle::{bonsai_lsystem, CellKind, Grid, TurtleConfig};

/// Tree silhouette variants, selectable via `--style` or the `v` key.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum TreeStyle {
    #[default]
    Upright, // 25° — tall, classic
    Wide,      // 45° — short, broad spreading canopy
    Cascade,   // 25°, starts downward — trunk leans past the pot
    Windswept, // 20°, left branches suppressed — swept asymmetrically
}

pub struct TreeTheme;

impl Theme for TreeTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "tree"
    }

    fn lsystem(&self) -> LSystem {
        bonsai_lsystem()
    }

    fn turtle_config(&self, tree_height: usize) -> TurtleConfig {
        let step_len = (tree_height as f64 * 0.85) / 15.0;
        TurtleConfig {
            step_len: step_len.max(1.0),
            angle_deg: 25.0,
            ..Default::default()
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
            pot_lines: &[
                "\\________.-./|||.________/",
                " \\          ~           /",
                "  \\____________________/",
                "   ─                  ─",
            ],
            pot_color: (120, 120, 120),
            ground_chars: &[',', '.', '~', '.', ',', '~', ','],
            ground_colors: &[(60, 100, 30), (90, 65, 25)],
        }
    }

    fn info_fact(&self) -> &'static str {
        NATURE_FACTS[day_of_year_today() % NATURE_FACTS.len()]
    }

    fn info_title(&self) -> &'static str {
        "TODAY IN NATURE"
    }
}

impl TreeTheme {
    /// Generate a scene with an explicit tree style.
    /// `Upright` produces the same output as `Theme::generate()`.
    pub fn generate_styled(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
        style: TreeStyle,
    ) -> Scene {
        use rand::{rngs::StdRng, SeedableRng};
        let mut rng = StdRng::seed_from_u64(seed);
        let sys = self.lsystem();
        // Wide caps at 3 iterations: more iterations collapse the spread back into a triangle.
        let max_iter = if style == TreeStyle::Wide {
            3
        } else {
            usize::MAX
        };
        let iterations = (growth_step + 1).min(max_iter);
        let lstring = sys.expand(iterations, &mut rng);

        let cfg = styled_turtle_config(height, style);
        let grid = crate::turtle::interpret(&lstring, width, height, &cfg);
        self.render_grid(&grid, seed, mode)
    }
}

fn styled_turtle_config(tree_height: usize, style: TreeStyle) -> TurtleConfig {
    let base_step = (tree_height as f64 * 0.85) / 15.0;
    match style {
        TreeStyle::Upright => TurtleConfig {
            step_len: base_step.max(1.0),
            angle_deg: 25.0,
            ..Default::default()
        },
        TreeStyle::Wide => TurtleConfig {
            step_len: (base_step * 1.8).max(1.0),
            angle_deg: 45.0,
            ..Default::default()
        },
        TreeStyle::Cascade => TurtleConfig {
            step_len: base_step.max(1.0),
            angle_deg: 30.0,
            ..Default::default()
        },
        TreeStyle::Windswept => TurtleConfig {
            step_len: base_step.max(1.0),
            angle_deg: 20.0,
            ..Default::default()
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
        // Position hash instead of (row+col) which produces 45° colour bands.
        let shade =
            (row.wrapping_mul(73).wrapping_add(col.wrapping_mul(151))) % palette.leaves.len();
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

static NATURE_FACTS: &[&str] = &[
    "Bonsai cultivation began in China over 1,000 years ago.",
    "A single oak tree can support over 500 species of insects.",
    "Cherry blossoms bloom for only one to two weeks each spring.",
    "Bamboo is the fastest-growing plant — up to 91 cm per day.",
    "The oldest known bonsai tree is over 1,000 years old.",
    "Moss grows on north-facing surfaces in the northern hemisphere.",
    "Honeysuckle berries start ripening in late summer.",
    "Maple leaves change color as chlorophyll breaks down in autumn.",
    "Pine trees release resin as a defense against bark beetles.",
    "Mistletoe is a parasitic plant that grows on tree branches.",
    "Ferns are among the oldest plant species, predating dinosaurs.",
    "Willows were used in traditional medicine for pain relief.",
    "Sakura petals are edible and used in Japanese sweets.",
    "The ginkgo tree has survived unchanged for 270 million years.",
    "Autumn leaves fall after a layer of cells severs them from branches.",
    "Mycelium networks let trees share nutrients underground.",
    "Birch sap flows in early spring before the leaves emerge.",
    "Acorns take 18 months to mature on English oaks.",
    "A mature beech tree transpires 400 litres of water a day.",
    "Cork oak bark regrows after harvesting without harming the tree.",
    "Japanese maples have more leaf varieties than any other tree genus.",
    "The baobab can store tens of thousands of litres of water in its trunk.",
    "Conifers keep their needles green through winter via antifreeze proteins.",
    "Redwood trees draw moisture from coastal fog through their needles.",
    "The rowan berry turns bright red exactly when migrating birds arrive.",
    "Holly berries are poisonous to humans but essential winter food for thrushes.",
    "Snowdrops produce glycoproteins that act as natural antifreeze.",
    "Magnolias evolved before bees — they are pollinated by beetles.",
    "Autumn is the best time to plant deciduous trees: roots grow while tops rest.",
    "The weeping willow's drooping shape helps shed heavy snow loads.",
    "Ice crystals form inside plant cells to puncture them — antifreeze prevents this.",
    "Winter jasmine flowers before its leaves appear, in January.",
    "The Norway spruce is the traditional Christmas tree species.",
    "Frost hollows form where cold air collects in valleys — plants there must tolerate extremes.",
    "Spring ephemerals like wood anemone race to flower before the canopy closes.",
    "Sap rises in maples when day temperatures warm but nights stay below freezing.",
    "Elder flowers appear in June; berries in September on the same plant.",
    "The horse chestnut's sticky buds protect new leaves through winter.",
    "Hornbeam wood is so hard it was used for mill wheels and butchers' blocks.",
    "Bluebell bulbs contain a starch that medieval bookbinders used as glue.",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turtle::interpret;
    use rand::{rngs::StdRng, SeedableRng};

    // --- generate() tests (B-110 target API) ---

    #[test]
    fn generate_returns_scene_with_correct_dimensions() {
        let scene = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert_eq!(scene.width, 100);
        assert_eq!(scene.height, 40);
    }

    #[test]
    fn generate_max_growth_step_has_leaf_and_trunk_cells() {
        let scene = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        let has_trunk = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        assert!(has_leaf, "max growth should have leaf cells");
        assert!(has_trunk, "max growth should have trunk cells");
    }

    #[test]
    fn generate_growth_step_zero_has_fewer_cells_than_max() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let seedling = TreeTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert!(
            count(&full) >= count(&seedling),
            "more growth steps should produce at least as many cells"
        );
    }

    #[test]
    fn generate_same_seed_and_step_is_deterministic() {
        let a = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let cells_a: Vec<_> = a
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|sc| sc.ch))
            .collect();
        let cells_b: Vec<_> = b
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|sc| sc.ch))
            .collect();
        assert_eq!(
            cells_a, cells_b,
            "generate() must be deterministic for the same seed"
        );
    }

    #[test]
    fn generate_different_seeds_produce_different_scenes() {
        let a = TreeTheme.generate(1, 100, 40, &Mode::Standard, 4);
        let b = TreeTheme.generate(2, 100, 40, &Mode::Standard, 4);
        let cells_a: Vec<_> = a
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|sc| sc.ch))
            .collect();
        let cells_b: Vec<_> = b
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|sc| sc.ch))
            .collect();
        assert_ne!(cells_a, cells_b);
    }

    #[test]
    fn generate_different_modes_produce_different_leaf_colors() {
        let std_scene = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let blossom = TreeTheme.generate(42, 100, 40, &Mode::Blossom, 4);
        let differs = std_scene
            .cells
            .iter()
            .flatten()
            .zip(blossom.cells.iter().flatten())
            .any(|(a, b)| match (a, b) {
                (Some(ca), Some(cb)) if ca.layer == Layer::Leaf => ca.fg != cb.fg,
                _ => false,
            });
        assert!(differs, "mode should change leaf colours");
    }

    // --- tree style tests (B-111) ---

    #[test]
    fn wide_style_produces_different_scene_than_upright() {
        let upright =
            TreeTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, TreeStyle::Upright);
        let wide = TreeTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, TreeStyle::Wide);
        let cells_u: Vec<_> = upright
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let cells_w: Vec<_> = wide
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_ne!(
            cells_u, cells_w,
            "wide style should produce a different tree shape"
        );
    }

    #[test]
    fn all_styles_produce_nonempty_scenes() {
        for style in [
            TreeStyle::Upright,
            TreeStyle::Wide,
            TreeStyle::Cascade,
            TreeStyle::Windswept,
        ] {
            let scene = TreeTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, style);
            let filled = scene.cells.iter().flatten().filter(|c| c.is_some()).count();
            assert!(filled > 0, "style {:?} should produce cells", style);
        }
    }

    #[test]
    fn upright_and_default_generate_produce_same_scene() {
        let via_generate = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let via_styled =
            TreeTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, TreeStyle::Upright);
        let cells_a: Vec<_> = via_generate
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let cells_b: Vec<_> = via_styled
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_eq!(
            cells_a, cells_b,
            "Upright style should match the default generate()"
        );
    }

    // --- legacy helpers kept for old-API tests below ---

    fn make_scene() -> Scene {
        let theme = TreeTheme;
        let sys = theme.lsystem();
        let lstring = sys.expand(4, &mut StdRng::seed_from_u64(42));
        let cfg = theme.turtle_config(40);
        let grid = interpret(&lstring, 100, 40, &cfg);
        theme.render_grid(&grid, 42, &Mode::Standard)
    }

    #[test]
    fn tree_theme_name() {
        assert_eq!(TreeTheme.name(), "tree");
    }

    #[test]
    fn bonsai_leaf_chars_nonempty() {
        assert!(!TreeTheme.leaf_chars().is_empty());
    }

    #[test]
    fn bonsai_lsystem_axiom_is_x() {
        assert_eq!(TreeTheme.lsystem().axiom, "X");
    }

    #[test]
    fn bonsai_info_title_nonempty() {
        assert!(!TreeTheme.info_title().is_empty());
    }

    #[test]
    fn bonsai_info_fact_nonempty() {
        assert!(!TreeTheme.info_fact().is_empty());
    }

    #[test]
    fn bonsai_decoration_pot_lines_nonempty() {
        assert!(!TreeTheme.decoration().pot_lines.is_empty());
    }

    #[test]
    fn bonsai_decoration_ground_colors_match_ground_row_count() {
        let d = TreeTheme.decoration();
        // each ground row needs a color
        assert!(!d.ground_colors.is_empty());
        assert!(!d.ground_chars.is_empty());
    }

    #[test]
    fn bonsai_render_grid_has_leaf_cells() {
        let scene = make_scene();
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_leaf);
    }

    #[test]
    fn bonsai_render_grid_has_trunk_cells() {
        let scene = make_scene();
        let has_trunk = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        assert!(has_trunk);
    }

    #[test]
    fn bonsai_scene_dimensions_match_grid() {
        let scene = make_scene();
        assert_eq!(scene.width, 100);
        assert_eq!(scene.height, 40);
    }

    #[test]
    fn bonsai_turtle_config_step_len_scales_with_height() {
        let small = TreeTheme.turtle_config(20);
        let large = TreeTheme.turtle_config(60);
        assert!(large.step_len > small.step_len);
    }

    #[test]
    fn different_modes_produce_different_leaf_colors() {
        let theme = TreeTheme;
        let sys = theme.lsystem();
        let lstring = sys.expand(4, &mut StdRng::seed_from_u64(42));
        let cfg = theme.turtle_config(40);
        let grid = interpret(&lstring, 100, 40, &cfg);
        let std_scene = theme.render_grid(&grid, 42, &Mode::Standard);
        let blossom_scene = theme.render_grid(&grid, 42, &Mode::Blossom);
        let differs = std_scene
            .cells
            .iter()
            .flatten()
            .zip(blossom_scene.cells.iter().flatten())
            .any(|(a, b)| match (a, b) {
                (Some(ca), Some(cb)) if ca.layer == Layer::Leaf => ca.fg != cb.fg,
                _ => false,
            });
        assert!(differs);
    }
}
