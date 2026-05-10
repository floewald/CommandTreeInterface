use rand::{rngs::StdRng, SeedableRng};

use crate::cli::{Mode, Style};
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::{day_of_year_today, palette_for_mode, LEAF_CHARS};
use crate::turtle::{bonsai_theme_lsystem, CellKind, Grid, TurtleConfig};

pub struct BonsaiTheme;

// ---------------------------------------------------------------------------
// Theme impl
// ---------------------------------------------------------------------------

impl Theme for BonsaiTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "bonsai"
    }

    fn lsystem(&self) -> LSystem {
        bonsai_theme_lsystem()
    }

    fn turtle_config(&self, tree_height: usize) -> TurtleConfig {
        // Default (Upright) bonsai config.
        bonsai_turtle_config(tree_height, Style::Upright)
    }

    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        self.generate_styled(seed, width, height, mode, growth_step, Style::Upright)
    }

    fn render_grid(&self, grid: &Grid, seed: u64, mode: &Mode) -> Scene {
        render_depth_aware(grid, seed, mode)
    }

    fn leaf_chars(&self) -> &'static [char] {
        LEAF_CHARS
    }

    fn decoration(&self) -> Decoration {
        Decoration {
            pot_lines: &[
                "\\________.-./|||.________/",
                " \\          ~           /",
                "  \\____________________/",
                "   \u{2500}                  \u{2500}",
            ],
            pot_color: (120, 120, 120),
            ground_chars: &[',', '.', '~', '.', ',', '~', ','],
            ground_colors: &[(60, 100, 30), (90, 65, 25)],
        }
    }

    fn info_fact(&self) -> &'static str {
        BONSAI_FACTS[day_of_year_today() % BONSAI_FACTS.len()]
    }

    fn info_title(&self) -> &'static str {
        "ZEN GARDEN"
    }
}

impl BonsaiTheme {
    /// Generate with an explicit tree style (wired via `--style` / `v` key).
    pub fn generate_styled(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
        style: Style,
    ) -> Scene {
        let mut rng = StdRng::seed_from_u64(seed);
        let sys = bonsai_theme_lsystem();
        let max_iter = style_max_iter(style);
        let iterations = (growth_step + 1).min(max_iter);
        let lstring = sys.expand(iterations, &mut rng);
        let cfg = bonsai_turtle_config(height, style);
        let grid = crate::turtle::interpret(&lstring, width, height, &cfg);
        render_depth_aware(&grid, seed, mode)
    }
}

// ---------------------------------------------------------------------------
// Per-style turtle configuration
// ---------------------------------------------------------------------------

fn bonsai_turtle_config(tree_height: usize, style: Style) -> TurtleConfig {
    // Larger step than the generic tree theme — branches need to reach wide.
    let base = (tree_height as f64 * 0.85) / 10.0;
    match style {
        Style::Upright => TurtleConfig {
            step_len: (base * 1.1).max(1.5),
            angle_deg: 28.0,
            start_y_frac: 0.82,
        },
        Style::Wide => TurtleConfig {
            // 45° so level-2 sub-branches land at 90° (horizontal) and
            // level-3 children at 135° (downward). Start at 65% so those
            // 135° branches droop visibly below the canopy before clipping.
            step_len: (base * 1.6).max(2.0),
            angle_deg: 45.0,
            start_y_frac: 0.65,
        },
        Style::Cascade => TurtleConfig {
            // 40° + start at 55% gives dramatic downward cascade branches
            // that extend well below the main canopy toward the pot.
            step_len: (base * 1.4).max(1.5),
            angle_deg: 40.0,
            start_y_frac: 0.55,
        },
        Style::Windswept => TurtleConfig {
            step_len: (base * 1.1).max(1.5),
            angle_deg: 22.0,
            start_y_frac: 0.82,
        },
    }
}

/// Maximum L-system iterations per style.
/// Fewer iterations for Wide keeps the primary arms visually dominant.
fn style_max_iter(style: Style) -> usize {
    match style {
        Style::Wide => 3,
        _ => 4,
    }
}

// ---------------------------------------------------------------------------
// Depth-aware renderer
// ---------------------------------------------------------------------------

const MID_BRANCH_CHARS: &[char] = &['/', '\\', '|', '-', '~'];
const TIP_CHARS: &[char] = &[';', ':', '~', '-', '.'];

fn render_depth_aware(grid: &Grid, seed: u64, mode: &Mode) -> Scene {
    let palette = palette_for_mode(mode);
    let mut scatter_rng = StdRng::seed_from_u64(seed);

    // Build the leaf-cluster overlay from every X (Leaf) position.
    let overlay = build_leaf_overlay(grid, &mut scatter_rng);

    let mut scene = Scene::new(grid.width, grid.height);

    #[allow(clippy::needless_range_loop)]
    for row in 0..grid.height {
        for col in 0..grid.width {
            if let Some(cell) = scene_cell(grid, &overlay, &palette, row, col, seed) {
                scene.set(row, col, cell);
            }
        }
    }

    scene
}

fn scene_cell(
    grid: &Grid,
    overlay: &[Vec<Option<usize>>],
    palette: &Palette,
    row: usize,
    col: usize,
    seed: u64,
) -> Option<SceneCell> {
    // Leaf overlay wins, but never hides the trunk — trunk is always visible
    // so the connection between tree and pot is never broken.
    if let Some(idx) = overlay[row][col] {
        if grid.cells[row][col] != Some(CellKind::Trunk) {
            let shade = (row + col) % palette.leaves.len();
            return Some(SceneCell {
                ch: LEAF_CHARS[idx % LEAF_CHARS.len()],
                fg: palette.leaf_color(shade),
                layer: Layer::Leaf,
                variant_idx: idx,
            });
        }
    }

    let depth = grid.branch_depth[row][col] as usize;

    match grid.cells[row][col] {
        Some(CellKind::Trunk) => {
            let ch = trunk_char(grid, row, col);
            Some(SceneCell {
                ch,
                fg: palette.trunk_color(0),
                layer: Layer::Trunk,
                variant_idx: 0,
            })
        }
        Some(CellKind::Branch) => {
            // At depth ≥ 3 (fine tips), blend ~35 % of cells into leaf chars
            // so branch tips visually dissolve into the canopy.
            if depth >= 3 {
                let h = row.wrapping_mul(7).wrapping_add(col.wrapping_mul(13)) ^ seed as usize;
                if h % 100 < 35 {
                    let shade = (row + col) % palette.leaves.len();
                    let ch_idx = h % LEAF_CHARS.len();
                    return Some(SceneCell {
                        ch: LEAF_CHARS[ch_idx],
                        fg: palette.leaf_color(shade),
                        layer: Layer::Leaf,
                        variant_idx: ch_idx,
                    });
                }
            }

            let ch = branch_char(grid, row, col, depth, seed);
            let color_idx = (depth / 2).min(palette.trunk.len() - 1);
            Some(SceneCell {
                ch,
                fg: palette.trunk_color(color_idx),
                layer: Layer::Branch,
                variant_idx: 0,
            })
        }
        Some(CellKind::Leaf) => {
            // X marker — the overlay scatter handles this; show nothing here
            // so we don't block leaf cells placed by the overlay.
            None
        }
        None => None,
    }
}

// ---------------------------------------------------------------------------
// Character selection
// ---------------------------------------------------------------------------

fn trunk_char(grid: &Grid, row: usize, col: usize) -> char {
    use crate::tree::branch_char_from_neighbors;
    let base = branch_char_from_neighbors(grid, row, col);
    // Mix in occasional texture char for bark feel.
    let h = row.wrapping_mul(17).wrapping_add(col.wrapping_mul(31));
    if h.is_multiple_of(8) {
        '~'
    } else {
        base
    }
}

fn branch_char(grid: &Grid, row: usize, col: usize, depth: usize, seed: u64) -> char {
    use crate::tree::branch_char_from_neighbors;
    let base = branch_char_from_neighbors(grid, row, col);
    let h = row
        .wrapping_mul(7)
        .wrapping_add(col.wrapping_mul(13))
        .wrapping_add(seed as usize);

    match depth {
        0 | 1 => {
            if h.is_multiple_of(10) {
                '~'
            } else {
                base
            }
        }
        2 => {
            if h.is_multiple_of(5) {
                MID_BRANCH_CHARS[h % MID_BRANCH_CHARS.len()]
            } else {
                base
            }
        }
        _ => {
            if h.is_multiple_of(4) {
                base
            } else {
                TIP_CHARS[h % TIP_CHARS.len()]
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Leaf overlay — large overlapping elliptical clusters from every X position
// ---------------------------------------------------------------------------

fn build_leaf_overlay(grid: &Grid, _rng: &mut StdRng) -> Vec<Vec<Option<usize>>> {
    let mut overlay: Vec<Vec<Option<usize>>> = vec![vec![None; grid.width]; grid.height];

    for row in 0..grid.height {
        for col in 0..grid.width {
            if grid.cells[row][col] != Some(CellKind::Leaf) {
                continue;
            }
            let depth = grid.branch_depth[row][col] as usize;
            // Cluster size scales with depth: deeper tips get smaller clusters.
            let rx = match depth {
                0 | 1 => 11usize,
                2 => 9,
                _ => 7,
            };
            let ry = rx / 2 + 1;

            scatter_cluster(&mut overlay, row, col, rx, ry, grid.width, grid.height);
        }
    }

    overlay
}

#[allow(clippy::needless_range_loop)]
fn scatter_cluster(
    overlay: &mut [Vec<Option<usize>>],
    cy: usize,
    cx: usize,
    rx: usize,
    ry: usize,
    width: usize,
    height: usize,
) {
    let rx_f = rx as f64;
    let ry_f = ry as f64;

    let row_lo = cy.saturating_sub(ry);
    let row_hi = (cy + ry).min(height.saturating_sub(1));

    for row in row_lo..=row_hi {
        let dy = (row as f64 - cy as f64) / ry_f;
        if dy.abs() >= 1.0 {
            continue;
        }
        let dx_max = rx_f * (1.0 - dy * dy).sqrt();
        let col_lo = (cx as f64 - dx_max).ceil().max(0.0) as usize;
        let col_hi = ((cx as f64 + dx_max).floor() as usize).min(width.saturating_sub(1));

        for col in col_lo..=col_hi {
            // Hash-based fill at ~72 % density, varies per cell for organic look.
            let h = row.wrapping_mul(2_654_435_761) ^ col.wrapping_mul(2_246_822_519);
            if h % 100 < 72 {
                let idx = h % LEAF_CHARS.len();
                overlay[row][col] = Some(idx);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Facts
// ---------------------------------------------------------------------------

static BONSAI_FACTS: &[&str] = &[
    "Bonsai cultivation began in China over 1,000 years ago as 'penjing'.",
    "The oldest known bonsai tree is a Ficus over 1,000 years old, in Italy.",
    "Bonsai means 'planted in a container' — the art is in the shaping, not the species.",
    "Formal upright (chokkan) bonsai must have a perfectly straight, tapering trunk.",
    "Cascade (kengai) style mimics trees growing over cliffs above water.",
    "Windswept (fukinagashi) bonsai lean as if permanently shaped by a prevailing wind.",
    "Literati (bunjin) style has a tall, thin trunk with sparse, asymmetric branches.",
    "Bonsai soil must drain quickly — most trees die from overwatering, not drought.",
    "Wiring shapes bonsai branches; copper wire is removed before it cuts into bark.",
    "A bonsai must be repotted every 2-5 years to prevent root binding.",
    "The root spread (nebari) is as important as the canopy in judging a bonsai.",
    "Juniper is the most popular bonsai species worldwide.",
    "Japanese black pine bonsai require a two-stage needling process each summer.",
    "Bonsai exhibitions in Japan date back to the Kamakura period (1185-1333).",
    "The Omiya Bonsai Village near Tokyo was established in 1925.",
    "Some bonsai are worth more than a house — a prized Juniper sold for $2 million.",
    "Deadwood (jin and shari) is deliberately created to show age and hardship.",
    "Bonsai are often displayed on carved wooden stands called 'daiza'.",
    "Moss is cultivated on bonsai soil to suggest an aged, natural landscape.",
    "The ideal viewing angle for most bonsai is slightly below the tree's apex.",
    "Trident maple (Acer buergerianum) is prized for its autumn colour.",
    "Chinese elm bonsai are semi-evergreen — they keep some leaves through winter.",
    "Azalea bonsai bloom with vivid flowers and require acidic soil.",
    "Bonsai masters may spend decades perfecting a single tree.",
    "The negative space around a bonsai is as important as the tree itself.",
    "Rain water is preferred for watering bonsai — tap water is often too alkaline.",
    "A bonsai should suggest a full-grown tree in a natural setting, but in miniature.",
    "In Japan, bonsai is displayed in tokonoma (alcoves) as a form of fine art.",
    "The five classic styles: formal upright, informal upright, slanting, semi-cascade, cascade.",
    "Bonsai pots are chosen to complement the tree — colour, texture, and proportion all matter.",
];

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes::tree::TreeTheme;

    #[test]
    fn bonsai_theme_name() {
        assert_eq!(BonsaiTheme.name(), "bonsai");
    }

    #[test]
    fn bonsai_info_title_is_zen_garden() {
        assert_eq!(BonsaiTheme.info_title(), "ZEN GARDEN");
    }

    #[test]
    fn bonsai_generate_correct_dimensions() {
        let scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert_eq!(scene.width, 100);
        assert_eq!(scene.height, 40);
    }

    #[test]
    fn bonsai_generate_has_trunk_cells() {
        let scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_trunk = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        assert!(has_trunk);
    }

    #[test]
    fn bonsai_generate_has_leaf_cells() {
        let scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_leaf, "full growth should have leaf cells");
    }

    #[test]
    fn bonsai_generate_is_deterministic() {
        let a = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let b = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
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
    fn bonsai_different_seeds_produce_different_scenes() {
        let a = BonsaiTheme.generate(1, 100, 40, &Mode::Standard, 4);
        let b = BonsaiTheme.generate(2, 100, 40, &Mode::Standard, 4);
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
        assert_ne!(ca, cb, "different seeds must produce different bonsai");
    }

    #[test]
    fn bonsai_more_growth_produces_more_cells() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let small = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert!(count(&full) > count(&small));
    }

    #[test]
    fn bonsai_wide_style_produces_different_scene_than_upright() {
        let up = BonsaiTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, Style::Upright);
        let wide = BonsaiTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, Style::Wide);
        let cu: Vec<_> = up
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let cw: Vec<_> = wide
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_ne!(cu, cw, "wide style should differ from upright");
    }

    #[test]
    fn bonsai_and_tree_produce_different_scenes() {
        let b = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let t = TreeTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let cb: Vec<_> = b
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let ct: Vec<_> = t
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_ne!(cb, ct, "bonsai and tree themes must differ");
    }

    #[test]
    fn bonsai_decoration_has_pot_and_ground() {
        let d = BonsaiTheme.decoration();
        assert!(!d.pot_lines.is_empty());
        assert!(!d.ground_chars.is_empty());
    }

    #[test]
    fn bonsai_different_modes_produce_different_leaf_colors() {
        let std_scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let blossom = BonsaiTheme.generate(42, 100, 40, &Mode::Blossom, 4);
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

    /// The trunk must reach the very bottom of the scene for every style so
    /// there is no visual gap between the tree and the pot.
    #[test]
    fn trunk_connects_to_scene_bottom_for_all_styles() {
        let width = 100usize;
        let height = 40usize;
        let cx = width / 2;
        let bottom = height - 1;

        for style in [
            Style::Upright,
            Style::Wide,
            Style::Cascade,
            Style::Windswept,
        ] {
            let scene = BonsaiTheme.generate_styled(42, width, height, &Mode::Standard, 4, style);

            let has_trunk_at_bottom = scene.cells[bottom][cx]
                .as_ref()
                .map(|c| c.layer == Layer::Trunk)
                .unwrap_or(false);

            assert!(
                has_trunk_at_bottom,
                "style {style:?}: no trunk cell at scene bottom (row {bottom}, col {cx}) \
                 — gap between tree and pot"
            );
        }
    }

    /// No row in the trunk column (cx) between the trunk-start row and the
    /// bottom should be completely empty — every row must have at least a
    /// trunk cell there.
    #[test]
    fn trunk_column_has_no_gaps() {
        let width = 100usize;
        let height = 40usize;
        let cx = width / 2;

        for style in [
            Style::Upright,
            Style::Wide,
            Style::Cascade,
            Style::Windswept,
        ] {
            let scene = BonsaiTheme.generate_styled(42, width, height, &Mode::Standard, 4, style);

            // Find the topmost trunk cell in the centre column.
            let trunk_top = (0..height)
                .find(|&r| {
                    scene.cells[r][cx]
                        .as_ref()
                        .map(|c| c.layer == Layer::Trunk)
                        .unwrap_or(false)
                })
                .unwrap_or(height);

            // Every row from trunk_top to the bottom must have SOME cell
            // (trunk or branch — leaf overlay may appear but shouldn't leave
            // a blank gap in the trunk column).
            for row in trunk_top..height {
                assert!(
                    scene.cells[row][cx].is_some(),
                    "style {style:?}: empty cell at row {row} col {cx} — \
                     trunk column has a gap"
                );
            }
        }
    }
}
