//! Space Colonization Algorithm (Runions et al., 2007) for 2D tree growth.
//!
//! Given a cloud of attractor points and a root position, branches grow
//! iteratively toward the nearest attractors. Each iteration:
//!   1. Each attractor finds the closest tree node within `influence_radius`
//!      and casts a "vote" toward it.
//!   2. Each voted-on node grows one new child node in the average vote
//!      direction (plus an optional gravity bias).
//!   3. Attractors closer than `kill_distance` to any node are removed.
//!
//! The result is a tree graph (Vec<Node> with parent indices) that mirrors
//! the shape of the attractor cloud.

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

#[derive(Clone, Copy, Debug)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f64) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    pub fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(self) -> Vec2 {
        let l = self.length();
        if l < 1e-9 {
            Vec2::new(0.0, 0.0)
        } else {
            Vec2::new(self.x / l, self.y / l)
        }
    }

    pub fn distance_to(self, o: Vec2) -> f64 {
        self.sub(o).length()
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub pos: Vec2,
    pub parent: Option<usize>,
}

pub struct ScaParams {
    /// Max distance an attractor reaches to "vote" for a node.
    pub influence_radius: f64,
    /// Distance below which an attractor is consumed.
    pub kill_distance: f64,
    /// How far each new child node moves per iteration.
    pub growth_step: f64,
    /// Per-iteration downward bias added to growth direction.
    pub gravity: f64,
    /// Hard cap on iterations as a safety net.
    pub max_iterations: usize,
}

/// Run the SCA growth loop starting from a pre-existing set of nodes.
/// Use this when you want to seed the tree with a trunk before SCA takes over.
pub fn grow_from(initial: Vec<Node>, mut attractors: Vec<Vec2>, p: &ScaParams) -> Vec<Node> {
    let mut nodes: Vec<Node> = initial;

    for _ in 0..p.max_iterations {
        if attractors.is_empty() {
            break;
        }

        // For each attractor, find the closest node within influence_radius.
        // Accumulate a normalised vote vector per node.
        let mut votes: Vec<(Vec2, usize)> = vec![(Vec2::new(0.0, 0.0), 0); nodes.len()];

        for &att in &attractors {
            let mut best: Option<(usize, f64)> = None;
            for (i, n) in nodes.iter().enumerate() {
                let d = att.distance_to(n.pos);
                if d <= p.influence_radius && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                    best = Some((i, d));
                }
            }
            if let Some((i, _)) = best {
                let dir = att.sub(nodes[i].pos).normalize();
                votes[i].0 = votes[i].0.add(dir);
                votes[i].1 += 1;
            }
        }

        // Grow new nodes. Bail if no growth happens this iteration.
        let mut grew = false;
        let snapshot_len = nodes.len();
        for i in 0..snapshot_len {
            if votes[i].1 == 0 {
                continue;
            }
            let mut dir = votes[i].0.normalize();
            // Gravity pulls growth direction downward (positive y = down).
            dir = dir.add(Vec2::new(0.0, p.gravity)).normalize();
            let new_pos = nodes[i].pos.add(dir.scale(p.growth_step));
            nodes.push(Node {
                pos: new_pos,
                parent: Some(i),
            });
            grew = true;
        }

        // Remove attractors close to any node.
        attractors.retain(|att| {
            !nodes
                .iter()
                .any(|n| att.distance_to(n.pos) <= p.kill_distance)
        });

        if !grew {
            break;
        }
    }

    nodes
}

/// Convenience: grow from a single root node. Equivalent to grow_from with
/// one root node. Useful when no pre-trunk is needed.
#[cfg(test)]
pub fn grow(root: Vec2, attractors: Vec<Vec2>, p: &ScaParams) -> Vec<Node> {
    grow_from(
        vec![Node {
            pos: root,
            parent: None,
        }],
        attractors,
        p,
    )
}

/// Build a straight trunk from `root` upward in `n` segments, returning the
/// nodes (root is index 0, last node is index n).
#[cfg(test)]
pub fn straight_trunk(root: Vec2, top: Vec2, segments: usize) -> Vec<Node> {
    let mut nodes = vec![Node {
        pos: root,
        parent: None,
    }];
    let dx = (top.x - root.x) / segments as f64;
    let dy = (top.y - root.y) / segments as f64;
    for i in 1..=segments {
        nodes.push(Node {
            pos: Vec2::new(root.x + dx * i as f64, root.y + dy * i as f64),
            parent: Some(i - 1),
        });
    }
    nodes
}

/// Build a trunk from `root` to `top` with an optional horizontal sine curve.
///
/// `curve_amount` = maximum horizontal offset in cells at the curve's peak.
/// 0.0 produces a straight trunk; 2.0–3.0 gives a natural bonsai S-curve.
///
/// Math:
///   For each segment i at fraction t = i/segments along the trunk:
///     base      = lerp(root, top, t)               (point on the straight line)
///     envelope  = sin(t · π)                       (0 at endpoints, 1 at midpoint)
///     primary   = sin(t · π · freq1) · direction
///     secondary = sin(t · π · freq2) · direction2 · 0.35   (higher-octave wobble)
///     offset    = (primary + secondary) · envelope · curve_amount
///   With freq1 ≈ 2.0 the primary term is the classic S-curve. The secondary
///   term (freq2 in 2.5..4.5, independently signed, 35% amplitude) adds
///   higher-frequency wobble so the trunk doesn't look like a textbook sine.
///   The envelope guarantees the trunk endpoints stay on the straight line,
///   so the root touches the pot and the top reaches the canopy as planned.
pub fn curved_trunk(
    root: Vec2,
    top: Vec2,
    segments: usize,
    curve_amount: f64,
    rng: &mut StdRng,
) -> Vec<Node> {
    use std::f64::consts::PI;
    let direction = if rng.random::<bool>() { 1.0 } else { -1.0 };
    let direction2 = if rng.random::<bool>() { 1.0 } else { -1.0 };
    let freq1: f64 = rng.random_range(1.2..2.0);
    let freq2: f64 = rng.random_range(2.5..4.5);

    let mut nodes = vec![Node {
        pos: root,
        parent: None,
    }];
    for i in 1..=segments {
        let t = i as f64 / segments as f64;
        let base_x = root.x + (top.x - root.x) * t;
        let base_y = root.y + (top.y - root.y) * t;
        let envelope = (t * PI).sin();
        let primary = (t * PI * freq1).sin() * direction;
        let secondary = (t * PI * freq2).sin() * direction2 * 0.35;
        let offset = (primary + secondary) * envelope * curve_amount;
        nodes.push(Node {
            pos: Vec2::new(base_x + offset, base_y),
            parent: Some(i - 1),
        });
    }
    nodes
}

/// Subtree size (descendants + 1) for each node. Used to compute branch
/// thickness — more descendants = thicker branch.
pub fn subtree_sizes(nodes: &[Node]) -> Vec<usize> {
    let mut sizes = vec![1usize; nodes.len()];
    // Process in reverse so children are counted before parents.
    for i in (0..nodes.len()).rev() {
        if let Some(p) = nodes[i].parent {
            sizes[p] += sizes[i];
        }
    }
    sizes
}

/// For each node, the index of its first child (None if it has no children).
/// "First" = lowest index in `nodes`. Used for Catmull-Rom smoothing — the
/// child gives the "what comes after" control point.
pub fn first_child_indices(nodes: &[Node]) -> Vec<Option<usize>> {
    let mut first_child = vec![None; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        if let Some(p) = n.parent {
            if first_child[p].is_none() {
                first_child[p] = Some(i);
            }
        }
    }
    first_child
}

// ---------------------------------------------------------------------------
// Catmull-Rom spline — interpolates a smooth curve through P1..P2 using
// neighbours P0 (before) and P3 (after) for tangent continuity.
//
// Formula (uniform Catmull-Rom, tau = 0.5):
//   P(t) = 0.5 * (
//       (2·P1)
//     + (-P0 + P2)·t
//     + (2·P0 - 5·P1 + 4·P2 - P3)·t²
//     + (-P0 + 3·P1 - 3·P2 + P3)·t³
//   )
// At t=0 → P1, at t=1 → P2, with smooth tangents from P0 and P3.
// ---------------------------------------------------------------------------

pub fn catmull_rom(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f64) -> Vec2 {
    let t2 = t * t;
    let t3 = t2 * t;
    let x = 0.5
        * (2.0 * p1.x
            + (-p0.x + p2.x) * t
            + (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t2
            + (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t3);
    let y = 0.5
        * (2.0 * p1.y
            + (-p0.y + p2.y) * t
            + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2
            + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3);
    Vec2::new(x, y)
}

/// First derivative of the Catmull-Rom spline — gives the tangent direction
/// at parameter `t`. Used for choosing the per-cell directional character.
pub fn catmull_rom_tangent(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f64) -> Vec2 {
    let t2 = t * t;
    let x = 0.5
        * ((-p0.x + p2.x)
            + 2.0 * (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t
            + 3.0 * (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t2);
    let y = 0.5
        * ((-p0.y + p2.y)
            + 2.0 * (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t
            + 3.0 * (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t2);
    Vec2::new(x, y)
}

/// Indices of leaf nodes (no children).
pub fn leaf_indices(nodes: &[Node]) -> Vec<usize> {
    let mut has_child = vec![false; nodes.len()];
    for n in nodes {
        if let Some(p) = n.parent {
            has_child[p] = true;
        }
    }
    has_child
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| if !c { Some(i) } else { None })
        .collect()
}

// ---------------------------------------------------------------------------
// Attractor cloud helpers
// ---------------------------------------------------------------------------

/// Uniformly sample `n` points inside an axis-aligned ellipse centred at
/// `(cx, cy)` with semi-axes `(rx, ry)`. Rejection sampling.
pub fn ellipse_cloud(cx: f64, cy: f64, rx: f64, ry: f64, n: usize, rng: &mut StdRng) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(n);
    let mut tries = 0;
    while out.len() < n && tries < n * 8 {
        tries += 1;
        let x = rng.random_range(-rx..=rx);
        let y = rng.random_range(-ry..=ry);
        if (x / rx).powi(2) + (y / ry).powi(2) <= 1.0 {
            out.push(Vec2::new(cx + x, cy + y));
        }
    }
    out
}

/// Convenience: build an SCA RNG from a seed.
pub fn sca_rng(seed: u64) -> StdRng {
    StdRng::seed_from_u64(seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> ScaParams {
        ScaParams {
            influence_radius: 8.0,
            kill_distance: 2.0,
            growth_step: 1.5,
            gravity: 0.0,
            max_iterations: 200,
        }
    }

    #[test]
    fn root_is_first_node() {
        let nodes = grow(Vec2::new(0.0, 0.0), vec![Vec2::new(0.0, -5.0)], &p());
        assert_eq!(nodes[0].pos.x, 0.0);
        assert_eq!(nodes[0].pos.y, 0.0);
        assert!(nodes[0].parent.is_none());
    }

    #[test]
    fn growth_consumes_attractors() {
        // One attractor close to root: tree should grow toward it and consume it
        let root = Vec2::new(0.0, 0.0);
        let attractors = vec![Vec2::new(0.0, -5.0)];
        let nodes = grow(root, attractors, &p());
        assert!(nodes.len() > 1, "tree must grow at least one branch");
    }

    #[test]
    fn no_attractors_means_no_growth() {
        let nodes = grow(Vec2::new(0.0, 0.0), vec![], &p());
        assert_eq!(nodes.len(), 1);
    }

    #[test]
    fn deterministic_for_same_inputs() {
        // No RNG involved in grow() itself, so identical inputs == identical output.
        let root = Vec2::new(0.0, 0.0);
        let atts = vec![
            Vec2::new(2.0, -5.0),
            Vec2::new(-2.0, -5.0),
            Vec2::new(0.0, -10.0),
        ];
        let a = grow(root, atts.clone(), &p());
        let b = grow(root, atts, &p());
        assert_eq!(a.len(), b.len());
    }

    #[test]
    fn overwhelming_gravity_prevents_upward_growth() {
        // With gravity larger than the attractor pull, growth cannot escape
        // upward — every new node should be at or below the root.
        let root = Vec2::new(0.0, 0.0);
        let atts = vec![Vec2::new(2.0, -5.0)];
        let mut params = p();
        params.gravity = 5.0; // overwhelming
        let nodes = grow(root, atts, &params);
        let any_above_root = nodes.iter().any(|n| n.pos.y < -0.5);
        assert!(
            !any_above_root,
            "huge gravity should prevent meaningful upward growth"
        );
    }

    #[test]
    fn gravity_changes_tree_shape() {
        // With and without gravity should produce structurally different trees.
        let root = Vec2::new(0.0, 0.0);
        let atts = vec![
            Vec2::new(5.0, -5.0),
            Vec2::new(6.0, -3.0),
            Vec2::new(7.0, -4.0),
        ];

        let mut p_no = p();
        p_no.gravity = 0.0;
        let nodes_no = grow(root, atts.clone(), &p_no);

        let mut p_yes = p();
        p_yes.gravity = 0.5;
        let nodes_yes = grow(root, atts, &p_yes);

        let avg_y_no: f64 = nodes_no.iter().map(|n| n.pos.y).sum::<f64>() / nodes_no.len() as f64;
        let avg_y_yes: f64 =
            nodes_yes.iter().map(|n| n.pos.y).sum::<f64>() / nodes_yes.len() as f64;

        // With gravity, average y should be HIGHER (less negative, more
        // toward the bottom) because the path sags downward.
        assert!(
            avg_y_yes > avg_y_no,
            "with gravity, avg y should be larger (path sags): no={avg_y_no} yes={avg_y_yes}"
        );
    }

    #[test]
    fn curved_trunk_endpoints_match_root_and_top() {
        let mut rng = sca_rng(42);
        let root = Vec2::new(50.0, 40.0);
        let top = Vec2::new(50.0, 10.0);
        let trunk = curved_trunk(root, top, 5, 3.0, &mut rng);
        assert_eq!(trunk.len(), 6);
        // Root unchanged
        assert!((trunk[0].pos.x - root.x).abs() < 1e-9);
        assert!((trunk[0].pos.y - root.y).abs() < 1e-9);
        // Top: the envelope sin(π·1) = 0, so x stays on the line
        assert!((trunk[5].pos.x - top.x).abs() < 1e-9);
        assert!((trunk[5].pos.y - top.y).abs() < 1e-9);
    }

    #[test]
    fn curved_trunk_has_horizontal_offset_in_middle() {
        let mut rng = sca_rng(42);
        let root = Vec2::new(50.0, 40.0);
        let top = Vec2::new(50.0, 10.0);
        let trunk = curved_trunk(root, top, 8, 4.0, &mut rng);
        // At least one mid-segment should be off the straight line
        let mid_offset = trunk[1..trunk.len() - 1]
            .iter()
            .map(|n| (n.pos.x - 50.0).abs())
            .fold(0.0_f64, f64::max);
        assert!(
            mid_offset > 0.5,
            "curved trunk should bend (max offset {mid_offset})"
        );
    }

    #[test]
    fn curved_trunk_with_zero_curve_is_straight() {
        let mut rng = sca_rng(42);
        let root = Vec2::new(50.0, 40.0);
        let top = Vec2::new(50.0, 10.0);
        let trunk = curved_trunk(root, top, 5, 0.0, &mut rng);
        for n in &trunk {
            assert!(
                (n.pos.x - 50.0).abs() < 1e-9,
                "all trunk nodes should be at x=50"
            );
        }
    }

    #[test]
    fn straight_trunk_creates_linked_chain() {
        let trunk = straight_trunk(Vec2::new(0.0, 10.0), Vec2::new(0.0, 0.0), 5);
        assert_eq!(trunk.len(), 6); // root + 5 segments
        assert!(trunk[0].parent.is_none());
        for (i, node) in trunk.iter().enumerate().skip(1) {
            assert_eq!(node.parent, Some(i - 1));
        }
    }

    #[test]
    fn subtree_sizes_correct_for_simple_tree() {
        let nodes = vec![
            Node {
                pos: Vec2::new(0.0, 0.0),
                parent: None,
            },
            Node {
                pos: Vec2::new(1.0, 0.0),
                parent: Some(0),
            },
            Node {
                pos: Vec2::new(2.0, 0.0),
                parent: Some(1),
            },
            Node {
                pos: Vec2::new(0.0, 1.0),
                parent: Some(0),
            },
        ];
        let sizes = subtree_sizes(&nodes);
        assert_eq!(sizes[0], 4); // root has all
        assert_eq!(sizes[1], 2); // node 1 has self + node 2
        assert_eq!(sizes[2], 1); // leaf
        assert_eq!(sizes[3], 1); // leaf
    }

    #[test]
    fn leaf_indices_finds_terminal_nodes() {
        let nodes = vec![
            Node {
                pos: Vec2::new(0.0, 0.0),
                parent: None,
            },
            Node {
                pos: Vec2::new(1.0, 0.0),
                parent: Some(0),
            },
            Node {
                pos: Vec2::new(0.0, 1.0),
                parent: Some(0),
            },
        ];
        let leaves = leaf_indices(&nodes);
        assert_eq!(leaves, vec![1, 2]);
    }

    #[test]
    fn catmull_rom_passes_through_p1_at_t_zero() {
        let p0 = Vec2::new(0.0, 0.0);
        let p1 = Vec2::new(1.0, 2.0);
        let p2 = Vec2::new(3.0, 5.0);
        let p3 = Vec2::new(4.0, 7.0);
        let r = catmull_rom(p0, p1, p2, p3, 0.0);
        assert!((r.x - p1.x).abs() < 1e-9, "x at t=0 should equal p1.x");
        assert!((r.y - p1.y).abs() < 1e-9, "y at t=0 should equal p1.y");
    }

    #[test]
    fn catmull_rom_passes_through_p2_at_t_one() {
        let p0 = Vec2::new(0.0, 0.0);
        let p1 = Vec2::new(1.0, 2.0);
        let p2 = Vec2::new(3.0, 5.0);
        let p3 = Vec2::new(4.0, 7.0);
        let r = catmull_rom(p0, p1, p2, p3, 1.0);
        assert!((r.x - p2.x).abs() < 1e-9, "x at t=1 should equal p2.x");
        assert!((r.y - p2.y).abs() < 1e-9, "y at t=1 should equal p2.y");
    }

    #[test]
    fn catmull_rom_smooths_collinear_points() {
        // 4 collinear points: curve should stay on the line at t=0.5
        let p0 = Vec2::new(0.0, 0.0);
        let p1 = Vec2::new(1.0, 1.0);
        let p2 = Vec2::new(2.0, 2.0);
        let p3 = Vec2::new(3.0, 3.0);
        let mid = catmull_rom(p0, p1, p2, p3, 0.5);
        // Midpoint of p1-p2 is (1.5, 1.5)
        assert!((mid.x - 1.5).abs() < 1e-9);
        assert!((mid.y - 1.5).abs() < 1e-9);
    }

    #[test]
    fn first_child_indices_returns_first_child_only() {
        let nodes = vec![
            Node {
                pos: Vec2::new(0.0, 0.0),
                parent: None,
            },
            Node {
                pos: Vec2::new(1.0, 0.0),
                parent: Some(0),
            },
            Node {
                pos: Vec2::new(2.0, 0.0),
                parent: Some(0),
            }, // also child of 0
            Node {
                pos: Vec2::new(3.0, 0.0),
                parent: Some(1),
            },
        ];
        let fc = first_child_indices(&nodes);
        assert_eq!(fc[0], Some(1)); // first child of root is node 1
        assert_eq!(fc[1], Some(3));
        assert_eq!(fc[2], None);
        assert_eq!(fc[3], None);
    }

    #[test]
    fn ellipse_cloud_samples_within_ellipse() {
        let mut rng = sca_rng(42);
        let pts = ellipse_cloud(0.0, 0.0, 10.0, 5.0, 50, &mut rng);
        for p in &pts {
            let inside = (p.x / 10.0).powi(2) + (p.y / 5.0).powi(2);
            assert!(inside <= 1.0, "point ({}, {}) outside ellipse", p.x, p.y);
        }
    }
}
