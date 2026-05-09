pub fn ansi_fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

pub fn ansi_reset() -> &'static str {
    "\x1b[0m"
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
        // trunk should be in golden-yellow range: R high, G moderate, B low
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
}
