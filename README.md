# bonsai-cli

Procedurally generated ASCII bonsai trees for your terminal.

Each run grows a unique tree from a seed using an L-system algorithm, renders
it with ANSI truecolor, and displays a daily nature fact. The tree grows
visibly on startup and gently rustles in the breeze while you watch.

---

## Quick start

```bash
cargo run
```

Or install from source:

```bash
cargo install --path .
bonsai-cli
```

---

## CLI options

| Flag | Default | Description |
|------|---------|-------------|
| `--mode <MODE>` | `standard` | Colour palette — see [Modes](#modes) |
| `--seed <u64>` | current time | Reproducible tree — same seed, same tree |
| `--static-mode` | off | Print one frame to stdout, no TUI, no animation |
| `--theme <THEME>` | `bonsai` | Visual theme (`bonsai` is the only built-in for now) |
| `--color <DEPTH>` | `auto` | Colour depth override — see [Colour depth](#colour-depth) |
| `--export <FILE>` | — | Write plain ASCII (no colour) to a file and exit |
| `--export-ansi <FILE>` | — | Write ANSI-coloured output to a file and exit |
| `--help` | — | Print help |
| `--version` | — | Print version |

---

## Modes

Select with `--mode <name>` or cycle live with `m` in the TUI.

| Mode | Palette | Notes |
|------|---------|-------|
| `standard` | Multi-tone greens, golden trunk | Default — works year-round |
| `blossom` | Hot pink, deep pink, lavender | Sakura / spring cherry |
| `autumn` | Crimson, orange, gold, saddle brown | Warm thinning canopy |
| `winter` | Powder blue, ice white, grey trunk | Bare, frosted look |
| `season` | Auto | Picks based on the current calendar month |

`season` mapping (northern hemisphere):
- March–May → blossom
- June–August → standard
- September–November → autumn
- December–February → winter

---

## Interactive controls (TUI mode)

Press `?` inside the app to show the overlay. All keys work immediately
without Enter.

| Key | Action |
|-----|--------|
| `r` | New tree — picks a fresh random seed and replays growth |
| `m` | Cycle colour mode (Standard → Blossom → Autumn → Winter → Season) |
| `g` | Replay the growth animation from the beginning |
| `s` | Toggle the info panel (tree expands to fill the freed space) |
| `?` | Toggle this help overlay |
| `q` / `Esc` / `Ctrl+C` | Quit |

---

## Colour depth

`--color auto` detects support from the `COLORTERM` and `TERM` environment
variables. Override when detection is wrong:

| Value | Effect |
|-------|--------|
| `auto` | Detect from `$COLORTERM` / `$TERM` |
| `true` | Force 24-bit truecolor |
| `256` | Force xterm 256-colour palette |
| `16` | 16-colour fallback (currently maps to 256) |
| `none` | Plain ASCII — no colour codes at all |

---

## Static mode and export

`--static-mode` renders a single frame to stdout without entering the
alternate screen. Useful for piping or previewing in scripts:

```bash
bonsai-cli --static-mode --seed 42 --mode autumn
bonsai-cli --static-mode --color none   # plain ASCII, no escape codes
```

`--export` and `--export-ansi` write to a file and exit without opening the
TUI. The seed, mode, and colour flags all apply:

```bash
bonsai-cli --export tree.txt                   # plain ASCII
bonsai-cli --export-ansi tree.ans              # with ANSI colour codes
bonsai-cli --seed 42 --mode blossom --export spring.txt
```

---

## Reproducible trees

Every tree is fully determined by its seed. Use `--seed` to save and share
specific trees:

```bash
bonsai-cli --seed 1234567890
bonsai-cli --seed 1234567890 --mode blossom   # same shape, different colours
```

The default seed is the current Unix timestamp in seconds, so each run
produces a unique tree.

---

## Building from source

Requires Rust stable (see `rust-toolchain.toml`):

```bash
git clone <repo>
cd bonsai-cli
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

## Planned

- Particle animations: falling autumn leaves, sakura petal drift, snowfall
- More themes: Japanese temple, monstera, zen garden
- Moon phase in the info panel
- `cargo install bonsai-cli` via crates.io

---

## License

MIT — see [LICENSE](LICENSE).
