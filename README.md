# terminal-cafe (tcafe)

Cosy ASCII art scenes for your terminal — procedurally generated, seed-reproducible,
and gently animated. A bonsai tree, a coffee mug, a bubble tea, a torii gate. Press
`?` to see controls.

> **Note:** the binary is currently named `bonsai-cli` while the rename to `tcafe`
> is in progress (B-120).

---

## Quick start

```bash
cargo run
```

Or install from source:

```bash
cargo install --path .
bonsai-cli          # will become: tcafe
```

---

## Themes

Select with `--theme <name>`. All themes support `--seed`, `--mode`, and the
interactive controls below.

| Theme | Description | Status |
|-------|-------------|--------|
| `bonsai` | Procedural ASCII bonsai tree, two algorithms (`sca` and `recursive`) | **Available** |
| `tree` | Generic L-system stochastic tree (the original engine) | **Available** |
| `monstera` | Tropical houseplant with large frontal leaves, aerial roots, curved stem | **Available** |
| `fuji` | Mt Fuji landscape with vermillion torii foreground, mode-aware sky | **Available** |
| `bubble-tea` | Tall glass, straw, floating tapioca pearls | Planned |
| `gingerbread` | Gingerbread house | Planned |
| `coffee` | Ceramic mug with rising steam animation | Planned |
| `cake` | Birthday cake, candle flame blows in the breeze | Planned |

If you run with **no arguments at all** (e.g. just `bonsai-cli`), the theme, style, and algorithm are chosen randomly from the available options (mode always defaults to standard). The moment you specify *any* of `--theme`, `--style`, or `--algorithm`, the remaining unspecified ones use static defaults (`bonsai`, `upright`, `sca`) instead of randomising. The random combo is reproducible via `--seed`.

---

## CLI options

| Flag | Default | Description |
|------|---------|-------------|
| `--theme <THEME>` | random when no flags set, else `bonsai` | Visual theme — see table above |
| `--mode <MODE>` | `standard` | Colour palette — see [Modes](#modes) |
| `--style <STYLE>` | random when no flags set, else `upright` | Tree silhouette (bonsai / tree only) |
| `--algorithm <ALGO>` | random when no flags set, else `sca` | Bonsai growth algorithm: `sca` or `recursive` (pybonsai-style) |
| `--seed <u64>` | current time | Reproducible output — same seed, same scene |
| `--static-mode` | off | Print one frame to stdout, no TUI, no animation |
| `--color <DEPTH>` | `auto` | Colour depth override — see [Colour depth](#colour-depth) |
| `--export <FILE>` | — | Write plain ASCII (no colour) to file and exit |
| `--export-ansi <FILE>` | — | Write ANSI-coloured output to file and exit |
| `--help` | — | Print help |
| `--version` | — | Print version |

---

## Modes

Select with `--mode <name>` or cycle live with `m` in the TUI.

| Mode | Palette | Notes |
|------|---------|-------|
| `standard` | Multi-tone greens, golden trunk | Default |
| `blossom` | Hot pink, deep pink, lavender | Sakura / spring |
| `autumn` | Crimson, orange, gold, brown | Warm thinning canopy |
| `winter` | Powder blue, ice white, grey trunk | Bare, frosted |
| `season` | Auto | Picks based on current calendar month |

`season` mapping (northern hemisphere):
- March–May → blossom
- June–August → standard
- September–November → autumn
- December–February → winter

---

## Bonsai styles

Select with `--style <name>` or cycle live with `v` in the TUI. Applies to `--theme bonsai` and `--theme tree`.

| Style | Silhouette |
|-------|-----------|
| `upright` | Tall, classic formal upright |
| `wide` | Short, broad spreading canopy |
| `cascade` | Trunk leans past the pot; recursive algorithm adds a dramatic sweeping arm |
| `windswept` | Swept asymmetrically to one side |

## Bonsai algorithms

`--theme bonsai` supports two underlying generation algorithms:

| Algorithm | What it does |
|-----------|--------------|
| `sca` (default) | Space Colonization — branches grow toward attractor clouds shaped per style. Catmull-Rom spline rendering. Curved organic branches. |
| `recursive` | Pybonsai-style top-down recursion. Bresenham line branches with width/length taper. Cascade style additionally draws a hand-crafted sweeping arm. |

Toggle live in the TUI with `a`.

---

## Interactive controls (TUI mode)

Press `?` inside the app to show the overlay.

| Key | Action |
|-----|--------|
| `r` | New scene — picks a fresh random seed and replays growth |
| `m` | Cycle colour mode (Standard → Blossom → Autumn → Winter → Season) |
| `v` | Cycle tree style (bonsai/tree — Upright → Wide → Cascade → Windswept) |
| `a` | Cycle bonsai algorithm (SCA → Recursive) |
| `g` | Replay the growth animation from the beginning |
| `s` | Toggle the info panel |
| `?` | Toggle this help overlay |
| `q` / `Esc` / `Ctrl+C` | Quit |

---

## Colour depth

`--color auto` detects from `$COLORTERM` / `$TERM` environment variables.

| Value | Effect |
|-------|--------|
| `auto` | Detect from environment |
| `true` | Force 24-bit truecolor |
| `256` | Force xterm 256-colour |
| `16` | 16-colour fallback |
| `none` | Plain ASCII — no colour codes at all |

---

## Static mode and export

```bash
bonsai-cli --static-mode --seed 42 --mode autumn
bonsai-cli --static-mode --color none          # plain ASCII, no escape codes
bonsai-cli --theme monstera                    # tropical houseplant scene
bonsai-cli --theme bonsai --style wide         # broad spreading bonsai
bonsai-cli --export tree.txt                   # write plain ASCII to file
bonsai-cli --export-ansi tree.ans              # write ANSI-coloured to file
bonsai-cli --seed 42 --mode blossom --export spring.txt
```

---

## Reproducible scenes

Every scene is fully determined by its seed:

```bash
bonsai-cli --seed 1234567890
bonsai-cli --seed 1234567890 --mode blossom   # same shape, different colours
```

---

## Building from source

Requires Rust stable (see `rust-toolchain.toml`):

```bash
git clone <repo>
cd terminal-cafe        # currently: CommandTreeInterface
cargo build --release
./target/release/bonsai-cli
```

Run the test suite:

```bash
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

---

## For developers

If you're going to edit the code, start here:

- **[`docs/code_map.md`](docs/code_map.md)** — file-by-file overview and "where do I edit when I want to change X" lookup. Read this first.
- **[`docs/bonsai_tuning.md`](docs/bonsai_tuning.md)** — every per-style knob in the bonsai renderer, with typical ranges and "common adjustments" recipes.
- **[`docs/technical.md`](docs/technical.md)** — the *why*: L-systems, turtle graphics, the theme trait, ECS vs pipeline. Conceptual background.
- **[`docs/backlog.md`](docs/backlog.md)** — what's planned, what's blocked.
- **[`docs/progress.md`](docs/progress.md)** — historical log of attempts.

---

## License

MIT — see [LICENSE](LICENSE).
