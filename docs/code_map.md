# Code map

Start with [`src/pixel/mod.rs`](../src/pixel/mod.rs) to find a scene or
[`src/render.rs`](../src/render.rs) to trace how a frame reaches the terminal.
For the visual references, see [Photo references](photo-references.md).
For tree geometry, see [Bonsai tuning](bonsai_tuning.md). The
[technical notes](technical.md) cover the original L-system design.

## From CLI to terminal

`main.rs` builds an `App` from the CLI arguments. Both the TUI and static output
call `render::lines` for styled rows. Static output uses the last growth step
with the clock at tick zero. The TUI reserves three rows for the info panel
when it is visible and the terminal is at least 36 × 12. Press `s` to
compare the full-height view with a static render at the same terminal size.

```text
App → render::lines → Mode::resolved → Theme::artwork
    ├─ Pixel art         → pixel::lines → Canvas::lines       → ▀ spans
    ├─ Landscape ASCII   → pixel::lines → Canvas::ascii_lines → brightness glyphs
    └─ Classic ASCII     → Scene + Decoration + ground_overlay → character spans
                                ↓
                   ui::draw or static_render::render
```

- **Pixel art** is the default when colour is enabled. Each `▀` cell uses its
  foreground for the upper pixel and its background for the lower pixel.
- **ASCII** is selected by `--ascii`, disabled colour or a plain `--export`.
  The four classic themes have their own character drawings. Landscapes use
  the same canvas in both modes, mapping the average brightness of each
  vertical pair of pixels to a character in `Canvas::ascii_lines`.
- **Colour depth** is applied to the completed TUI buffer or to individual
  spans during static encoding. A plain export always disables colour.
  `--export-ansi` defaults to truecolour and honours explicit `--color` values.

## Find a scene

The `cli::Theme` enum defines the CLI names, aliases and browsing order.
Its `artwork()` method in [`src/pixel/mod.rs`](../src/pixel/mod.rs) maps each
variant to `Artwork::Classic` or `Artwork::Landscape`. `Artwork::info` supplies
the title and fact or caption for the info panel.

### Landscapes

Each file lives in `src/pixel/` and exports a `draw` function. Sakura uses the
landscape pipeline even though it depicts a bonsai.

| CLI theme | File | Scene |
|---|---|---|
| `last-tram` | `tram.rs` | Approaching tram and foreshortened tracks on the coast |
| `rainy-cafe` | `cafe.rs` | Coffee and steam beside a rainy window |
| `summer-meadows` | `meadows.rs` | Flower field and farmhouse |
| `lantern-alley` | `alley.rs` | Hanging lanterns, a walker, a pixel-lettered sushi sign and a sleeping cat |
| `seaside-cottage` | `seaside.rs` | Cliffside cottage and washing line |
| `enchanted-forest` | `forest.rs` | Mossy cascades, glowing mushrooms and fireflies |
| `winter-cabin` | `cabin.rs` | A stone fireplace and a snowy view through a peaked window |
| `rooftop-stargazing` | `rooftop.rs` | Telescope over a hillside town |
| `forgotten-shrine` | `shrine.rs` | Lantern-lined steps and a brook |
| `sky-islands` | `islands.rs` | Windmill, waterfalls and an airship |
| `sakura` | `sakura.rs` | Flowering bonsai in a shallow water tray |

### Classic themes

| CLI theme | Pixel drawing in `src/pixel/` | Character art and facts in `src/themes/` |
|---|---|---|
| `bonsai` | `plants.rs` shades the branch and leaf layers | `bonsai.rs` generates SCA and recursive trees |
| `tree` | `hillside.rs` draws a seeded oak with tapered limbs and sunlit foliage | `tree.rs` sets turtle parameters and scatters leaves |
| `monstera` | `monstera.rs` draws window light, a planter and leaves | `monstera.rs` draws veins, roots and the curved stem |
| `fuji` | `fuji.rs` draws the mountain, torii and lake reflections | `fuji.rs` draws the mountain, torii and sun or moon |

`render::tree_scene` supplies bonsai geometry in both renderers and the
ASCII tree geometry. The pixel oak projects each branch joint onto the canvas
before drawing the connecting limb, which keeps branches continuous on wide
screens. `pixel/plants.rs` also draws the night sky, wooden sill and pot for bonsai.
For ASCII, `theme.rs` defines the `Theme` trait, `Scene`, `SceneCell`, `Layer`,
`Decoration` and `GroundCell`. `themes/mod.rs` re-exports the four classic
theme structs and tests the CLI names and info panels.

## Add a landscape

1. Add a variant to `Theme` in `src/cli.rs`. Clap derives its kebab-case name.
   Use `#[value(alias = "…")]` for short forms. Random selection and
   `App::cycle_theme` both read `Theme::value_variants()`.
2. Create `src/pixel/your_scene.rs` with
   `pub(super) fn draw(c: &mut Canvas, seed: u64, mode: &Mode, tick: u64)`.
   Import `Canvas` from `super` and `Mode` from `crate::cli`. Use the seed
   for stable scenery and the tick for motion. Tick zero is the export frame.
3. Declare `mod your_scene;` in `src/pixel/mod.rs` and add a match arm in
   `Theme::artwork` returning `Landscape("TITLE", "Caption", your_scene::draw)`.
4. Check the scene with `cargo test pixel::` and preview both renderers with
   the same seed. Add the theme to the README and the table above.

[`src/pixel/canvas.rs`](../src/pixel/canvas.rs) provides clipped `set`, `get`,
`line`, `rect`, `oval`, `polygon`, `glow`, `gradient` and RGB mixing. Coordinates start at the upper
left. Shape endpoints are inclusive. `pixel::lines` gives all scenes except the procedural bonsai a working
canvas at least 64 × 36 pixels, limits the aspect ratio, applies the opening
fade to landscapes and calls `Canvas::fit` for nearest-neighbour scaling to the terminal.
The final canvas has two pixel rows per terminal row.

## Controls, timing and output

| File in `src/` | Where to edit |
|---|---|
| `cli.rs` | Arguments, valid values, aliases and seasonal month mapping |
| `main.rs` | `make_app` selects defaults, seed and export depth. `main` handles file writes and stdout. |
| `app.rs` | Animation state, growth steps, regeneration, theme and setting changes, `uses_pixels` |
| `tui.rs` | Terminal setup, key bindings, resize events and the 100 ms tick |
| `ui.rs` | Layout, info panel and `draw_help_overlay`, including flags for recreating the scene |
| `render.rs` | Renderer selection, tree dispatch, classic ASCII layout and idle leaf movement |
| `static_render.rs` | ANSI colour changes and plain-text encoding |
| `color.rs` | Automatic colour detection, 16- and 256-colour mapping, tree palettes |
| `moon.rs` | Moon phase in the info panel |
| `tree.rs` | Date helpers, palette selection and leaf scatter. The older `render` function remains for regression tests. |

`make_app` randomises theme, style and algorithm together only when all three
flags are absent. Mode defaults to `standard`. Use an explicit theme and seed
to keep a preview stable when adding or reordering variants.

`App::on_tick` advances the opening every five ticks. Bonsai, tree and
Monstera request a redraw at that interval. Fuji and landscapes request one
every tick. `t` or `→` moves forward and `T` or `←` moves back. Changing
themes preserves the seed and settings and restarts the opening.

## Bonsai tuning

Both algorithms live in `src/themes/bonsai.rs` and share the curved trunk
from `src/sca.rs`. The ASCII version of `tree` uses `src/lsystem.rs` and
`src/turtle.rs`.

| Change | `--algorithm sca` | `--algorithm recursive` |
|---|---|---|
| Silhouette | `StyleConfig::for_style` and its attractor clouds | `RecursiveCfg::for_style` sets depth, angle, scale and drift |
| Branches | `draw_smooth_segment` draws Catmull-Rom curves | `draw_bresenham_recursive` draws straight segments |
| ASCII glyphs | `direction_char` uses `-` for horizontal branches | `direction_char_recursive` uses `_` |
| Foliage | `spawn_leaf_cluster` | `spawn_leaf_cluster_scaled` with scale 0.85 at terminal tips |
| Cascade | Attractor cloud placement | `draw_cascade_arm` traces a Bézier curve |

For trunk curvature, start with `trunk_curve`. For leaf density and shape,
check `leaves_per_tip`, `leaf_radius` and `leaf_droop`. For autumn leaves on
the ground, follow `BonsaiTheme::ground_overlay` into `render::ground_lines`
in ASCII mode or inspect `paint_plant` in `src/pixel/plants.rs` for pixels.

## Reproduce and verify

```bash
cargo run -- --theme sky-islands --seed 42
cargo run -- --theme sky-islands --seed 42 --static-mode --color true
cargo run -- --theme sky-islands --seed 42 --static-mode --ascii --color none

cargo test pixel::          # canvas encoding, growth, seeds and viewport sizes
cargo test static_render::  # plain and ANSI output
cargo test themes::bonsai   # branch geometry and ground overlays
cargo test                  # full suite
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release
```
