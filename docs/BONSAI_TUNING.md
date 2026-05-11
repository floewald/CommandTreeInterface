# Bonsai tuning guide

The `--theme bonsai` renderer is built on the **Space Colonization Algorithm**
(Runions et al., 2007). Branches grow toward attractor points; the resulting
tree is rendered with thick lines + particle leaves.

All tuning lives in **one place**: the `StyleConfig::for_style` match in
[`src/themes/bonsai.rs`](../src/themes/bonsai.rs) (around lines 130–230).

## Quick workflow

1. Edit a parameter in `StyleConfig::for_style`
2. `cargo run -- --theme bonsai --static-mode --seed 42`
   *(static mode prints once and exits — fastest feedback loop)*
3. Try multiple seeds to see range: `--seed 1`, `--seed 2`, etc.
4. When happy, run `cargo test` to confirm nothing broke

For live tuning with the TUI: `cargo run -- --theme bonsai`, then press `r`
to reseed, `v` to cycle styles.

## Parameters cheat sheet

Each style has 11 dials. Group them by what they control.

### A. Where the canopy is — `attractor_clouds: Vec<(cx, cy, rx, ry, n)>`

A list of elliptical clouds of attractor points. Branches grow toward them.

| Field | Meaning | Typical range |
|-------|---------|---------------|
| `cx`, `cy` | Cloud centre in cells (cx ≈ width/2 for symmetric trees) | depends on screen |
| `rx`, `ry` | Half-width and half-height of the ellipse | `w*0.15..0.4`, `h*0.15..0.30` |
| `n` | How many attractor points to scatter inside | `40..120` |

**To make canopy denser**: more points (`n`) or smaller cloud (`rx`, `ry` smaller)
**To make canopy wider**: bigger `rx`
**To add a cascade arm**: append a second cloud below+offset:
```rust
(cx + w*0.22, pot_top - h*0.15, w*0.13, h*0.18, 30),
```
**To make windswept**: shift `cx` off-centre (`cx + w*0.18`)

### B. How branches grow — `sca: ScaParams`

| Field | Meaning | Typical |
|-------|---------|---------|
| `influence_radius` | How far an attractor can "see" branch tips | `8..12` |
| `kill_distance` | When tip is this close to attractor, attractor dies | `1.5..3.0` |
| `growth_step` | Length of each new branch segment | `1.2..2.0` |
| `gravity` | Per-iteration downward bias on growth direction | `0.0..0.3` |
| `max_iterations` | Safety cap; usually unreached | `150..300` |

**To make branches longer between forks**: larger `growth_step`
**To make tips reach attractors faster** (sparser branching): larger `kill_distance`
**To add droop**: increase `gravity` (Cascade uses 0.20)
**To increase branching at every step**: larger `influence_radius`
(more attractors influence each tip → more vote vectors → more child nodes)

### C. The pre-trunk — `trunk_top_y` + `trunk_segments`

SCA can't reach the canopy from a single root one influence-radius away, so we
hand it a starting trunk that goes straight up from the pot to just below the
canopy. Then SCA branches from there.

| Field | Meaning |
|-------|---------|
| `trunk_top_y` | Y-coord where pre-trunk ends (smaller = taller trunk reaching higher) |
| `trunk_segments` | How many nodes the trunk is split into (more = SCA branches at more heights) |

**To make trunk shorter**: increase `trunk_top_y` (e.g. `h * 0.75`)
**To make trunk taller**: decrease `trunk_top_y` (e.g. `h * 0.50`)
**To allow side branches lower on the trunk**: more `trunk_segments` (4–6)

### D. Branch thickness — `trunk_width_scale`

Branch thickness in cells = `log2(subtree_size) × trunk_width_scale`, clamped to `[1, 4]`.

| Value | Effect |
|-------|--------|
| `0.4` | All branches thin, trunk maxes out at 2 chars |
| `0.5` | Default — trunk ~3, branches mostly 1–2 |
| `0.7` | Thick trunk (4), prominent secondaries |
| `1.0+` | Everything saturates at 4 (clipped) |

### E. Branch character softening — module constants in `bonsai.rs`

Two file-level constants near `draw_smooth_segment` control how branches blend
visually:

| Constant | Default | Effect |
|----------|---------|--------|
| `SOFTEN_PCT` | `30` | Percent of branch cells replaced with a random softener char (no direction). Higher = blurrier branches that hide elbow joins between segments. |
| `SOFTENER_CHARS` | `['~', ';', ':', '=']` | The pool of softener characters. |

**To make branches sharper / more "stick"**: lower `SOFTEN_PCT` to 10–15
**To make branches more textured / blurry**: raise to 40–50
**To change the texture style**: edit `SOFTENER_CHARS` (e.g. add `'.'` for sparser texture, use `['*', '+']` for a different aesthetic)

Branch geometry is also smoothed via Catmull-Rom splines (each parent→child
edge is sampled along a curve, not drawn as a straight line). This is wired
in `draw_smooth_segment` and isn't a tunable knob, but is what removes the
visible "elbows" you'd see with straight Bresenham lines.

### F. Foliage — leaf particles

Each branch tip spawns particles that walk for a few steps with gravity, dropping
random leaf chars at each position.

| Field | Meaning | Typical |
|-------|---------|---------|
| `leaves_per_tip` | Particles per tip | `3..8` |
| `leaf_walk_steps` | How many steps each particle takes | `4..8` |
| `leaf_gravity` | Per-step downward acceleration on particles | `0.1..0.4` |

**To make foliage denser**: more `leaves_per_tip` or longer `leaf_walk_steps`
**To make foliage hang lower**: increase `leaf_gravity`
**To make foliage tighter to branches**: shorter `leaf_walk_steps`

## Common adjustments

### "Too much brown showing"
The branches are visible because the foliage doesn't cover them. Two fixes:
- Increase `leaves_per_tip` (5 → 7) — denser leaf cloud per tip
- Decrease attractor `n` — fewer branches to cover

### "Trunk too thick"
- Lower `trunk_width_scale` (0.5 → 0.4)
- The thickness clamp is `[1, 4]`; to lower the cap edit `thickness_for` in `bonsai.rs:262`

### "Branches all look the same"
- Increase `gravity` slightly (0.05 → 0.10) — adds organic bend
- More `attractor_clouds` of varied sizes — more tip locations

### "Tree is too tall / hits the top"
- Increase `trunk_top_y` (e.g. `h * 0.55` → `h * 0.65`)
- Move `cy` of the canopy ellipse downward (smaller cy → higher; larger → lower)

### "Cascade branch goes off-screen"
The cascade cluster's `cy` is `pot_top - h * 0.15` (just above the pot). If branches
overshoot:
- Make the cluster smaller (`ry` smaller)
- Move the cluster up (subtract more from `pot_top`)
- Reduce `growth_step` for cascade so steps are smaller

### "I want a totally new style"
Add a new `Style` enum variant in `src/cli.rs`, then add a match arm in
`StyleConfig::for_style`. The whole shape comes from `attractor_clouds`.

## Reading list

- Original SCA paper: *Runions, Lane, Prusinkiewicz (2007), "Modeling Trees with a Space Colonization Algorithm"* — 8 pages, very approachable
- The pybonsai source (`tree.py`, `draw.py`) for comparison: a different algorithm that also produces nice ASCII bonsai

## Files

- `src/sca.rs` — generic Space Colonization Algorithm (vectors, growth loop, ellipse sampling)
- `src/themes/bonsai.rs` — bonsai-specific config + rendering
  - `StyleConfig::for_style` — **the tuning knobs**
  - `SOFTEN_PCT` / `SOFTENER_CHARS` — character blending (top of rendering section)
  - `thickness_for` — branch width formula
  - `direction_char` — base character picked per tangent
  - `draw_smooth_segment` — Catmull-Rom curve sampler with softening
  - `spawn_leaf_particles` — leaf walk + gravity
- `src/sca.rs` — generic SCA + Catmull-Rom helpers (`catmull_rom`, `catmull_rom_tangent`, `first_child_indices`)
