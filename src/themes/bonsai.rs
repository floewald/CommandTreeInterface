use rand::rngs::StdRng;
use rand::RngExt;

use crate::cli::{Mode, Style};
use crate::lsystem::LSystem;
use crate::sca::{
    catmull_rom, catmull_rom_tangent, curved_trunk, ellipse_cloud, first_child_indices, grow_from,
    leaf_indices, sca_rng, subtree_sizes, Node, ScaParams, Vec2,
};
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::{day_of_year_today, palette_for_mode, LEAF_CHARS};
use crate::turtle::{Grid, TurtleConfig};

pub struct BonsaiTheme;

// ===========================================================================
// Theme impl
// ===========================================================================

impl Theme for BonsaiTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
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

        // 4. Render: thick branches + particle leaves
        let mut scene = render_tree(revealed, &nodes, &cfg, mode, seed, width, height);

        // 5. Autumn-only: scatter fallen leaves on the ground.
        if matches!(mode, Mode::Autumn) {
            scatter_fallen_leaves(&mut scene, mode, seed);
        }

        scene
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

        match style {
            Style::Upright => StyleConfig {
                sca: ScaParams {
                    influence_radius: 10.0,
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
                    influence_radius: 10.0,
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
                    influence_radius: 10.0,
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
                    influence_radius: 10.0,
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
/// (rows 75–95% of height). Skips trunk cells. Deterministic per seed.
/// Drop autumn leaves on the ground. Leaves pile densely on the bottom row
/// (just above the pot) with a few drifting up to about 2 rows above. The
/// distribution is quadratically weighted toward the bottom so most cells
/// are on the floor and only a sparse trail floats slightly above.
fn scatter_fallen_leaves(scene: &mut Scene, mode: &Mode, seed: u64) {
    if scene.height < 2 || scene.width == 0 {
        return;
    }
    let palette = palette_for_mode(mode);
    let mut rng = sca_rng(seed ^ 0xFA11);

    let bottom = scene.height - 1;
    // Cover roughly 60-80 % of the bottom row with leaves, plus a few above.
    let count: usize = rng.random_range((scene.width * 6 / 10)..=(scene.width * 8 / 10));

    for _ in 0..count {
        // Quadratic bias toward the bottom row: u² stays near 0 most of the
        // time → row stays near `bottom`. Occasional leaf drifts up by 1-2 rows.
        let u: f64 = rng.random::<f64>();
        let lift = (u * u * 2.5) as usize; // 0..=2
        let row = bottom.saturating_sub(lift);
        let col = rng.random_range(0..scene.width);

        // Don't bury the trunk under fallen leaves.
        let is_trunk = scene.cells[row][col]
            .as_ref()
            .map(|c| c.layer == Layer::Trunk)
            .unwrap_or(false);
        if is_trunk {
            continue;
        }

        let ch_idx = rng.random_range(0..BONSAI_LEAF_CHARS.len());
        let shade = rng.random_range(0..palette.leaves.len());
        scene.set(
            row,
            col,
            SceneCell {
                ch: BONSAI_LEAF_CHARS[ch_idx],
                fg: palette.leaf_color(shade),
                layer: Layer::Leaf,
                variant_idx: ch_idx,
            },
        );
    }
}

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
                let h = (row.wrapping_mul(7) ^ col.wrapping_mul(13) ^ seed as usize) % 100;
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
    let rx = cfg.leaf_radius;
    let ry = cfg.leaf_radius * 1.3;
    let cluster_centre = origin.add(Vec2::new(0.0, cfg.leaf_droop));

    let target = cfg.leaves_per_tip;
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

        let ch_idx = (row.wrapping_mul(7) ^ col.wrapping_mul(13)) % BONSAI_LEAF_CHARS.len();
        let shade = (row + col) % palette.leaves.len();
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
    fn bonsai_growth_step_reveals_progressively() {
        let count = |s: &Scene| s.cells.iter().flatten().filter(|c| c.is_some()).count();
        let small = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 0);
        let full = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        assert!(count(&full) > count(&small));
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

    /// Autumn mode scatters extra fallen-leaf cells in the lower portion of
    /// the scene, so total leaf-cell count must exceed Standard mode at the
    /// same seed/dimensions.
    #[test]
    fn autumn_mode_has_more_leaves_than_standard() {
        let count_leaves = |s: &Scene| -> usize {
            s.cells
                .iter()
                .flatten()
                .filter(|c| matches!(c.as_ref(), Some(cell) if cell.layer == Layer::Leaf))
                .count()
        };
        let std_scene = BonsaiTheme.generate(42, 100, 40, &Mode::Standard, 4);
        let autumn = BonsaiTheme.generate(42, 100, 40, &Mode::Autumn, 4);
        let std_n = count_leaves(&std_scene);
        let autumn_n = count_leaves(&autumn);
        assert!(
            autumn_n > std_n,
            "autumn ({autumn_n}) should have more leaf cells than standard ({std_n})"
        );
    }

    /// The fallen-leaf scatter targets rows 75–95% of the scene. Verify at
    /// least one Autumn leaf cell lives in that band but Standard has none
    /// added there by this code path. (Standard may still place leaves below
    /// 75% via canopy droop near tall narrow scenes — so we only assert the
    /// Autumn side.)
    #[test]
    fn autumn_fallen_leaves_appear_in_lower_band() {
        let scene = BonsaiTheme.generate(42, 100, 40, &Mode::Autumn, 4);
        let row_lo = (scene.height as f64 * 0.75) as usize;
        let row_hi = (scene.height as f64 * 0.95) as usize;
        let any_lower_leaf = (row_lo..row_hi).any(|r| {
            (0..scene.width).any(|c| {
                scene.cells[r][c]
                    .as_ref()
                    .map(|cell| cell.layer == Layer::Leaf)
                    .unwrap_or(false)
            })
        });
        assert!(
            any_lower_leaf,
            "autumn mode should place at least one leaf in rows {row_lo}..{row_hi}"
        );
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
