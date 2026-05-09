use rand::{rngs::StdRng, SeedableRng};

use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Layer, Scene, SceneCell, Theme};
use crate::tree::{branch_char_from_neighbors, compute_leaf_overlay, palette_for_mode, LEAF_CHARS};
use crate::turtle::{bonsai_lsystem, CellKind, Grid, TurtleConfig};

pub struct BonsaiTheme;

impl Theme for BonsaiTheme {
    fn name(&self) -> &str {
        "bonsai"
    }

    fn lsystem(&self) -> LSystem {
        bonsai_lsystem()
    }

    fn turtle_config(&self, tree_height: usize) -> TurtleConfig {
        // step_len calibrated for 5 iterations × 3 F-moves ≈ 15 F per path
        let step_len = (tree_height as f64 * 0.85) / 15.0;
        TurtleConfig {
            step_len: step_len.max(1.0),
            angle_deg: 25.0,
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
            Some(CellKind::Leaf) => {
                // bare leaf marker not reached by scatter
                Some(SceneCell {
                    ch: LEAF_CHARS[row % LEAF_CHARS.len()],
                    fg: palette.leaf_color(row % palette.leaves.len()),
                    layer: Layer::Leaf,
                    variant_idx: row,
                })
            }
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turtle::interpret;

    fn make_scene() -> Scene {
        let theme = BonsaiTheme;
        let sys = theme.lsystem();
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        use rand::SeedableRng;
        let lstring = sys.expand(4, &mut rng);
        let cfg = theme.turtle_config(40);
        let grid = interpret(&lstring, 100, 40, &cfg);
        theme.render_grid(&grid, 42, &Mode::Standard)
    }

    #[test]
    fn bonsai_theme_name() {
        assert_eq!(BonsaiTheme.name(), "bonsai");
    }

    #[test]
    fn bonsai_leaf_chars_nonempty() {
        assert!(!BonsaiTheme.leaf_chars().is_empty());
    }

    #[test]
    fn bonsai_lsystem_axiom_is_x() {
        assert_eq!(BonsaiTheme.lsystem().axiom, "X");
    }

    #[test]
    fn bonsai_render_grid_has_leaf_cells() {
        let scene = make_scene();
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_leaf, "scene should contain leaf cells");
    }

    #[test]
    fn bonsai_render_grid_has_trunk_cells() {
        let scene = make_scene();
        let has_trunk = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        assert!(has_trunk, "scene should contain trunk cells");
    }

    #[test]
    fn bonsai_scene_dimensions_match_grid() {
        let scene = make_scene();
        assert_eq!(scene.width, 100);
        assert_eq!(scene.height, 40);
        assert_eq!(scene.cells.len(), 40);
        assert_eq!(scene.cells[0].len(), 100);
    }

    #[test]
    fn bonsai_turtle_config_step_len_scales_with_height() {
        let cfg_small = BonsaiTheme.turtle_config(20);
        let cfg_large = BonsaiTheme.turtle_config(60);
        assert!(
            cfg_large.step_len > cfg_small.step_len,
            "larger terminal → longer steps"
        );
    }

    #[test]
    fn different_modes_produce_different_leaf_colors() {
        let theme = BonsaiTheme;
        let sys = theme.lsystem();
        use rand::{rngs::StdRng, SeedableRng};
        let lstring = sys.expand(4, &mut StdRng::seed_from_u64(42));
        let cfg = theme.turtle_config(40);
        let grid = interpret(&lstring, 100, 40, &cfg);
        let std_scene = theme.render_grid(&grid, 42, &Mode::Standard);
        let blossom_scene = theme.render_grid(&grid, 42, &Mode::Blossom);
        // At least one leaf cell should differ in colour between modes
        let differs = std_scene
            .cells
            .iter()
            .flatten()
            .zip(blossom_scene.cells.iter().flatten())
            .any(|(a, b)| match (a, b) {
                (Some(ca), Some(cb)) if ca.layer == Layer::Leaf => ca.fg != cb.fg,
                _ => false,
            });
        assert!(differs, "different modes should produce different leaf colours");
    }
}
