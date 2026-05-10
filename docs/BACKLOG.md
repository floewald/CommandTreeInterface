# bonsai-cli — Development Backlog

## Development Loop

Each iteration follows a **RAPH loop** (Read → Architect → Program → Harden):

1. **Read** — Study the problem space. Read relevant algorithms, review prior art, understand constraints.
2. **Architect** — Design the solution. Data structures, interfaces, module boundaries. Sketch before code.
3. **Program** — Implement. TDD where sensible (red → green → refactor). Small commits.
4. **Harden** — Test edge cases, benchmark, document. Snapshot tests for visual output. Clippy clean.

Each iteration produces a **shippable increment** — the binary does something useful after every iteration, not just at the end.

---

## Iteration 0 — Scaffold & First Pixel

**Goal:** Cargo project compiles, renders a single hardcoded ASCII tree to the terminal with raw ANSI colors. No TUI framework yet. Prove the concept.

### Issues

- [x] **B-001** — Init cargo project with workspace structure ✓ 2026-05-09
  - `cargo init --name bonsai-cli`
  - Set up `src/main.rs`, `Cargo.toml` with metadata
  - Add LICENSE (MIT), `.gitignore`
  - Configure `rust-toolchain.toml` (stable)

- [x] **B-002** — Hardcoded ASCII tree output with ANSI colors ✓ 2026-05-09
  - Pybonsai-style aesthetic: multi-tone green leaves, golden trunk, pot, info panel
  - Raw `\x1b[38;2;r;g;bm` truecolor escape codes + crossterm for terminal size
  - Responsive centering, date + nature facts panel
  - 6 tests covering color output, leaf chars, reset codes, visible width stripping

- [x] **B-003** — Add `clap` for CLI argument parsing ✓ 2026-05-09
  - `--mode <standard|blossom|autumn|winter|season>`
  - `--seed <u64>` for reproducible trees
  - `--static-mode` flag (disables animation; default = animated)
  - `--theme <bonsai>` (only one for now)
  - 9 tests: defaults, all modes, static flag, seed, invalid mode rejection

**Deliverable:** `cargo run` prints a colored ASCII bonsai. Seed flag exists but doesn't affect output yet.

---

## Iteration 1 — Procedural Tree Generation (L-System)

**Goal:** Generate trees procedurally from a seed. Different seeds produce different trees. Foundation algorithm working.

### Issues

- [x] **B-010** — Implement L-system core engine ✓ 2026-05-09
  - `LSystem` struct, `WeightedRule`, stochastic `expand()` via seeded `StdRng`
  - 8 tests: algae example, passthrough, determinism, divergence, growth, zero-weight

- [x] **B-011** — Define bonsai-specific L-system rules ✓ 2026-05-09
  - X→F[+X][-X]FX (0.4), F[+X]FX (0.3), F[-X]FX (0.3)
  - F has no production rule — length controlled by TurtleConfig.step_len

- [x] **B-012** — Turtle graphics interpreter ✓ 2026-05-09
  - Bresenham line rasterization, bracket stack, Trunk/Branch/Leaf cell types
  - `interpret(lstring, width, height, cfg) -> Grid`
  - 7 tests covering draw, push/pop, out-of-bounds safety, leaf presence

- [x] **B-013** — Character selection for tree parts ✓ 2026-05-09
  - `branch_char_from_neighbors()` — 8-neighbor analysis → |, \, /, _
  - Leaf scatter: radius-3 spray with distance-weighted probability
  - Trunk chars: golden-yellow palette shades

- [x] **B-014** — Seed-based RNG integration ✓ 2026-05-09
  - `StdRng::seed_from_u64(seed)` — same seed → same tree always
  - Default: current Unix timestamp → unique tree each run
  - `--seed` CLI flag wired to `main.rs`
  - Tests: same-seed determinism, different-seed divergence
  - CLI `--seed` flag wired up

**Deliverable:** `cargo run --seed 42` renders a procedurally generated tree. Different seeds = different trees. Same seed = same tree.

---

## Iteration 2 — Color Engine & Modes

**Goal:** Multi-tone colored foliage. All five modes working with distinct palettes.

### Issues

- [x] **B-020** — Color palette data structure ✓ 2026-05-09
  - `struct Palette { name, leaf_colors: Vec<Color>, trunk_colors: Vec<Color>, ground_color, bg_color }`
  - `Color` supports RGB truecolor
  - Each leaf char gets random color from palette (seed-controlled)

- [x] **B-021** — Terminal capability detection & fallback ✓ 2026-05-09
  - Detect truecolor support (`COLORTERM=truecolor`)
  - Fallback: truecolor → 256-color → 16-color → no color
  - Map RGB to nearest 256-color using Euclidean distance in RGB space
  - Test flag: `--color <true|256|16|none>`

- [x] **B-022** — Implement Standard mode palette ✓ 2026-05-09
  - 4-5 green tones: `#2d5a1e`, `#3a7a2a`, `#4a9a3a`, `#6abf4a`, `#8fd46a`
  - Trunk browns: `#5c3d1e`, `#7a5230`, `#8b6914`
  - Leaves denser at branch tips

- [x] **B-023** — Implement Blossom mode palette ✓ 2026-05-09
  - Pink/magenta: `#ff69b4`, `#ff1493`, `#db7093`, `#fff0f5`
  - Mixed with green — ~40% blossoms, 60% green
  - White accent chars for petal scatter

- [x] **B-024** — Implement Autumn mode palette ✓ 2026-05-09
  - Gradient: red `#dc143c` → orange `#ff8c00` → yellow `#ffd700` → brown `#8b4513`
  - Leaf density reduced 30% vs standard (thinning canopy)
  - Fallen leaves on ground line

- [x] **B-025** — Implement Winter mode palette ✓ 2026-05-09
  - Bare branches (no/minimal leaves)
  - Snow accents: white chars on branches (`*`, `.`)
  - Ice blue: `#b0e0e6`, `#add8e6`
  - Ground: white snow chars

- [x] **B-026** — Implement Season auto-detection ✓ 2026-05-09
  - Read system date → determine hemisphere (configurable, default northern)
  - Mar-May → Blossom, Jun-Aug → Standard, Sep-Nov → Autumn, Dec-Feb → Winter
  - `--hemisphere <north|south>` flag

**Deliverable:** All modes render with rich multi-tone colors. `--mode season` picks based on date.

---

## Iteration 3 — TUI Framework & Layout

**Goal:** Migrate from raw stdout to `ratatui`. Add pot, ground, info panel. Proper layout.

### Issues

- [x] **B-030** — Integrate `ratatui` + `crossterm` ✓ 2026-05-09
  - Add deps, set up `Terminal`, `Frame` rendering loop
  - Alternate screen buffer (clean exit)
  - Handle `Ctrl+C` / `q` for graceful shutdown
  - Terminal resize detection

- [x] **B-031** — Scene layout system ✓ 2026-05-09
  - Vertical split: tree area (80%) + info panel (20% bottom)
  - Tree centered horizontally in its area
  - Pot centered below trunk
  - Ground line spans width

- [x] **B-032** — Pot ASCII art ✓ 2026-05-09
  - Classic bonsai pot shape:
    ```
    \______._./||\.________/
     \         ~          /
      \_________________ /
    ```
  - Multiple pot styles (flat, round, tall) — config selectable
  - Pot color: grey/white/terracotta

- [x] **B-033** — Info panel widget ✓ 2026-05-09
  - Date display: `DD/MM TODAY IN NATURE`
  - Nature fact: rotating from embedded database
  - Border: horizontal line separator
  - Styled with `ratatui` `Paragraph` + `Block`

- [x] **B-034** — Nature facts database ✓ 2026-05-09
  - Embed ~365 facts (one per day) as static data
  - Seasonal relevance (spring facts in spring, etc.)
  - Source: public domain nature almanacs
  - Format: `Vec<(month, day, fact_text)>`

- [ ] **B-035** — Config file support (TOML)
  - `~/.config/bonsai-cli/config.toml`
  - Settings: default mode, hemisphere, custom greeting, pot style
  - `--config` flag to specify alt path
  - Merge: CLI flags override config file

**Deliverable:** Full TUI app with tree + pot + info panel. Config file. Clean exit.

---

## Iteration 4 — Animations

**Goal:** Bring the tree to life. Leaf movement, growth animation, seasonal effects.

### Issues

- [x] **B-040** — Animation loop architecture ✓ 2026-05-09
  - Tick-based event loop (configurable FPS, default 10)
  - `enum Event { Tick, Key(KeyEvent), Resize(u16, u16) }`
  - Animation state machine: `Growing | Idle | Transitioning`
  - `--static-mode` skips to final state

- [x] **B-041** — Growth animation ✓ 2026-05-09
  - Tree grows from seed/sapling to full size over ~2.5 seconds
  - Progressive L-system expansion (show iteration 1, 2, 3... n)
  - Satisfying "watching it grow" feeling

- [x] **B-042** — Leaf rustle animation ✓ 2026-05-09
  - Idle state: leaf char index drifts via tick+position jitter
  - ~2.5 changes/sec at 100 ms ticks, spatially distributed
  - Subtle — branches stable, only leaf chars shimmer

- [ ] **B-043** — Falling leaves (autumn mode)
  - Particles: leaf chars detach and fall
  - Simple gravity + slight horizontal drift
  - Accumulate on ground line
  - Rate: 1-2 leaves per second

- [ ] **B-044** — Blossom petal drift
  - Similar to falling leaves but lighter, more horizontal
  - Petals drift sideways more than down
  - Occasional petal "burst" (3-5 at once)

- [ ] **B-045** — Snow animation (winter mode)
  - Snowflake chars (`.`, `*`, `+`) fall from top
  - Random horizontal drift
  - Accumulate on branches and ground
  - Layer buildup over time

- [ ] **B-046** — Seasonal transition animation
  - When mode = season and time crosses season boundary
  - Smooth color transition over ~30 seconds
  - Leaves change color gradually (green → yellow → orange → fall off)
  - Optional: triggered manually with `--transition` flag for demo

**Deliverable:** Living, breathing bonsai. Growth, idle movement, mode-specific particle effects.

---

## Iteration 5 — Theme System & Generator

**Goal:** Abstract bonsai into a theme. Build generator framework for future themes.

### Issues

- [x] **B-050** — Define `Theme` trait ✓ 2026-05-09
  ```rust
  trait Theme {
      fn name(&self) -> &str;
      fn generate(&self, seed: u64, size: (u16, u16)) -> Scene;
      fn palettes(&self) -> HashMap<Mode, Palette>;
      fn animations(&self) -> Vec<Box<dyn Animation>>;
      fn info_content(&self, date: NaiveDate) -> InfoPanel;
  }
  ```
  - `Scene` = grid of `Cell { char, color, layer }`
  - `Animation` trait for pluggable effects

- [x] **B-051** — Refactor bonsai into `BonsaiTheme` implementing `Theme` ✓ 2026-05-09
  - Extract all bonsai-specific logic from core
  - Core becomes theme-agnostic renderer
  - Verify zero visual regression (snapshot tests)

- [x] **B-052** — Theme registry & loading ✓ 2026-05-09
  - `ThemeRegistry` maps name → Theme impl
  - Built-in themes compiled in
  - Future: dynamic loading via TOML/Lua (not now, just leave the door open)

- [x] **B-053** — Scene generator framework ✓ 2026-05-09
  - Base tools: grid drawing primitives (line, rect, filled area, text)
  - Noise functions for natural variation (Perlin noise for terrain)
  - Character mapping: angle → char lookup tables
  - Reusable across themes

- [x] **B-054** — Design ECS-compatible data model ✓ 2026-05-09
  - Current `Scene` grid maps cleanly to future ECS:
    - Entity = each visual element (leaf, branch segment, snowflake)
    - Component = Position, Char, Color, Velocity, Lifetime
    - System = RenderSystem, PhysicsSystem, AnimationSystem
  - Document migration path in architecture doc
  - Don't implement ECS yet — design structs so migration is data-reshape, not rewrite

**Deliverable:** Theme trait defined. Bonsai is first theme. Generator framework ready for new themes.

---

## Iteration 6 — Polish, Distribution & Extras

**Goal:** Ship-ready. Homebrew, AUR, GitHub releases. Nice extras.

### Issues

- [x] **B-060** — Screenshot/export mode
  - `--export <path.txt>` — dump ASCII (no color) to file
  - `--export-ansi <path.ans>` — dump with ANSI codes
  - `--export-png <path.png>` — render to image (optional, via `image` crate)

- [x] **B-061** — Interactive controls
  - `r` = regenerate (new seed)
  - `m` = cycle modes
  - `t` = cycle themes
  - `s` = show/hide info panel
  - `g` = replay growth animation
  - `?` = help overlay

- [x] **B-062** — GitHub Actions CI pipeline
  - Matrix: `ubuntu-latest`, `macos-latest`, `windows-latest`
  - Steps: `fmt --check`, `clippy`, `test`, `build --release`
  - Cross-compilation via `cross` for ARM targets

- [x] **B-063** — Release automation
  - `cargo-dist` or `release-plz` config
  - Tag push → build matrix → GitHub Release with binaries
  - Homebrew formula auto-generated
  - `cargo install bonsai-cli` via crates.io publish

- [x] **B-064** — AUR package
  - PKGBUILD for Arch Linux
  - Binary and source variants

- [ ] **B-065** — README with GIF demo
  - Record terminal session with `vhs` (Charmbracelet tool)
  - GIF showing growth animation + mode switching
  - Installation instructions for all platforms
  - Badge: CI status, crates.io version, license

- [ ] **B-066** — Optional weather integration
  - `--weather` flag, fetches from wttr.in (no API key needed)
  - Display temp + condition in info panel
  - Influence mode: rainy → add rain animation, sunny → brighter palette

- [x] **B-067** — Moon phase display
  - Calculate from date (algorithmic, no API)
  - Small ASCII moon in info panel corner
  - Phase-appropriate emoji or ASCII art

**Deliverable:** Published on crates.io + homebrew. CI green. README with demo GIF.

---

---

## Iteration 7 — Tree Variety & Monstera

**Goal:** Tree style selector for bonsai (wide/cascade/windswept), Monstera as a
second L-system theme. Architecture refactor to unblock geometric themes.

### Issues

- [ ] **B-110** — Refactor `Theme::generate()` API
  - Replace `lsystem() + turtle_config() + render_grid()` with a single
    `generate(seed, width, height, mode, growth_step) -> Scene`
  - `growth_step` (0–4) lets every theme implement its own growth animation
  - Remove `App::precompute_lstrings()`; ui.rs calls `theme.generate()` each draw
  - BonsaiTheme handles L-system internally; geometric themes bypass it entirely
  - All existing tests must pass after refactor

- [ ] **B-111** — Bonsai tree styles
  - `--style <upright|wide|cascade|windswept>` CLI flag
  - TUI: `v` key cycles styles
  - `upright` (default, 25°, balanced) — current behaviour
  - `wide` (45°, symmetric branching) — short, broad spreading canopy
  - `cascade` (25°, initial angle shifted ≈ –45°) — trunk leans past pot rim
  - `windswept` (20°, left-branch suppressed) — swept asymmetrically
  - Same palette and pot for all styles; only silhouette changes

- [ ] **B-112** — Monstera theme
  - Still L-system based, but different rules: 50° angle, 3 iterations max
  - Leaf chars `O o ( )` — suggests split-leaf / hole pattern
  - Deep saturated tropical greens, glossy yellow-green highlights
  - Wide shallow ceramic planter decoration (no tall bonsai pot)
  - Tropical houseplant facts database (~40 entries)
  - Requires B-110 (uses `generate()` API)

**Deliverable:** `tcafe --style wide`, `tcafe --theme monstera`

---

## Iteration 8 — Japanese Themes

**Goal:** Two geometric themes that bypass the L-system entirely.
Both require B-110.

### Issues

- [ ] **B-113** — Japanese Temple theme
  - Pagoda silhouette: base → N ascending tiers → spire
  - Each roof tier: `╱──────╲` with flaring eaves; walls `║`; floor beams `═`
  - Colours: dark wood brown walls, near-black tile roofs, gold spire accent
  - Growth animation: tiers appear bottom-to-top (one per growth_step)
  - Japanese Buddhist / temple culture facts database
  - Decoration: stone steps and lantern base below the pagoda

- [ ] **B-114** — Torii Gate theme
  - Two `║` pillars + two horizontal beams (upper beam curves up at ends)
  - Vermillion red `rgb(192, 57, 43)` — the defining colour
  - Optional: small L-system sakura trees at the base (reuse BonsaiTheme internals)
  - Growth: gate snaps in immediately; sakura grows around it over growth steps
  - Shinto / shrine facts database
  - Decoration: gravel ground (`.` chars in grey), torii casts no pot

**Deliverable:** `tcafe --theme temple`, `tcafe --theme torii`

---

## Iteration 9 — Cosy Scenes (Static Geometric)

**Goal:** Three geometric themes that are visually complete without animation.
All require B-110. Rename binary from `bonsai-cli` → `tcafe` (B-120).

### Issues

- [ ] **B-120** — Rename project: `bonsai-cli` → `terminal-cafe` / binary `tcafe`
  - Cargo.toml: name, description, repository URL
  - README: new name, updated theme list, updated install instructions
  - GitHub repository rename: `CommandTreeInterface` → `terminal-cafe`
  - cli.rs binary name in clap command attribute
  - All `--theme` deliverables below use `tcafe`

- [ ] **B-121** — Bubble tea theme
  - Tall glass with wide straw, tapioca pearls at the base
  - Pearl chars: `○ ● ◦` in varied brown/cream tones; straw: `│` in coloured stripe
  - Tea body: amber/brown gradient fading upward to lighter foam
  - Optional: bubbles rising slowly up the straw (idle animation via variant_idx)
  - Info: tea culture / bubble tea origin facts (~30 entries)
  - Decoration: coaster below the glass (flat dark circles)

- [ ] **B-122** — Mount Fuji theme
  - Symmetric triangular silhouette, snow cap, optional cloud band mid-mountain
  - Growth animation: mountain appears bottom to top, snow cap last
  - Optional: cherry blossom trees at the base (reuse BonsaiTheme L-system,
    blossom mode palette) — these grow during final growth_step
  - Colours: near-black outline, white snow `rgb(240,245,255)`, slate blue sky
  - Info: Japanese geography / nature / Mount Fuji facts (~30 entries)
  - Decoration: torii silhouette at base (optional, small)

- [ ] **B-123** — Gingerbread theme
  - Gingerbread house silhouette: walls, roof with icing drips, door, windows
  - Warm brown `rgb(139,90,43)` walls, white icing `#FFFFFF` trim, candy accents
  - Seasonal flag: auto-selects in December (or `--mode season` for December mapping)
  - Growth animation: house builds left-to-right, icing drips appear last
  - Info: holiday / baking / Christmas tradition facts (~30 entries)
  - Decoration: snow-dusted ground (white `*` and `.` chars)

**Deliverable:** `tcafe --theme bubble-tea`, `tcafe --theme fuji`,
               `tcafe --theme gingerbread`

---

## Iteration 10 — Animated Cosy Scenes

**Goal:** Two themes where animation IS the main event — steam and flame.
Requires fleshed-out Animation trait (extend B-Animation stub from theme.rs)
and the `generate()` API from B-110.

### Issues

- [ ] **B-124** — Animation layer: scene-level particle effects
  - Extend `Animation` trait with `tick(scene: &mut Scene, tick: u64)`
  - Particles: a position + char variant that changes each tick
  - Built-in particle types: `Rising` (steam/bubbles), `Flicker` (flame)
  - `Rising`: chars drift upward one row every N ticks, new ones spawn at base
  - `Flicker`: char cycles through flame variants `▲ ∧ ^ ~` at ~3Hz
  - Theme's `animations()` method returns active particle systems
  - Renderer applies animations on top of the base Scene each draw

- [ ] **B-125** — Coffee mug theme
  - Ceramic mug with handle, coffee surface visible from above
  - Steam: 2–3 wavy rising columns of `~` `≈` `~` chars above the rim
  - Animation: steam chars shift upward each second, fade at top (variant_idx)
  - Colours: dark espresso brown, cream ceramic, warm grey steam
  - Info: coffee culture / espresso origin / café facts (~30 entries)
  - Decoration: saucer below the mug, spoon on the right

- [ ] **B-126** — Birthday cake theme
  - Multi-tiered cake with icing layers and a single lit candle
  - Candle flame: `▲` chars in yellow/orange, flickers between variants
  - Flame "leans" — wind direction biases which flame variant appears
    (idle animation uses tick + slight horizontal offset to simulate breeze)
  - Growth animation: tiers stack bottom to top; candle appears last; flame ignites
  - Colours: pastel cake layers, white icing, golden candle flame
  - Info: celebration / birthday / cake culture facts (~30 entries)
  - Decoration: plate below the cake, confetti scatter on ground

**Deliverable:** `tcafe --theme coffee`, `tcafe --theme cake`

---

## Future Backlog (Unprioritized)

- [ ] **B-100** — Mountain landscape / valley scene
- [ ] **B-101** — Zen garden theme (raked sand + stones)
- [ ] **B-102** — Go language port (parallel impl)
- [ ] **B-103** — Plugin system (Lua/WASM for custom themes)
- [ ] **B-104** — ECS migration (when animation complexity demands it)
- [ ] **B-105** — Network mode (share trees via URL/seed)
- [ ] **B-106** — Screensaver mode (cycle themes/seeds endlessly)
- [ ] **B-107** — Pomodoro timer integration (tree grows during focus session)
- [ ] **B-108** — Weather integration (wttr.in, no API key) — influences mode
- [ ] **B-109** — Sound integration (terminal bell patterns — experimental)
- [ ] **B-115** — Particle animations for bonsai: falling leaves (autumn),
                   petals (blossom), snow (winter), seasonal transitions

---

## Tracking

| Iteration | Status | Target |
|-----------|--------|--------|
| 0 — Scaffold | Done | Week 1 |
| 1 — L-System | Done | Week 2-3 |
| 2 — Colors | Done | Week 3-4 |
| 3 — TUI | Done (B-035 deferred) | Week 4-5 |
| 4 — Animations | B-040/041/042 done; B-043–046 deferred | Week 6-7 |
| 5 — Themes | Done | Week 8-9 |
| 6 — Polish | Done (B-066 deferred) | Week 10-11 |
| 7 — Tree Variety & Monstera | Not started | — |
| 8 — Japanese Themes | Not started | — |
| 9 — Cosy Scenes (static) | Not started | — |
| 10 — Animated Scenes | Not started | — |
