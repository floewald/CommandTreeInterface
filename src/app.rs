use rand::{rngs::StdRng, SeedableRng};

use crate::cli::Mode;
use crate::theme::Theme;

pub const MAX_ITER: usize = 5;
const GROWTH_TICKS_PER_STEP: u64 = 5;

#[derive(Debug, PartialEq)]
pub enum AnimPhase {
    Growing,
    Idle,
}

pub struct App {
    pub seed: u64,
    pub mode: Mode,
    pub theme: Box<dyn Theme>,
    pub tick: u64,
    pub growth_step: usize,
    pub phase: AnimPhase,
    lstrings: Vec<String>,
}

impl App {
    pub fn new(seed: u64, mode: Mode, theme: Box<dyn Theme>) -> Self {
        let lstrings = precompute_lstrings(seed, theme.as_ref());
        Self {
            seed,
            mode,
            theme,
            tick: 0,
            growth_step: 0,
            phase: AnimPhase::Growing,
            lstrings,
        }
    }

    pub fn on_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.phase == AnimPhase::Growing
            && self.tick.is_multiple_of(GROWTH_TICKS_PER_STEP)
        {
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

fn precompute_lstrings(seed: u64, theme: &dyn Theme) -> Vec<String> {
    let sys = theme.lsystem();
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
    use crate::themes::BonsaiTheme;

    fn make_app() -> App {
        App::new(42, Mode::Standard, Box::new(BonsaiTheme))
    }

    #[test]
    fn new_app_starts_in_growing_phase_at_step_zero() {
        let app = make_app();
        assert_eq!(app.growth_step, 0);
        assert_eq!(app.phase, AnimPhase::Growing);
        assert_eq!(app.tick, 0);
    }

    #[test]
    fn growth_step_advances_after_correct_tick_count() {
        let mut app = make_app();
        for _ in 0..GROWTH_TICKS_PER_STEP {
            app.on_tick();
        }
        assert_eq!(app.growth_step, 1);
        assert_eq!(app.phase, AnimPhase::Growing);
    }

    #[test]
    fn phase_transitions_to_idle_after_all_growth_steps() {
        let mut app = make_app();
        for _ in 0..GROWTH_TICKS_PER_STEP * MAX_ITER as u64 {
            app.on_tick();
        }
        assert_eq!(app.phase, AnimPhase::Idle);
    }

    #[test]
    fn lstrings_grow_in_length_with_each_step() {
        let app = make_app();
        for i in 1..MAX_ITER {
            assert!(app.lstrings[i].len() >= app.lstrings[i - 1].len());
        }
    }

    #[test]
    fn current_lstring_changes_after_growth_step_advances() {
        let mut app = make_app();
        let initial = app.current_lstring().to_string();
        for _ in 0..GROWTH_TICKS_PER_STEP {
            app.on_tick();
        }
        assert_ne!(initial, app.current_lstring());
    }

    #[test]
    fn tick_wraps_without_panic() {
        let mut app = make_app();
        app.tick = u64::MAX;
        app.on_tick();
    }
}
