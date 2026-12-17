use crate::cli::{ColorMode, Mode};
use ratatui::style::Color;

pub fn ansi_fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

pub fn ansi_reset() -> &'static str {
    "\x1b[0m"
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ColorDepth {
    True,
    C256,
    C16,
    Off,
}

impl From<ColorMode> for ColorDepth {
    fn from(mode: ColorMode) -> Self {
        match mode {
            ColorMode::Auto => detect_color_depth(),
            ColorMode::True => Self::True,
            ColorMode::C256 => Self::C256,
            ColorMode::C16 => Self::C16,
            ColorMode::Off => Self::Off,
        }
    }
}

impl ColorDepth {
    pub fn map_color(self, color: Color) -> Color {
        match color {
            Color::Rgb(r, g, b) => self.terminal_color((r, g, b)),
            _ => color,
        }
    }

    pub fn terminal_color(self, rgb: (u8, u8, u8)) -> Color {
        match self {
            Self::True => Color::Rgb(rgb.0, rgb.1, rgb.2),
            Self::C256 => Color::Indexed(nearest_xterm(rgb)),
            Self::C16 => Color::Indexed(nearest_ansi(rgb)),
            Self::Off => Color::Reset,
        }
    }
}

/// Detect truecolor support from environment. Falls back to C256 for unknown terminals.
pub fn detect_color_depth() -> ColorDepth {
    if std::env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty()) {
        return ColorDepth::Off;
    }
    match std::env::var("COLORTERM").as_deref() {
        Ok("truecolor") | Ok("24bit") => return ColorDepth::True,
        _ => {}
    }
    match std::env::var("TERM_PROGRAM").as_deref() {
        Ok("iTerm.app") | Ok("WezTerm") | Ok("Hyper") | Ok("vscode") => return ColorDepth::True,
        _ => {}
    }
    match std::env::var("TERM").as_deref() {
        Ok(t) if t.contains("256color") => ColorDepth::C256,
        Ok("dumb") => ColorDepth::Off,
        _ => ColorDepth::C256,
    }
}

/// Map an RGB triple to the nearest xterm 256-color cube index (16–231).
pub fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    fn to_6(c: u8) -> u8 {
        match c {
            0..=47 => 0,
            48..=114 => 1,
            115..=154 => 2,
            155..=194 => 3,
            195..=234 => 4,
            _ => 5,
        }
    }
    16 + 36 * to_6(r) + 6 * to_6(g) + to_6(b)
}

fn distance_squared(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    u32::from(a.0.abs_diff(b.0)).pow(2)
        + u32::from(a.1.abs_diff(b.1)).pow(2)
        + u32::from(a.2.abs_diff(b.2)).pow(2)
}

/// Compare the closest cube entry with the closest of xterm's 24 grays.
/// Indices 0–15 are user-configurable, so prefer the fixed palette here.
fn nearest_xterm(rgb: (u8, u8, u8)) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let (r, g, b) = rgb;
    let index = rgb_to_256(r, g, b);
    let n = usize::from(index - 16);
    let cube = (LEVELS[n / 36], LEVELS[n / 6 % 6], LEVELS[n % 6]);

    // Grays run from 8 to 238 in steps of 10. Round the channel mean.
    let mean = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
    let step = ((mean.saturating_sub(8) + 5) / 10).min(23);
    let gray = 8 + 10 * step;
    if distance_squared(rgb, (gray, gray, gray)) < distance_squared(rgb, cube) {
        232 + step
    } else {
        index
    }
}

fn nearest_ansi(rgb: (u8, u8, u8)) -> u8 {
    // Reference colors for the normal and bright ANSI slots.
    const ANSI: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
        (128, 128, 128),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (0, 0, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    (0..16)
        .min_by_key(|&i| distance_squared(rgb, ANSI[i]))
        .unwrap() as u8
}

pub struct Palette {
    pub leaves: Vec<(u8, u8, u8)>,
    pub trunk: Vec<(u8, u8, u8)>,
}

impl Palette {
    pub fn standard() -> Self {
        Self {
            leaves: vec![(45, 90, 30), (58, 122, 42), (74, 154, 58), (106, 191, 74)],
            trunk: vec![(140, 100, 20), (165, 125, 30), (180, 140, 30)],
        }
    }

    pub fn blossom() -> Self {
        Self {
            leaves: vec![
                (255, 105, 180), // hot pink
                (255, 20, 147),  // deep pink
                (219, 112, 147), // pale violet red
                (255, 240, 245), // lavender blush
            ],
            trunk: vec![(140, 100, 20), (165, 125, 30), (180, 140, 30)],
        }
    }

    pub fn autumn() -> Self {
        Self {
            leaves: vec![
                (220, 20, 60), // crimson
                (255, 140, 0), // dark orange
                (255, 215, 0), // gold
                (139, 69, 19), // saddle brown
            ],
            trunk: vec![(101, 67, 33), (120, 80, 40), (139, 90, 43)],
        }
    }

    pub fn winter() -> Self {
        Self {
            leaves: vec![
                (176, 224, 230), // powder blue
                (173, 216, 230), // light blue
                (240, 248, 255), // alice blue
            ],
            trunk: vec![(105, 105, 105), (119, 136, 153), (147, 161, 161)],
        }
    }

    /// Select palette based on northern hemisphere month (1–12).
    pub fn for_month(month: u8) -> Self {
        match Mode::for_month(month) {
            Mode::Blossom => Self::blossom(),
            Mode::Autumn => Self::autumn(),
            Mode::Winter => Self::winter(),
            _ => Self::standard(),
        }
    }

    pub fn leaf_color(&self, index: usize) -> (u8, u8, u8) {
        self.leaves[index % self.leaves.len()]
    }

    pub fn trunk_color(&self, index: usize) -> (u8, u8, u8) {
        self.trunk[index % self.trunk.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_color_modes_resolve_to_distinct_depths() {
        assert_eq!(ColorDepth::from(ColorMode::Auto), detect_color_depth());
        assert_eq!(ColorDepth::from(ColorMode::True), ColorDepth::True);
        assert_eq!(ColorDepth::from(ColorMode::C256), ColorDepth::C256);
        assert_eq!(ColorDepth::from(ColorMode::C16), ColorDepth::C16);
        assert_eq!(ColorDepth::from(ColorMode::Off), ColorDepth::Off);
    }

    #[test]
    fn terminal_color_respects_depth() {
        let rgb = (251, 3, 10);
        assert_eq!(ColorDepth::True.terminal_color(rgb), Color::Rgb(251, 3, 10));
        assert_eq!(ColorDepth::C256.terminal_color(rgb), Color::Indexed(196));
        assert_eq!(ColorDepth::C16.terminal_color(rgb), Color::Indexed(9));
        assert_eq!(
            ColorDepth::C16.terminal_color((1, 120, 4)),
            Color::Indexed(2)
        );
        assert_eq!(ColorDepth::Off.terminal_color(rgb), Color::Reset);
    }

    #[test]
    fn xterm_compares_cube_and_grayscale_for_each_color() {
        assert_eq!(nearest_xterm((0, 0, 0)), 16);
        assert_eq!(nearest_xterm((8, 8, 8)), 232);
        assert_eq!(nearest_xterm((95, 95, 95)), 59);
        assert_eq!(nearest_xterm((125, 128, 131)), 244);
        assert_eq!(nearest_xterm((240, 240, 240)), 255);
        assert_eq!(nearest_xterm((255, 255, 255)), 231);
    }

    #[test]
    fn ansi_fg_produces_correct_escape_sequence() {
        assert_eq!(ansi_fg(255, 0, 128), "\x1b[38;2;255;0;128m");
    }

    #[test]
    fn ansi_fg_zero_values() {
        assert_eq!(ansi_fg(0, 0, 0), "\x1b[38;2;0;0;0m");
    }

    #[test]
    fn ansi_reset_is_correct_escape() {
        assert_eq!(ansi_reset(), "\x1b[0m");
    }

    #[test]
    fn palette_standard_has_multiple_leaf_shades() {
        let p = Palette::standard();
        assert!(
            p.leaves.len() >= 3,
            "need at least 3 leaf shades for visual depth"
        );
    }

    #[test]
    fn palette_standard_has_golden_trunk() {
        let p = Palette::standard();
        for (r, _g, b) in &p.trunk {
            assert!(*r > 100, "trunk R should be warm, got {}", r);
            assert!(*b < 80, "trunk B should be low (not blue), got {}", b);
            assert!(*r > *b, "trunk should be warmer than cool");
        }
    }

    #[test]
    fn palette_leaf_color_wraps_index() {
        let p = Palette::standard();
        let len = p.leaves.len();
        assert_eq!(p.leaf_color(0), p.leaf_color(len));
    }

    #[test]
    fn palette_trunk_color_wraps_index() {
        let p = Palette::standard();
        let len = p.trunk.len();
        assert_eq!(p.trunk_color(0), p.trunk_color(len));
    }

    #[test]
    fn blossom_palette_has_pink_dominant_leaves() {
        let p = Palette::blossom();
        // pink = high R, R dominates G
        let pink_count = p
            .leaves
            .iter()
            .filter(|(r, g, _b)| *r > 200 && *r > *g)
            .count();
        assert!(
            pink_count >= 2,
            "blossom should have at least 2 pink-dominant leaf shades"
        );
    }

    #[test]
    fn autumn_palette_has_warm_dominant_leaves() {
        let p = Palette::autumn();
        // warm = high R, low B
        let warm_count = p
            .leaves
            .iter()
            .filter(|(r, _g, b)| *r > 100 && *b < 100)
            .count();
        assert!(
            warm_count >= 3,
            "autumn should have at least 3 warm leaf shades"
        );
    }

    #[test]
    fn winter_palette_has_low_saturation_trunk() {
        let p = Palette::winter();
        for (r, g, b) in &p.trunk {
            let max = (*r).max(*g).max(*b);
            let min = (*r).min(*g).min(*b);
            assert!(
                max - min < 80,
                "winter trunk should be low saturation, got diff {}",
                max - min
            );
        }
    }

    #[test]
    fn season_spring_month_returns_blossom_palette() {
        let p = Palette::for_month(4); // April
        assert_eq!(p.leaves, Palette::blossom().leaves);
    }

    #[test]
    fn season_summer_month_returns_standard_palette() {
        let p = Palette::for_month(7); // July
        assert_eq!(p.leaves, Palette::standard().leaves);
    }

    #[test]
    fn season_autumn_month_returns_autumn_palette() {
        let p = Palette::for_month(10); // October
        assert_eq!(p.leaves, Palette::autumn().leaves);
    }

    #[test]
    fn season_winter_month_returns_winter_palette() {
        let p = Palette::for_month(1); // January
        assert_eq!(p.leaves, Palette::winter().leaves);
    }

    #[test]
    fn rgb_to_256_black_maps_to_16() {
        assert_eq!(rgb_to_256(0, 0, 0), 16);
    }

    #[test]
    fn rgb_to_256_white_maps_to_231() {
        assert_eq!(rgb_to_256(255, 255, 255), 231);
    }

    #[test]
    fn rgb_to_256_result_in_cube_range() {
        for r in [0u8, 128, 255] {
            for g in [0u8, 128, 255] {
                for b in [0u8, 128, 255] {
                    let idx = rgb_to_256(r, g, b);
                    assert!(
                        (16..=231).contains(&idx),
                        "idx {} out of range for ({},{},{})",
                        idx,
                        r,
                        g,
                        b
                    );
                }
            }
        }
    }

    #[test]
    fn detect_color_depth_does_not_panic() {
        // env-dependent result, just verify it returns without panic
        let _ = detect_color_depth();
    }
}
