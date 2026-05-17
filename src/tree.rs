use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::Mode;
use crate::color::{ansi_fg, ansi_reset, ColorDepth, Palette};
use crate::turtle::{bonsai_lsystem, interpret, CellKind, Grid, TurtleConfig};

pub const LEAF_CHARS: &[char] = &['&', '@', '%', '#', ':', ';', '='];

/// Legacy L-system bonsai renderer (pre-Theme-system). Static/export modes
/// now route through `static_render` which respects --theme, --style, and
/// --algorithm. This function is retained for the regression tests that
/// pin the original pipeline's character-level behaviour.
#[allow(dead_code)]
pub fn render(width: u16, height: u16, seed: u64, mode: Mode, color: ColorDepth) -> String {
    let palette = palette_for_mode(&mode);
    let output = build_scene(width, height, seed, &palette);
    if color == ColorDepth::Off {
        strip_ansi_codes(&output)
    } else {
        output
    }
}

pub fn palette_for_mode(mode: &Mode) -> Palette {
    match mode {
        Mode::Standard => Palette::standard(),
        Mode::Blossom => Palette::blossom(),
        Mode::Autumn => Palette::autumn(),
        Mode::Winter => Palette::winter(),
        Mode::Season => Palette::for_month(current_month()),
    }
}

fn current_month() -> u8 {
    day_and_month_today().1 as u8
}

fn is_leap_year(year: u64) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// Walk from the Unix epoch counting real calendar years (with leap years).
/// Returns (year, 0-indexed day-of-that-year).
fn year_and_doy() -> (u64, usize) {
    let mut days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400;
    let mut year = 1970u64;
    loop {
        let in_year = if is_leap_year(year) { 366u64 } else { 365 };
        if days < in_year {
            return (year, days as usize);
        }
        days -= in_year;
        year += 1;
    }
}

pub fn day_and_month_today() -> (u32, u32) {
    let (year, doy) = year_and_doy();
    let months: [u32; 12] = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    let mut remaining = doy as u32;
    let mut month = 1u32;
    for m in &months {
        if remaining < *m {
            return (remaining + 1, month);
        }
        remaining -= m;
        month += 1;
    }
    (remaining + 1, month)
}

/// 0-indexed day of year, leap-year-aware. Used for fact rotation.
pub fn day_of_year_today() -> usize {
    year_and_doy().1
}

/// Public helper — delegates to BonsaiTheme (single source of truth).
#[allow(dead_code)]
pub fn nature_fact_today() -> &'static str {
    use crate::theme::Theme;
    crate::themes::TreeTheme.info_fact()
}

/// Compute a leaf scatter overlay for a grid: each Leaf cell sprays neighbouring
/// positions with probability that falls off with distance.
pub fn compute_leaf_overlay(grid: &Grid, rng: &mut StdRng) -> Vec<Vec<Option<usize>>> {
    let mut overlay: Vec<Vec<Option<usize>>> = vec![vec![None; grid.width]; grid.height];
    let mut counter = 0usize;
    #[allow(clippy::needless_range_loop)]
    for row in 0..grid.height {
        for col in 0..grid.width {
            if grid.cells[row][col] == Some(CellKind::Leaf) {
                scatter_leaves(
                    &mut overlay,
                    row,
                    col,
                    grid.width,
                    grid.height,
                    rng,
                    &mut counter,
                );
            }
        }
    }
    overlay
}

pub fn branch_char_from_neighbors(grid: &Grid, row: usize, col: usize) -> char {
    let has_above = row > 0 && grid.cells[row - 1][col].is_some();
    let has_below = row + 1 < grid.height && grid.cells[row + 1][col].is_some();
    let has_left = col > 0 && grid.cells[row][col - 1].is_some();
    let has_right = col + 1 < grid.width && grid.cells[row][col + 1].is_some();
    let has_ul = row > 0 && col > 0 && grid.cells[row - 1][col - 1].is_some();
    let has_ur = row > 0 && col + 1 < grid.width && grid.cells[row - 1][col + 1].is_some();
    let has_ll = row + 1 < grid.height && col > 0 && grid.cells[row + 1][col - 1].is_some();
    let has_lr =
        row + 1 < grid.height && col + 1 < grid.width && grid.cells[row + 1][col + 1].is_some();

    if has_above || has_below {
        '|'
    } else if has_ul || has_lr {
        '\\'
    } else if has_ur || has_ll {
        '/'
    } else if has_left || has_right {
        '_'
    } else {
        '.'
    }
}

fn strip_ansi_codes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_escape = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_escape = true;
        } else if in_escape && ch == 'm' {
            in_escape = false;
        } else if !in_escape {
            out.push(ch);
        }
    }
    out
}

fn build_scene(width: u16, height: u16, seed: u64, palette: &Palette) -> String {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut out = String::new();

    let tree_height = ((height as usize) * 75 / 100).max(10);
    let tree_width = (width as usize).min(120);

    let sys = bonsai_lsystem();
    let iterations = 5;
    let max_path_f = iterations * 3;
    let step_len = (tree_height as f64 * 0.85) / max_path_f as f64;
    let lstring = sys.expand(iterations, &mut rng);
    let cfg = TurtleConfig {
        step_len: step_len.max(1.0),
        angle_deg: 25.0,
        ..Default::default()
    };
    let grid = interpret(&lstring, tree_width, tree_height, &cfg);

    let tree_lines = grid_to_lines(&grid, palette, &mut rng);
    let info_line = build_info_panel(width);

    // Decoration comes from the theme — single source of truth.
    use crate::theme::Theme;
    let dec = crate::themes::TreeTheme.decoration();

    let (pr, pg, pb) = dec.pot_color;
    let pot_lines: Vec<String> = dec
        .pot_lines
        .iter()
        .map(|l| format!("{}{}{}", ansi_fg(pr, pg, pb), l, ansi_reset()))
        .collect();

    let total_art = tree_lines.len() + pot_lines.len();
    let top_pad = ((height as usize).saturating_sub(total_art + 3)) / 2;

    for _ in 0..top_pad {
        out.push('\n');
    }

    let h_offset = ((width as usize).saturating_sub(tree_width)) / 2;
    for line in &tree_lines {
        out.push_str(&" ".repeat(h_offset));
        out.push_str(line);
        out.push('\n');
    }

    let pot_max_width = pot_lines
        .iter()
        .map(|l| visible_width(l))
        .max()
        .unwrap_or(0);
    let pot_offset = (width as usize).saturating_sub(pot_max_width) / 2;
    for line in &pot_lines {
        out.push_str(&" ".repeat(pot_offset));
        out.push_str(line);
        out.push('\n');
    }

    let ground_str: String = (0..width as usize)
        .map(|i| dec.ground_chars[i % dec.ground_chars.len()])
        .collect();
    for &(r, g, b) in dec.ground_colors {
        out.push_str(&format!(
            "{}{}{}\n",
            ansi_fg(r, g, b),
            ground_str,
            ansi_reset()
        ));
    }

    out.push_str(&info_line);
    out.push_str(ansi_reset());

    out
}

#[allow(clippy::needless_range_loop)]
fn grid_to_lines(grid: &Grid, palette: &Palette, rng: &mut StdRng) -> Vec<String> {
    let leaf_overlay = compute_leaf_overlay(grid, rng);

    let mut lines = Vec::with_capacity(grid.height);
    let mut leaf_counter = 0usize;
    for row in 0..grid.height {
        let mut line = String::new();
        for col in 0..grid.width {
            if let Some(idx) = leaf_overlay[row][col] {
                let ch = LEAF_CHARS[idx % LEAF_CHARS.len()];
                // Position hash — additive (row+col) form produces 45° bands.
                let shade_idx = (row.wrapping_mul(73).wrapping_add(col.wrapping_mul(151)))
                    % palette.leaves.len();
                let (r, g, b) = palette.leaf_color(shade_idx);
                line.push_str(&ansi_fg(r, g, b));
                line.push(ch);
                line.push_str(ansi_reset());
            } else {
                match grid.cells[row][col] {
                    Some(CellKind::Trunk) => {
                        let ch = branch_char_from_neighbors(grid, row, col);
                        let (r, g, b) = palette.trunk_color(row % palette.trunk.len());
                        line.push_str(&ansi_fg(r, g, b));
                        line.push(ch);
                        line.push_str(ansi_reset());
                    }
                    Some(CellKind::Branch) => {
                        let ch = branch_char_from_neighbors(grid, row, col);
                        let shade = (row % 2) + 1;
                        let (r, g, b) = palette.trunk_color(shade % palette.trunk.len());
                        line.push_str(&ansi_fg(r, g, b));
                        line.push(ch);
                        line.push_str(ansi_reset());
                    }
                    Some(CellKind::Leaf) => {
                        let ch = LEAF_CHARS[leaf_counter % LEAF_CHARS.len()];
                        let (r, g, b) = palette.leaf_color(leaf_counter % palette.leaves.len());
                        line.push_str(&ansi_fg(r, g, b));
                        line.push(ch);
                        line.push_str(ansi_reset());
                        leaf_counter += 1;
                    }
                    None => line.push(' '),
                }
            }
        }
        lines.push(line);
    }
    lines
}

fn scatter_leaves(
    overlay: &mut [Vec<Option<usize>>],
    row: usize,
    col: usize,
    width: usize,
    height: usize,
    rng: &mut StdRng,
    counter: &mut usize,
) {
    let radius: isize = 3;
    for dr in -radius..=radius {
        for dc in -radius..=radius {
            let dist = ((dr * dr + dc * dc) as f64).sqrt();
            if dist > radius as f64 {
                continue;
            }
            let prob = 0.85 - (dist / radius as f64) * 0.65;
            if rng.random::<f64>() < prob {
                let nr = row as isize + dr;
                let nc = col as isize + dc;
                if nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize {
                    overlay[nr as usize][nc as usize] = Some(*counter);
                    *counter += 1;
                }
            }
        }
    }
}

pub fn visible_width(s: &str) -> usize {
    let mut count = 0;
    let mut in_escape = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_escape = true;
        } else if in_escape && ch == 'm' {
            in_escape = false;
        } else if !in_escape {
            count += 1;
        }
    }
    count
}

fn build_info_panel(term_width: u16) -> String {
    use crate::theme::Theme;
    let (day, month) = day_and_month_today();
    let fact = crate::themes::TreeTheme.info_fact();
    let title_text = crate::themes::TreeTheme.info_title();
    let moon = crate::moon::current();

    let tw = term_width as usize;
    let inner_w = tw.saturating_sub(2); // chars between ┌ and ┐
    let content_w = tw.saturating_sub(4); // chars for "│ {content} │"

    // Top border: ┌─ DD/MM TITLE ───────────────── ○ Moon Name ─┐
    let left = format!("─ {:02}/{:02} {} ", day, month, title_text);
    let right = format!(" {} {} ─", moon.symbol, moon.name);
    let left_len = left.chars().count();
    let right_len = right.chars().count();
    let mid_len = inner_w.saturating_sub(left_len + right_len);
    let top = format!("{left}{}{right}", "─".repeat(mid_len));

    // Pad fact so closing │ aligns with corners.
    let fact_display: String = fact.chars().take(content_w).collect();
    let fact_padded = format!("{:<width$}", fact_display, width = content_w);

    let g = ansi_fg(74, 154, 58);
    let wc = ansi_fg(200, 200, 200);
    let r = ansi_reset();
    let bottom = "─".repeat(inner_w);

    format!("{g}┌{top}┐\n{g}│ {wc}{fact_padded}{g} │\n{g}└{bottom}┘{r}")
}

// NATURE_FACTS lives in themes/bonsai.rs — single source of truth.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Mode;
    use crate::color::ColorDepth;

    fn render_std(seed: u64) -> String {
        render(80, 24, seed, Mode::Standard, ColorDepth::True)
    }

    #[test]
    fn render_output_contains_leaf_chars() {
        let output = render_std(42);
        let has_leaf = ['&', '@', '%', '#'].iter().any(|c| output.contains(*c));
        assert!(has_leaf, "rendered output should contain leaf characters");
    }

    #[test]
    fn render_output_contains_reset_code() {
        let output = render_std(42);
        assert!(
            output.contains("\x1b[0m"),
            "rendered output must reset colors to avoid terminal bleed"
        );
    }

    #[test]
    fn render_output_contains_ansi_color() {
        let output = render_std(42);
        assert!(
            output.contains("\x1b[38;2;"),
            "rendered output should use truecolor escape codes"
        );
    }

    #[test]
    fn visible_width_strips_ansi_codes() {
        let colored = format!("{}hello{}", "\x1b[38;2;255;0;0m", "\x1b[0m");
        assert_eq!(visible_width(&colored), 5);
    }

    #[test]
    fn visible_width_plain_text() {
        assert_eq!(visible_width("hello"), 5);
    }

    #[test]
    fn info_panel_contains_today_in_nature() {
        let output = render_std(42);
        assert!(
            output.contains("TODAY IN NATURE"),
            "info panel header must be present"
        );
    }

    #[test]
    fn same_seed_produces_same_output() {
        let a = render_std(42);
        let b = render_std(42);
        assert_eq!(a, b, "same seed must produce identical render");
    }

    #[test]
    fn different_seeds_produce_different_output() {
        let a = render_std(1);
        let b = render_std(2);
        assert_ne!(a, b, "different seeds should produce different trees");
    }

    #[test]
    fn blossom_mode_produces_different_output_than_standard() {
        let standard = render(80, 24, 42, Mode::Standard, ColorDepth::True);
        let blossom = render(80, 24, 42, Mode::Blossom, ColorDepth::True);
        assert_ne!(
            standard, blossom,
            "blossom mode should have different colors than standard"
        );
    }

    #[test]
    fn autumn_mode_produces_different_output_than_standard() {
        let standard = render(80, 24, 42, Mode::Standard, ColorDepth::True);
        let autumn = render(80, 24, 42, Mode::Autumn, ColorDepth::True);
        assert_ne!(
            standard, autumn,
            "autumn mode should have different colors than standard"
        );
    }

    #[test]
    fn winter_mode_produces_different_output_than_standard() {
        let standard = render(80, 24, 42, Mode::Standard, ColorDepth::True);
        let winter = render(80, 24, 42, Mode::Winter, ColorDepth::True);
        assert_ne!(
            standard, winter,
            "winter mode should have different colors than standard"
        );
    }

    #[test]
    fn season_mode_renders_without_panic() {
        let output = render(80, 24, 42, Mode::Season, ColorDepth::True);
        assert!(!output.is_empty());
    }

    #[test]
    fn color_off_strips_ansi_codes() {
        let output = render(80, 24, 42, Mode::Standard, ColorDepth::Off);
        assert!(
            !output.contains("\x1b["),
            "ColorDepth::Off should produce plain text without escape codes"
        );
    }

    #[test]
    fn color_off_still_contains_tree_chars() {
        let output = render(80, 24, 42, Mode::Standard, ColorDepth::Off);
        let has_leaf = ['&', '@', '%', '#'].iter().any(|c| output.contains(*c));
        assert!(
            has_leaf,
            "color-off output should still contain tree characters"
        );
    }

    #[test]
    fn strip_ansi_codes_removes_escape_sequences() {
        let input = "\x1b[38;2;255;0;0mhello\x1b[0m world";
        assert_eq!(strip_ansi_codes(input), "hello world");
    }

    #[test]
    fn compute_leaf_overlay_fills_area_around_leaf_cells() {
        use rand::SeedableRng;
        let sys = crate::turtle::bonsai_lsystem();
        let mut rng = StdRng::seed_from_u64(42);
        let lstring = sys.expand(4, &mut rng);
        let cfg = TurtleConfig::default();
        let grid = interpret(&lstring, 80, 40, &cfg);
        let overlay = compute_leaf_overlay(&grid, &mut rng);
        let filled = overlay.iter().flatten().filter(|c| c.is_some()).count();
        assert!(filled > 0, "leaf overlay should have filled cells");
    }
}
