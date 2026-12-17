# code map

Pragmatic developer reference: **where things live, what they do, where to edit when you want to change X**. Read this when you need to fix something fast.

For *why* the design is the way it is, see `technical.md`. For tuning numbers without reading code, see `bonsai_tuning.md`.

---

## the rendering pipeline

`main.rs` builds an `App` from the seed and CLI options. Both the TUI and
static exports call `render::lines` for the same styled rows. Static output
uses the final growth step with the animation clock at zero.

```
App → render::lines
      ├─ pixel::lines → Canvas → pairs of RGB rows → ▀ spans
      └─ ASCII → Scene + Decoration + ground_overlay → character spans
                         ↓
              ratatui TUI or static_render::render
```

Pixel art is the default. Plain exports, disabled colour and `--ascii` select
the ASCII renderer. Both renderers use `render::scene` for the bonsai and
L-system tree geometry. Fuji and Monstera have dedicated pixel drawings.

## file by file

### top level (`src/`)

| file | what it owns |
|------|--------------|
| `main.rs` | CLI parse, random-when-omitted policy, dispatch to TUI or static path |
| `cli.rs` | All flags (`Args`), enums (`Mode`, `Theme`, `Style`, `Algorithm`, `ColorMode`) |
| `app.rs` | TUI state: seed, mode, style, algorithm, growth_step, animation phase. Key cycle methods (`cycle_mode`, `cycle_style`, `cycle_algorithm`, `regenerate`). |
| `tui.rs` | Ratatui event loop. Maps keys (`p t r m v a g s ?`) to `App` methods. |
| `ui.rs` | Ratatui layout, info panel, help overlay and colour depth. |
| `render.rs` | Renderer choice, style and algorithm dispatch, ASCII scene rows and decorations. |
| `static_render.rs` | Encodes styled rows as ANSI or plain text for stdout and exports. |
| `theme.rs` | `Theme` trait, `Scene`, `SceneCell`, `Layer` enum, `Decoration` struct, `GroundCell` type alias. |
| `color.rs` | Palettes, ANSI escape helpers (`ansi_fg`, `ansi_reset`), color depth detection. |
| `moon.rs` | Algorithmic moon-phase calculation for the info panel. |
| `tree.rs` | **Legacy** L-system bonsai (pre-Theme-system). Kept for tests + `palette_for_mode`. Static path no longer routes through this. |
| `lsystem.rs` | Generic stochastic L-system implementation (used by `--theme tree` only). |
| `turtle.rs` | Turtle interpreter for L-system output (used by `--theme tree` only). |
| `sca.rs` | Space Colonization Algorithm + Catmull-Rom + curved trunk helpers. Used by SCA bonsai. |

### pixel art (`src/pixel/`)

| file | what it owns |
|------|--------------|
| `mod.rs` | RGB canvas with clipped drawing and half-block encoding. Canvas height is twice the terminal row count. |
| `fuji.rs` | Sky, mountain, torii, layered hills and animated lake reflections. |
| `plants.rs` | Night sky, sill, pots, shaded tree canopies and seasonal particles. |
| `monstera.rs` | Arched stems and split leaves, growing from the pot rim. |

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
4. Map the variant in `cli::Theme::definition` in `src/themes/mod.rs` and update `App::cycle_theme`. Random selection uses the CLI variants.
5. Route the pixel scene in `src/pixel/mod.rs`. For a tree theme, reuse the pot and night sky in `plants.rs`.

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
- For ASCII, check `BonsaiTheme::ground_overlay` in `src/themes/bonsai.rs` and `render::ground_lines`.
- For pixels, check the last pass of `paint_plant` in `src/pixel/plants.rs`.

### static mode / export doesn't honour `--style` or `--algorithm`
- Check `render::scene` for the shared dispatch and `main::make_app` for the initial settings.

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
- `src/ui.rs::draw_help_overlay`. Edit the `controls` array.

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

ASCII mode uses `Theme::decoration` for the pot and ground and `ground_overlay` for autumn leaves. Pixel mode shades the same branch and leaf layers in `pixel::plants`.

---

## tests — where to look when something breaks

```bash
cargo test                          # all tests
cargo test pixel::                  # pixel art and half-block encoding
cargo test themes::bonsai     # just bonsai tests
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
cargo test                       # all tests
cargo clippy --all-targets -- -D warnings      # must pass for CI
cargo fmt --check                # must pass for CI
```
