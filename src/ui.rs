use rand::{rngs::StdRng, SeedableRng};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::cli::Mode;
use crate::color::Palette;
use crate::tree::{
    branch_char_from_neighbors, compute_leaf_overlay, day_and_month_today, nature_fact_today,
    palette_for_mode, LEAF_CHARS,
};
use crate::turtle::{bonsai_lsystem, interpret, CellKind, Grid, TurtleConfig};

pub fn draw(frame: &mut Frame, seed: u64, mode: &Mode) {
    let area = frame.area();

    // fill background
    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(26, 27, 38))),
        area,
    );

    let info_height = 4u16;
    let tree_height = area.height.saturating_sub(info_height);

    let chunks = Layout::vertical([
        Constraint::Length(tree_height),
        Constraint::Length(info_height),
    ])
    .split(area);

    let tree_text = build_tree_text(seed, mode, area.width, tree_height);
    frame.render_widget(Paragraph::new(tree_text), chunks[0]);
    frame.render_widget(build_info_panel(), chunks[1]);
}

fn build_tree_text(seed: u64, mode: &Mode, width: u16, height: u16) -> Text<'static> {
    let mut rng = StdRng::seed_from_u64(seed);
    let palette = palette_for_mode(mode);

    let tree_h = (height as usize).max(10);
    let tree_w = (width as usize).min(120);
    let step_len = (tree_h as f64 * 0.85) / 15.0;

    let sys = bonsai_lsystem();
    let lstring = sys.expand(5, &mut rng);
    let cfg = TurtleConfig {
        step_len: step_len.max(1.0),
        angle_deg: 25.0,
    };
    let grid = interpret(&lstring, tree_w, tree_h, &cfg);
    let overlay = compute_leaf_overlay(&grid, &mut rng);

    let h_offset = (width as usize).saturating_sub(tree_w) / 2;

    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.extend(tree_grid_lines(&grid, &overlay, &palette, h_offset));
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
) -> Vec<Line<'static>> {
    let mut lines = Vec::with_capacity(grid.height);
    for row in 0..grid.height {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if h_offset > 0 {
            spans.push(Span::raw(" ".repeat(h_offset)));
        }
        for col in 0..grid.width {
            spans.push(cell_span(grid, overlay, palette, row, col));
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
) -> Span<'static> {
    if let Some(idx) = overlay[row][col] {
        let ch = LEAF_CHARS[idx % LEAF_CHARS.len()];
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
                // bare leaf marker not reached by scatter — use row as fallback index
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
        "  \\___________________/",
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
    let header = format!("{:02}/{:02} TODAY IN NATURE", day, month);
    let fact = nature_fact_today();

    let text = Text::from(vec![
        Line::from(Span::styled(
            header,
            Style::default().fg(Color::Rgb(180, 180, 60)),
        )),
        Line::from(Span::styled(
            fact,
            Style::default().fg(Color::Rgb(200, 200, 200)),
        )),
    ]);

    Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Rgb(74, 154, 58))),
    )
}
