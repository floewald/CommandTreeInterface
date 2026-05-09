# bonsai-cli — Progress Log

Running record of what was tried, what failed, what was learned. Each entry = honest account of the work.

---

## Format

```
### [Issue ID] — [Title]
**Status:** Not Started | In Progress | Blocked | Done
**Started:** YYYY-MM-DD
**Completed:** YYYY-MM-DD

#### Approach
What we planned to do.

#### Attempts & Failures
What we tried. What broke. Error messages. Dead ends.
Failure is data — log it without shame.

#### Solution
What finally worked. Why.

#### Learned
Non-obvious insight worth keeping.
```

---

## Iteration 0 — Scaffold & First Pixel

### B-001 — Init cargo project with workspace structure
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- Fresh `git init` + `cargo init --name bonsai-cli` in project root
- `Cargo.toml` with edition 2021, MIT license, description
- `rust-toolchain.toml` pinning stable
- `.gitignore` (cargo default + .DS_Store)
- MIT `LICENSE`

#### Attempts & Failures
- `cargo init` generates `edition = "2024"` by default — changed to `2021` (more stable, widely supported toolchain)

#### Solution
Scaffold compiles, `cargo test` passes 1 test (scaffold_compiles). `color.rs` extracted early so B-002 tests have a clean home.

#### Learned
Extract modules early even if empty — lets you write tests for them before implementation exists. The module declaration in `main.rs` forces you to create the file, giving you a clean RED test failure.

---

### B-002 — Hardcoded ASCII tree with ANSI colors
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- `src/color.rs`: `ansi_fg(r,g,b)`, `ansi_reset()`, `Palette` struct with leaf/trunk shade vecs
- `src/tree.rs`: `render(width, height) -> String` builds full scene
- `crossterm::terminal::size()` for responsive centering
- Leaf chars (`&`, `@`, `%`, `#`, `:`, `;`, `=`) get 4 rotating green shades
- Trunk/branch chars (`|`, `/`, `\`) get brown shades
- No external deps, raw stdout only
- Manual test in iTerm2 + Terminal.app

#### Attempts & Failures
- First format string in `build_info_panel` had 10 arguments, 9 `{}` placeholders → compile error `argument never used`. Root cause: miscounted while writing. Fixed by removing one redundant `ansi_reset()` call (next format arg sets a new color anyway, reset is implicit).

#### Solution
`color.rs` holds pure color logic + `Palette` struct. `tree.rs` holds `render()` and all scene-building fns. `visible_width()` strips ANSI codes for correct centering math. Tests run in-process (no terminal needed) — `render(80, 24)` is fully testable.

#### Learned
ANSI escape codes make string length unreliable. Always strip escapes before measuring width for layout math. Writing `visible_width()` as a pure fn made it trivially testable and naturally reusable.

---

### B-003 — Add clap for CLI argument parsing
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- `clap = { version = "4", features = ["derive"] }` + derive-style `Args` struct in `src/cli.rs`
- `ValueEnum` for `Mode` and `Theme` — clap handles validation + `--help` generation automatically
- Flag renamed `--static-mode` (clap reserves `--static` as a keyword in some contexts)
- Wire to `main.rs` — parse and print config for now

#### Attempts & Failures
- Planned flag name `--static` but clap field names map from snake_case — used `static_mode: bool` → CLI flag becomes `--static-mode`. This is acceptable; aligns with the rename decision from Q-005.

#### Solution
9 tests cover all modes, defaults, static flag, seed parsing including u64::MAX, and invalid mode rejection. `try_parse_from` used for error case testing (doesn't exit process, returns Result).

#### Learned
`ValueEnum` is the right clap tool for enums with a fixed set of valid strings. It auto-generates the error message listing valid choices when the user passes an invalid value. `parse_from` panics on error (good for happy-path tests); `try_parse_from` returns `Result` (required for error-case tests).

---

## Iteration 1 — Procedural Tree Generation

### B-010 — L-system core engine
**Status:** Done
**Completed:** 2026-05-09

#### Approach
`LSystem` struct with `HashMap<char, Vec<WeightedRule>>`. `expand()` calls `step()` n times. `pick_rule()` does weighted random selection via `rand::RngExt::random::<f64>()`.

#### Attempts & Failures
- `rand` upgraded to 0.10 — `Rng::gen::<f64>()` removed, replaced with `RngExt::random::<f64>()`. Import is `use rand::RngExt` not `use rand::Rng`. Breaking change not obvious from docs.

#### Solution
8 tests passing including: classic algae L-system, stochastic determinism (same seed = same output), zero-weight rule never fires.

#### Learned
`rand` 0.10 uses a new trait `RngExt` for `.random::<T>()` replacing the old `.gen::<T>()`. When upgrading deps, compiler error `no method named 'gen' found` is the signal. Check `RngExt` import.

---

### B-011 / B-012 / B-013 / B-014 — Bonsai rules + turtle + character selection + seed
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- `turtle.rs`: `interpret(lstring, w, h, cfg) -> Grid`. Bresenham rasterization per F segment. `CellKind: Trunk | Branch | Leaf`. Stack for `[`/`]`.
- `tree.rs`: replaced hardcoded art with `bonsai_lsystem().expand(5, rng)` + `interpret()`. `scatter_leaves()` sprays leaf chars in radius-3 clusters. `branch_char_from_neighbors()` selects char by 8-way neighbor analysis.
- `step_len = tree_height * 0.85 / (iterations * 3)` — grid-proportional.

#### Attempts & Failures
**Critical bug:** `F→FF` expansion rule + 5 iterations → trunk has 2^5=32 F steps × 1.8px = 57px. Test grid is 18 rows. Entire tree exits top of grid; only bare trunk visible. Two tests failed: `render_output_contains_leaf_chars` and `different_seeds_produce_different_output`.

**Root cause:** Exponential F expansion makes tree size uncontrollable. F→FF is the standard L-system textbook approach but incompatible with bounded grids without careful step_len scaling.

**Fix:** Remove `F→FF` rule entirely. F stays as F (identity). Step_len calculated from grid proportions: `(height * 0.85) / max_path_depth`. Max path depth estimated as `iterations * 3` (each X rule has ~3 F chars).

#### Solution
40 tests passing. Tree fits in any grid size. Same seed = same tree (verified by test).

#### Learned
**L-system + bounded grids:** Textbook L-systems with `F→FF` grow exponentially and assume infinite canvas. For terminal rendering, either: (a) remove F expansion, control length via step_len, OR (b) compute step_len as `target_height / (2^iterations)`. Option (a) is simpler and more controllable.

**8-neighbor char selection:** The `branch_char_from_neighbors()` approach is simpler than storing angle in each cell. Works well for post-processing. Limitation: isolated dots get `'.'` which is visible — acceptable for now, improve in Iter 3.

---

---

## Iteration 2 — Color Engine & Modes

### B-020 / B-022 / B-023 / B-024 / B-025 — Palette data structure + all mode palettes
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- Added `Palette::blossom()`, `Palette::autumn()`, `Palette::winter()` constructors to `color.rs`
- Added `Palette::for_month(month: u8)` factory: 3–5=blossom, 6–8=standard, 9–11=autumn, 12/1/2=winter
- Added `palette_for_mode(mode: &Mode) -> Palette` dispatcher in `tree.rs`
- Updated `render()` signature to accept `mode: Mode`
- Tests verify each palette's color characteristics (pink dominance in blossom, warmth in autumn, low saturation in winter trunk, season month→palette mapping)

#### Attempts & Failures
None — straightforward struct additions. Palette color tests written first, then constructors filled in to match the behavioral spec.

#### Solution
22 new tests (color.rs + tree.rs). All 62 tests passing. Each mode flag (`--mode blossom`, `--mode autumn`, etc.) wires through to distinct palettes.

#### Learned
Testing palette color "characteristics" (is R high? is saturation low?) rather than exact RGB values makes the tests more resilient — you can tweak hues without breaking tests. Testing that `for_month(4).leaves == blossom().leaves` is the right level of specificity for season dispatch.

---

### B-021 — Terminal capability detection & fallback
**Status:** Done (partial — 256-color rendering deferred to Iter 3)
**Completed:** 2026-05-09

#### Approach
- Added `ColorDepth` enum (`True`, `C256`, `Off`) to `color.rs`
- `detect_color_depth()` checks `COLORTERM`, `TERM_PROGRAM`, `TERM` env vars in priority order
- `rgb_to_256(r, g, b)` maps RGB to xterm 256-color cube index (16–231) via threshold lookup
- Added `--color <auto|true|256|16|none>` flag to CLI (`ColorMode` enum in `cli.rs`)
- `render()` now accepts `ColorDepth`; `ColorDepth::Off` strips all ANSI codes via `strip_ansi_codes()`
- Main resolves `ColorMode::Auto` → `detect_color_depth()` at startup

#### Attempts & Failures
- `#[allow(clippy::needless_range_loop)]` must go on the function, not the loop statement inside it — statements don't accept item-level attributes.

#### Solution
`--color none` produces plain ASCII (useful for scripts, export, CI). `--color auto` detects terminal. Full 256-color fallback rendering (threading depth through `ansi_fg` calls) deferred: ratatui handles this natively in Iter 3, so reinventing it now would be waste.

#### Learned
Binary crates flag `pub fn` as dead code if never called from non-test code. `#[allow(dead_code)]` is the right suppression when the function is infrastructure (ready for use, not yet wired). A short comment explaining _why_ it's staged prevents future confusion.

---

### B-026 — Season auto-detection
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- `current_month() -> u8` in `tree.rs` — Unix timestamp → day-of-year → month (1–12)
- `Palette::for_month()` in `color.rs` encapsulates season logic
- `Mode::Season` in `palette_for_mode()` calls `for_month(current_month())`

#### Attempts & Failures
None.

#### Solution
Season mode picks correct palette from system date. Tests use fixed months (4=spring, 7=summer, 10=autumn, 1=winter) to avoid date-dependent test flakiness.

#### Learned
Never call `SystemTime::now()` inside tests you want to be deterministic. Inject the month as a parameter to the core logic and only call the time source at the top of the call stack.

---

---

## Iteration 3 — TUI Framework & Layout

### B-030 / B-031 / B-032 / B-033 / B-034 — ratatui TUI + layout + info panel + facts
**Status:** Done (B-035 config file deferred)
**Completed:** 2026-05-09

#### Approach
- Added `ratatui = "0.29"` dep. Cargo resolves two crossterm versions: ratatui uses 0.28.1, our static-mode path keeps 0.29.0. They live in separate code paths — no conflict.
- `src/tui.rs`: terminal setup (raw mode + alternate screen), 200ms tick event loop, `q`/Ctrl+C exit, teardown via `LeaveAlternateScreen`.
- `src/ui.rs`: `draw(frame, seed, mode)` — builds `Text<'static>` by converting the Grid to ratatui `Span`s (each cell is one Span with `Color::Rgb`). Layout: vertical split — tree area fills remaining height, info panel fixed at 4 lines.
- `src/tree.rs`: extracted `compute_leaf_overlay`, `branch_char_from_neighbors`, `day_and_month_today`, `nature_fact_today`, `palette_for_mode` as `pub` so `ui.rs` can share the same logic without duplication.
- `main.rs`: branches on `--static-mode`. Static → raw ANSI stdout (existing `render()`). Default → `tui::run()` with alternate screen.
- Nature facts expanded from 12 to 40 seasonally-themed entries.

#### Attempts & Failures
- `crossterm v0.28.1` vs `v0.29.0` two-version concern: solved by using `ratatui::crossterm::*` re-export in tui.rs, keeping `crossterm::terminal::size` in the static path. The two versions live at different call sites, no type mixing.
- `Span<'static>` lifetime: owned `String` content gives `Cow::Owned` → `'static` lifetime. `&'static str` from `nature_fact_today()` gives `Cow::Borrowed` → `'static`. Both work without explicit lifetime annotations.

#### Solution
63 tests passing, clippy clean. Two render paths:
- `cargo run -- --static-mode` → raw ANSI (scripts, pipes, `--color none`)
- `cargo run` → ratatui TUI, alternate screen, `q` to quit

#### Learned
**ratatui Span lifetimes**: `Span<'static>` works for both owned Strings (via `Cow::Owned`) and `&'static str` (via `Cow::Borrowed`). The lifetime refers to the inner `Cow` borrow, not the Span itself. Build `Text<'static>` from a Vec of Lines, then pass to `Paragraph::new()` — ratatui renders it within the widget bounds automatically.

**Two-backend crossterm**: ratatui 0.29 pins crossterm 0.28.x. Cargo will compile both if your crate has an explicit 0.29 dep. Keep them in separate code paths (static vs TUI) and use `ratatui::crossterm::*` for all TUI-side crossterm usage — this avoids mismatched `Event` types at compile time.

**B-035 deferred**: TOML config file (`~/.config/bonsai-cli/config.toml`) deferred. The `--color`, `--mode`, `--seed` CLI flags provide equivalent per-run configuration. Config file will be useful when animations and default preferences are implemented in Iter 4–5.

---

---

## Iteration 4 — Animations (B-040 / B-041 / B-042)

### B-040 — Animation loop architecture
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- `App` struct (src/app.rs): owns seed, mode, tick counter, growth_step, phase (Growing | Idle), pre-computed lstrings.
- Tick rate: 100 ms. `tui.rs` event loop calls `app.on_tick()` after each frame.
- `on_tick()` advances growth_step every GROWTH_TICKS_PER_STEP (5 ticks = 0.5 s), transitions to Idle after MAX_ITER steps.
- `--static-mode` bypasses the TUI entirely — renders one frame to stdout.

#### Attempts & Failures
- Placing `App` in `tui.rs` and importing it from `ui.rs` caused a perceived circular import concern (tui→ui, ui→tui). Resolved by extracting `App` to `app.rs` — both `tui` and `ui` import from `app`, no cycle.

#### Learned
**Module extraction for shared state**: When two modules (event loop + renderer) both need the same state type, extracting that type to a third module is the cleanest solution. It makes the dependency graph a DAG: app ← tui, app ← ui. The alternative (passing the state as a primitive tuple) loses type safety.

---

### B-041 — Growth animation
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- Pre-compute lstrings for L-system iterations 1–5 in `App::new()`. Each expansion uses `StdRng::seed_from_u64(seed)` with a fresh rng per step — deterministic and independent.
- `ui.rs` calls `app.current_lstring()` to get the lstring for the current growth step.
- Grid interpretation + rendering is unchanged — same turtle code runs at each step with the same step_len calibrated for step 5. At earlier steps, the tree is physically smaller (fewer F moves). Visual effect: tree grows from a tiny sprout to full size over ~2.5 s.

#### Learned
**Why fresh rng per step works**: `expand(i, rng)` with `seed_from_u64(seed)` produces the same first `i` expansion steps regardless of the target iteration. So lstrings[2] is a natural extension of lstrings[1] — the growth feels continuous, not like a jump between unrelated trees.

---

### B-042 — Leaf rustle
**Status:** Done
**Completed:** 2026-05-09

#### Approach
- Scatter positions fixed (same seed → same overlay), only char selection drifts.
- Jitter formula: `(tick / 4 + row * 7 + col * 13) % LEAF_CHARS.len()`. Applied only in Idle phase — no rustle during growth.
- Dividing tick by 4 slows the shimmer to ~2.5 visible changes/sec.

#### Fix also included: Pot visibility bug
- Root cause: `tree_h = height` filled the full widget with the grid, leaving no room for the 4 pot + 2 ground lines — they overflowed and were clipped.
- Fix: `tree_h = height - POT_HEIGHT - GROUND_HEIGHT` reserves 6 rows at the bottom of the tree widget before computing the grid height.

#### Learned
**Stable positions, drifting chars**: Separating leaf scatter positions (computed once, fixed) from leaf character identity (jittered per tick) gives the best "alive without jittery" feel. If positions also changed, the canopy would look like it's being reshuffled every tick.

---

## Open Questions / Assumptions to Resolve

Track unresolved questions that could cause rework if wrong.

| ID | Question | Impact | Resolved? |
|----|----------|--------|-----------|
| Q-001 | Target terminal size? Fixed 80x24 or responsive? | Affects tree sizing in B-002 | **YES: Responsive. Resize support required.** |
| Q-002 | Should B-002 tree be exact reference art or placeholder? | Affects how much time to spend on it | **YES: Match pybonsai reference image aesthetic. Dark bg, multi-tone leaves, golden trunk, pot, info panel. Future themes: monstera, japanese temple etc.** |
| Q-003 | `cargo init` in project root or subdir? | Directory structure | **YES: Root dir. Go version later may get its own subdir.** |
| Q-004 | Git history: fresh repo or keep existing? | B-001 setup | **YES: Fresh git repo (reinit, clean history).** |
| Q-005 | `--no-animation` flag naming — what flag enables animation? | UX clarity | **RESOLVED: Rename to `--static`. Default = animated. `--static` = no animation. Double negatives confuse.** |

---

## Blocked Items

_none yet_

---

## Decisions Log

Record architectural + product decisions made during implementation. Prevents relitigating.

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-05-09 | Rust + ratatui stack | Single binary, truecolor, best TUI ecosystem |
| 2026-05-09 | Pipeline architecture, ECS-ready data | Testable now, migratable later |
| 2026-05-09 | L-system for tree generation | Biologically accurate, seed-controllable, well-studied |
| 2026-05-09 | RAPH development loop | Read→Architect→Program→Harden per issue |
| 2026-05-09 | `--static` not `--no-animation` | Double negatives confuse. Default = animated, `--static` opts out |
