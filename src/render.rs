//! Scene selection and terminal rows shared by the TUI and static output.

use crate::app::App;
use crate::cli::{Algorithm, Mode, Theme};
use crate::theme::{Layer, Scene};
use crate::themes::{BonsaiTheme, TreeTheme};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

pub fn scene(app: &App, width: usize, height: usize, mode: &Mode) -> Scene {
    let (seed, step, style) = (app.seed, app.growth_step, app.style);
    match app.theme {
        Theme::Tree => TreeTheme.generate_styled(seed, width, height, mode, step, style),
        Theme::Bonsai => match app.algorithm {
            Algorithm::Sca => BonsaiTheme.generate_styled(seed, width, height, mode, step, style),
            Algorithm::Recursive => {
                BonsaiTheme.generate_recursive(seed, width, height, mode, step, style)
            }
        },
        theme => theme.definition().generate(seed, width, height, mode, step),
    }
}

pub fn lines(app: &App, width: usize, height: usize) -> Vec<Line<'static>> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let mode = app.mode.resolved();
    if app.uses_pixels() {
        return crate::pixel::lines(app, width, height, &mode);
    }
    let theme = app.theme.definition();
    let dec = theme.decoration();
    let reserved = dec.pot_lines.len() + dec.ground_colors.len();
    let scene_width = width.min(120);
    let scene_height = height.saturating_sub(reserved).max(6);
    let scene = scene(app, scene_width, scene_height, &mode);
    let mut lines = scene_to_lines(&scene, (width - scene_width) / 2, app);
    lines.extend(pot_lines(width, dec.pot_lines, dec.pot_color));
    let overlay = theme.ground_overlay(app.seed, &mode, width);
    lines.extend(ground_lines(
        width,
        dec.ground_chars,
        dec.ground_colors,
        &overlay,
    ));
    lines
}

fn scene_to_lines(scene: &crate::theme::Scene, h_offset: usize, app: &App) -> Vec<Line<'static>> {
    let leaf_chars = app.theme.definition().leaf_chars();
    let mut lines = Vec::with_capacity(scene.height);

    for (row, cells) in scene.cells.iter().enumerate() {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if h_offset > 0 {
            spans.push(Span::raw(" ".repeat(h_offset)));
        }
        for (col, cell) in cells.iter().enumerate() {
            let span = match cell {
                None => Span::raw(" "),
                Some(cell) => {
                    // Rustle a few leaves at a time. Veins, snow and the sun
                    // also occupy the leaf layer but have fixed glyphs.
                    let phase = ((row * 73) ^ (col * 151)) as u64;
                    let ch = if app.is_idle()
                        && cell.layer == Layer::Leaf
                        && leaf_chars.contains(&cell.ch)
                        && (app.tick / 5).wrapping_add(phase).is_multiple_of(9)
                    {
                        leaf_chars[(cell.variant_idx + 1) % leaf_chars.len()]
                    } else {
                        cell.ch
                    };
                    let (r, g, b) = cell.fg;
                    Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(r, g, b)))
                }
            };
            spans.push(span);
        }
        lines.push(Line::from(spans));
    }
    lines
}

fn pot_lines(
    width: usize,
    art: &'static [&'static str],
    color: (u8, u8, u8),
) -> Vec<Line<'static>> {
    let pot_max = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let pad = " ".repeat(width.saturating_sub(pot_max) / 2);
    let style = Style::default().fg(Color::Rgb(color.0, color.1, color.2));

    art.iter()
        .map(|line| {
            Line::from(vec![
                Span::raw(pad.clone()),
                Span::styled(line.to_string(), style),
            ])
        })
        .collect()
}

fn ground_lines(
    width: usize,
    chars: &'static [char],
    colors: &'static [(u8, u8, u8)],
    overlay: &[crate::theme::GroundCell],
) -> Vec<Line<'static>> {
    // Group overlay cells by row for O(1) lookup per cell.
    type Cell = Option<(char, (u8, u8, u8))>;
    let n_rows = colors.len();
    let mut per_row: Vec<Vec<Cell>> = (0..n_rows).map(|_| vec![None; width]).collect();
    for &(r, c, ch, fg) in overlay {
        if r < n_rows && c < width {
            per_row[r][c] = Some((ch, fg));
        }
    }

    colors
        .iter()
        .enumerate()
        .map(|(row_idx, &(r, g, b))| {
            let ground_style = Style::default().fg(Color::Rgb(r, g, b));
            let mut spans: Vec<Span<'static>> = Vec::with_capacity(width);
            for (col, &cell) in per_row[row_idx].iter().enumerate() {
                if let Some((ch, (or, og, ob))) = cell {
                    spans.push(Span::styled(
                        ch.to_string(),
                        Style::default().fg(Color::Rgb(or, og, ob)),
                    ));
                } else {
                    let ch = chars[col % chars.len()];
                    spans.push(Span::styled(ch.to_string(), ground_style));
                }
            }
            Line::from(spans)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::MAX_ITER, cli::Style};

    #[test]
    fn idle_ascii_rustle_preserves_the_disc_snow_and_leaf_veins() {
        for theme in [Theme::Fuji, Theme::Monstera] {
            let mut app = App::new(42, Mode::Standard, Style::Upright, Algorithm::Sca, theme);
            app.ascii = true;
            app.growth_step = MAX_ITER - 1;
            let initial = lines(&app, 80, 24);
            let leaves = theme.definition().leaf_chars();
            for _ in 0..45 {
                if app.on_tick() && app.is_idle() {
                    let updated = lines(&app, 80, 24);
                    for (before, after) in initial.iter().zip(updated) {
                        for (a, b) in before.to_string().chars().zip(after.to_string().chars()) {
                            assert!(a == b || (leaves.contains(&a) && leaves.contains(&b)));
                        }
                    }
                }
            }
        }
    }
}
