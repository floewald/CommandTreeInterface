use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::color::{ansi_fg, ansi_reset, Palette};
use crate::turtle::{bonsai_lsystem, interpret, CellKind, TurtleConfig};

const LEAF_CHARS: &[char] = &['&', '@', '%', '#', ':', ';', '='];

pub fn render(width: u16, height: u16, seed: u64) -> String {
    let palette = Palette::standard();
    build_scene(width, height, seed, &palette)
}

fn build_scene(width: u16, height: u16, seed: u64, palette: &Palette) -> String {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut out = String::new();

    out.push_str("\x1b[2J\x1b[H");
    out.push_str("\x1b[48;2;26;27;38m");

    // reserve ~20% height for pot + info panel
    let tree_height = ((height as usize) * 75 / 100).max(10);
    let tree_width = (width as usize).min(120);

    let sys = bonsai_lsystem();
    // iterations=5: max path depth ~15 F moves. step_len = height/15 keeps tree in bounds.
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

    for line in &pot_lines {
        let visible_len = visible_width(line);
        let pad = ((width as usize).saturating_sub(visible_len)) / 2;
        out.push_str(&" ".repeat(pad));
        out.push_str(line);
        out.push('\n');
    }

    out.push('\n');
    out.push_str(&info_line);
    out.push_str(ansi_reset());

    out
}

fn grid_to_lines(grid: &crate::turtle::Grid, palette: &Palette, rng: &mut StdRng) -> Vec<String> {
    // Scatter leaf clusters: build a secondary leaf overlay grid
    // Each Leaf cell sprays characters in a radius around it
    let mut leaf_overlay: Vec<Vec<Option<usize>>> = vec![vec![None; grid.width]; grid.height];

    let mut leaf_counter = 0usize;
    for row in 0..grid.height {
        for col in 0..grid.width {
            if grid.cells[row][col] == Some(CellKind::Leaf) {
                scatter_leaves(
                    &mut leaf_overlay,
                    row,
                    col,
                    grid.width,
                    grid.height,
                    rng,
                    &mut leaf_counter,
                );
            }
        }
    }

    let mut lines = Vec::with_capacity(grid.height);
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
                        // bare leaf marker with no overlay — shouldn't happen often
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
    overlay: &mut Vec<Vec<Option<usize>>>,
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
            // probability decreases with distance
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

fn branch_char_from_neighbors(grid: &crate::turtle::Grid, row: usize, col: usize) -> char {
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
    let pot_color = (160, 130, 100);
    let lines = [
        "\\________.-./|||.________/",
        " \\          ~           /",
        "  \\___________________/",
        "   ─────────────────",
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

fn build_info_panel(width: u16) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let day_of_year = ((secs / 86400) % 365) as usize;
    let months = [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut day = day_of_year as u32 + 1;
    let mut month = 1u32;
    for m in &months {
        if day <= *m {
            break;
        }
        day -= m;
        month += 1;
    }

    let fact = NATURE_FACTS[day_of_year % NATURE_FACTS.len()];
    let header = format!("{:02}/{:02} TODAY IN NATURE", day, month);
    let border = "─".repeat(width as usize - 2);

    format!(
        "{}┌{}┐\n│ {}{}{} │\n│ {}{}{} │\n└{}┘",
        ansi_fg(74, 154, 58),
        border,
        ansi_fg(180, 180, 60),
        header,
        ansi_reset(),
        ansi_fg(200, 200, 200),
        fact,
        ansi_reset(),
        border,
    )
}

static NATURE_FACTS: &[&str] = &[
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
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_output_contains_leaf_chars() {
        let output = render(80, 24, 42);
        let has_leaf = ['&', '@', '%', '#'].iter().any(|c| output.contains(*c));
        assert!(has_leaf, "rendered output should contain leaf characters");
    }

    #[test]
    fn render_output_contains_reset_code() {
        let output = render(80, 24, 42);
        assert!(
            output.contains("\x1b[0m"),
            "rendered output must reset colors to avoid terminal bleed"
        );
    }

    #[test]
    fn render_output_contains_ansi_color() {
        let output = render(80, 24, 42);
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
        let output = render(80, 24, 42);
        assert!(
            output.contains("TODAY IN NATURE"),
            "info panel header must be present"
        );
    }

    #[test]
    fn same_seed_produces_same_output() {
        let a = render(80, 24, 42);
        let b = render(80, 24, 42);
        assert_eq!(a, b, "same seed must produce identical render");
    }

    #[test]
    fn different_seeds_produce_different_output() {
        let a = render(80, 24, 1);
        let b = render(80, 24, 2);
        assert_ne!(a, b, "different seeds should produce different trees");
    }
}
