use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::Mode;
use crate::color::{ansi_fg, ansi_reset, ColorDepth, Palette};
use crate::turtle::{bonsai_lsystem, interpret, CellKind, Grid, TurtleConfig};

pub const LEAF_CHARS: &[char] = &['&', '@', '%', '#', ':', ';', '='];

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

pub fn day_and_month_today() -> (u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let day_of_year = ((secs / 86400) % 365) as u32;
    let months = [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut day = day_of_year + 1;
    let mut month = 1u32;
    for m in &months {
        if day <= *m {
            break;
        }
        day -= m;
        month += 1;
    }
    (day, month)
}

pub fn nature_fact_today() -> &'static str {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let day_of_year = ((secs / 86400) % 365) as usize;
    NATURE_FACTS[day_of_year % NATURE_FACTS.len()]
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
                scatter_leaves(&mut overlay, row, col, grid.width, grid.height, rng, &mut counter);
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
    };
    let grid = interpret(&lstring, tree_width, tree_height, &cfg);

    let tree_lines = grid_to_lines(&grid, palette, &mut rng);
    let pot_lines = build_pot();
    let info_line = build_info_panel(width);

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

    let pot_max_width = pot_lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let pot_offset = (width as usize).saturating_sub(pot_max_width) / 2;
    for line in &pot_lines {
        out.push_str(&" ".repeat(pot_offset));
        out.push_str(line);
        out.push('\n');
    }

    out.push_str(&build_ground_line(width));
    out.push('\n');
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
                let shade_idx = (row + col) % palette.leaves.len();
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

fn build_pot() -> Vec<String> {
    let pot_color = (120, 120, 120); // grey ceramic
    let lines = [
        "\\________.-./|||.________/",
        " \\          ~           /",
        "  \\____________________/",
        "   ─                  ─",
    ];
    lines
        .iter()
        .map(|l| {
            format!(
                "{}{}{}",
                ansi_fg(pot_color.0, pot_color.1, pot_color.2),
                l,
                ansi_reset()
            )
        })
        .collect()
}

fn build_ground_line(width: u16) -> String {
    let chars = [',', '.', '~', '.', ',', '~', ','];
    let line: String = (0..width as usize)
        .map(|i| chars[i % chars.len()])
        .collect();
    format!(
        "{}{}{}\n{}{}{}",
        ansi_fg(60, 100, 30),
        line,
        ansi_reset(),
        ansi_fg(90, 65, 25),
        line,
        ansi_reset()
    )
}

fn build_info_panel(term_width: u16) -> String {
    let (day, month) = day_and_month_today();
    let fact = nature_fact_today();
    let header = format!("{:02}/{:02} TODAY IN NATURE", day, month);

    let tw = term_width as usize;
    let inner_w = tw.saturating_sub(2);   // chars between ┌ and ┐
    let content_w = tw.saturating_sub(4); // chars for "│ {content} │"

    // Embed date in top border: ┌─ DD/MM TODAY IN NATURE ─────┐
    let title_section = format!("─ {header} ");
    let filler = inner_w.saturating_sub(title_section.chars().count());
    let top = format!("{title_section}{}", "─".repeat(filler));

    // Pad fact so closing │ always aligns with ┐/┘ corners.
    let fact_display: String = fact.chars().take(content_w).collect();
    let fact_padded = format!("{:<width$}", fact_display, width = content_w);

    let g = ansi_fg(74, 154, 58);
    let wc = ansi_fg(200, 200, 200);
    let r = ansi_reset();
    let bottom = "─".repeat(inner_w);

    format!("{g}┌{top}┐\n{g}│ {wc}{fact_padded}{g} │\n{g}└{bottom}┘{r}")
}

pub static NATURE_FACTS: &[&str] = &[
    "Bonsai cultivation began in China over 1,000 years ago.",
    "A single oak tree can support over 500 species of insects.",
    "Cherry blossoms bloom for only one to two weeks each spring.",
    "Bamboo is the fastest-growing plant — up to 91 cm per day.",
    "The oldest known bonsai tree is over 1,000 years old.",
    "Moss grows on north-facing surfaces in the northern hemisphere.",
    "Honeysuckle berries start ripening in late summer.",
    "Maple leaves change color as chlorophyll breaks down in autumn.",
    "Pine trees release resin as a defense against bark beetles.",
    "Mistletoe is a parasitic plant that grows on tree branches.",
    "Ferns are among the oldest plant species, predating dinosaurs.",
    "Willows were used in traditional medicine for pain relief.",
    "Sakura petals are edible and used in Japanese sweets.",
    "The ginkgo tree has survived unchanged for 270 million years.",
    "Autumn leaves fall after a layer of cells severs them from branches.",
    "Mycelium networks let trees share nutrients underground.",
    "Birch sap flows in early spring before the leaves emerge.",
    "Acorns take 18 months to mature on English oaks.",
    "A mature beech tree transpires 400 litres of water a day.",
    "Cork oak bark regrows after harvesting without harming the tree.",
    "Japanese maples have more leaf varieties than any other tree genus.",
    "The baobab can store tens of thousands of litres of water in its trunk.",
    "Conifers keep their needles green through winter via antifreeze proteins.",
    "Redwood trees draw moisture from coastal fog through their needles.",
    "The rowan berry turns bright red exactly when migrating birds arrive.",
    "Holly berries are poisonous to humans but essential winter food for thrushes.",
    "Snowdrops produce glycoproteins that act as natural antifreeze.",
    "Magnolias evolved before bees — they are pollinated by beetles.",
    "Autumn is the best time to plant deciduous trees: roots grow while tops rest.",
    "The weeping willow's drooping shape helps shed heavy snow loads.",
    "Ice crystals form inside plant cells to puncture them — antifreeze prevents this.",
    "Winter jasmine flowers before its leaves appear, in January.",
    "The Norway spruce is the traditional Christmas tree species.",
    "Frost hollows form where cold air collects in valleys — plants there must tolerate extremes.",
    "Spring ephemerals like wood anemone race to flower before the canopy closes.",
    "Sap rises in maples when day temperatures warm but nights stay below freezing.",
    "Elder flowers appear in June; berries in September on the same plant.",
    "The horse chestnut's sticky buds protect new leaves through winter.",
    "Hornbeam wood is so hard it was used for mill wheels and butchers' blocks.",
    "Bluebell bulbs contain a starch that medieval bookbinders used as glue.",
];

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
        assert_ne!(standard, blossom, "blossom mode should have different colors than standard");
    }

    #[test]
    fn autumn_mode_produces_different_output_than_standard() {
        let standard = render(80, 24, 42, Mode::Standard, ColorDepth::True);
        let autumn = render(80, 24, 42, Mode::Autumn, ColorDepth::True);
        assert_ne!(standard, autumn, "autumn mode should have different colors than standard");
    }

    #[test]
    fn winter_mode_produces_different_output_than_standard() {
        let standard = render(80, 24, 42, Mode::Standard, ColorDepth::True);
        let winter = render(80, 24, 42, Mode::Winter, ColorDepth::True);
        assert_ne!(standard, winter, "winter mode should have different colors than standard");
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
        assert!(has_leaf, "color-off output should still contain tree characters");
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
