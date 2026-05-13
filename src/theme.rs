use crate::cli::Mode;
use crate::lsystem::LSystem;
use crate::turtle::{Grid, TurtleConfig};

// ---------------------------------------------------------------------------
// Scene — the output contract between a Theme and the renderer.
//
// ECS migration path (B-054): each non-None cell maps to an Entity with
// Position, Char, Color, and Layer components. A RenderSystem reads the
// entity store and writes to the output buffer. Migration = data reshape.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layer {
    Trunk,
    Branch,
    Leaf,
}

#[derive(Clone)]
pub struct SceneCell {
    /// Display character. For leaves this is the base; renderer may animate.
    pub ch: char,
    pub fg: (u8, u8, u8),
    pub layer: Layer,
    /// Position in `Theme::leaf_chars()` — used for rustle animation cycling.
    /// Zero for non-leaf cells.
    pub variant_idx: usize,
}

pub struct Scene {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<Option<SceneCell>>>,
}

impl Scene {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![vec![None; width]; height],
        }
    }

    pub fn set(&mut self, row: usize, col: usize, cell: SceneCell) {
        if row < self.height && col < self.width {
            self.cells[row][col] = Some(cell);
        }
    }
}

// ---------------------------------------------------------------------------
// Decoration — pot and ground below the tree.
// Owned by the theme so each theme controls its own visual identity.
// ---------------------------------------------------------------------------

pub struct Decoration {
    /// Lines of ASCII art for the pot/base, bottom-aligned under the tree.
    pub pot_lines: &'static [&'static str],
    pub pot_color: (u8, u8, u8),
    /// Characters tiled across ground rows.
    pub ground_chars: &'static [char],
    /// One RGB entry per ground row (top to bottom).
    pub ground_colors: &'static [(u8, u8, u8)],
}

// ---------------------------------------------------------------------------
// Animation — stub for B-043–046 particle effects (falling leaves, snow…).
// Concrete tick/apply API will be added when particle designs are finalised.
// Default impl returns empty vec so existing themes require no changes.
// ---------------------------------------------------------------------------

#[allow(dead_code)]
pub trait Animation: Send + Sync {
    fn name(&self) -> &str;
}

// ---------------------------------------------------------------------------
// Theme trait
// ---------------------------------------------------------------------------

pub trait Theme: Send + Sync {
    /// Support runtime downcasting (e.g. to access BonsaiTheme::generate_styled).
    fn as_any(&self) -> &dyn std::any::Any;

    fn name(&self) -> &str;

    // ------------------------------------------------------------------
    // Primary generation API (B-110)
    // ------------------------------------------------------------------

    /// Produce a fully styled Scene for the given terminal area and growth
    /// step. `growth_step` ranges 0 (seedling) to MAX_ITER-1 (full grown)
    /// and lets every theme implement its own progressive reveal.
    ///
    /// Default: composes the legacy lsystem/turtle/render_grid pipeline.
    /// Override in themes that do not use an L-system (e.g. geometric).
    fn generate(
        &self,
        seed: u64,
        width: usize,
        height: usize,
        mode: &Mode,
        growth_step: usize,
    ) -> Scene {
        use rand::{rngs::StdRng, SeedableRng};
        let mut rng = StdRng::seed_from_u64(seed);
        let sys = self.lsystem();
        let iterations = growth_step + 1;
        let lstring = sys.expand(iterations, &mut rng);
        let cfg = self.turtle_config(height);
        let grid = crate::turtle::interpret(&lstring, width, height, &cfg);
        self.render_grid(&grid, seed, mode)
    }

    // ------------------------------------------------------------------
    // Legacy L-system pipeline — used by the default generate() above.
    // Geometric themes that override generate() do not need to implement
    // these; they can leave them as stubs or omit them once the old
    // callers are updated.
    // ------------------------------------------------------------------

    /// The L-system used to generate this theme's tree structure.
    fn lsystem(&self) -> LSystem;

    /// Turtle configuration for a given tree height in terminal rows.
    fn turtle_config(&self, tree_height: usize) -> TurtleConfig;

    /// Characters cycled during leaf-rustle animation.
    fn leaf_chars(&self) -> &'static [char];

    /// Convert a turtle Grid into a fully styled Scene.
    /// `seed` is forwarded for scatter RNG determinism.
    fn render_grid(&self, grid: &Grid, seed: u64, mode: &Mode) -> Scene;

    // ------------------------------------------------------------------
    // Decoration and info panel
    // ------------------------------------------------------------------

    /// Pot, ground, and any other below-tree decoration.
    fn decoration(&self) -> Decoration;

    /// Rotating daily fact shown in the info panel.
    fn info_fact(&self) -> &'static str;

    /// Header text shown alongside the date in the info panel border.
    fn info_title(&self) -> &'static str;

    /// Mode-specific particle effects (falling leaves, snow, petals…).
    /// Returns empty by default; override in themes that support them.
    #[allow(dead_code, unused_variables)]
    fn animations(&self, mode: &Mode) -> Vec<Box<dyn Animation>> {
        vec![]
    }

    /// Cells to overlay on the ground rows. Each entry is
    /// `(row_within_ground, col, char, color)`. Used for autumn fallen
    /// leaves, snow drifts, etc. Default: empty (no overlay).
    #[allow(unused_variables)]
    fn ground_overlay(&self, seed: u64, mode: &Mode, width: usize) -> Vec<GroundCell> {
        vec![]
    }
}

/// One ground-overlay cell: `(row_within_ground, col, char, rgb)`.
pub type GroundCell = (usize, usize, char, (u8, u8, u8));
