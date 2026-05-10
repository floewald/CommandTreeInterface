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
| `bonsai` | Procedural ASCII bonsai tree — the original | **Available** |
| `monstera` | Tropical houseplant, wide spreading leaves | **Available** |
| `temple` | Japanese pagoda, tiers build bottom-to-top | Planned (Iter 8) |
| `torii` | Vermillion shrine gate with optional sakura | Planned (Iter 8) |
| `bubble-tea` | Tall glass, straw, floating tapioca pearls | Planned (Iter 9) |
| `fuji` | Mount Fuji silhouette with cherry blossoms | Planned (Iter 9) |
| `gingerbread` | Gingerbread house, auto-selects in December | Planned (Iter 9) |
| `coffee` | Ceramic mug with rising steam animation | Planned (Iter 10) |
| `cake` | Birthday cake, candle flame blows in the breeze | Planned (Iter 10) |

---

## CLI options

| Flag | Default | Description |
|------|---------|-------------|
| `--theme <THEME>` | `bonsai` | Visual theme — see table above |
| `--mode <MODE>` | `standard` | Colour palette — see [Modes](#modes) |
| `--style <STYLE>` | `upright` | Tree silhouette (bonsai only) — see [Styles](#bonsai-styles) |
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

Select with `--style <name>` or cycle live with `v` in the TUI. Only applies to `--theme bonsai`.

| Style | Angle | Silhouette |
|-------|-------|-----------|
| `upright` | 25° | Tall, classic formal upright — default |
| `wide` | 45° | Short, broad spreading canopy |
| `cascade` | 25° | Trunk leans past the pot rim |
| `windswept` | 20° | Swept asymmetrically to one side |

---

## Interactive controls (TUI mode)

Press `?` inside the app to show the overlay.

| Key | Action |
|-----|--------|
| `r` | New scene — picks a fresh random seed and replays growth |
| `m` | Cycle colour mode (Standard → Blossom → Autumn → Winter → Season) |
| `v` | Cycle tree style (bonsai only — Upright → Wide → Cascade → Windswept) |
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

## License

MIT — see [LICENSE](LICENSE).
