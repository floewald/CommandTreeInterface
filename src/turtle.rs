use std::f64::consts::PI;

#[derive(Clone)]
struct State {
    x: f64,
    y: f64,
    angle: f64,
}

pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<Option<CellKind>>>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellKind {
    Trunk,
    Branch,
    Leaf,
}

pub struct TurtleConfig {
    pub step_len: f64,
    pub angle_deg: f64,
}

impl Default for TurtleConfig {
    fn default() -> Self {
        Self {
            step_len: 1.5,
            angle_deg: 25.0,
        }
    }
}

impl Grid {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![vec![None; width]; height],
        }
    }

    fn set(&mut self, x: f64, y: f64, kind: CellKind) {
        let col = x.round() as isize;
        let row = y.round() as isize;
        if col >= 0 && col < self.width as isize && row >= 0 && row < self.height as isize {
            self.cells[row as usize][col as usize] = Some(kind);
        }
    }
}

pub fn interpret(lstring: &str, width: usize, height: usize, cfg: &TurtleConfig) -> Grid {
    let mut grid = Grid::new(width, height);
    let angle_rad = cfg.angle_deg * PI / 180.0;

    // start at bottom-center (last row), facing up (270° = -π/2)
    let mut state = State {
        x: width as f64 / 2.0,
        y: (height as f64) - 1.0,
        angle: -PI / 2.0,
    };
    let mut stack: Vec<State> = Vec::new();
    let mut depth = 0usize;

    for ch in lstring.chars() {
        match ch {
            'F' => {
                let nx = state.x + cfg.step_len * state.angle.cos();
                let ny = state.y + cfg.step_len * state.angle.sin();
                let kind = if depth == 0 {
                    CellKind::Trunk
                } else {
                    CellKind::Branch
                };
                bresenham(&mut grid, state.x, state.y, nx, ny, kind);
                state.x = nx;
                state.y = ny;
            }
            'X' => {
                // X is a non-drawing symbol marking leaf positions
                grid.set(state.x, state.y, CellKind::Leaf);
            }
            '+' => state.angle += angle_rad,
            '-' => state.angle -= angle_rad,
            '[' => {
                stack.push(state.clone());
                depth += 1;
            }
            ']' => {
                if let Some(saved) = stack.pop() {
                    state = saved;
                    depth = depth.saturating_sub(1);
                }
            }
            _ => {}
        }
    }

    grid
}

fn bresenham(grid: &mut Grid, x0: f64, y0: f64, x1: f64, y1: f64, kind: CellKind) {
    let mut x = x0.round() as isize;
    let mut y = y0.round() as isize;
    let x1i = x1.round() as isize;
    let y1i = y1.round() as isize;
    let dx = (x1i - x).abs();
    let dy = -(y1i - y).abs();
    let sx = if x < x1i { 1 } else { -1 };
    let sy = if y < y1i { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        grid.set(x as f64, y as f64, kind);
        if x == x1i && y == y1i {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Build the standard bonsai L-system rules.
/// F has no production rule (stays as F) so trunk length stays bounded.
/// Step length is controlled externally via TurtleConfig.
pub fn bonsai_lsystem() -> crate::lsystem::LSystem {
    let mut sys = crate::lsystem::LSystem::new("X");
    // Main branching: symmetric
    sys.add_rule('X', "F[+X][-X]FX", 0.4);
    // Right-biased branch (natural asymmetry)
    sys.add_rule('X', "F[+X]FX", 0.3);
    // Left-biased branch
    sys.add_rule('X', "F[-X]FX", 0.3);
    // F has no rule — stays as F, controlled by step_len in TurtleConfig
    sys
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn single_f_draws_vertical_line() {
        let cfg = TurtleConfig {
            step_len: 3.0,
            angle_deg: 25.0,
        };
        let grid = interpret("F", 20, 20, &cfg);
        let filled: Vec<_> = grid
            .cells
            .iter()
            .flatten()
            .filter(|c| c.is_some())
            .collect();
        assert!(!filled.is_empty(), "F should draw at least one cell");
    }

    #[test]
    fn push_pop_restores_position() {
        // F[+F]F: branches then returns — both tips should exist
        let cfg = TurtleConfig::default();
        let grid = interpret("F[+F]F", 80, 40, &cfg);
        let filled_count = grid.cells.iter().flatten().filter(|c| c.is_some()).count();
        // three F segments = at least 3 cells drawn
        assert!(filled_count >= 3);
    }

    #[test]
    fn out_of_bounds_cells_do_not_panic() {
        let cfg = TurtleConfig {
            step_len: 100.0,
            angle_deg: 0.0,
        };
        // drawing far off-screen should not panic
        interpret("FFFFFFFF", 10, 10, &cfg);
    }

    #[test]
    fn leaf_cells_present_in_bonsai_expansion() {
        let sys = bonsai_lsystem();
        let lstring = sys.expand(4, &mut rng(42));
        let grid = interpret(&lstring, 120, 60, &TurtleConfig::default());
        let has_leaf = grid
            .cells
            .iter()
            .flatten()
            .any(|c| *c == Some(CellKind::Leaf));
        assert!(has_leaf, "bonsai expansion should produce leaf cells");
    }

    #[test]
    fn bonsai_expansion_covers_reasonable_area() {
        let sys = bonsai_lsystem();
        let lstring = sys.expand(5, &mut rng(42));
        let grid = interpret(&lstring, 120, 60, &TurtleConfig::default());
        let filled: usize = grid.cells.iter().flatten().filter(|c| c.is_some()).count();
        assert!(
            filled > 20,
            "bonsai should cover more than 20 cells, got {}",
            filled
        );
    }

    #[test]
    fn bonsai_lsystem_axiom_is_x() {
        let sys = bonsai_lsystem();
        assert_eq!(sys.axiom, "X");
    }

    #[test]
    fn different_seeds_produce_different_grids() {
        let sys = bonsai_lsystem();
        let g1 = interpret(
            &sys.expand(5, &mut rng(1)),
            120,
            60,
            &TurtleConfig::default(),
        );
        let g2 = interpret(
            &sys.expand(5, &mut rng(2)),
            120,
            60,
            &TurtleConfig::default(),
        );
        let cells1: Vec<_> = g1.cells.iter().flatten().copied().collect();
        let cells2: Vec<_> = g2.cells.iter().flatten().copied().collect();
        assert_ne!(
            cells1, cells2,
            "different seeds should produce different tree layouts"
        );
    }
}
