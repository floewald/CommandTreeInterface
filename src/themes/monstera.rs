use crate::cli::Mode;
use crate::color::Palette;
use crate::lsystem::LSystem;
use crate::theme::{Decoration, Layer, Scene, SceneCell, Theme};
use crate::tree::day_of_year_today;
use crate::turtle::{Grid, TurtleConfig};
use std::f64::consts::PI;

/// Chars suggesting large, smooth tropical foliage.
const LEAF_CHARS: &[char] = &['&', '#', '%', '@', '*'];

pub struct MonsteraTheme;

impl Theme for MonsteraTheme {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn name(&self) -> &str {
        "monstera"
    }

    // Monstera is NOT an L-system tree.
    // It is a central woody stalk with large leaves viewed FACE-ON:
    //   • leaves are vertical egg/teardrop shapes — wider at the petiole
    //   • each leaf is tilted slightly so the canopy is not perfectly aligned
    //   • sinus cuts at the leaf base create the characteristic lobes
    //   • fenestrations (holes) appear in the inner zone of each blade
    //   • aerial roots drop diagonally from the mid-trunk
    //   • stalk is always brownish; only leaf colours shift with mode
    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        let palette = palette_for_mode(mode);

        // Fewer but bigger leaves — looks more like a real Monstera, where
        // each leaf is a dramatic statement piece rather than one of many.
        let num_leaves = (growth_step + 1).clamp(2, 4);
        let stalk_x = width / 2;
        let stalk_bottom = height.saturating_sub(1);
        let stalk_top = height / 7;
        let stalk_height = stalk_bottom.saturating_sub(stalk_top);

        let mut scene = Scene::new(width, height);

        if stalk_height == 0 {
            return scene;
        }

        // --- Curved stem geometry -------------------------------------------
        // The stem follows a sine wave so it doesn't read as a straight pipe
        // beside the leaves (which are filled with horizontal-ish chars).
        // Endpoints stay on-axis (envelope sin(t·π)) so the stem touches the
        // pot and reaches the canopy floor cleanly.
        // Per-seed variation: amount goes 0 (straight vertical) up to ~8
        // (extreme C-shape); frequency goes from ~0.7 (single bump → 'C')
        // to ~2.2 (full S-curve). Independent ±1 direction.
        let stem_curve = ((seed.wrapping_mul(0x9E37_79B9) >> 28) % 9) as f64;
        let stem_freq = 0.7 + ((seed.wrapping_mul(0x85EB_CA77) >> 28) % 16) as f64 * 0.1;
        let stem_dir: f64 = if (seed >> 7) & 1 == 0 { 1.0 } else { -1.0 };
        // Monstera stems are GREEN, not woody — the plant is a herbaceous vine,
        // not a tree. Mode-aware so autumn yellows the stem too.
        let stalk_fg: (u8, u8, u8) = match mode {
            Mode::Autumn => (140, 150, 50),
            Mode::Winter => (50, 95, 65),
            _ => (60, 130, 75),
        };
        let stem_col_at = |row: usize| -> f64 {
            if row <= stalk_top {
                return stalk_x as f64;
            }
            if row >= stalk_bottom {
                return stalk_x as f64;
            }
            let t = (row - stalk_top) as f64 / stalk_height as f64;
            let envelope = (t * PI).sin();
            let curve = (t * PI * stem_freq).sin();
            stalk_x as f64 + curve * envelope * stem_curve * stem_dir
        };

        let leaf_spacing = stalk_height / (num_leaves + 1);

        // Draw leaves BEFORE the stalk so the stalk is always visible through them.
        for i in 0..num_leaves {
            let node_row = stalk_bottom.saturating_sub(leaf_spacing * (i + 1));
            let goes_right = i % 2 == 0;

            // Bottom leaves largest; scale down toward the top.
            let t = i as f64 / (num_leaves as f64 - 1.0).max(1.0);
            // Was 0.18 → 0.24: leaves significantly bigger now we have fewer.
            let ry_max = ((height as f64 * 0.24) as usize).max(4);
            let ry = ((ry_max as f64 * (1.0 - t * 0.32)).round() as usize).max(4);
            let rx = ((ry as f64 * 1.8).round() as usize).max(6);

            // Per-leaf horizontal jitter (0..3) so same-side leaves sit at
            // different distances from the stalk → less columnar stacking.
            let jitter = ((seed.wrapping_add(i as u64) >> 3) % 4) as usize;
            // Larger base offset (was rx/2 + 2 → now rx/2 + 4 + jitter) so
            // adjacent leaves overlap less.
            let cx_offset = rx / 2 + 4 + jitter;

            // Stalk follows a curve, so the petiole anchors at the curved
            // stem column (not the straight stalk_x).
            let stem_col_here = stem_col_at(node_row).round() as usize;
            let leaf_cx = if goes_right {
                (stem_col_here + cx_offset).min(width.saturating_sub(rx + 1))
            } else {
                stem_col_here.saturating_sub(cx_offset).max(rx + 1)
            };
            let leaf_cy = node_row.saturating_sub(ry);

            draw_petiole(&mut scene, stem_col_here, node_row, leaf_cx, stalk_fg);

            let n_lobes = 2 + (i + seed as usize) % 2;
            draw_frontal_leaf(
                &mut scene,
                &LeafParams {
                    cx: leaf_cx,
                    cy: leaf_cy,
                    rx,
                    ry,
                    n_lobes,
                    leaf_idx: i,
                    seed,
                    mode,
                },
                &palette,
            );
        }

        // --- Curved stem drawn last so it shows through leaf blades.
        // Char picked from local slope: nearly-vertical → '|', otherwise
        // '/' or '\' so the stem's curve is visually obvious.
        for row in stalk_top..=stalk_bottom {
            let col_f = stem_col_at(row);
            let col = col_f.round() as usize;
            if col >= scene.width {
                continue;
            }
            let prev_col_f = stem_col_at(row.saturating_sub(1));
            let slope = col_f - prev_col_f;
            let ch = if slope.abs() < 0.35 {
                '|'
            } else if slope > 0.0 {
                '\\'
            } else {
                '/'
            };
            scene.set(
                row,
                col,
                SceneCell {
                    ch,
                    fg: stalk_fg,
                    layer: Layer::Trunk,
                    variant_idx: 0,
                },
            );
        }

        // Aerial roots: 2-3 thin diagonal lines dropping from the curved stem.
        let n_roots = 2 + (seed as usize % 2); // 2 or 3
        for r in 0..n_roots {
            let h = (seed as usize)
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add(r.wrapping_mul(0x85EB_CA77));
            let frac_num = 25 + (h % 46); // 25..=70
            let start_row = stalk_top + (stalk_height * frac_num) / 100;
            let length = 6 + (h / 7) % 5; // 6..=10
            let direction: i32 = if (h / 13) % 2 == 0 { 1 } else { -1 };
            // Anchor root to the curved stem at its emergence row.
            let stem_col_here = stem_col_at(start_row).round() as usize;
            draw_aerial_root(
                &mut scene,
                start_row,
                stem_col_here,
                length,
                direction,
                &palette,
            );
        }

        scene
    }

    // --- stubs (never called; generate() is fully overridden) ---

    fn lsystem(&self) -> LSystem {
        LSystem::new("F")
    }

    fn turtle_config(&self, _tree_height: usize) -> TurtleConfig {
        TurtleConfig {
            step_len: 1.0,
            angle_deg: 50.0,
            ..Default::default()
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
// Palettes
// ---------------------------------------------------------------------------

fn palette_for_mode(mode: &Mode) -> Palette {
    // Monstera stems are GREEN (herbaceous, not woody) in real life.
    // Slightly darker / more saturated than the leaves so the stem reads
    // as a structural element against the foliage.
    let trunk = vec![(35, 110, 45), (50, 130, 55), (65, 150, 65)];
    match mode {
        Mode::Standard | Mode::Season => Palette {
            leaves: vec![
                (18, 85, 30),  // very dark forest green
                (30, 115, 50), // rich mid-green
                (50, 150, 70), // bright green
                (75, 180, 90), // light green highlight
            ],
            trunk,
        },
        Mode::Blossom => Palette {
            // Fresh new growth: bright, slightly yellow-green.
            leaves: vec![
                (60, 170, 60),
                (95, 200, 80),
                (130, 220, 90),
                (160, 235, 100),
            ],
            trunk,
        },
        Mode::Autumn => Palette {
            // Stressed tropical: yellowing, tip-burn.
            leaves: vec![
                (70, 130, 30),
                (130, 160, 40),
                (180, 170, 35),
                (200, 145, 30),
            ],
            trunk,
        },
        Mode::Winter => Palette {
            // Kept indoors — darker, slightly blue-green.
            leaves: vec![(20, 70, 50), (30, 95, 65)],
            trunk,
        },
    }
}

// ---------------------------------------------------------------------------
// Rendering helpers
// ---------------------------------------------------------------------------

struct LeafParams<'a> {
    cx: usize,
    cy: usize,
    rx: usize,
    ry: usize,
    n_lobes: usize,
    leaf_idx: usize,
    seed: u64,
    mode: &'a Mode,
}

/// Horizontal petiole from stalk to the leaf base (both at `row`).
/// Arching petiole from the stem to a leaf base.
///
/// Models a real Monstera petiole: it rises slightly above the attachment
/// row before bending down to meet the leaf. We sample a quadratic Bezier
/// curve and pick each cell's char from the curve TANGENT:
///   tx>0, ty<0 → '/'  (going up-right out of the stem)
///   |ty|≈0    → '-'   (the flat top of the arch)
///   tx>0, ty>0 → '\\' (descending to the leaf base)
/// and mirrored for left-going petioles.
fn draw_petiole(
    scene: &mut Scene,
    stem_col: usize,
    stem_row: usize,
    leaf_cx: usize,
    fg: (u8, u8, u8),
) {
    let p0 = (stem_col as f64, stem_row as f64);
    let p2 = (leaf_cx as f64, stem_row as f64);
    if (p0.0 - p2.0).abs() < 0.5 {
        return;
    }
    let arch_height = 2.5;
    let p1 = ((p0.0 + p2.0) / 2.0, p0.1 - arch_height);

    let span = (p2.0 - p0.0).abs();
    let n = (span * 1.5).ceil() as usize + 2;

    for i in 0..=n {
        let t = i as f64 / n as f64;
        let one_t = 1.0 - t;
        let x = one_t * one_t * p0.0 + 2.0 * one_t * t * p1.0 + t * t * p2.0;
        let y = one_t * one_t * p0.1 + 2.0 * one_t * t * p1.1 + t * t * p2.1;
        // Tangent (derivative of B(t)).
        let tx = 2.0 * one_t * (p1.0 - p0.0) + 2.0 * t * (p2.0 - p1.0);
        let ty = 2.0 * one_t * (p1.1 - p0.1) + 2.0 * t * (p2.1 - p1.1);
        let ch = petiole_char(tx, ty);

        let row = y.round() as isize;
        let col = x.round() as isize;
        if row < 0 || col < 0 || (row as usize) >= scene.height || (col as usize) >= scene.width {
            continue;
        }
        let row = row as usize;
        let col = col as usize;
        if scene.cells[row][col].is_none() {
            scene.set(
                row,
                col,
                SceneCell {
                    ch,
                    fg,
                    layer: Layer::Branch,
                    variant_idx: 0,
                },
            );
        }
    }
}

fn petiole_char(tx: f64, ty: f64) -> char {
    let ax = tx.abs();
    let ay = ty.abs();
    if ay * 2.5 < ax {
        '-'
    } else if ax * 2.5 < ay {
        '|'
    } else if tx.signum() == ty.signum() {
        '\\'
    } else {
        '/'
    }
}

/// Fill a face-on Monstera leaf (egg-shape, rotated, sinus cuts, fenestrations).
///
/// Layout:
///   • cy = ellipse centre (leaf tip is at cy-ry, leaf base/petiole at cy+ry).
///   • Egg/teardrop: rx tapers toward the tip (dy_rot = -1) so the leaf is
///     widest near the petiole side (dy_rot = +1).
///   • Each leaf is rotated by a small per-leaf angle (±~15°) using a 2-D
///     rotation matrix on (dx, dy) BEFORE the shape test. The sinus and
///     egg-shape calculations all use the rotated frame so the lobes still
///     face outward along the leaf's own axis.
///   • Lower half (dy_rot > 0.20): split into n_lobes by sinus cuts.
///   • Inner zone (0.2 < dist < 0.65): ~15 % cells left empty as fenestrations.
///   • Vertical midrib along screen col == cx — the visible spine connecting
///     to the petiole.
///   • Autumn mode: outer-edge cells (dist > 0.7) use the warmest palette
///     colour, simulating yellowing leaf margins.
///   • After fill, 2–3 sparse veins are drawn from midrib to leaf edge.
fn draw_frontal_leaf(scene: &mut Scene, p: &LeafParams<'_>, palette: &Palette) {
    let LeafParams {
        cx,
        cy,
        rx,
        ry,
        n_lobes,
        leaf_idx,
        seed,
        mode,
    } = *p;
    let rx_f = rx as f64;
    let ry_f = ry as f64;

    // Per-leaf tilt: deterministic ±25° from leaf_idx + seed.
    // Wider range than before so the leaves are more visually distinct
    // and don't all read as parallel.
    let angle_deg = (((leaf_idx as i64) + (seed as i64)).rem_euclid(51) - 25) as f64;
    let angle = angle_deg * PI / 180.0;
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    // Rotation only adds a small extension to the bounding box; pad
    // conservatively so we don't crop a tilted leaf.
    let pad = (rx.max(ry)) / 4 + 1;
    let row_lo = cy.saturating_sub(ry + pad);
    let row_hi = (cy + ry + pad).min(scene.height.saturating_sub(1));
    let col_lo_full = cx.saturating_sub(rx + pad);
    let col_hi_full = (cx + rx + pad).min(scene.width.saturating_sub(1));

    let is_autumn = matches!(mode, Mode::Autumn);
    let edge_idx = palette.leaves.len().saturating_sub(1);

    for row in row_lo..=row_hi {
        if col_lo_full > col_hi_full {
            continue;
        }

        for col in col_lo_full..=col_hi_full {
            // Un-rotated normalised offsets from the leaf centre.
            let dx_screen = (col as f64 - cx as f64) / rx_f;
            let dy_screen = (row as f64 - cy as f64) / ry_f;

            // Rotate INTO the leaf's own frame.
            let dx_rot = dx_screen * cos_a + dy_screen * sin_a;
            let dy_rot = -dx_screen * sin_a + dy_screen * cos_a;

            if dy_rot.abs() >= 1.0 {
                continue;
            }

            // Egg-shape: rx narrows toward the tip (dy_rot = -1).
            // taper = 1.0 at base (+1), 0.30 at tip (-1).
            let taper = 1.0 - 0.35 * (1.0 - dy_rot).max(0.0);
            let dx_max_norm = taper * (1.0 - dy_rot * dy_rot).sqrt();
            if dx_rot.abs() > dx_max_norm {
                continue;
            }

            // Sinus cuts (in the leaf's own frame). Normalise dx by taper so
            // cuts stay proportional to the local width at this row.
            if dy_rot > 0.20 && is_in_sinus(dx_rot / taper.max(1e-6), dy_rot, n_lobes) {
                continue;
            }

            // Fenestrations in inner zone (not on the screen midrib column).
            if col != cx && is_fenestration(row, col, dx_rot, dy_rot, leaf_idx, seed) {
                continue;
            }

            let dist = (dx_rot * dx_rot + dy_rot * dy_rot).sqrt();

            // Autumn: warm/yellow edge tint.
            let shade = if is_autumn && dist > 0.7 {
                edge_idx
            } else {
                // Position hash, not (row+col), to avoid 45° banding.
                (row.wrapping_mul(73)
                    .wrapping_add(col.wrapping_mul(151))
                    .wrapping_add(leaf_idx * 31))
                    % palette.leaves.len()
            };

            // Vertical midrib rendered as '|' along screen col == cx.
            let ch = if col == cx {
                '|'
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
                    variant_idx: (row
                        .wrapping_mul(7)
                        .wrapping_add(col.wrapping_mul(13))
                        .wrapping_add(leaf_idx))
                        % LEAF_CHARS.len(),
                },
            );
        }
    }

    // Subtle veins on top of the fill (lighter green).
    draw_leaf_veins(scene, cx, cy, rx, ry, leaf_idx, seed, angle, palette);
}

/// Draw 2–3 thin vein lines from the midrib outward to the leaf edge.
///
/// Each vein starts at a point on the leaf's own y-axis (the midrib) and
/// steps outward in the rotated leaf frame, stopping when it crosses the
/// egg-shape boundary. Drawn over existing leaf cells in a slightly lighter
/// green; midrib cells (`|`) are skipped so the spine stays clean.
#[allow(clippy::too_many_arguments)]
fn draw_leaf_veins(
    scene: &mut Scene,
    cx: usize,
    cy: usize,
    rx: usize,
    ry: usize,
    leaf_idx: usize,
    seed: u64,
    angle: f64,
    palette: &Palette,
) {
    if palette.leaves.len() < 2 {
        return;
    }
    // leaves[1] or leaves[2] (whichever exists) — a slightly lighter green.
    let vein_idx = palette.leaves.len().min(3) - 1;
    let vein_color = palette.leaf_color(vein_idx);

    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let rx_f = rx as f64;
    let ry_f = ry as f64;

    // 2 or 3 veins, alternating sides.
    let n_veins = 2 + ((leaf_idx.wrapping_add(seed as usize)) % 2); // 2..=3
    for v in 0..n_veins {
        let h = leaf_idx
            .wrapping_mul(0x27D4_EB2F)
            .wrapping_add(v.wrapping_mul(0x9E37_79B1))
            .wrapping_add(seed as usize);
        // Vein origin row inside the leaf along its own y-axis (-0.5..0.5).
        let dy_rot_origin = -0.5 + ((h % 100) as f64) / 100.0;
        // Direction in leaf frame: outward, tilted slightly toward the tip.
        let side: f64 = if v % 2 == 0 { 1.0 } else { -1.0 };
        let leaf_frame_step_x = side * 0.85;
        let leaf_frame_step_y = -0.18;
        // Convert leaf-frame step back to screen-normalised step.
        let step_dx = leaf_frame_step_x * cos_a - leaf_frame_step_y * sin_a;
        let step_dy = leaf_frame_step_x * sin_a + leaf_frame_step_y * cos_a;

        // Origin in screen-normalised coords (from leaf-frame (0, dy_rot_origin)).
        let origin_dx = -dy_rot_origin * sin_a;
        let origin_dy = dy_rot_origin * cos_a;

        // Step in cell-space.
        let step_col = step_dx * rx_f * 0.18;
        let step_row = step_dy * ry_f * 0.18;
        let mut cur_col = cx as f64 + origin_dx * rx_f;
        let mut cur_row = cy as f64 + origin_dy * ry_f;

        // Pick a vein character based on screen-space slope.
        let ch = if step_col.abs() < 0.25 * step_row.abs().max(1e-6) {
            '|'
        } else if step_col.signum() == step_row.signum() {
            '\\'
        } else {
            '/'
        };

        for _ in 0..20 {
            cur_col += step_col;
            cur_row += step_row;
            let r = cur_row.round();
            let c = cur_col.round();
            if r < 0.0 || c < 0.0 {
                break;
            }
            let rr = r as usize;
            let cc = c as usize;
            if rr >= scene.height || cc >= scene.width {
                break;
            }
            // Egg-shape inside test in the rotated leaf frame.
            let dx_screen = (cc as f64 - cx as f64) / rx_f;
            let dy_screen = (rr as f64 - cy as f64) / ry_f;
            let dx_rot = dx_screen * cos_a + dy_screen * sin_a;
            let dy_rot = -dx_screen * sin_a + dy_screen * cos_a;
            if dy_rot.abs() >= 1.0 {
                break;
            }
            let taper = 1.0 - 0.35 * (1.0 - dy_rot).max(0.0);
            let dx_max_norm = taper * (1.0 - dy_rot * dy_rot).sqrt();
            if dx_rot.abs() > dx_max_norm {
                break;
            }
            // Only paint over existing leaf cells; never replace the midrib.
            if let Some(existing) = scene.cells[rr][cc].clone() {
                if existing.layer != Layer::Leaf || existing.ch == '|' {
                    continue;
                }
                scene.set(
                    rr,
                    cc,
                    SceneCell {
                        ch,
                        fg: vein_color,
                        layer: Layer::Leaf,
                        variant_idx: existing.variant_idx,
                    },
                );
            }
        }
    }
}

/// Draw a single aerial root: a thin diagonal line dropping from a point on
/// the stalk down + slightly outward. `direction` is +1 (right) or -1 (left).
///
/// Chars: `|` for plain drops, `\\`/`/` at drift steps, `;` at the tip.
/// Uses trunk colour and the Branch layer; never overwrites existing cells.
fn draw_aerial_root(
    scene: &mut Scene,
    start_row: usize,
    start_col: usize,
    length: usize,
    direction: i32,
    palette: &Palette,
) {
    if start_row >= scene.height || start_col >= scene.width {
        return;
    }
    let trunk_fg = palette.trunk_color(0);
    // Drift one column outward every 2 rows.
    let mut col_acc: i32 = 0;
    for step in 0..length {
        let row = start_row + step;
        if row >= scene.height {
            break;
        }
        let drifted = step > 0 && step % 2 == 0;
        if drifted {
            col_acc += direction;
        }
        let col_signed = start_col as i32 + col_acc;
        if col_signed < 0 || col_signed as usize >= scene.width {
            break;
        }
        let col = col_signed as usize;
        let ch = if step + 1 == length {
            ';'
        } else if drifted {
            if direction > 0 {
                '\\'
            } else {
                '/'
            }
        } else {
            '|'
        };
        if scene.cells[row][col].is_none() {
            scene.set(
                row,
                col,
                SceneCell {
                    ch,
                    fg: trunk_fg,
                    layer: Layer::Branch,
                    variant_idx: 0,
                },
            );
        }
    }
}

/// True if the cell falls inside a sinus (the cut between adjacent lobes).
///
/// Cuts are equally spaced along the x-axis; they start at the leaf base
/// (dy_norm = 1.0) and reach up to dy_norm ≈ 0.25 (partway to centre).
/// Width widens toward the base to look like a natural V-shaped notch.
fn is_in_sinus(dx_norm: f64, dy_norm: f64, n_lobes: usize) -> bool {
    // n_lobes lobes → n_lobes-1 cuts evenly spaced from dx = -1 to +1.
    for k in 1..n_lobes {
        let sinus_dx = -1.0 + 2.0 * k as f64 / n_lobes as f64;
        // Notch widens toward the leaf base.
        let half_w = 0.05 + (dy_norm - 0.20).max(0.0) * 0.12;
        if (dx_norm - sinus_dx).abs() < half_w && dy_norm > 0.25 {
            return true;
        }
    }
    false
}

/// True for cells that should be left empty (fenestrations / holes).
fn is_fenestration(
    row: usize,
    col: usize,
    dx_norm: f64,
    dy_norm: f64,
    leaf_idx: usize,
    seed: u64,
) -> bool {
    let dist = (dx_norm * dx_norm + dy_norm * dy_norm).sqrt();
    if !(0.20..=0.65).contains(&dist) {
        return false;
    }
    // Avoid slicing the midrib row.
    if dy_norm.abs() < 0.08 {
        return false;
    }
    let h = row.wrapping_mul(2_654_435_761)
        ^ col.wrapping_mul(2_246_822_519)
        ^ leaf_idx.wrapping_mul(97)
        ^ (seed as usize).wrapping_mul(6_364_136_223);
    h % 100 < 15
}

// ---------------------------------------------------------------------------
// Facts
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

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
        assert!(
            has_trunk,
            "Monstera must have a central stalk (Trunk cells)"
        );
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
        assert_ne!(
            chars_m, chars_b,
            "Monstera and Bonsai must produce different scenes"
        );
    }

    #[test]
    fn monstera_stalk_uses_green_color() {
        let scene = MonsteraTheme.generate(42, 100, 40, &Mode::Standard, 4);
        // Real Monsteras have green herbaceous stems, not woody brown ones.
        // The stalk should be GREEN (G > R), distinct from the leaves but
        // still in the green family.
        let stalk_cell = scene
            .cells
            .iter()
            .flatten()
            .find(|c| matches!(c, Some(sc) if sc.layer == Layer::Trunk));
        if let Some(Some(sc)) = stalk_cell {
            assert!(
                sc.fg.1 > sc.fg.0,
                "monstera stalk should be greenish (G > R), got {:?}",
                sc.fg
            );
        }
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
        assert_eq!(ca, cb, "generate() must be deterministic for the same seed");
    }
}
