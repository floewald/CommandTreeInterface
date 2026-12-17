use clap::ValueEnum;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::{Algorithm, Mode, Style, Theme};
use crate::color::ColorDepth;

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
    pub style: Style,
    pub algorithm: Algorithm,
    pub theme: Theme,
    pub ascii: bool,
    pub depth: ColorDepth,
    pub tick: u64,
    pub growth_step: usize,
    pub phase: AnimPhase,
    pub show_info: bool,
    pub show_help: bool,
}

impl App {
    pub fn new(seed: u64, mode: Mode, style: Style, algorithm: Algorithm, theme: Theme) -> Self {
        Self {
            seed,
            mode,
            style,
            algorithm,
            theme,
            ascii: false,
            depth: ColorDepth::True,
            tick: 0,
            growth_step: 0,
            phase: AnimPhase::Growing,
            show_info: true,
            show_help: false,
        }
    }

    /// The original potted plants use a slower animation cadence.
    pub fn on_tick(&mut self) -> bool {
        self.tick = self.tick.wrapping_add(1);
        let advance = self.tick.is_multiple_of(GROWTH_TICKS_PER_STEP);
        if self.phase == AnimPhase::Growing && advance {
            if self.growth_step + 1 < MAX_ITER {
                self.growth_step += 1;
            } else {
                self.phase = AnimPhase::Idle;
            }
        }
        advance || !matches!(self.theme, Theme::Bonsai | Theme::Tree | Theme::Monstera)
    }

    pub fn regenerate(&mut self) {
        let new_seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        self.seed = new_seed;
        self.replay_growth();
    }

    pub fn cycle_theme(&mut self, backwards: bool) {
        let themes = Theme::value_variants();
        let index = themes.iter().position(|&t| t == self.theme).unwrap();
        let offset = if backwards { themes.len() - 1 } else { 1 };
        self.theme = themes[(index + offset) % themes.len()];
        self.replay_growth();
    }

    pub fn cycle_style(&mut self) {
        if !matches!(self.theme, Theme::Bonsai | Theme::Tree) {
            return;
        }
        self.style = match self.style {
            Style::Upright => Style::Wide,
            Style::Wide => Style::Cascade,
            Style::Cascade => Style::Windswept,
            Style::Windswept => Style::Upright,
        };
    }

    /// Toggle between the SCA growth algorithm and the recursive (pybonsai-style)
    /// algorithm. Only the bonsai theme reacts to this; other themes ignore it.
    pub fn cycle_algorithm(&mut self) {
        if self.theme != Theme::Bonsai {
            return;
        }
        self.algorithm = match self.algorithm {
            Algorithm::Sca => Algorithm::Recursive,
            Algorithm::Recursive => Algorithm::Sca,
        };
        // Replay the growth animation so the new algorithm's tree builds up.
        self.replay_growth();
    }

    pub fn cycle_mode(&mut self) {
        self.mode = match self.mode {
            Mode::Standard => Mode::Blossom,
            Mode::Blossom => Mode::Autumn,
            Mode::Autumn => Mode::Winter,
            Mode::Winter => Mode::Season,
            Mode::Season => Mode::Standard,
        };
    }

    pub fn replay_growth(&mut self) {
        self.growth_step = 0;
        self.phase = AnimPhase::Growing;
        self.tick = 0;
    }

    pub fn uses_pixels(&self) -> bool {
        !self.ascii && self.depth != ColorDepth::Off
    }

    pub fn is_idle(&self) -> bool {
        self.phase == AnimPhase::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app() -> App {
        App::new(
            42,
            Mode::Standard,
            Style::Upright,
            Algorithm::Sca,
            Theme::Bonsai,
        )
    }

    #[test]
    fn new_app_starts_in_growing_phase_at_step_zero() {
        let app = make_app();
        assert_eq!(app.growth_step, 0);
        assert_eq!(app.phase, AnimPhase::Growing);
        assert_eq!(app.tick, 0);
        assert!(app.show_info);
        assert!(!app.show_help);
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
    fn growth_step_reaches_max_iter_minus_one() {
        let mut app = make_app();
        for _ in 0..GROWTH_TICKS_PER_STEP * MAX_ITER as u64 {
            app.on_tick();
        }
        assert_eq!(app.growth_step, MAX_ITER - 1);
    }

    #[test]
    fn cycle_mode_rotates_through_all_modes() {
        let mut app = make_app();
        assert_eq!(app.mode, Mode::Standard);
        for _ in 0..5 {
            app.cycle_mode();
        }
        assert_eq!(
            app.mode,
            Mode::Standard,
            "five cycles should return to Standard"
        );
    }

    #[test]
    fn replay_growth_resets_to_growing_phase() {
        let mut app = make_app();
        for _ in 0..GROWTH_TICKS_PER_STEP * MAX_ITER as u64 {
            app.on_tick();
        }
        assert_eq!(app.phase, AnimPhase::Idle);
        app.replay_growth();
        assert_eq!(app.phase, AnimPhase::Growing);
        assert_eq!(app.growth_step, 0);
    }

    #[test]
    fn regenerate_changes_seed_and_resets_growth() {
        let mut app = make_app();
        let original_seed = app.seed;
        app.regenerate();
        assert_ne!(app.seed, original_seed);
        assert_eq!(app.phase, AnimPhase::Growing);
        assert_eq!(app.growth_step, 0);
    }

    #[test]
    fn theme_cycle_keeps_the_selected_settings_and_replays_growth() {
        let mut app = make_app();
        app.cycle_style();
        app.cycle_algorithm();
        app.cycle_mode();
        let themes = Theme::value_variants();
        for &next in themes.iter().cycle().skip(1).take(themes.len()) {
            for _ in 0..30 {
                app.on_tick();
            }
            app.cycle_theme(false);
            assert_eq!(app.theme, next);
            assert!(app.uses_pixels());
            assert_eq!(app.seed, 42);
            assert_eq!(app.mode, Mode::Blossom);
            assert_eq!(app.style, Style::Wide);
            assert_eq!(app.algorithm, Algorithm::Recursive);
            assert_eq!(app.growth_step, 0);
            assert_eq!(app.tick, 0);
        }
        for &previous in themes.iter().rev() {
            app.cycle_theme(true);
            assert_eq!(app.theme, previous);
        }
    }

    #[test]
    fn tick_wraps_without_panic() {
        let mut app = make_app();
        app.tick = u64::MAX;
        app.on_tick();
    }
}
