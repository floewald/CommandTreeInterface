use rand::rngs::StdRng;
use rand::RngExt;

use crate::cli::{Mode, Style};
use crate::lsystem::LSystem;
use crate::sca::{
    catmull_rom, catmull_rom_tangent, curved_trunk, ellipse_cloud, first_child_indices, grow_from,
    leaf_indices, sca_rng, subtree_sizes, Node, ScaParams, Vec2,
};
use crate::theme::{Decoration, GroundCell, Layer, Scene, SceneCell, Theme};
use crate::tree::{day_of_year_today, palette_for_mode};
use crate::turtle::{Grid, TurtleConfig};

pub struct BonsaiTheme;

// ===========================================================================
// Theme impl
// ===========================================================================

impl Theme for BonsaiTheme {
    fn name(&self) -> &str {
        "bonsai"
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
        BONSAI_LEAF_CHARS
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

    /// Autumn: fallen leaves on the ground rows beneath the pot.
    /// Other modes return empty (no overlay).
    fn ground_overlay(&self, seed: u64, mode: &Mode, width: usize) -> Vec<GroundCell> {
        if !matches!(mode, Mode::Autumn) || width == 0 {
            return vec![];
        }
        let palette = palette_for_mode(mode);
        let mut rng = sca_rng(seed ^ 0xFA11);
        let count = ((width * 6) / 10).max(8);
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            // 80% of leaves on the bottom ground row, 20% on the upper.
            let row: usize = if rng.random::<f64>() < 0.8 { 1 } else { 0 };
            let col = rng.random_range(0..width);
            let ch_idx = rng.random_range(0..BONSAI_LEAF_CHARS.len());
            let shade = rng.random_range(0..palette.leaves.len());
            out.push((
                row,
                col,
                BONSAI_LEAF_CHARS[ch_idx],
                palette.leaf_color(shade),
            ));
        }
        out
    }
}

impl BonsaiTheme {
    pub fn generate_styled(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
        style: Style,
    ) -> Scene {
        let mut rng = sca_rng(seed);
        let cfg = StyleConfig::for_style(style, width, height);

        // 1. Place attractor cloud(s) for this style
        let attractors = build_attractors(&cfg, &mut rng);

        // 2. Pre-grow a curved trunk from the pot up to the canopy floor.
        // The trunk gets a sine-wave horizontal offset (bonsai S-curve);
        // the Catmull-Rom renderer then traces a smooth curve through it.
        // Separate RNG so trunk parameters don't shift attractor placement.
        let root = Vec2::new(width as f64 / 2.0, height as f64 - 1.0);
        let trunk_top = Vec2::new(width as f64 / 2.0, cfg.trunk_top_y);
        let mut trunk_rng = sca_rng(seed.wrapping_add(0xBAD_BEEF));
        let trunk = curved_trunk(
            root,
            trunk_top,
            cfg.trunk_segments,
            cfg.trunk_curve,
            &mut trunk_rng,
        );

        // 3. Grow SCA from the pre-built trunk
        let nodes = grow_from(trunk, attractors, &cfg.sca);

        // 3. Reveal a fraction of nodes based on growth_step (0..=4)
        let reveal_frac = ((growth_step + 1) as f64 / 5.0).min(1.0);
        let reveal_count = (nodes.len() as f64 * reveal_frac).ceil() as usize;
        let revealed = &nodes[..reveal_count.min(nodes.len())];

        // 4. Render: thick branches + particle leaves.
        // (Autumn fallen leaves live on the ground rows via ground_overlay()
        //  so they appear UNDER the pot, not floating in the scene.)
        render_tree(revealed, &nodes, &cfg, mode, seed, width, height)
    }

    // ===========================================================================
    // Recursive (pybonsai-style) algorithm
    //
    // Top-down recursion: trunk top calls `draw_branch_recursive` which spawns
    // N children at jittered angles, each ~75 % the length and 1 cell thinner.
    // At max depth, each terminal tip gets a `spawn_leaf_cluster` (same as SCA).
    //
    // Produces classic fractal binary-tree silhouettes with delicate tips.
    // ===========================================================================

    pub fn generate_recursive(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
        style: Style,
    ) -> Scene {
        let cfg = StyleConfig::for_style(style, width, height);
        let palette = palette_for_mode(mode);
        let mut scene = Scene::new(width, height);

        // 1. Pre-grow the curved trunk (same as SCA — same nice S-curve)
        let root = Vec2::new(width as f64 / 2.0, height as f64 - 1.0);
        let trunk_top = Vec2::new(width as f64 / 2.0, cfg.trunk_top_y);
        let mut trunk_rng = sca_rng(seed.wrapping_add(0xBAD_BEEF));
        let trunk = curved_trunk(
            root,
            trunk_top,
            cfg.trunk_segments,
            cfg.trunk_curve,
            &mut trunk_rng,
        );

        // Draw the trunk via Catmull-Rom (smooth) — same as SCA renderer.
        let trunk_first_child = first_child_indices(&trunk);
        for (i, node) in trunk.iter().enumerate().skip(1) {
            let parent_idx = node.parent.unwrap();
            let parent = &trunk[parent_idx];
            let p0 = trunk[parent.parent.unwrap_or(parent_idx)].pos;
            let p1 = parent.pos;
            let p2 = node.pos;
            let p3 = trunk_first_child[i]
                .map(|c| trunk[c].pos)
                .unwrap_or(node.pos);
            draw_smooth_segment(&mut scene, p0, p1, p2, p3, 3, true, &palette, seed);
        }

        // 2. Configure the recursion from the style
        let rec = RecursiveCfg::for_style(style, height);
        // Growth_step animation: reveal more layers as growth progresses.
        let max_layers = ((growth_step + 1) as f64 / 5.0 * rec.num_layers as f64).ceil() as usize;
        let max_layers = max_layers.max(1).min(rec.num_layers);

        let mut rng = sca_rng(seed.wrapping_add(0xDEAD_C0DE));

        // 3. Recurse from the trunk top, going straight up initially.
        let trunk_top_pos = trunk.last().map(|n| n.pos).unwrap_or(trunk_top);
        draw_branch_recursive(
            &mut scene,
            trunk_top_pos,
            0,
            max_layers,
            rec.initial_length,
            rec.initial_width,
            -std::f64::consts::FRAC_PI_2, // theta = -PI/2 → pointing up
            &rec,
            &cfg,
            &palette,
            &mut rng,
            seed,
        );

        // 4. Cascade style only: draw a single hand-crafted "rebel" arm
        // going down-right past the canopy, with leaf clusters trailing
        // along its length. This is the iconic dramatic cascade element
        // that pybonsai-style recursion only produces occasionally — we
        // make it reliable.
        if matches!(style, Style::Cascade) {
            draw_cascade_arm(&mut scene, trunk_top_pos, &cfg, &palette, &mut rng, seed);
        }

        scene
    }
}

/// Per-style tuning for the recursive algorithm.
struct RecursiveCfg {
    /// Recursion depth (number of layers below the trunk top).
    num_layers: usize,
    /// Length of the first (level-0) branch from the trunk top.
    initial_length: f64,
    /// Length scale per layer (typically 0.7-0.8).
    length_scale: f64,
    /// Mean half-angle per child (in radians), measured from the parent.
    branch_angle: f64,
    /// Std-dev of per-call angle jitter (in radians).
    angle_jitter: f64,
    /// Mean number of children per parent (rounded; min 1).
    mean_children: f64,
    /// Initial branch width in cells (saturates to 1 at deep layers).
    initial_width: usize,
    /// Constant theta offset added each recursion — gives cascade/windswept lean.
    theta_drift: f64,
}

impl RecursiveCfg {
    fn for_style(style: Style, height: usize) -> Self {
        let h = height as f64;
        // Initial branch length scales with screen height (~12-15 % of h).
        // base_len chosen so the worst-case upward recursion reach fits
        // inside trunk_top_y:
        //   reach = base_len × Σ(scale^i for i in 0..layers)
        //         = base_len × (1 - scale^layers) / (1 - scale)
        // For scale=0.78, layers=6: reach = base_len × 3.52.
        // trunk_top_y is roughly h × 0.65–0.70 for the four styles, so
        // base_len × 3.52 ≤ h × 0.65 → base_len ≤ h × 0.185. We use 0.15
        // to leave a safety margin at the top.
        let base_len = h * 0.15;
        match style {
            Style::Upright => RecursiveCfg {
                num_layers: 6,
                initial_length: base_len,
                length_scale: 0.78,
                branch_angle: 22.0_f64.to_radians(),
                angle_jitter: 9.0_f64.to_radians(),
                mean_children: 2.0,
                initial_width: 2,
                theta_drift: 0.0,
            },
            Style::Wide => RecursiveCfg {
                num_layers: 5,
                initial_length: base_len * 1.05,
                length_scale: 0.80,
                branch_angle: 35.0_f64.to_radians(),
                angle_jitter: 10.0_f64.to_radians(),
                mean_children: 2.3,
                initial_width: 2,
                theta_drift: 0.0,
            },
            Style::Cascade => RecursiveCfg {
                // Main canopy behaves like Upright; the dramatic cascade
                // comes from a hand-drawn "rebel arm" appended separately
                // (see draw_cascade_arm in generate_recursive).
                num_layers: 6,
                initial_length: base_len,
                length_scale: 0.78,
                branch_angle: 22.0_f64.to_radians(),
                angle_jitter: 9.0_f64.to_radians(),
                mean_children: 2.0,
                initial_width: 2,
                theta_drift: 0.0,
            },
            Style::Windswept => RecursiveCfg {
                num_layers: 6,
                initial_length: base_len,
                length_scale: 0.78,
                branch_angle: 24.0_f64.to_radians(),
                angle_jitter: 8.0_f64.to_radians(),
                mean_children: 2.0,
                initial_width: 2,
                // Constant right-ward bias → tree leans.
                theta_drift: 0.14,
            },
        }
    }
}

/// Recursive branching call. `theta` is measured from screen-up (-PI/2),
/// rotating clockwise for positive values.
#[allow(clippy::too_many_arguments)]
fn draw_branch_recursive(
    scene: &mut Scene,
    pos: Vec2,
    layer: usize,
    max_layers: usize,
    length: f64,
    width: usize,
    theta: f64,
    rec: &RecursiveCfg,
    style_cfg: &StyleConfig,
    palette: &crate::color::Palette,
    rng: &mut StdRng,
    seed: u64,
) {
    if layer >= max_layers {
        // Terminal tip: smaller cluster (scale 0.55) so branches stay visible.
        spawn_leaf_cluster_scaled(scene, pos, style_cfg, palette, rng, 0.85);
        return;
    }

    // Endpoint via trig: theta=0 → right, theta=-PI/2 → up, theta=PI/2 → down.
    let end = Vec2::new(pos.x + length * theta.cos(), pos.y + length * theta.sin());

    // Draw the branch (may no-op for very short segments via the inner len check).
    // softener_pct ramps from 30 % (trunk-level branches) to 55 % (terminal
    // twigs). Capped at 55 % so the directional chars still dominate at the
    // tips — at 85 % branches became invisible noise instead of delicate
    // lines.
    let is_trunk = layer == 0;
    let depth_t = (layer as f64 / max_layers.max(1) as f64).clamp(0.0, 1.0);
    let softener_pct = (30.0 + depth_t * 25.0) as usize; // 30..=55
    draw_bresenham_recursive(
        scene,
        pos,
        end,
        width.max(1),
        is_trunk,
        softener_pct,
        palette,
        seed,
    );

    // In the first half of the recursion always at least one child (preserves
    // the silhouette). In the second half allow 0 children → natural pruning
    // with a leaf cluster at the cut point. Less crowded than the old "always
    // ≥1" version that forced every node to branch.
    let min_children = if layer < max_layers / 2 { 1 } else { 0 };
    let n_children = sample_int_near(rng, rec.mean_children, min_children, 3);

    if n_children == 0 {
        // Pruned mid-branch — smaller cluster.
        spawn_leaf_cluster_scaled(scene, end, style_cfg, palette, rng, 0.55);
        return;
    }

    let mut sign = 1.0;
    for _ in 0..n_children {
        let jitter = (rng.random::<f64>() - 0.5) * 2.0 * rec.angle_jitter;
        let new_theta = theta + sign * rec.branch_angle + jitter + rec.theta_drift;
        let new_length = length * rec.length_scale;
        let new_width = width.saturating_sub(1).max(1);

        draw_branch_recursive(
            scene,
            end,
            layer + 1,
            max_layers,
            new_length,
            new_width,
            new_theta,
            rec,
            style_cfg,
            palette,
            rng,
            seed,
        );
        sign = -sign;
    }
}

/// Sample a small integer near `mean`, clamped to `[lo, hi]`.
/// Two draws ≈ Irwin-Hall(2)/2 → roughly normal-ish around mean.
fn sample_int_near(rng: &mut StdRng, mean: f64, lo: usize, hi: usize) -> usize {
    let u: f64 = (rng.random::<f64>() + rng.random::<f64>()) * 0.5; // 0..1, centered
    let v = mean + (u - 0.5) * 1.2; // jitter range ≈ ±0.6
    (v.round() as i64).clamp(lo as i64, hi as i64) as usize
}

/// Draw a single dramatic cascade arm — a long branch that emerges from
/// the trunk top, sweeps down and to the right past the main canopy and
/// the pot rim, with small leaf clusters trailing along its length.
///
/// This is what gives Cascade its visual signature. Pybonsai-style
/// recursion produces a dramatic long branch only by accident (when angle
/// jitter happens to push one path heavily one way); we draw it
/// deliberately so the iconic element is always present.
///
/// The arm is a quadratic Bezier: starts at the trunk top, swings out
/// horizontally, then arcs down past the pot. Three leaf clusters drop
/// along the curve at evenly-spaced parameter values, plus a final
/// cluster at the tip.
fn draw_cascade_arm(
    scene: &mut Scene,
    trunk_top: Vec2,
    style_cfg: &StyleConfig,
    palette: &crate::color::Palette,
    rng: &mut StdRng,
    seed: u64,
) {
    let w = scene.width as f64;
    let h = scene.height as f64;
    let dir: f64 = if (seed >> 11) & 1 == 0 { 1.0 } else { -1.0 };

    let p0 = trunk_top;
    // Control: pulled out to the side
    let p1 = Vec2::new(trunk_top.x + dir * w * 0.30, trunk_top.y + h * 0.10);
    // End: down and out past the pot rim (clamped within scene)
    let end_x = (trunk_top.x + dir * w * 0.35).clamp(2.0, w - 3.0);
    let end_y = (h - 2.0).max(trunk_top.y + h * 0.30);
    let p2 = Vec2::new(end_x, end_y);

    // Sample the Bezier — 30 samples covering the curve.
    let n = 30usize;
    let mut prev = p0;
    let branch_fg = palette.trunk_color(1);

    for i in 1..=n {
        let t = i as f64 / n as f64;
        let one_t = 1.0 - t;
        let pt = Vec2::new(
            one_t * one_t * p0.x + 2.0 * one_t * t * p1.x + t * t * p2.x,
            one_t * one_t * p0.y + 2.0 * one_t * t * p1.y + t * t * p2.y,
        );
        // Draw a thin segment (width 1) from prev to pt using the
        // existing Bresenham primitive — softener_pct 30 % keeps it
        // legible as a line.
        draw_bresenham_recursive(scene, prev, pt, 1, false, 30, palette, seed);

        // Sprinkle small leaf clusters at three points along the arm.
        if matches!(i, 10 | 20 | 28) {
            spawn_leaf_cluster_scaled(scene, pt, style_cfg, palette, rng, 0.45);
        }
        prev = pt;
        let _ = branch_fg; // colour resolved inside draw_bresenham_recursive
    }
}

/// Bresenham thick line for the recursive algorithm. Uses
/// `direction_char_recursive` which picks `_` (underscore, sits at the
/// bottom of the cell) for near-horizontal segments — the visual "weight"
/// drops noticeably vs `-`, giving pybonsai's delicate twig feel.
#[allow(clippy::too_many_arguments)]
fn draw_bresenham_recursive(
    scene: &mut Scene,
    a: Vec2,
    b: Vec2,
    width: usize,
    is_trunk: bool,
    softener_pct: usize,
    palette: &crate::color::Palette,
    seed: u64,
) {
    let dir = b.sub(a);
    let len = dir.length();
    if len < 0.5 {
        return;
    }
    let step = Vec2::new(dir.x / len, dir.y / len);
    let perp = Vec2::new(-step.y, step.x);
    let n_samples = len.ceil() as usize + 1;
    let layer = if is_trunk {
        Layer::Trunk
    } else {
        Layer::Branch
    };
    let depth_idx = if is_trunk { 0 } else { 1 };
    let fg = palette.trunk_color(depth_idx);
    let ch_dir = direction_char_recursive(step);

    for i in 0..=n_samples {
        let p = a.add(step.scale(i as f64));
        let half = (width as f64 - 1.0) / 2.0;
        let mut k = -half;
        while k <= half + 1e-6 {
            let q = p.add(perp.scale(k));
            let row = q.y.round() as isize;
            let col = q.x.round() as isize;
            if row >= 0 && col >= 0 && (row as usize) < scene.height && (col as usize) < scene.width
            {
                let row = row as usize;
                let col = col as usize;
                // Knuth multiplicative hash — large coprime constants scatter
                // bits across all positions, avoiding the visible diagonal
                // patterns of small-multiplier XOR (which leak low-frequency
                // structure into `% N`).
                let h = (row
                    .wrapping_mul(2_654_435_761)
                    .wrapping_add(col.wrapping_mul(40_503))
                    .wrapping_add(seed as usize))
                    % 100;
                let ch = if h < softener_pct {
                    SOFTENER_CHARS[h % SOFTENER_CHARS.len()]
                } else {
                    ch_dir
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
            k += 1.0;
        }
    }
}

// ===========================================================================
// Style configuration — the only place per-style tuning lives.
// ===========================================================================

struct StyleConfig {
    sca: ScaParams,
    /// Attractor clouds (centre_x, centre_y, rx, ry, n_points)
    attractor_clouds: Vec<(f64, f64, f64, f64, usize)>,
    /// Where the pre-grown trunk should reach (just below the canopy).
    trunk_top_y: f64,
    /// How many segments the pre-trunk is split into.
    trunk_segments: usize,
    /// Maximum horizontal offset of the trunk's S-curve, in cells.
    /// 0.0 = straight trunk; 2.0–3.0 = natural bonsai bend.
    trunk_curve: f64,
    /// Trunk thickness scaling — multiplied by log2(subtree_size).
    trunk_width_scale: f64,
    /// Number of leaves to scatter per branch tip.
    leaves_per_tip: usize,
    /// Cluster radius in cells. Ellipse is `radius` wide × `radius * 1.3` tall.
    leaf_radius: f64,
    /// Vertical offset of cluster centre below the branch tip ("hang").
    leaf_droop: f64,
}

impl StyleConfig {
    fn for_style(style: Style, w: usize, h: usize) -> Self {
        let cx = w as f64 / 2.0;
        let pot_top = h as f64 - 1.0;
        // Canopy reaches from ~25% height (top) to ~70% height (bottom of canopy)
        let canopy_cy = h as f64 * 0.40;

        // The lowest canopy points sit up to 10% of the height above
        // the trunk, plus the gap between samples. A fixed ten-cell reach
        // can leave the entire canopy out of range on a tall pixel canvas.
        let influence_radius = 10.0_f64.max(h as f64 * 0.23);

        match style {
            Style::Upright => StyleConfig {
                sca: ScaParams {
                    influence_radius,
                    kill_distance: 2.5,
                    growth_step: 1.6,
                    gravity: 0.05,
                    max_iterations: 200,
                },
                attractor_clouds: vec![
                    // main canopy
                    (cx, canopy_cy, w as f64 * 0.20, h as f64 * 0.28, 60),
                    // dense crown above the main canopy → more leaves at the top
                    (
                        cx,
                        canopy_cy - h as f64 * 0.10,
                        w as f64 * 0.13,
                        h as f64 * 0.08,
                        30,
                    ),
                ],
                trunk_top_y: h as f64 * 0.65,
                trunk_segments: 5,
                trunk_curve: 2.0,
                trunk_width_scale: 0.5,
                leaves_per_tip: 18,
                leaf_radius: 3.2,
                leaf_droop: 0.6,
            },
            Style::Wide => StyleConfig {
                sca: ScaParams {
                    influence_radius,
                    kill_distance: 2.5,
                    growth_step: 1.6,
                    gravity: 0.10,
                    max_iterations: 200,
                },
                attractor_clouds: vec![
                    (cx, canopy_cy, w as f64 * 0.32, h as f64 * 0.20, 80),
                    // wide flat crown
                    (
                        cx,
                        canopy_cy - h as f64 * 0.07,
                        w as f64 * 0.22,
                        h as f64 * 0.06,
                        35,
                    ),
                ],
                trunk_top_y: h as f64 * 0.70,
                trunk_segments: 4,
                trunk_curve: 1.2,
                trunk_width_scale: 0.55,
                leaves_per_tip: 20,
                leaf_radius: 3.5,
                leaf_droop: 0.7,
            },
            Style::Cascade => StyleConfig {
                sca: ScaParams {
                    influence_radius,
                    kill_distance: 2.5,
                    growth_step: 1.6,
                    gravity: 0.20,
                    max_iterations: 200,
                },
                attractor_clouds: vec![
                    (cx, canopy_cy, w as f64 * 0.22, h as f64 * 0.20, 50),
                    // top crown
                    (
                        cx,
                        canopy_cy - h as f64 * 0.06,
                        w as f64 * 0.13,
                        h as f64 * 0.06,
                        22,
                    ),
                    // cascade cluster reaching down past the pot
                    (
                        cx + w as f64 * 0.22,
                        pot_top - h as f64 * 0.15,
                        w as f64 * 0.13,
                        h as f64 * 0.18,
                        30,
                    ),
                ],
                trunk_top_y: h as f64 * 0.70,
                trunk_segments: 4,
                trunk_curve: 2.5, // dramatic curve into the cascade
                trunk_width_scale: 0.55,
                leaves_per_tip: 20,
                leaf_radius: 3.3,
                leaf_droop: 1.0, // heavier hang for cascade aesthetic
            },
            Style::Windswept => StyleConfig {
                sca: ScaParams {
                    influence_radius,
                    kill_distance: 2.5,
                    growth_step: 1.6,
                    gravity: 0.08,
                    max_iterations: 200,
                },
                attractor_clouds: vec![
                    (
                        cx + w as f64 * 0.18,
                        canopy_cy,
                        w as f64 * 0.25,
                        h as f64 * 0.20,
                        70,
                    ),
                    // crown also offset to the windswept side
                    (
                        cx + w as f64 * 0.20,
                        canopy_cy - h as f64 * 0.07,
                        w as f64 * 0.15,
                        h as f64 * 0.06,
                        25,
                    ),
                ],
                trunk_top_y: h as f64 * 0.65,
                trunk_segments: 5,
                trunk_curve: 2.5,
                trunk_width_scale: 0.5,
                leaves_per_tip: 18,
                leaf_radius: 3.2,
                leaf_droop: 0.6,
            },
        }
    }
}

fn build_attractors(cfg: &StyleConfig, rng: &mut StdRng) -> Vec<Vec2> {
    let mut out = Vec::new();
    for &(cx, cy, rx, ry, n) in &cfg.attractor_clouds {
        out.extend(ellipse_cloud(cx, cy, rx, ry, n, rng));
    }
    out
}

// ===========================================================================
// Rendering
// ===========================================================================

fn render_tree(
    revealed: &[Node],
    full: &[Node],
    cfg: &StyleConfig,
    mode: &Mode,
    seed: u64,
    width: usize,
    height: usize,
) -> Scene {
    let palette = palette_for_mode(mode);
    let mut scene = Scene::new(width, height);

    // Subtree sizes for thickness — computed on the FULL tree so revealing
    // fewer nodes still shows the right thickness for what is shown.
    let sizes = subtree_sizes(full);
    let first_child = first_child_indices(full);

    // Draw branches: each non-root node draws a Catmull-Rom curve from its
    // parent to itself, smoothed by the grandparent and the node's first child.
    for (i, node) in revealed.iter().enumerate().skip(1) {
        let parent_idx = node.parent.unwrap();
        let parent = &full[parent_idx];
        let p0 = full[parent.parent.unwrap_or(parent_idx)].pos; // grandparent or parent
        let p1 = parent.pos;
        let p2 = node.pos;
        let p3 = first_child[i].map(|c| full[c].pos).unwrap_or(node.pos);

        let thickness = thickness_for(sizes[i], cfg.trunk_width_scale);
        let is_trunk = sizes[i] >= full.len() / 2;
        draw_smooth_segment(
            &mut scene, p0, p1, p2, p3, thickness, is_trunk, &palette, seed,
        );
    }

    // Leaf clusters at each revealed leaf node.
    let leaves = leaf_indices(revealed);
    let mut leaf_rng = sca_rng(seed ^ 0xC0FFEE);
    for &li in &leaves {
        let pos = revealed[li].pos;
        spawn_leaf_cluster(&mut scene, pos, cfg, &palette, &mut leaf_rng);
    }

    // Post-pass: remove "floating debris" leaves whose 3×3 neighbourhood
    // contains no other tree cell. A single sweep is enough — we only delete
    // leaves that were already isolated; we don't cascade.
    prune_disconnected_leaves(&mut scene);

    scene
}

/// Remove every Layer::Leaf cell whose 8-neighbour ring contains zero cells
/// of ANY layer. Operates on a snapshot of which positions were occupied
/// before the sweep, so deletions don't influence each other.
fn prune_disconnected_leaves(scene: &mut Scene) {
    // Snapshot of "is occupied" before any removal — so two adjacent isolated
    // leaves don't accidentally keep each other alive (they wouldn't here,
    // since we only check non-self neighbours, but explicit snapshot makes
    // the single-pass semantics obvious and order-independent).
    let h = scene.height;
    let w = scene.width;
    let occupied: Vec<Vec<bool>> = (0..h)
        .map(|r| (0..w).map(|c| scene.cells[r][c].is_some()).collect())
        .collect();

    for r in 0..h {
        for c in 0..w {
            let is_leaf = scene.cells[r][c]
                .as_ref()
                .map(|cell| cell.layer == Layer::Leaf)
                .unwrap_or(false);
            if !is_leaf {
                continue;
            }
            // Scan the 3×3 neighbourhood (excluding self), bounds-clamped.
            let r0 = r.saturating_sub(1);
            let c0 = c.saturating_sub(1);
            let r1 = (r + 1).min(h - 1);
            let c1 = (c + 1).min(w - 1);
            let mut has_neighbour = false;
            'scan: for (nr, row_occ) in occupied.iter().enumerate().take(r1 + 1).skip(r0) {
                for (nc, &cell_occ) in row_occ.iter().enumerate().take(c1 + 1).skip(c0) {
                    if nr == r && nc == c {
                        continue;
                    }
                    if cell_occ {
                        has_neighbour = true;
                        break 'scan;
                    }
                }
            }
            if !has_neighbour {
                scene.cells[r][c] = None;
            }
        }
    }
}

/// Scatter ~15-25 fallen-leaf cells along the lower portion of the scene
/// Branch thickness in cells, derived from subtree size.
/// Aggressive falloff: only the very root gets thick, tips stay 1 char.
fn thickness_for(subtree_size: usize, scale: f64) -> usize {
    if subtree_size < 4 {
        return 1;
    }
    let raw = (subtree_size as f64).log2() * scale;
    raw.round().clamp(1.0, 4.0) as usize
}

// ---------------------------------------------------------------------------
// Smooth segment rendering
//
// We sample a Catmull-Rom curve from P1 to P2 (using P0 and P3 as tangent
// anchors). At each sample we:
//   1. Pick a directional char from the curve TANGENT at that point.
//   2. With probability SOFTEN_PCT/100, swap it for a random softener char
//      (`~ ; : =`) — these blend visually because they have no strong
//      direction, hiding the "elbow" where one straight segment would have
//      met the next.
//   3. Stamp `width` cells perpendicular to the tangent.
//
// This implements both improvements together: smooth geometry (curves) and
// smooth characters (softeners).
// ---------------------------------------------------------------------------

const SOFTEN_PCT: usize = 30;
const SOFTENER_CHARS: &[char] = &['~', ';', ':', '='];

#[allow(clippy::too_many_arguments)]
fn draw_smooth_segment(
    scene: &mut Scene,
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    width: usize,
    is_trunk: bool,
    palette: &crate::color::Palette,
    seed: u64,
) {
    let seg_len = p1.distance_to(p2);
    if seg_len < 0.5 {
        return;
    }
    // 2 samples per cell of length, so adjacent stamps fully cover the curve.
    let n_samples = (seg_len * 2.0).ceil() as usize + 1;
    let layer = if is_trunk {
        Layer::Trunk
    } else {
        Layer::Branch
    };
    let depth_idx = if is_trunk { 0 } else { 1 };
    let fg = palette.trunk_color(depth_idx);

    for s in 0..n_samples {
        let t = s as f64 / n_samples as f64;
        let pos = catmull_rom(p0, p1, p2, p3, t);
        let tangent = catmull_rom_tangent(p0, p1, p2, p3, t).normalize();
        let perp = Vec2::new(-tangent.y, tangent.x);
        let ch_dir = direction_char(tangent);

        let half = (width as f64 - 1.0) / 2.0;
        let mut k = -half;
        while k <= half + 1e-6 {
            let q = pos.add(perp.scale(k));
            let row = q.y.round() as isize;
            let col = q.x.round() as isize;
            if row >= 0 && col >= 0 && (row as usize) < scene.height && (col as usize) < scene.width
            {
                let row = row as usize;
                let col = col as usize;
                // Position-hashed character pick — same cell always gets the
                // same char, so the result is deterministic per seed.
                // Knuth multiplicative hash — large coprime constants scatter
                // bits across all positions, avoiding the visible diagonal
                // patterns of small-multiplier XOR (which leak low-frequency
                // structure into `% N`).
                let h = (row
                    .wrapping_mul(2_654_435_761)
                    .wrapping_add(col.wrapping_mul(40_503))
                    .wrapping_add(seed as usize))
                    % 100;
                let ch = if h < SOFTEN_PCT {
                    SOFTENER_CHARS[h % SOFTENER_CHARS.len()]
                } else {
                    ch_dir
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
            k += 1.0;
        }
    }
}

fn direction_char(step: Vec2) -> char {
    // 8-sector picker: `|` only for near-vertical, `-` only for near-horizontal,
    // diagonals get `/` or `\`.  Threshold is 22.5° (1/8 of a circle).
    let ax = step.x.abs();
    let ay = step.y.abs();
    let ratio = if ax > ay {
        ay / ax.max(1e-9)
    } else {
        ax / ay.max(1e-9)
    };
    // ratio ~= tan(angle from major axis); 0.41 ≈ tan(22.5°)
    if ratio < 0.41 {
        if ax > ay {
            '-'
        } else {
            '|'
        }
    } else if step.x.signum() == step.y.signum() {
        '\\'
    } else {
        '/'
    }
}

/// Same as `direction_char` but picks `_` (underscore) for near-horizontal
/// instead of `-` (dash). The underscore sits at the bottom of its cell so
/// the branch reads as a thin line at the bottom of the row rather than a
/// horizontal bar through the middle — significantly more delicate.
fn direction_char_recursive(step: Vec2) -> char {
    let ax = step.x.abs();
    let ay = step.y.abs();
    let ratio = if ax > ay {
        ay / ax.max(1e-9)
    } else {
        ax / ay.max(1e-9)
    };
    if ratio < 0.41 {
        if ax > ay {
            '_'
        } else {
            '|'
        }
    } else if step.x.signum() == step.y.signum() {
        '\\'
    } else {
        '/'
    }
}

// ---------------------------------------------------------------------------
// Leaf clusters — uniform random scatter inside a slightly-tall ellipse,
// centred a little below the branch tip (so foliage hangs).
//
// Why scatter and not particle walks?  Walking N steps from a normalised
// random start vector produces a *line* of N leaves, not a cluster.  With
// only a handful of particles per tip, you visibly see those rays radiating
// at discrete angles (a 2D random unit vector mostly snaps to ±X / ±Y / ±45°
// after rounding to cells).  A scattered cluster has no preferred direction
// and stays compact, which reads as a leaf tuft rather than a starburst.
// ---------------------------------------------------------------------------

/// Bonsai uses ONLY the dense leaf chars (`& @ % # *`) for foliage. The
/// shared LEAF_CHARS (re-exported from tree.rs) also includes thinner chars
/// like `: ; =` which pybonsai reserves for BRANCHES, not leaves — using
/// them in the canopy makes the foliage look airy/sparse instead of dense.
const BONSAI_LEAF_CHARS: &[char] = &['&', '@', '%', '#', '*', '8', '0'];

fn spawn_leaf_cluster(
    scene: &mut Scene,
    origin: Vec2,
    cfg: &StyleConfig,
    palette: &crate::color::Palette,
    rng: &mut StdRng,
) {
    spawn_leaf_cluster_scaled(scene, origin, cfg, palette, rng, 1.0);
}

/// Same as `spawn_leaf_cluster` but scales `leaves_per_tip` and `leaf_radius`
/// by `scale`. The recursive algorithm produces many more terminal tips
/// than SCA (up to 2^layers) so each cluster must be smaller — otherwise the
/// canopy is solid green and the delicate branches we just rendered get
/// completely buried.
fn spawn_leaf_cluster_scaled(
    scene: &mut Scene,
    origin: Vec2,
    cfg: &StyleConfig,
    palette: &crate::color::Palette,
    rng: &mut StdRng,
    scale: f64,
) {
    let rx = cfg.leaf_radius * scale;
    let ry = rx * 1.3;
    let cluster_centre = origin.add(Vec2::new(0.0, cfg.leaf_droop * scale));

    let target = ((cfg.leaves_per_tip as f64 * scale * scale).round() as usize).max(2);
    let mut placed = 0;
    let mut tries = 0;
    let max_tries = target * 4;

    while placed < target && tries < max_tries {
        tries += 1;
        let dx: f64 = rng.random_range(-rx..=rx);
        let dy: f64 = rng.random_range(-ry..=ry);
        if (dx / rx).powi(2) + (dy / ry).powi(2) > 1.0 {
            continue;
        }

        let pos = cluster_centre.add(Vec2::new(dx, dy));
        let row = pos.y.round() as isize;
        let col = pos.x.round() as isize;
        if row < 0 || col < 0 || (row as usize) >= scene.height || (col as usize) >= scene.width {
            placed += 1;
            continue;
        }
        let row = row as usize;
        let col = col as usize;

        let is_trunk = scene.cells[row][col]
            .as_ref()
            .map(|c| c.layer == Layer::Trunk)
            .unwrap_or(false);
        if is_trunk {
            placed += 1;
            continue;
        }

        let ch_idx = (row
            .wrapping_mul(2_654_435_761)
            .wrapping_add(col.wrapping_mul(40_503)))
            % BONSAI_LEAF_CHARS.len();
        // Use a position hash (not row+col) — the additive form puts every
        // cell on the same diagonal into the same colour bucket and produces
        // visible 45° colour bands across the canopy.
        let shade =
            (row.wrapping_mul(73).wrapping_add(col.wrapping_mul(151))) % palette.leaves.len();
        let base_fg = palette.leaf_color(shade);
        // Per-cell colour jitter — slight RGB perturbation from a position
        // hash gives the canopy an organic mottled look instead of uniform
        // bands of identical green.
        let h = (row.wrapping_mul(31) ^ col.wrapping_mul(17)) as i32;
        let g_jit = (h % 23) - 11;
        let rb_jit = (h % 11) - 5;
        let fg = (
            (base_fg.0 as i32 + rb_jit).clamp(0, 255) as u8,
            (base_fg.1 as i32 + g_jit).clamp(0, 255) as u8,
            (base_fg.2 as i32 + rb_jit).clamp(0, 255) as u8,
        );

        scene.set(
            row,
            col,
            SceneCell {
                ch: BONSAI_LEAF_CHARS[ch_idx],
                fg,
                layer: Layer::Leaf,
                variant_idx: ch_idx,
            },
        );
        placed += 1;
    }
}

// ===========================================================================
// Facts
// ===========================================================================

static BONSAI_FACTS: &[&str] = &[
    "Bonsai cultivation began in China over 1,000 years ago as 'penjing'.",
    "The oldest known bonsai tree is a Ficus over 1,000 years old, in Italy.",
    "Bonsai means 'planted in a container' — the art is in the shaping.",
    "Formal upright (chokkan) bonsai must have a perfectly straight trunk.",
    "Cascade (kengai) style mimics trees growing over cliffs above water.",
    "Windswept (fukinagashi) bonsai lean as if shaped by a prevailing wind.",
    "Literati (bunjin) style has a tall, thin trunk with sparse asymmetric branches.",
    "Bonsai soil must drain quickly — most trees die from overwatering.",
    "Wiring shapes bonsai branches; copper wire is removed before it cuts the bark.",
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
    "The ideal viewing angle for most bonsai is slightly below the apex.",
    "Trident maple (Acer buergerianum) is prized for its autumn colour.",
    "Chinese elm bonsai are semi-evergreen — they keep some leaves through winter.",
    "Azalea bonsai bloom with vivid flowers and require acidic soil.",
    "Bonsai masters may spend decades perfecting a single tree.",
    "The negative space around a bonsai is as important as the tree itself.",
    "Rain water is preferred for watering bonsai — tap water is often too alkaline.",
    "A bonsai should suggest a full-grown tree in a natural setting, in miniature.",
    "In Japan, bonsai is displayed in tokonoma alcoves as fine art.",
    "Five classic styles: formal upright, informal upright, slanting, semi-cascade, cascade.",
    "Bonsai pots are chosen to complement the tree — colour and proportion both matter.",
];

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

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
        let s = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert_eq!(s.width, 100);
        assert_eq!(s.height, 40);
    }

    #[test]
    fn bonsai_has_trunk_branch_and_leaf_layers() {
        let s = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let mut has_trunk = false;
        let mut has_branch = false;
        let mut has_leaf = false;
        for cell in s.cells.iter().flatten().flatten() {
            match cell.layer {
                Layer::Trunk => has_trunk = true,
                Layer::Branch => has_branch = true,
                Layer::Leaf => has_leaf = true,
            }
        }
        assert!(has_trunk, "must have trunk");
        assert!(has_branch, "must have branches");
        assert!(has_leaf, "must have leaves");
    }

    #[test]
    fn bonsai_is_deterministic() {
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
        assert_ne!(ca, cb);
    }

    #[test]
    fn wide_bonsai_reaches_its_canopy_on_tall_pixel_canvases() {
        for height in [60, 74, 100] {
            for seed in [7, 23, 42] {
                let scene =
                    BonsaiTheme.generate_styled(seed, 120, height, &Mode::Standard, 4, Style::Wide);
                let crown = &scene.cells[..height / 2];
                assert!(
                    crown
                        .iter()
                        .flatten()
                        .flatten()
                        .any(|cell| cell.layer == Layer::Leaf),
                    "no crown for seed {seed} at height {height}"
                );
            }
        }
    }

    #[test]
    fn bonsai_growth_step_reveals_progressively() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let small = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert!(count(&full) > count(&small));
    }

    #[test]
    fn recursive_algorithm_produces_branch_and_leaf_cells() {
        let s = BonsaiTheme.generate_recursive(42, 120, 40, &Mode::Standard, 4, Style::Upright);
        let mut has_branch = false;
        let mut has_leaf = false;
        let mut has_trunk = false;
        for cell in s.cells.iter().flatten().flatten() {
            match cell.layer {
                Layer::Trunk => has_trunk = true,
                Layer::Branch => has_branch = true,
                Layer::Leaf => has_leaf = true,
            }
        }
        assert!(has_trunk, "recursive must include trunk cells");
        assert!(has_branch, "recursive must include branch cells");
        assert!(has_leaf, "recursive must include leaf cells");
    }

    #[test]
    fn recursive_differs_from_sca_for_same_seed() {
        let sca = BonsaiTheme.generate_styled(42, 120, 40, &Mode::Standard, 4, Style::Upright);
        let rec = BonsaiTheme.generate_recursive(42, 120, 40, &Mode::Standard, 4, Style::Upright);
        let ca: Vec<_> = sca
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        let cb: Vec<_> = rec
            .cells
            .iter()
            .flatten()
            .map(|c| c.as_ref().map(|s| s.ch))
            .collect();
        assert_ne!(
            ca, cb,
            "the two algorithms must produce visibly different output"
        );
    }

    #[test]
    fn recursive_styles_produce_different_scenes() {
        let up = BonsaiTheme.generate_recursive(42, 120, 40, &Mode::Standard, 4, Style::Upright);
        let wide = BonsaiTheme.generate_recursive(42, 120, 40, &Mode::Standard, 4, Style::Wide);
        let casc = BonsaiTheme.generate_recursive(42, 120, 40, &Mode::Standard, 4, Style::Cascade);
        let chars = |s: &Scene| -> Vec<_> {
            s.cells
                .iter()
                .flatten()
                .map(|c| c.as_ref().map(|sc| sc.ch))
                .collect()
        };
        assert_ne!(chars(&up), chars(&wide), "recursive Upright vs Wide differ");
        assert_ne!(
            chars(&up),
            chars(&casc),
            "recursive Upright vs Cascade differ"
        );
        assert_ne!(
            chars(&wide),
            chars(&casc),
            "recursive Wide vs Cascade differ"
        );
    }

    #[test]
    fn recursive_is_deterministic() {
        let a = BonsaiTheme.generate_recursive(7, 120, 40, &Mode::Standard, 4, Style::Wide);
        let b = BonsaiTheme.generate_recursive(7, 120, 40, &Mode::Standard, 4, Style::Wide);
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

    /// The recursive canopy must NOT extend off the top of the scene.
    /// We check that the topmost 2 rows are empty for several seeds —
    /// some randomness can shift the canopy upward, but with safe
    /// initial_length math nothing should reach row 0 or 1.
    #[test]
    fn recursive_crown_stays_within_scene() {
        for seed in [1u64, 42, 100, 999, 7777] {
            for style in [
                Style::Upright,
                Style::Wide,
                Style::Cascade,
                Style::Windswept,
            ] {
                let scene =
                    BonsaiTheme.generate_recursive(seed, 120, 40, &Mode::Standard, 4, style);
                let topmost_cell =
                    (0..2).any(|r| (0..scene.width).any(|c| scene.cells[r][c].is_some()));
                assert!(
                    !topmost_cell,
                    "recursive crown grew into top 2 rows (seed={seed}, style={style:?})"
                );
            }
        }
    }

    /// The pipe test: trunk must reach the very bottom of the scene.
    #[test]
    fn trunk_connects_to_scene_bottom_for_all_styles() {
        for style in [
            Style::Upright,
            Style::Wide,
            Style::Cascade,
            Style::Windswept,
        ] {
            let s = BonsaiTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, style);
            let cx = 100 / 2;
            let bottom = s.height - 1;

            // Centre column at the very bottom must have a trunk or branch cell.
            // (In pybonsai-style rendering the very root may be drawn as a
            // thick branch rather than a designated trunk cell, both count.)
            let cx: usize = cx;
            let has_woody = (cx.saturating_sub(2)..=cx + 2).any(|c| {
                s.cells[bottom][c]
                    .as_ref()
                    .map(|cell| matches!(cell.layer, Layer::Trunk | Layer::Branch))
                    .unwrap_or(false)
            });
            assert!(
                has_woody,
                "style {style:?}: no trunk/branch cell in bottom row near centre — gap to pot"
            );
        }
    }

    #[test]
    fn cascade_branch_extends_into_lower_half() {
        // The cascade attractor cluster is below + right of the trunk.
        // Tree should have at least one branch cell in the lower-right quadrant.
        let s = BonsaiTheme.generate_styled(42, 100, 40, &Mode::Standard, 4, Style::Cascade);
        let lower_right_branch = (s.height / 2..s.height).any(|r| {
            (s.width / 2..s.width).any(
                |c| matches!(s.cells[r][c].as_ref(), Some(cell) if cell.layer == Layer::Branch),
            )
        });
        assert!(
            lower_right_branch,
            "cascade style should have a branch in the lower-right quadrant"
        );
    }

    #[test]
    fn bonsai_modes_produce_different_leaf_colors() {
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

    #[test]
    fn prune_disconnected_leaves_removes_isolated_leaf() {
        // Hand-built scene: a single Leaf cell in the middle of an empty grid
        // should be removed because it has zero neighbours.
        let mut scene = Scene::new(10, 10);
        scene.set(
            5,
            5,
            SceneCell {
                ch: '&',
                fg: (0, 0, 0),
                layer: Layer::Leaf,
                variant_idx: 0,
            },
        );
        prune_disconnected_leaves(&mut scene);
        assert!(
            scene.cells[5][5].is_none(),
            "isolated leaf should have been pruned"
        );
    }

    #[test]
    fn prune_disconnected_leaves_keeps_connected_leaf() {
        // A Leaf next to a Branch must be kept (one neighbour is enough).
        let mut scene = Scene::new(10, 10);
        scene.set(
            5,
            5,
            SceneCell {
                ch: '&',
                fg: (0, 0, 0),
                layer: Layer::Leaf,
                variant_idx: 0,
            },
        );
        scene.set(
            5,
            6,
            SceneCell {
                ch: '|',
                fg: (0, 0, 0),
                layer: Layer::Branch,
                variant_idx: 0,
            },
        );
        prune_disconnected_leaves(&mut scene);
        assert!(
            scene.cells[5][5].is_some(),
            "leaf with a Branch neighbour must NOT be pruned"
        );
        assert!(
            scene.cells[5][6].is_some(),
            "the branch neighbour itself must NOT be pruned"
        );
    }

    /// Autumn mode provides a non-empty ground overlay; other modes don't.
    #[test]
    fn autumn_ground_overlay_has_cells() {
        let overlay = BonsaiTheme.ground_overlay(42, &Mode::Autumn, 100);
        assert!(
            !overlay.is_empty(),
            "autumn mode should produce ground-overlay cells"
        );
    }

    #[test]
    fn standard_mode_has_no_ground_overlay() {
        let overlay = BonsaiTheme.ground_overlay(42, &Mode::Standard, 100);
        assert!(
            overlay.is_empty(),
            "non-autumn modes should not produce overlay cells"
        );
    }

    /// Overlay cells stay within the (row, col) bounds (row < 2 for the
    /// two-row ground; col < width).
    #[test]
    fn autumn_ground_overlay_within_bounds() {
        let overlay = BonsaiTheme.ground_overlay(42, &Mode::Autumn, 100);
        for (row, col, _, _) in overlay {
            assert!(row < 2, "overlay row {row} must be < 2 (ground is 2 rows)");
            assert!(col < 100, "overlay col {col} must be < width=100");
        }
    }

    /// Performance regression: generation should take < 50 ms on a typical
    /// terminal size.
    #[test]
    fn bonsai_generation_is_fast() {
        let t = Instant::now();
        let _ = BonsaiTheme.generate_styled(42, 120, 40, &Mode::Standard, 4, Style::Wide);
        let elapsed = t.elapsed();
        assert!(
            elapsed.as_millis() < 50,
            "Wide style generation took {} ms (limit 50)",
            elapsed.as_millis()
        );
    }
}
