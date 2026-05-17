# bonsai-cli — Technical Design Document

## Purpose of This Document

This document explains the *why* behind every technical decision in bonsai-cli. It's written as a learning resource — not just what we're building, but the computer science, algorithms, and system design principles that make it work. If you understand this document, you understand more than most "vibe coders" ever will.

---

## Table of Contents

1. [Architecture: Pipeline vs ECS vs Monolith](#1-architecture)
2. [L-Systems: How Trees Grow from Rules](#2-l-systems)
3. [Turtle Graphics: Turning Symbols into Pictures](#3-turtle-graphics)
4. [Stochastic Generation: Controlled Randomness](#4-stochastic-generation)
5. [Color Theory in Terminals](#5-color-theory-in-terminals)
6. [Animation Architecture: Game Loop in a Terminal](#6-animation-architecture)
7. [The Theme Trait: Polymorphism in Practice](#7-the-theme-trait)
8. [ECS: Why We're Keeping the Door Open](#8-ecs)
9. [Terminal Rendering: How Characters Become Pictures](#9-terminal-rendering)
10. [Distribution: Getting Binaries to Users](#10-distribution)

---

## 1. Architecture

### What We're Building

A pipeline that flows: **Config → Generate → Color → Render → Display**.

```
User Input (CLI/Config)
        │
        v
┌───────────────┐
│  Config Layer  │  Merge CLI args + TOML file + defaults
└───────┬───────┘
        │ Settings { mode, seed, theme, ... }
        v
┌───────────────┐
│   Generator   │  L-system + turtle graphics → Scene grid
└───────┬───────┘
        │ Scene { cells: Vec<Vec<Cell>>, metadata }
        v
┌───────────────┐
│ Color Engine  │  Apply palette to cells based on type + RNG
└───────┬───────┘
        │ ColoredScene
        v
┌───────────────┐
│   Renderer    │  Map to ratatui widgets, compose layout
└───────┬───────┘
        │ Frame
        v
┌───────────────┐
│   Terminal    │  crossterm backend → actual pixels
└───────────────┘
```

### Why Pipeline?

**Data flows one direction.** Each stage has a clear input and output. You can test each stage in isolation:

- Test generator: does seed 42 produce the expected grid? (No terminal needed)
- Test color engine: does autumn palette produce the right RGB values? (No rendering needed)
- Test renderer: does this scene grid produce the expected widget tree? (No terminal needed)

This is called **separation of concerns** — each module has exactly one job. When you change the color algorithm, you don't touch the tree generator. When you add a new theme, you don't touch the renderer.

### Why Not Monolith?

A monolith puts everything in one file/module. Fast to write, impossible to test, painful to extend. When you add temple theme to a monolith, you're editing the same functions that render bonsai — one mistake breaks both.

### The Trade-off

Pipeline = more files, more types, more boilerplate. But each piece is simple, testable, replaceable. This is worth it when:
- Multiple people work on it (they won't step on each other)
- You'll add features over months (clear where new code goes)
- You want to learn software design (this is how production systems work)

### Comparison Table

| Property | Monolith | Pipeline | ECS |
|----------|----------|----------|-----|
| Setup complexity | Low | Medium | High |
| Testability | Poor | Excellent | Excellent |
| Extensibility | Poor | Good | Excellent |
| Performance | Fine | Fine | Best (cache-friendly) |
| Learning curve | None | Moderate | Steep |
| When to use | Prototype | Most apps | Many interacting entities |

---

## 2. L-Systems

### What Is an L-System?

An **L-system** (Lindenmayer system) is a formal grammar that rewrites strings. Invented by biologist Aristid Lindenmayer in 1968 to model plant growth. It's the most important algorithm in this project.

### How It Works

You start with an **axiom** (initial string) and apply **production rules** repeatedly.

**Example — Algae growth:**
```
Axiom:  A
Rule 1: A → AB
Rule 2: B → A

Iteration 0: A
Iteration 1: AB
Iteration 2: ABA
Iteration 3: ABAAB
Iteration 4: ABAABABA
```

Notice: this produces the Fibonacci sequence in string length (1, 2, 3, 5, 8...). L-systems are deeply connected to natural growth patterns.

### For Trees: Bracketed L-Systems

Tree-like structures need **branching**. We use brackets `[` and `]` to represent "save position, branch off, return to saved position."

**Simple tree:**
```
Axiom:  F
Rule:   F → FF+[+F-F-F]-[-F+F+F]

Symbols:
  F = draw forward
  + = turn right by angle
  - = turn left by angle
  [ = save position + angle (push to stack)
  ] = restore position + angle (pop from stack)
```

After 3-4 iterations, this produces something that looks remarkably like a tree. The bracket stack is what creates branching — every `[` starts a new branch, every `]` returns to the branch point.

### Why L-Systems for Bonsai?

1. **Biologically accurate** — they model how real plants grow (cell division)
2. **Compact** — a few rules produce infinite complexity
3. **Seed-controllable** — with stochastic rules, different RNG seeds produce different trees from the same rules
4. **Tunable** — change angle = change tree shape. Change iteration count = change tree size. Change rules = change species
5. **Well-studied** — 50+ years of research. "The Algorithmic Beauty of Plants" (Prusinkiewicz & Lindenmayer, 1990) is the definitive reference

### Our Bonsai Rules

```
Axiom: X
Rules:
  X → F[+X][-X]FX        (main branching)
  F → FF                   (trunk elongation)

Parameters:
  angle: 25° (base, randomized ±5°)
  iterations: 5-7 (based on desired size)
  char_length: 1 (each F = one character on screen)
```

The `X` symbol is a **non-drawing** symbol — it exists only to be rewritten and controls branching structure. `F` is the drawing symbol that produces visible trunk/branch characters.

### Stochastic Extension

Real trees aren't perfectly symmetric. We add randomness:

```
Rule: X → F[+X][-X]FX    (probability 0.33)
      X → F[+X]FX         (probability 0.33)  — skip left branch
      X → F[-X]FX         (probability 0.33)  — skip right branch
```

The RNG (seeded) picks which rule to apply each time. Same seed = same choices = same tree. Different seed = different tree.

### Computational Complexity

L-system string length grows exponentially: if each symbol maps to k symbols, after n iterations you have O(k^n) symbols. For our tree:
- 5 iterations ≈ 200-500 symbols → fine
- 7 iterations ≈ 2000-5000 symbols → fine
- 10 iterations ≈ 100,000+ symbols → still fine, but tree won't fit on screen

We cap at 7 iterations for bonsai. Terminal width is the real constraint (~80-200 chars).

---

## 3. Turtle Graphics

### What Is Turtle Graphics?

Imagine a turtle on a canvas holding a pen. You give it commands: "walk forward", "turn left 25 degrees", "lift pen", "put pen down." The path it walks draws the picture.

This is how we convert L-system strings into 2D positions.

### The Turtle State

```rust
struct Turtle {
    x: f64,           // position
    y: f64,
    angle: f64,        // heading in radians
    stack: Vec<(f64, f64, f64)>,  // saved states for branching
}
```

### Interpreting Symbols

```
F → move forward by step_length in current direction
    new_x = x + step_length * cos(angle)
    new_y = y + step_length * sin(angle)
    record line segment (x,y) → (new_x, new_y)

+ → angle += turn_angle
- → angle -= turn_angle
[ → stack.push((x, y, angle))
] → (x, y, angle) = stack.pop()
```

### From Floating-Point to Character Grid

The turtle walks in continuous 2D space (floating point). The terminal is a discrete character grid. We need to **rasterize** — convert continuous lines to grid cells.

**Bresenham's line algorithm** does this efficiently. Given two endpoints, it determines which grid cells the line passes through, using only integer arithmetic. Invented in 1962 for plotters, still used in every graphics system.

```
Line from (2.3, 1.7) to (5.8, 3.2)

Bresenham produces cells: (2,2), (3,2), (4,3), (5,3), (6,3)

Grid:
. . . . . . .
. . . . . X X
. . . X X . .
. . X . . . .
```

### Character Selection

The angle of each line segment determines which character to draw:

| Angle range | Character | Visual |
|-------------|-----------|--------|
| 67.5° - 112.5° | `\|` | Vertical trunk |
| 22.5° - 67.5° | `/` | Right-leaning branch |
| 112.5° - 157.5° | `\` | Left-leaning branch |
| 0° - 22.5° or 157.5° - 180° | `_` or `─` | Horizontal branch |

Leaf characters (`&`, `@`, `%`, `#`) are placed at branch tips — positions where the L-system string ends with `X` (terminal symbols that weren't expanded further).

---

## 4. Stochastic Generation

### Pseudorandom Number Generators (PRNG)

We use **deterministic** randomness. This sounds like a contradiction but is fundamental to procedural generation.

A PRNG takes a **seed** (a number) and produces a sequence of numbers that *appear* random but are completely determined by the seed. Same seed → same sequence → same tree.

```rust
use rand::rngs::StdRng;
use rand::SeedableRng;

let mut rng = StdRng::seed_from_u64(42);
// rng.gen::<f64>() always returns the same sequence for seed 42
```

### Why Deterministic Randomness Matters

1. **Reproducibility** — share a seed number, anyone can see the exact same tree
2. **Testing** — snapshot tests work because output is deterministic
3. **Debugging** — "bug happens with seed 7381" → always reproducible
4. **User experience** — "I love today's tree" → save the seed

### Where Randomness Enters

| What | How | Range |
|------|-----|-------|
| L-system rule selection | Weighted random choice | Which production rule to apply |
| Branch angle variation | `base_angle ± rng.gen_range(-5.0..5.0)` | ±5 degrees |
| Leaf density | `rng.gen::<f64>() < 0.7` | 70% chance each tip gets leaves |
| Leaf color shade | `palette.leaves[rng.gen_range(0..n)]` | Random shade from palette |
| Leaf character | `chars[rng.gen_range(0..chars.len())]` | Random from `&@%#*` |

### Default Seed Strategy

When no seed is provided:
```rust
let seed = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_secs();
```

This means: new tree every second. But you could also hash the date for "tree of the day":
```rust
let seed = hash(format!("{}", Local::now().format("%Y-%m-%d")));
```

Same tree all day, new tree tomorrow. Good for the "daily nature" vibe.

---

## 5. Color Theory in Terminals

### Terminal Color History

Terminals evolved through color capabilities:

1. **No color** — monochrome terminals (1970s)
2. **8 colors** — ANSI standard (1979): black, red, green, yellow, blue, magenta, cyan, white
3. **16 colors** — 8 + bright variants
4. **256 colors** — 6×6×6 color cube + 24 grayscale (xterm-256color, 1999)
5. **Truecolor** — 24-bit RGB, 16.7 million colors (2010s, now standard)

### ANSI Escape Codes

Colors in terminals work via **escape sequences** — special character sequences that the terminal interprets as formatting commands, not text.

```
\x1b[38;2;R;G;Bm    — set foreground color to RGB
\x1b[48;2;R;G;Bm    — set background color to RGB
\x1b[0m              — reset all formatting

Example: \x1b[38;2;58;154;58mHello\x1b[0m
         → "Hello" in forest green
```

`\x1b` = ESC character (hex 1B, decimal 27). `[` starts a CSI (Control Sequence Introducer). `38;2` = "set foreground, truecolor mode." Then R;G;B values. `m` = end of sequence.

### Why Multiple Shades Matter

A single-color tree looks flat and artificial. Real foliage has:
- **Light variation** — leaves at different angles catch different light
- **Depth cues** — darker = deeper in canopy, lighter = surface
- **Age variation** — new growth lighter, old growth darker

By randomly assigning 4-5 shades of green to leaf characters, we create visual depth with zero extra complexity. The human eye interprets shade variation as three-dimensionality.

### Palette Design Principles

**Standard (green):**
```
Dark interior    ████  #2d5a1e  (45, 90, 30)
Mid shadow       ████  #3a7a2a  (58, 122, 42)
Base green       ████  #4a9a3a  (74, 154, 58)
Highlight        ████  #6abf4a  (106, 191, 74)
Bright tip       ████  #8fd46a  (143, 212, 106)
```

These follow a **monochromatic color scheme** — same hue (green, ~120°), varying saturation and lightness. Looks natural because real leaves vary this way.

**Autumn (warm gradient):**
```
Deep red         ████  #8b0000
Crimson          ████  #dc143c
Orange           ████  #ff8c00
Gold             ████  #ffd700
Brown            ████  #8b4513
```

This is an **analogous color scheme** — hues adjacent on the color wheel (red → orange → yellow). Feels warm and cohesive.

### Color Fallback Algorithm

Not all terminals support truecolor. We detect capability and fall back:

```rust
fn detect_color_support() -> ColorDepth {
    if env::var("COLORTERM").map(|v| v == "truecolor" || v == "24bit").unwrap_or(false) {
        ColorDepth::TrueColor
    } else if env::var("TERM").map(|v| v.contains("256color")).unwrap_or(false) {
        ColorDepth::Color256
    } else {
        ColorDepth::Basic16
    }
}
```

To map truecolor to 256-color, we find the nearest color in the 256-color palette using **Euclidean distance** in RGB space:

```
distance = sqrt((r1-r2)² + (g1-g2)² + (b1-b2)²)
```

Pick the 256-color entry with smallest distance. Not perceptually perfect (human eyes are more sensitive to green) but good enough.

---

## 6. Animation Architecture

### The Game Loop

Every animated application — from AAA games to terminal UIs — runs a **game loop**:

```
loop {
    handle_input()       // keyboard, mouse, resize
    update_state(dt)     // physics, animation, timers
    render(state)        // draw current state to screen
    sleep(until_next_frame)
}
```

This is the fundamental pattern. In ratatui:

```rust
loop {
    // 1. Handle events (non-blocking)
    if crossterm::event::poll(tick_rate)? {
        match crossterm::event::read()? {
            Event::Key(key) => handle_key(key, &mut app),
            Event::Resize(w, h) => app.resize(w, h),
            _ => {}
        }
    }

    // 2. Update animation state
    app.tick();

    // 3. Render
    terminal.draw(|frame| ui::render(frame, &app))?;

    // 4. Check exit
    if app.should_quit { break; }
}
```

### Frame Rate Considerations

Games run at 60 FPS. We don't need that. Terminal rendering is expensive (full screen rewrite via escape codes) and our animations are slow/subtle.

- **10 FPS** (100ms tick) — enough for falling leaves, rustling
- **2 FPS** (500ms tick) — enough for growth animation
- **Idle: 1 FPS** — just check for input, minimal CPU

We use a variable tick rate: faster during animation, slower when idle.

### Animation as State Machines

Each animation is a state machine:

```
GrowthAnimation:
  Growing(step: usize, max_steps: usize)
    → on tick: step += 1, regenerate tree at L-system iteration = step * max_iter / max_steps
    → when step == max_steps: transition to Complete
  Complete
    → no more updates

LeafRustle:
  Active(timer: f64)
    → on tick: swap 2-3 random adjacent leaf chars
    → runs indefinitely

FallingLeaf:
  Falling(x: f64, y: f64, vx: f64, vy: f64)
    → on tick: x += vx, y += vy, vy += gravity
    → when y > ground_y: transition to Landed
  Landed(x: f64, y: f64)
    → stays on ground
```

### Particle Systems

Falling leaves, petals, and snow are **particle systems** — a classic computer graphics technique:

1. **Emitter** — spawns particles at a rate (e.g., 1 leaf/second from random canopy position)
2. **Particle** — has position, velocity, lifetime, character, color
3. **Physics** — simple each tick: `pos += vel`, `vel.y += gravity`, `vel.x += wind`
4. **Death** — particle removed when: lifetime expires, goes off screen, or hits ground

```rust
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    char: char,
    color: Color,
    lifetime: f64,
}

fn tick(p: &mut Particle, dt: f64, wind: f64, gravity: f64) {
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    p.vx += wind * dt;
    p.vy += gravity * dt;
    p.lifetime -= dt;
}
```

This is the exact same system used in games for fire, smoke, sparks, rain. Scale is different (we track ~50 particles, games track millions) but the math is identical.

### Why This Matters for ECS Later

Particles are the first sign that pipeline architecture gets strained. Each particle is an independent entity with position, velocity, appearance. If we add:
- Particles colliding with branches
- Birds that perch on branches
- Fireflies that orbit the tree

...then we have many entities interacting, and ECS becomes the natural fit. The pipeline handles "one tree, one pot, one panel" well. ECS handles "hundreds of things doing their own thing" well.

---

## 7. The Theme Trait

### What Is a Trait?

In Rust, a `trait` defines a contract — "any type implementing this trait must provide these methods." It's Rust's version of interfaces (Java/Go) or abstract classes (C++/Python).

```rust
trait Theme {
    fn name(&self) -> &str;
    fn generate(&self, seed: u64, size: (u16, u16)) -> Scene;
    fn palettes(&self) -> HashMap<Mode, Palette>;
    fn animations(&self) -> Vec<Box<dyn Animation>>;
    fn info_content(&self, date: NaiveDate) -> InfoPanel;
}
```

### Why a Trait and Not an Enum?

**Enum approach:**
```rust
enum Theme { Bonsai, Temple, Mountain }

fn generate(theme: &Theme, seed: u64) -> Scene {
    match theme {
        Theme::Bonsai => generate_bonsai(seed),
        Theme::Temple => generate_temple(seed),
        // Every new theme: add a variant + match arm
    }
}
```

**Trait approach:**
```rust
struct BonsaiTheme;
impl Theme for BonsaiTheme { ... }

struct TempleTheme;
impl Theme for TempleTheme { ... }

// New theme: add a new struct + impl. Touch ZERO existing code.
```

The trait approach follows the **Open-Closed Principle** — open for extension (add new themes), closed for modification (don't change existing code). This is one of the SOLID principles, and it's why large codebases use traits/interfaces everywhere.

### Dynamic Dispatch

```rust
fn run(theme: Box<dyn Theme>) {
    let scene = theme.generate(seed, size);
    // ...
}
```

`Box<dyn Theme>` is a **trait object** — a pointer to *any* type implementing `Theme`. The compiler doesn't know at compile time which theme it is. Method calls go through a **vtable** (virtual method table) — a lookup table of function pointers. This is called **dynamic dispatch**.

Cost: one pointer dereference per method call (~1 nanosecond). For our use case (called once per render, not in a tight loop): zero impact.

Alternative: **static dispatch** via generics (`fn run<T: Theme>(theme: T)`) — compiler generates specialized code per type, zero overhead, but binary gets bigger per theme. Either works here. We pick dynamic for simplicity.

---

## 8. ECS

### What Is ECS?

**Entity-Component-System** is an architecture pattern from game development:

- **Entity** — just an ID number (e.g., 42). No data, no behavior.
- **Component** — pure data attached to an entity. `Position(3, 7)`, `Color(green)`, `Velocity(0.1, 0.5)`.
- **System** — logic that operates on all entities with specific components. "For every entity with Position + Velocity: position += velocity."

```
Entity 1: [Position(5,3), Char('&'), LeafColor(green)]        → a leaf
Entity 2: [Position(5,4), Char('|'), TrunkColor(brown)]       → trunk segment
Entity 3: [Position(8,2), Char('*'), Velocity(0,-1), Snow]    → snowflake
```

```
RenderSystem:  query all (Position, Char, Color) → draw to grid
PhysicsSystem: query all (Position, Velocity) → pos += vel
SpawnSystem:   every N ticks → create new snow entity
DeathSystem:   query all (Position, Lifetime) → remove if expired
```

### Why We're NOT Using ECS Now

Our current entities are simple:
- ~200 leaf cells (static after generation)
- ~100 branch cells (static)
- ~10-50 particles (animated)
- 1 pot (static)
- 1 info panel (static)

ECS overhead (entity storage, component arrays, system scheduling) isn't justified for ~300 mostly-static things. Pipeline is simpler and sufficient.

### When to Migrate

Migrate when you find yourself writing:
- "For each thing that has position and velocity, do X" across multiple places
- Collision detection between different entity types
- Complex spawn/despawn logic
- Multiple independent animation systems that interact

Rough threshold: **when entity count > 500 or interaction patterns > 3 types**, ECS starts paying for itself.

### Migration Path

We design current structs to make migration smooth:

**Current (pipeline):**
```rust
struct Cell {
    char: char,
    color: Color,
    cell_type: CellType,  // Leaf, Branch, Trunk
}
struct Scene {
    grid: Vec<Vec<Option<Cell>>>,
    particles: Vec<Particle>,
}
```

**Future (ECS):**
```rust
// Cell → Entity + components
// grid position → Position component
// char → Renderable component
// cell_type → tag component (Leaf, Branch, etc.)
// particle fields → Position + Velocity + Renderable + Lifetime components
```

The data is the same. Reshape, don't rewrite. If we name our current fields to match future component names, migration is find-and-replace, not redesign.

### ECS Libraries in Rust

- **`bevy_ecs`** — most popular, from Bevy game engine. Can use standalone without the full engine
- **`hecs`** — minimal, zero-overhead, no dependencies
- **`legion`** — feature-rich, good docs

For a terminal app: `hecs` (lightweight). For maximum ecosystem: `bevy_ecs`.

---

## 9. Terminal Rendering

### How Terminal Output Works

When you `println!("Hello")`, your program writes bytes to **stdout**. The terminal emulator interprets those bytes:
- Printable chars → display at cursor position, advance cursor
- `\n` → move cursor to next line
- `\x1b[...m` → change color/style
- `\x1b[H` → move cursor to top-left
- `\x1b[2J` → clear screen

### Double Buffering

Naive approach: clear screen, redraw everything each frame. Problem: **screen flicker**. The user briefly sees a blank screen between frames.

Solution: **double buffering**. Keep two buffers:
1. **Front buffer** — what's currently displayed
2. **Back buffer** — what you're drawing next

When done drawing to back buffer, only send the **differences** to the terminal. If cell (5,3) didn't change, don't rewrite it.

`ratatui` does this automatically. It diffs the previous and current frame and emits minimal escape codes.

### Alternate Screen

When bonsai-cli starts, it enters the **alternate screen buffer** — a separate screen that doesn't affect your shell history. When you exit (`q` or Ctrl+C), it restores the original screen. This is why `vim`, `less`, and `htop` don't leave junk in your scrollback.

```rust
crossterm::terminal::enable_raw_mode()?;
crossterm::execute!(stdout, EnterAlternateScreen)?;

// ... run app ...

crossterm::execute!(stdout, LeaveAlternateScreen)?;
crossterm::terminal::disable_raw_mode()?;
```

**Raw mode** disables line buffering — keystrokes are sent immediately instead of waiting for Enter. Required for interactive TUI apps.

### Unicode and Terminal Width

Some characters are **double-width** in terminals (CJK characters, some emoji). A `全` takes 2 columns. If you're doing grid-based rendering, you must track character width, not just character count.

For ASCII art we stick to single-width ASCII chars, so this isn't a problem — but it's why we use `&@%#` instead of emoji for leaves. Emoji width is inconsistent across terminals.

---

## 10. Distribution

### Why Single Binary Matters

```
# Node.js tool
npm install -g some-tool    # downloads 200MB of node_modules
some-tool                    # hope your Node version is compatible

# Rust tool
curl -L https://releases.../bonsai-cli > /usr/local/bin/bonsai-cli
chmod +x bonsai-cli
bonsai-cli                   # just works. 3MB binary. no runtime.
```

Zero-dependency binaries eliminate an entire class of "works on my machine" bugs. The binary contains everything: the compiled code, the nature facts database, the color palettes. No node_modules, no Python venv, no DLL hell.

### Cross-Compilation

Rust compiles to native code. Different OS + CPU = different binary. We need:

| Target | Triple | Use |
|--------|--------|-----|
| macOS Intel | `x86_64-apple-darwin` | Older Macs |
| macOS ARM | `aarch64-apple-darwin` | M1/M2/M3 Macs |
| Linux Intel | `x86_64-unknown-linux-gnu` | Most Linux servers/desktops |
| Linux ARM | `aarch64-unknown-linux-gnu` | Raspberry Pi, cloud ARM |
| Windows | `x86_64-pc-windows-msvc` | Windows desktops |

The `cross` tool runs each target's compilation in a Docker container with the right toolchain. One CI pipeline → five binaries.

### cargo-dist

`cargo-dist` automates the entire release pipeline:
1. You push a git tag (`v0.1.0`)
2. GitHub Actions triggers
3. Builds binaries for all targets
4. Creates a GitHub Release with download links
5. Generates a Homebrew formula
6. Optionally publishes to crates.io

This is the gold standard for Rust CLI distribution. Set it up once, every release is automated.

### Homebrew

```ruby
# Auto-generated formula
class BonsaiCli < Formula
  desc "Procedurally generated ASCII bonsai trees for your terminal"
  homepage "https://github.com/user/bonsai-cli"
  url "https://github.com/user/bonsai-cli/releases/download/v0.1.0/bonsai-cli-x86_64-apple-darwin.tar.gz"
  sha256 "abc123..."

  def install
    bin.install "bonsai-cli"
  end
end
```

User experience: `brew install user/tap/bonsai-cli`. Done.

---

## Key Takeaways

1. **L-systems** turn simple rules into complex natural structures. This principle (simple rules → emergent complexity) appears everywhere in CS: cellular automata, fractals, neural networks.

2. **Separation of concerns** (pipeline architecture) makes code testable and extensible. Each module has one job.

3. **Deterministic randomness** (seeded PRNG) gives you controlled chaos — reproducible yet natural-looking output.

4. **Architecture decisions are trade-offs**, not right/wrong. Pipeline is right *for now*. ECS is right *when entity complexity grows*. Knowing when to switch is more valuable than picking the "best" pattern.

5. **Distribution is a feature.** The easiest code to install wins users. Single binary > package manager dependency chain.

6. **Game loop pattern** (input → update → render) applies to any interactive application, not just games.

7. **Design for migration, not for maybe.** We don't build ECS now, but we name our data so migration is a reshape. This is cheaper than either building ECS prematurely or ignoring it entirely.

---

## Further Reading

- *The Algorithmic Beauty of Plants* — Prusinkiewicz & Lindenmayer (1990) — the L-system bible
- *Game Programming Patterns* — Robert Nystrom (free online) — game loop, component pattern, state pattern
- *The Rust Programming Language* — official book (free online) — traits, ownership, lifetimes
- *ratatui documentation* — https://ratatui.rs — the TUI framework we use
- *Bevy ECS docs* — even if not using Bevy, their ECS explanation is the clearest
