# terminal-cafe

Fifteen animated pixel art scenes for your terminal. Watch petals drift into
a bonsai tray, wait out the rain at a café, or warm up by a cabin fire.

![Fifteen terminal renders, starting with a flowering bonsai, a snowy cabin with an open fire and Mount Fuji](docs/pixel-preview.png)

[Browse the photo references](docs/photo-references.md) · [Watch Sakura and Winter Cabin in motion](docs/sakura-cabin.gif)

## Quick start

Run from the repository with Rust stable installed.

```bash
cargo run --release
cargo run --release -- --theme sakura --seed 42
cargo run --release -- --theme winter-cabin --seed 42
```

Press **←** or **→** to browse, **m** for another palette, **s** for a full
view, **?** for the controls and current seed, and **q** to quit.

To install the current binary locally, run `cargo install --path .`.
The first four rows of the gallery use `--seed 42` and the default palette.
The bottom row uses these settings.

```bash
bonsai-cli --theme bonsai --style wide --mode blossom --seed 42
bonsai-cli --theme monstera --seed 11
bonsai-cli --theme tree --mode autumn --seed 43
```

Each preview is a 100 × 28 terminal frame rendered with `--static-mode --color true`.
Pixel art uses the foreground and background of the Unicode upper half-block
(`▀`) to draw two pixels per character. An 80 × 24 terminal gives you an
80 × 48 canvas with the info panel hidden. Use a monospace font with
continuous block characters and a terminal with truecolour for the best result.

Press **p** or start with `--ascii` for character art. Bonsai, Tree, Fuji
and Monstera have their original text drawings. The other scenes map
brightness to characters. Switching keeps the seed and settings.

---

## Themes

Use `--theme <name>` to open a scene. This table follows the gallery from
left to right. Every scene supports `--seed` and `--mode`.

| Theme | Scene |
|-------|-------|
| `sakura` | Pink blossoms, a winding trunk, mossy rocks and a shallow blue tray |
| `winter-cabin` | A stone fireplace, a blanket on the chair and snowy pines beyond a peaked window |
| `fuji` | Mount Fuji, a vermilion torii gate and rippling reflections |
| `rainy-cafe` | A steaming cup beside rain-streaked glass and distant streetlights |
| `summer-meadows` | Butterflies above the wildflowers on a path to a farmhouse |
| `lantern-alley` | A red umbrella, swaying paper lanterns and a cat asleep outside a sushi shop |
| `seaside-cottage` | Gulls over turquoise water and laundry drying on a clifftop |
| `enchanted-forest` | A mossy cascade with fireflies and glowing mushrooms |
| `rooftop-stargazing` | A telescope, a hillside town and the arch of the Milky Way |
| `last-tram` | A green and cream tram approaching a seaside platform at sunset |
| `forgotten-shrine` | Petals drifting over stone steps beside a stream |
| `sky-islands` | A windmill, waterfalls and an airship above the clouds |
| `bonsai` | Procedural bonsai with four silhouettes and two growth algorithms |
| `monstera` | Split leaves catching the sunlight beside a window |
| `tree` | A spreading oak on a Tuscan hillside at sunset |

With `--theme`, `--style` and `--algorithm` all omitted, the seed picks a
combination. Specifying any one of these flags sets the others to their
defaults (`bonsai`, `upright`, `sca`). The palette defaults to `standard`.
Include the theme with the seed to keep the same scene as the collection grows.

---

## CLI options

| Flag | Default | Description |
|------|---------|-------------|
| `--theme <THEME>` | random when all three omitted, else `bonsai` | Visual theme — see table above |
| `--mode <MODE>` | `standard` | Colour palette — see [Modes](#modes) |
| `--style <STYLE>` | random when all three omitted, else `upright` | Tree silhouette (bonsai / tree only) |
| `--algorithm <ALGO>` | random when all three omitted, else `sca` | Choose `sca` or `recursive` for bonsai growth |
| `--seed <u64>` | current time | Reproduce a scene at the same size and settings |
| `--ascii` | off | Show character art |
| `--static-mode` | off | Print one frame to stdout, no TUI, no animation |
| `--color <DEPTH>` | `auto` | Colour depth override — see [Colour depth](#colour-depth) |
| `--export <FILE>` | — | Write plain-text art to a file and exit |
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
| `→` / `t` | Next theme, keeping the seed and palette |
| `←` / `T` | Previous theme, keeping the seed and palette |
| `p` | Switch between pixel art and ASCII |
| `r` | Pick a fresh seed for the current theme and replay the opening |
| `m` | Cycle colour mode (Standard → Blossom → Autumn → Winter → Season) |
| `v` | Cycle tree style (bonsai/tree — Upright → Wide → Cascade → Windswept) |
| `a` | Cycle bonsai algorithm (SCA → Recursive) |
| `g` | Replay growth or the opening fade |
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
