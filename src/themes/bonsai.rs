use rand::{rngs::StdRng, RngExt, SeedableRng};

use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::{day_of_year_today, palette_for_mode, LEAF_CHARS};
use crate::turtle::{Grid, TurtleConfig};

pub struct BonsaiTheme;

// ---------------------------------------------------------------------------
// Structural types
// ---------------------------------------------------------------------------

struct Arm {
    end_row: usize,
    end_col: usize,
    droop_col: usize, // midpoint col for two-segment droop curve
    subs: Vec<SubBranch>,
}

struct SubBranch {
    start_row: usize,
    start_col: usize,
    end_row: usize,
    end_col: usize,
}

struct BonsaiParams {
    cx: usize,
    trunk_bottom: usize,
    trunk_top: usize,
    arm_l: Arm,
    arm_r: Arm,
}

impl BonsaiParams {
    fn generate(rng: &mut StdRng, width: usize, height: usize) -> Self {
        let cx = width / 2;
        let trunk_bottom = height.saturating_sub(1);

        // Trunk height: 50-65 % of screen height.
        let trunk_frac: f64 = rng.random_range(0.50..0.65);
        let trunk_top = trunk_bottom.saturating_sub((height as f64 * trunk_frac) as usize);

        let arm_l = Self::make_arm(rng, trunk_top, cx, width, false);
        let arm_r = Self::make_arm(rng, trunk_top, cx, width, true);

        Self {
            cx,
            trunk_bottom,
            trunk_top,
            arm_l,
            arm_r,
        }
    }

    fn make_arm(
        rng: &mut StdRng,
        trunk_top: usize,
        cx: usize,
        width: usize,
        goes_right: bool,
    ) -> Arm {
        // Primary arm: 30-44 % of screen width, droops 8-22 % of its length.
        let arm_len = (width as f64 * rng.random_range(0.30..0.44)) as usize;
        let droop = (arm_len as f64 * rng.random_range(0.08..0.22)) as usize;

        let (end_col, droop_col) = if goes_right {
            (
                (cx + arm_len).min(width.saturating_sub(1)),
                (cx + arm_len / 2).min(width.saturating_sub(1)),
            )
        } else {
            (cx.saturating_sub(arm_len), cx.saturating_sub(arm_len / 2))
        };
        let end_row = trunk_top + droop;

        // 2-3 sub-branches distributed along the arm.
        let n_subs: usize = rng.random_range(2..=3);
        let mut subs = Vec::with_capacity(n_subs);
        for k in 0..n_subs {
            let t = (0.40 + (k as f64 / n_subs as f64) * 0.60 + rng.random_range(-0.05..0.05_f64))
                .clamp(0.30, 1.0);

            let s_col = if goes_right {
                (cx + (arm_len as f64 * t) as usize).min(width.saturating_sub(1))
            } else {
                cx.saturating_sub((arm_len as f64 * t) as usize)
            };
            let s_row = trunk_top + (droop as f64 * t) as usize;

            let sub_len = (arm_len as f64 * rng.random_range(0.28..0.48)) as usize;
            let sub_angle: f64 = rng.random_range(20.0_f64..42.0);
            let sub_dx = (sub_len as f64 * sub_angle.to_radians().sin()) as usize;
            let sub_dy = (sub_len as f64 * sub_angle.to_radians().cos()) as usize;

            let e_col = if goes_right {
                (s_col + sub_dx).min(width.saturating_sub(1))
            } else {
                s_col.saturating_sub(sub_dx)
            };
            let e_row = s_row.saturating_sub(sub_dy);

            subs.push(SubBranch {
                start_row: s_row,
                start_col: s_col,
                end_row: e_row,
                end_col: e_col,
            });
        }

        Arm {
            end_row,
            end_col,
            droop_col,
            subs,
        }
    }
}

// ---------------------------------------------------------------------------
// Theme implementation
// ---------------------------------------------------------------------------

impl Theme for BonsaiTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "bonsai"
    }

    /// Growth animation:
    ///   step 0 → short trunk stub
    ///   step 1 → full trunk
    ///   step 2 → trunk + primary arms growing in
    ///   step 3 → trunk + full arms + sub-branches
    ///   step 4 → full tree with leaf clusters
    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        let palette = palette_for_mode(mode);
        let mut rng = StdRng::seed_from_u64(seed);
        let p = BonsaiParams::generate(&mut rng, width, height);
        let mut scene = Scene::new(width, height);

        // --- Trunk ---
        let trunk_top = if growth_step == 0 {
            p.trunk_bottom
                .saturating_sub((p.trunk_bottom - p.trunk_top) / 2)
        } else {
            p.trunk_top
        };
        draw_line(
            &mut scene,
            p.trunk_bottom,
            p.cx,
            trunk_top,
            p.cx,
            true,
            &palette,
        );

        if growth_step < 2 {
            return scene;
        }

        // --- Primary arms ---
        let arm_frac = if growth_step == 2 { 0.55_f64 } else { 1.0 };
        for (arm, right) in [(&p.arm_l, false), (&p.arm_r, true)] {
            let end_col = lerp_col(p.cx, arm.end_col, arm_frac, right);
            let end_row = p.trunk_top + ((arm.end_row - p.trunk_top) as f64 * arm_frac) as usize;
            let mid_col = lerp_col(p.cx, arm.droop_col, arm_frac, right);
            // Two-segment droop: first half stays level, second half droops slightly.
            draw_line(
                &mut scene,
                p.trunk_top,
                p.cx,
                p.trunk_top,
                mid_col,
                false,
                &palette,
            );
            draw_line(
                &mut scene,
                p.trunk_top,
                mid_col,
                end_row,
                end_col,
                false,
                &palette,
            );
        }

        if growth_step < 3 {
            return scene;
        }

        // --- Sub-branches ---
        for arm in [&p.arm_l, &p.arm_r] {
            for sub in &arm.subs {
                draw_line(
                    &mut scene,
                    sub.start_row,
                    sub.start_col,
                    sub.end_row,
                    sub.end_col,
                    false,
                    &palette,
                );
            }
        }

        if growth_step < 4 {
            return scene;
        }

        // --- Leaf clusters at all tips ---
        let mut leaf_rng = StdRng::seed_from_u64(seed ^ 0xDEAD_BEEF);
        let tips: Vec<(usize, usize)> = [
            (p.arm_l.end_row, p.arm_l.end_col),
            (p.arm_r.end_row, p.arm_r.end_col),
        ]
        .into_iter()
        .chain(p.arm_l.subs.iter().map(|s| (s.end_row, s.end_col)))
        .chain(p.arm_r.subs.iter().map(|s| (s.end_row, s.end_col)))
        .collect();

        for (tip_row, tip_col) in tips {
            scatter_leaves(&mut scene, tip_row, tip_col, &palette, &mut leaf_rng);
        }

        scene
    }

    // --- stubs: BonsaiTheme does not use the L-system pipeline ---

    fn lsystem(&self) -> LSystem {
        LSystem::new("F")
    }

    fn turtle_config(&self, _tree_height: usize) -> TurtleConfig {
        TurtleConfig {
            step_len: 1.0,
            angle_deg: 25.0,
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

// ---------------------------------------------------------------------------
// Drawing helpers
// ---------------------------------------------------------------------------

fn draw_line(
    scene: &mut Scene,
    r0: usize,
    c0: usize,
    r1: usize,
    c1: usize,
    is_trunk: bool,
    palette: &Palette,
) {
    let (r0i, c0i) = (r0 as isize, c0 as isize);
    let (r1i, c1i) = (r1 as isize, c1 as isize);
    let dr = (r1i - r0i).abs();
    let dc = (c1i - c0i).abs();
    let sr: isize = if r0i < r1i { 1 } else { -1 };
    let sc: isize = if c0i < c1i { 1 } else { -1 };
    let mut err = dr - dc;
    let mut r = r0i;
    let mut c = c0i;

    let ch = seg_char(r0i, c0i, r1i, c1i);
    let layer = if is_trunk {
        Layer::Trunk
    } else {
        Layer::Branch
    };
    let fg = if is_trunk {
        palette.trunk_color(0)
    } else {
        palette.trunk_color(1 % palette.trunk.len())
    };

    loop {
        if r >= 0 && c >= 0 && (r as usize) < scene.height && (c as usize) < scene.width {
            scene.set(
                r as usize,
                c as usize,
                SceneCell {
                    ch,
                    fg,
                    layer,
                    variant_idx: 0,
                },
            );
        }
        if r == r1i && c == c1i {
            break;
        }
        let e2 = 2 * err;
        if e2 > -dc {
            err -= dc;
            r += sr;
        }
        if e2 < dr {
            err += dr;
            c += sc;
        }
    }
}

fn seg_char(r0: isize, c0: isize, r1: isize, c1: isize) -> char {
    let dr = (r1 - r0).abs();
    let dc = (c1 - c0).abs();
    if dc == 0 {
        return '|';
    }
    if dr == 0 {
        return '-';
    }
    let slope = dr as f64 / dc as f64;
    if slope > 1.5 {
        '|'
    } else if slope < 0.5 {
        '-'
    } else if (c1 > c0) == (r1 < r0) {
        '/'
    } else {
        '\\'
    }
}

fn scatter_leaves(
    scene: &mut Scene,
    tip_row: usize,
    tip_col: usize,
    palette: &Palette,
    rng: &mut StdRng,
) {
    let rx: usize = rng.random_range(7..12);
    let ry: usize = rng.random_range(3..6);
    let n: usize = rng.random_range(20..35);

    for _ in 0..n {
        let dx: f64 = rng.random_range(-(rx as f64)..=(rx as f64));
        let dy: f64 = rng.random_range(-(ry as f64)..=(ry as f64));
        if (dx / rx as f64).powi(2) + (dy / ry as f64).powi(2) > 1.0 {
            continue;
        }
        let row = (tip_row as isize + dy as isize).clamp(0, scene.height as isize - 1) as usize;
        let col = (tip_col as isize + dx as isize).clamp(0, scene.width as isize - 1) as usize;
        let shade = (row + col) % palette.leaves.len();
        let ch_idx = (row.wrapping_mul(7).wrapping_add(col.wrapping_mul(13))) % LEAF_CHARS.len();
        scene.set(
            row,
            col,
            SceneCell {
                ch: LEAF_CHARS[ch_idx],
                fg: palette.leaf_color(shade),
                layer: Layer::Leaf,
                variant_idx: ch_idx,
            },
        );
    }
}

fn lerp_col(start: usize, end: usize, frac: f64, goes_right: bool) -> usize {
    if goes_right {
        start + ((end.saturating_sub(start)) as f64 * frac) as usize
    } else {
        start.saturating_sub(((start.saturating_sub(end)) as f64 * frac) as usize)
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
    fn bonsai_generate_step4_has_leaf_cells() {
        let scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let has_leaf = scene
            .cells
            .iter()
            .flatten()
            .any(|c| matches!(c, Some(sc) if sc.layer == Layer::Leaf));
        assert!(has_leaf, "full growth should have leaf clusters");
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
}
