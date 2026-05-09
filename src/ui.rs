use rand::{rngs::StdRng, SeedableRng};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;
use crate::color::Palette;
use crate::tree::{
    branch_char_from_neighbors, compute_leaf_overlay, day_and_month_today, nature_fact_today,
    palette_for_mode, LEAF_CHARS,
};
use crate::turtle::{interpret, CellKind, Grid, TurtleConfig};

const POT_HEIGHT: usize = 4;
const GROUND_HEIGHT: usize = 2;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(26, 27, 38))),
        area,
    );

    let info_height = 3u16; // top border (with date) + fact line + bottom border
    let tree_area_height = area.height.saturating_sub(info_height);

    let chunks = Layout::vertical([
        Constraint::Length(tree_area_height),
        Constraint::Length(info_height),
    ])
    .split(area);

    let tree_text = build_tree_text(app, area.width, tree_area_height);
    frame.render_widget(Paragraph::new(tree_text), chunks[0]);
    frame.render_widget(build_info_panel(), chunks[1]);
}

fn build_tree_text(app: &App, width: u16, height: u16) -> Text<'static> {
    let palette = palette_for_mode(&app.mode);

    // Reserve rows so the pot and ground fit within the widget area.
    let reserved = POT_HEIGHT + GROUND_HEIGHT;
    let tree_h = (height as usize).saturating_sub(reserved).max(6);
    let tree_w = (width as usize).min(120);
    let step_len = (tree_h as f64 * 0.85) / 15.0;

    let cfg = TurtleConfig {
        step_len: step_len.max(1.0),
        angle_deg: 25.0,
    };
    let grid = interpret(app.current_lstring(), tree_w, tree_h, &cfg);

    // Scatter positions are fixed by seed (stable structure).
    // Only the char selection jitters in idle phase (leaf rustle).
    let mut scatter_rng = StdRng::seed_from_u64(app.seed);
    let overlay = compute_leaf_overlay(&grid, &mut scatter_rng);

    let h_offset = (width as usize).saturating_sub(tree_w) / 2;

    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.extend(tree_grid_lines(&grid, &overlay, &palette, h_offset, app));
    lines.extend(pot_lines(width as usize));
    lines.extend(ground_lines(width as usize));

    Text::from(lines)
}

#[allow(clippy::needless_range_loop)]
fn tree_grid_lines(
    grid: &Grid,
    overlay: &[Vec<Option<usize>>],
    palette: &Palette,
    h_offset: usize,
    app: &App,
) -> Vec<Line<'static>> {
    let mut lines = Vec::with_capacity(grid.height);
    for row in 0..grid.height {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if h_offset > 0 {
            spans.push(Span::raw(" ".repeat(h_offset)));
        }
        for col in 0..grid.width {
            spans.push(cell_span(grid, overlay, palette, row, col, app));
        }
        lines.push(Line::from(spans));
    }
    lines
}

fn cell_span(
    grid: &Grid,
    overlay: &[Vec<Option<usize>>],
    palette: &Palette,
    row: usize,
    col: usize,
    app: &App,
) -> Span<'static> {
    if let Some(idx) = overlay[row][col] {
        // Leaf rustle: in Idle phase, slowly drift the char index using tick + position.
        // Dividing tick by 4 slows the shimmer to ~2.5 changes/sec at 100 ms ticks.
        let jitter = if app.is_idle() {
            (app.tick / 20)
                .wrapping_add(row as u64 * 7)
                .wrapping_add(col as u64 * 13) as usize
        } else {
            0
        };
        let ch = LEAF_CHARS[idx.wrapping_add(jitter) % LEAF_CHARS.len()];
        let (r, g, b) = palette.leaf_color((row + col) % palette.leaves.len());
        Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(r, g, b)))
    } else {
        match grid.cells[row][col] {
            Some(CellKind::Trunk) => {
                let ch = branch_char_from_neighbors(grid, row, col);
                let (r, g, b) = palette.trunk_color(row % palette.trunk.len());
                Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(r, g, b)))
            }
            Some(CellKind::Branch) => {
                let ch = branch_char_from_neighbors(grid, row, col);
                let shade = (row % 2) + 1;
                let (r, g, b) = palette.trunk_color(shade % palette.trunk.len());
                Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(r, g, b)))
            }
            Some(CellKind::Leaf) => {
                let ch = LEAF_CHARS[row % LEAF_CHARS.len()];
                let (r, g, b) = palette.leaf_color(row % palette.leaves.len());
                Span::styled(ch.to_string(), Style::default().fg(Color::Rgb(r, g, b)))
            }
            None => Span::raw(" "),
        }
    }
}

fn pot_lines(width: usize) -> Vec<Line<'static>> {
    const POT_ART: [&str; 4] = [
        "\\________.-./|||.________/",
        " \\          ~           /",
        "  \\____________________/",
        "   ─────────────────",
    ];
    let pot_max = POT_ART[0].chars().count();
    let pad = " ".repeat(width.saturating_sub(pot_max) / 2);
    let style = Style::default().fg(Color::Rgb(120, 120, 120));

    POT_ART
        .iter()
        .map(|art| {
            Line::from(vec![
                Span::raw(pad.clone()),
                Span::styled(art.to_string(), style),
            ])
        })
        .collect()
}

fn ground_lines(width: usize) -> Vec<Line<'static>> {
    const CHARS: [char; 7] = [',', '.', '~', '.', ',', '~', ','];
    let ground: String = (0..width).map(|i| CHARS[i % CHARS.len()]).collect();
    vec![
        Line::from(Span::styled(
            ground.clone(),
            Style::default().fg(Color::Rgb(60, 100, 30)),
        )),
        Line::from(Span::styled(
            ground,
            Style::default().fg(Color::Rgb(90, 65, 25)),
        )),
    ]
}

fn build_info_panel<'a>() -> Paragraph<'a> {
    let (day, month) = day_and_month_today();
    let fact = nature_fact_today();
    // Date lives in the border title; content area shows only the fact.
    let title = format!(" {:02}/{:02} TODAY IN NATURE ", day, month);

    Paragraph::new(Text::from(Line::from(Span::styled(
        fact,
        Style::default().fg(Color::Rgb(200, 200, 200)),
    ))))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(74, 154, 58)))
            .title(Span::styled(
                title,
                Style::default().fg(Color::Rgb(180, 180, 60)),
            )),
    )
}
