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
