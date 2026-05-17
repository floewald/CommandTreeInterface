//! Theme-aware rendering for `--static-mode`, `--export`, and `--export-ansi`.
//!
//! This is the mirror of `ui::build_tree_text` but produces a plain (optionally
//! ANSI-coloured) `String` instead of ratatui `Line` widgets. It dispatches on
//! theme + style + algorithm the same way the TUI does so the flags actually
//! affect the static output.

use crate::cli::{Algorithm, Mode, Style};
use crate::color::{ansi_fg, ansi_reset, ColorDepth};
use crate::theme::{Scene, Theme};
use crate::themes::bonsai::BonsaiTheme;
use crate::themes::tree::{TreeStyle, TreeTheme};

const GROWTH_STEP_FULL: usize = crate::app::MAX_ITER - 1;

#[allow(clippy::too_many_arguments)]
pub fn render(
    theme: &dyn Theme,
    width: usize,
    height: usize,
    seed: u64,
    mode: &Mode,
    style: Style,
    algorithm: Algorithm,
    color_depth: ColorDepth,
) -> String {
    let dec = theme.decoration();
    let reserved = dec.pot_lines.len() + dec.ground_colors.len();
    let tree_h = height.saturating_sub(reserved).max(6);
    let tree_w = width.min(120);

    let scene = build_scene(theme, tree_w, tree_h, seed, mode, style, algorithm);
    let overlay = theme.ground_overlay(seed, mode, width);

    let mut out = String::new();
    let want_color = color_depth != ColorDepth::Off;

    let h_offset = width.saturating_sub(tree_w) / 2;

    // --- Scene rows ---
    for row in &scene.cells {
        out.push_str(&" ".repeat(h_offset));
        for cell in row {
            match cell {
                Some(sc) => {
                    if want_color {
                        out.push_str(&ansi_fg(sc.fg.0, sc.fg.1, sc.fg.2));
                    }
                    out.push(sc.ch);
                }
                None => out.push(' '),
            }
        }
        if want_color {
            out.push_str(ansi_reset());
        }
        out.push('\n');
    }

    // --- Pot rows (centered) ---
    let pot_max_w = dec
        .pot_lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    let pot_pad = width.saturating_sub(pot_max_w) / 2;
    for line in dec.pot_lines {
        out.push_str(&" ".repeat(pot_pad));
        if want_color {
            out.push_str(&ansi_fg(dec.pot_color.0, dec.pot_color.1, dec.pot_color.2));
        }
        out.push_str(line);
        if want_color {
            out.push_str(ansi_reset());
        }
        out.push('\n');
    }

    // --- Ground rows with overlay (autumn fallen leaves, etc.) ---
    type OverlayCell = Option<(char, (u8, u8, u8))>;
    let n_rows = dec.ground_colors.len();
    let mut per_row: Vec<Vec<OverlayCell>> = (0..n_rows).map(|_| vec![None; width]).collect();
    for &(r, c, ch, fg) in &overlay {
        if r < n_rows && c < width {
            per_row[r][c] = Some((ch, fg));
        }
    }

    for (ri, &(gr, gg, gb)) in dec.ground_colors.iter().enumerate() {
        for col in 0..width {
            if let Some((ch, (or, og, ob))) = per_row[ri][col] {
                if want_color {
                    out.push_str(&ansi_fg(or, og, ob));
                }
                out.push(ch);
            } else {
                if want_color {
                    out.push_str(&ansi_fg(gr, gg, gb));
                }
                let gc = dec.ground_chars[col % dec.ground_chars.len()];
                out.push(gc);
            }
        }
        if want_color {
            out.push_str(ansi_reset());
        }
        out.push('\n');
    }

    out
}

fn build_scene(
    theme: &dyn Theme,
    width: usize,
    height: usize,
    seed: u64,
    mode: &Mode,
    style: Style,
    algorithm: Algorithm,
) -> Scene {
    if let Some(t) = theme.as_any().downcast_ref::<TreeTheme>() {
        let ts = match style {
            Style::Upright => TreeStyle::Upright,
            Style::Wide => TreeStyle::Wide,
            Style::Cascade => TreeStyle::Cascade,
            Style::Windswept => TreeStyle::Windswept,
        };
        t.generate_styled(seed, width, height, mode, GROWTH_STEP_FULL, ts)
    } else if let Some(b) = theme.as_any().downcast_ref::<BonsaiTheme>() {
        match algorithm {
            Algorithm::Sca => b.generate_styled(seed, width, height, mode, GROWTH_STEP_FULL, style),
            Algorithm::Recursive => {
                b.generate_recursive(seed, width, height, mode, GROWTH_STEP_FULL, style)
            }
        }
    } else {
        theme.generate(seed, width, height, mode, GROWTH_STEP_FULL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes::bonsai::BonsaiTheme;

    #[test]
    fn render_respects_bonsai_style() {
        let theme = BonsaiTheme;
        let up = render(
            &theme,
            120,
            40,
            42,
            &Mode::Standard,
            Style::Upright,
            Algorithm::Sca,
            ColorDepth::Off,
        );
        let wide = render(
            &theme,
            120,
            40,
            42,
            &Mode::Standard,
            Style::Wide,
            Algorithm::Sca,
            ColorDepth::Off,
        );
        assert_ne!(up, wide, "static render must differ between styles");
    }

    #[test]
    fn render_respects_bonsai_algorithm() {
        let theme = BonsaiTheme;
        let sca = render(
            &theme,
            120,
            40,
            42,
            &Mode::Standard,
            Style::Upright,
            Algorithm::Sca,
            ColorDepth::Off,
        );
        let rec = render(
            &theme,
            120,
            40,
            42,
            &Mode::Standard,
            Style::Upright,
            Algorithm::Recursive,
            ColorDepth::Off,
        );
        assert_ne!(sca, rec, "static render must differ between algorithms");
    }
}
