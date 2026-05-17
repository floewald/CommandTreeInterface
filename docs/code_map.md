# code map

Pragmatic developer reference: **where things live, what they do, where to edit when you want to change X**. Read this when you need to fix something fast.

For *why* the design is the way it is, see `technical.md`. For tuning numbers without reading code, see `bonsai_tuning.md`.

---

## the pipeline in one paragraph

CLI args → main builds a `Box<dyn Theme>` → either `tui::run` (animated loop) or `static_render::render` (one frame to stdout/file). Both ask the theme for a `Scene` (per-cell grid of chars + colors) plus a `Decoration` (pot art + ground rows). `ui.rs` (TUI) or `static_render.rs` (non-TUI) walks that data and produces ratatui spans or ANSI strings. Same theme, two renderers.

```
main.rs  →  theme: Box<dyn Theme>  →  tui or static_render
                                       │
                                       ├─ theme.generate(seed, w, h, mode, growth_step) → Scene
                                       ├─ theme.decoration() → pot + ground art
                                       └─ theme.ground_overlay(seed, mode, w) → autumn fallen leaves etc
```

---

## file by file

### top level (`src/`)

| file | what it owns |
|------|--------------|
| `main.rs` | CLI parse, random-when-omitted policy, dispatch to TUI or static path |
| `cli.rs` | All flags (`Args`), enums (`Mode`, `Theme`, `Style`, `Algorithm`, `ColorMode`) |
| `app.rs` | TUI state: seed, mode, style, algorithm, growth_step, animation phase. Key cycle methods (`cycle_mode`, `cycle_style`, `cycle_algorithm`, `regenerate`). |
| `tui.rs` | Ratatui event loop. Maps keys (`r m v a g s ?`) to `App` methods. |
| `ui.rs` | Builds ratatui spans from `Scene` + `Decoration`. The TUI's renderer. Algorithm dispatch for bonsai lives here. |
| `static_render.rs` | Same as `ui.rs` but for `--static-mode` / `--export`. Builds an ANSI String instead of widgets. |
| `theme.rs` | `Theme` trait, `Scene`, `SceneCell`, `Layer` enum, `Decoration` struct, `GroundCell` type alias. |
| `color.rs` | Palettes, ANSI escape helpers (`ansi_fg`, `ansi_reset`), color depth detection. |
| `moon.rs` | Algorithmic moon-phase calculation for the info panel. |
| `tree.rs` | **Legacy** L-system bonsai (pre-Theme-system). Kept for tests + `palette_for_mode`. Static path no longer routes through this. |
| `lsystem.rs` | Generic stochastic L-system implementation (used by `--theme tree` only). |
| `turtle.rs` | Turtle interpreter for L-system output (used by `--theme tree` only). |
| `sca.rs` | Space Colonization Algorithm + Catmull-Rom + curved trunk helpers. Used by SCA bonsai. |

### themes (`src/themes/`)

| file | what it owns |
|------|--------------|
| `mod.rs` | `ThemeRegistry`, re-exports of `*Theme` structs. |
| `bonsai.rs` | The big one. SCA bonsai (`generate_styled`), recursive bonsai (`generate_recursive`), all the rendering helpers (`draw_smooth_segment`, `draw_bresenham_recursive`, `spawn_leaf_cluster`, `draw_cascade_arm`), `StyleConfig` and `RecursiveCfg` per-style tuning. |
| `tree.rs` | `TreeTheme` (the original L-system bonsai, renamed). Uses turtle + lsystem. The four styles (`Upright/Wide/Cascade/Windswept`) configure step_len + angle_deg. |
| `monstera.rs` | Stalk + frontal-view leaves with sinus cuts, fenestrations, aerial roots, curved stem, leaf veins. No L-system, no SCA — its own custom renderer. |
| `fuji.rs` | Mt Fuji landscape. Concave mountain silhouette (taper exponent < 1), snow cap, sun/moon disc, vermillion torii foreground. |

---

## "I want to change X" — where to edit

### add a new theme
1. New file: `src/themes/yourtheme.rs` with a `pub struct YourTheme;` impl-ing `Theme`.
2. Register in `src/themes/mod.rs`: add `pub mod yourtheme;` and `pub use yourtheme::YourTheme;`, then `r.register(Box::new(YourTheme))` inside `ThemeRegistry::default`.
3. Add variant to `cli::Theme` enum in `src/cli.rs`.
4. Add match arm in `src/main.rs` (theme construction block).
5. Add a variant to the random theme list in `main.rs::random_theme`.

### tweak a bonsai style (silhouette, angles, density)
- SCA path: `src/themes/bonsai.rs` → `StyleConfig::for_style` (~line 158). All numbers per style live in one place.
- Recursive path: `src/themes/bonsai.rs` → `RecursiveCfg::for_style` (~line 240).

### the canopy looks wrong (too sparse, too dense, wrong shape)
- `attractor_clouds` in `StyleConfig::for_style` controls SCA canopy shape (ellipse position, radii, point count).
- `leaves_per_tip`, `leaf_radius`, `leaf_droop` control per-tip clusters.
- For recursive: `leaves_per_tip` is multiplied by the per-call `scale` parameter to `spawn_leaf_cluster_scaled`. Currently `0.85` at terminal tips.

### a branch character looks wrong
- SCA branches: `draw_smooth_segment` + `direction_char` (the 8-sector slope picker).
- Recursive branches: `draw_bresenham_recursive` + `direction_char_recursive` (uses `_` instead of `-` for horizontals).
- Softener chars (`~ ; : =`) are in `SOFTENER_CHARS` near the top of `bonsai.rs`.

### the trunk doesn't curve / curves wrong
- `cfg.trunk_curve` per style in `StyleConfig::for_style`.
- The curve math is in `src/sca.rs` → `curved_trunk`.

### leaves are floating / not on the ground (autumn)
- `BonsaiTheme::ground_overlay` in `src/themes/bonsai.rs`. Returns `Vec<GroundCell>` rendered by `ui.rs::ground_lines` / `static_render::render`.

### static mode / export doesn't honour `--style` or `--algorithm`
- The dispatch lives in `src/static_render.rs::build_scene`. If a future theme adds its own `generate_styled` variant, add a downcast there.

### add a CLI flag
- `src/cli.rs` — add a field to `Args`.
- `src/main.rs` — read it from `args`, pass it down through `tui::run` or `static_render::render`.
- If it needs to be live-toggleable: add it to `App` in `src/app.rs`, give it a `cycle_*` method, bind a key in `src/tui.rs::event_loop`, surface it in `src/ui.rs::draw_help_overlay`.

### change which mode/algorithm gets randomised when no args provided
- `src/main.rs` near the top. Currently: Mode always defaults to `Standard`; theme/style/algorithm randomise *only* when all three are unset.

### TUI key binding
- `src/tui.rs::event_loop` match arm.
- Update `src/ui.rs::draw_help_overlay` so the help popup lists it.

### the help overlay
- `src/ui.rs::draw_help_overlay`. Edit the `LINES` array.

---

## the two bonsai algorithms

| | `--algorithm sca` (default) | `--algorithm recursive` |
|--|----------------------------|--------------------------|
| Approach | Bottom-up: branches grow toward attractor clouds | Top-down: recursive binary-ish tree from trunk top |
| Branch geometry | Catmull-Rom curves through SCA nodes | Bresenham straight segments |
| Branch chars | `direction_char` (`-` for horizontal) | `direction_char_recursive` (`_` for horizontal — lighter) |
| Per-tip leaves | full `spawn_leaf_cluster` | `spawn_leaf_cluster_scaled(0.85)` — smaller |
| Style tuning | `StyleConfig` (attractor clouds) | `RecursiveCfg` (`num_layers`, `branch_angle`, `length_scale`, `theta_drift`) |
| Cascade arm | falls out of cascade attractor cluster | hand-drawn Bezier via `draw_cascade_arm` |
| Trunk | Catmull-Rom over `curved_trunk` output | Same (shared codepath) |

Both go through `Theme::decoration` for pot + ground, and through `ground_overlay` for autumn leaves.

---

## tests — where to look when something breaks

```bash
cargo test                          # all 170 tests
cargo test --lib themes::bonsai     # just bonsai tests
cargo test trunk_connects           # the "pipe test"
cargo test recursive_crown          # the bounds test
```

Notable invariants captured by tests:
- `trunk_connects_to_scene_bottom_for_all_styles` — bonsai trunk reaches the bottom row (no gap to the pot)
- `recursive_crown_stays_within_scene` — recursive canopy doesn't grow past row 0
- `recursive_styles_produce_different_scenes` — Upright/Wide/Cascade output differs
- `render_respects_bonsai_style` / `_algorithm` — static mode honours the flags
- `autumn_ground_overlay_has_cells` — autumn produces fallen leaves on ground rows

If you change rendering and these fail, the user-facing fix usually went wrong.

---

## the bare minimum to reproduce locally

```bash
cargo build --release            # ~15s first time, <1s incremental
cargo run -- --static-mode       # one frame to stdout
cargo run -- --theme bonsai      # TUI
cargo test                       # 170 tests, ~0.05s after first compile
cargo clippy -- -D warnings      # must pass for CI
cargo fmt --check                # must pass for CI
```
