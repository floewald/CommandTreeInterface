pub fn ansi_fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

pub fn ansi_reset() -> &'static str {
    "\x1b[0m"
}

#[derive(Debug, PartialEq, Clone)]
pub enum ColorDepth {
    True,
    C256,
    Off,
}

/// Detect truecolor support from environment. Falls back to C256 for unknown terminals.
pub fn detect_color_depth() -> ColorDepth {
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
/// Wired into rendering in Iter 3 when ratatui replaces raw ANSI output.
#[allow(dead_code)]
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
        match month {
            3..=5 => Self::blossom(),
            6..=8 => Self::standard(),
            9..=11 => Self::autumn(),
            _ => Self::winter(),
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
