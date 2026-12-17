# terminal-cafe

Animated pixel art for your terminal. Grow a bonsai, watch the light ripple
across the lake below Mount Fuji, or put a Monstera on the windowsill.

![Four terminal renders showing a flowering bonsai, Mount Fuji at sunset, a Monstera and an autumn tree](docs/pixel-preview.png)

## Quick start

Run from the repository with Rust stable installed.

```bash
cargo run --release
```

Press **t** for the next theme, **m** for another palette, **s** for a full
view, **?** for the controls and current seed, and **q** to quit.

To install the current binary locally, run `cargo install --path .`. The
four scenes in the preview use these settings, in reading order.

```bash
bonsai-cli --theme bonsai --style wide --mode blossom --seed 42
bonsai-cli --theme fuji --seed 42
bonsai-cli --theme monstera --seed 11
bonsai-cli --theme tree --mode autumn --seed 43
```

Each preview is a 100 × 28 terminal frame rendered with `--static-mode --color true`.
Pixel art uses the foreground and background of the Unicode upper half-block
(`▀`) to draw two pixels per character. An 80 × 24 terminal gives you an
80 × 48 canvas with the info panel hidden. Use a monospace font with
continuous block characters and a terminal with truecolour for the best result.

Press **p** or start with `--ascii` for the original character art. Switching
keeps the seed and settings. Each renderer composes the scene differently
to suit its grid.

---

## Themes

Select with `--theme <name>`. All themes support `--seed`, `--mode`, and the
interactive controls below.

| Theme | Description | Status |
|-------|-------------|--------|
| `bonsai` | Procedural bonsai tree, two algorithms (`sca` and `recursive`) | **Available** |
| `tree` | Stochastic L-system tree with seasonal foliage | **Available** |
| `monstera` | Tropical houseplant with broad, split leaves | **Available** |
| `fuji` | Mount Fuji, a vermilion torii gate and rippling reflections | **Available** |
| `bubble-tea` | Tall glass, straw, floating tapioca pearls | Planned |
| `gingerbread` | Gingerbread house | Planned |
| `coffee` | Ceramic mug with rising steam animation | Planned |
| `cake` | Birthday cake, candle flame blows in the breeze | Planned |

With `--theme`, `--style` and `--algorithm` all omitted, the seed picks a
combination. Specifying any one of these flags sets the others to their
defaults (`bonsai`, `upright`, `sca`). The palette defaults to `standard`.

---

## CLI options

| Flag | Default | Description |
|------|---------|-------------|
| `--theme <THEME>` | random when all three omitted, else `bonsai` | Visual theme — see table above |
| `--mode <MODE>` | `standard` | Colour palette — see [Modes](#modes) |
| `--style <STYLE>` | random when all three omitted, else `upright` | Tree silhouette (bonsai / tree only) |
| `--algorithm <ALGO>` | random when all three omitted, else `sca` | Choose `sca` or `recursive` for bonsai growth |
| `--seed <u64>` | current time | Reproduce a scene at the same size and settings |
| `--ascii` | off | Use the original character art instead of pixel art |
| `--static-mode` | off | Print one frame to stdout, no TUI, no animation |
| `--color <DEPTH>` | `auto` | Colour depth override — see [Colour depth](#colour-depth) |
| `--export <FILE>` | — | Write the original plain-text art to a file and exit |
| `--export-ansi <FILE>` | — | Save the selected renderer’s coloured output and exit |
| `--help` | — | Print help |
| `--version` | — | Print version |

---

## Modes

Select with `--mode <name>` or cycle live with `m` in the TUI.

| Mode | Palette | Notes |
|------|---------|-------|
| `standard` | Multi-tone greens, warm bark | Default |
| `blossom` | Pink and rose | Drifting petals in pixel tree scenes |
| `autumn` | Crimson, orange, gold, brown | Falling leaves in pixel tree scenes |
| `winter` | Powder blue and ice white | Frosted foliage and snow in pixel tree scenes |
| `season` | Auto | Picks based on current calendar month |

`season` follows the northern hemisphere calendar.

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
| `cascade` | Cascading branches with a sweeping arm in recursive mode |
| `windswept` | Swept asymmetrically to one side |

## Bonsai algorithms

Choose a growth algorithm with `--theme bonsai --algorithm <name>`.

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
| `t` | Next theme, keeping the seed and palette |
| `p` | Switch between pixel art and ASCII |
| `r` | New scene — picks a fresh random seed and replays growth |
| `m` | Cycle colour mode (Standard → Blossom → Autumn → Winter → Season) |
| `v` | Cycle tree style (bonsai/tree — Upright → Wide → Cascade → Windswept) |
| `a` | Cycle bonsai algorithm (SCA → Recursive) |
| `g` | Replay the growth animation from the beginning |
| `s` | Toggle the info panel |
| `?` | Show controls and the flags to recreate the scene |
| `q` / `Esc` / `Ctrl+C` | Quit |

---

## Colour depth

`--color auto` checks `COLORTERM`, `TERM_PROGRAM` and `TERM`. A nonempty
`NO_COLOR` selects plain text in auto mode. Explicit colour choices override it.

| Value | Effect |
|-------|--------|
| `auto` | Detect from environment |
| `true` | Force 24-bit truecolour |
| `256` | Force xterm 256-colour |
| `16` | 16-colour fallback |
| `none` | Plain character art without colour |

---

## Static mode and export

```bash
bonsai-cli --theme fuji --seed 42 --static-mode
bonsai-cli --theme bonsai --seed 42 --ascii --static-mode
bonsai-cli --theme fuji --seed 42 --export-ansi fuji.ans
bonsai-cli --theme bonsai --seed 42 --export tree.txt
```

`--export-ansi` defaults to truecolour. Pass `--color 256` or `--color 16`
for a smaller palette. `--export` and `--color none` always use character
art because the half-blocks need colour to show detail.

To revisit a scene, press `?` and reuse the flags shown below the controls.
Keep the same terminal dimensions and info panel setting. For a fixed palette
across months, use a named mode instead of `season`.

---

## Building from source

The project uses Rust stable, as specified in `rust-toolchain.toml`.

```bash
git clone https://github.com/floewald/CommandTreeInterface.git
cd CommandTreeInterface
cargo build --release
./target/release/bonsai-cli
```

The following checks cover tests, linting and formatting.

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

---

## For developers

- **[`docs/code_map.md`](docs/code_map.md)** — file-by-file overview and "where do I edit when I want to change X" lookup. Read this first.
- **[`docs/bonsai_tuning.md`](docs/bonsai_tuning.md)** — every per-style knob in the bonsai renderer, with typical ranges and "common adjustments" recipes.
- **[`docs/technical.md`](docs/technical.md)** — the *why*: L-systems, turtle graphics, the theme trait, ECS vs pipeline. Conceptual background.
- **[`docs/backlog.md`](docs/backlog.md)** — what's planned, what's blocked.
- **[`docs/progress.md`](docs/progress.md)** — historical log of attempts.

---

## License

MIT — see [LICENSE](LICENSE).
