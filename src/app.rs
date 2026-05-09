use rand::{rngs::StdRng, SeedableRng};

use crate::cli::Mode;
use crate::turtle::bonsai_lsystem;

pub const MAX_ITER: usize = 5;
/// Ticks (at 100 ms each) to hold each growth step before advancing.
const GROWTH_TICKS_PER_STEP: u64 = 5; // 0.5 s per step → ~2.5 s full growth

#[derive(Debug, PartialEq)]
pub enum AnimPhase {
    Growing,
    Idle,
}

pub struct App {
    pub seed: u64,
    pub mode: Mode,
    pub tick: u64,
    pub growth_step: usize, // 0-indexed: 0 = expand(1), 4 = expand(5)
    pub phase: AnimPhase,
    lstrings: Vec<String>, // pre-expanded lstrings[i] = expand(i+1)
}

impl App {
    pub fn new(seed: u64, mode: Mode) -> Self {
        let lstrings = precompute_lstrings(seed);
        Self {
            seed,
            mode,
            tick: 0,
            growth_step: 0,
            phase: AnimPhase::Growing,
            lstrings,
        }
    }

    pub fn on_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.phase == AnimPhase::Growing && self.tick.is_multiple_of(GROWTH_TICKS_PER_STEP) {
            if self.growth_step + 1 < MAX_ITER {
                self.growth_step += 1;
            } else {
                self.phase = AnimPhase::Idle;
            }
        }
    }

    pub fn current_lstring(&self) -> &str {
        &self.lstrings[self.growth_step]
    }

    pub fn is_idle(&self) -> bool {
        self.phase == AnimPhase::Idle
    }
}

/// Pre-compute L-system strings for all growth steps using a fresh rng per step
/// so each expansion is reproducible and independent.
fn precompute_lstrings(seed: u64) -> Vec<String> {
    let sys = bonsai_lsystem();
    (1..=MAX_ITER)
        .map(|i| {
            let mut rng = StdRng::seed_from_u64(seed);
            sys.expand(i, &mut rng)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_app_starts_in_growing_phase_at_step_zero() {
        let app = App::new(42, Mode::Standard);
        assert_eq!(app.growth_step, 0);
        assert_eq!(app.phase, AnimPhase::Growing);
        assert_eq!(app.tick, 0);
    }

    #[test]
    fn growth_step_advances_after_correct_tick_count() {
        let mut app = App::new(42, Mode::Standard);
        for _ in 0..GROWTH_TICKS_PER_STEP {
            app.on_tick();
        }
        assert_eq!(app.growth_step, 1);
        assert_eq!(app.phase, AnimPhase::Growing);
    }

    #[test]
    fn phase_transitions_to_idle_after_all_growth_steps() {
        let mut app = App::new(42, Mode::Standard);
        let total_ticks = GROWTH_TICKS_PER_STEP * MAX_ITER as u64;
        for _ in 0..total_ticks {
            app.on_tick();
        }
        assert_eq!(app.growth_step, MAX_ITER - 1);
        assert_eq!(app.phase, AnimPhase::Idle);
    }

    #[test]
    fn lstrings_grow_in_length_with_each_step() {
        let app = App::new(42, Mode::Standard);
        for i in 1..MAX_ITER {
            assert!(
                app.lstrings[i].len() >= app.lstrings[i - 1].len(),
                "step {} lstring should be at least as long as step {}",
                i, i - 1
            );
        }
    }

    #[test]
    fn current_lstring_matches_growth_step() {
        let mut app = App::new(42, Mode::Standard);
        let initial = app.current_lstring().to_string();
        for _ in 0..GROWTH_TICKS_PER_STEP {
            app.on_tick();
        }
        assert_ne!(
            initial,
            app.current_lstring(),
            "lstring should change after growth step advances"
        );
    }

    #[test]
    fn tick_wraps_without_panic() {
        let mut app = App::new(1, Mode::Standard);
        app.tick = u64::MAX;
        app.on_tick(); // should not panic on wrapping_add
    }
}
