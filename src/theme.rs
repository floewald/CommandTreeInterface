use crate::cli::Mode;
use crate::lsystem::LSystem;
use crate::turtle::{Grid, TurtleConfig};

// ---------------------------------------------------------------------------
// Scene — the output contract between a Theme and the renderer.
//
// ECS migration path (B-054): each non-None cell here maps to an Entity with
// Position, Char, Color, and Layer components. A future RenderSystem reads
// the entity store and writes to the output buffer. Migration = data reshape,
// not a code rewrite — the Scene grid becomes a component table.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layer {
    Trunk,
    Branch,
    Leaf,
}

#[derive(Clone)]
pub struct SceneCell {
    /// Final character to display (for non-leaves) or base character (for leaves,
    /// which may be animated by the renderer via `variant_idx`).
    pub ch: char,
    /// Foreground RGB colour.
    pub fg: (u8, u8, u8),
    pub layer: Layer,
    /// Index into `Theme::leaf_chars()` used for animation cycling.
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
// Theme trait
// ---------------------------------------------------------------------------

pub trait Theme: Send + Sync {
    #[allow(dead_code)]
    fn name(&self) -> &str;

    /// The L-system used to generate this theme's tree structure.
    fn lsystem(&self) -> LSystem;

    /// Turtle configuration for a given tree height in terminal rows.
    fn turtle_config(&self, tree_height: usize) -> TurtleConfig;

    /// Characters cycled during the leaf-rustle animation.
    fn leaf_chars(&self) -> &'static [char];

    /// Convert a raw turtle Grid into a fully styled Scene.
    /// `seed` is forwarded for scatter RNG so the result is deterministic.
    fn render_grid(&self, grid: &Grid, seed: u64, mode: &Mode) -> Scene;
}
