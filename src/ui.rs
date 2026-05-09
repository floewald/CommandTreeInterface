use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;
use crate::theme::Layer;
use crate::tree::{day_and_month_today, nature_fact_today};
use crate::turtle::interpret;

const POT_HEIGHT: usize = 4;
const GROUND_HEIGHT: usize = 2;

const POT_ART: [&str; 4] = [
    "\\________.-./|||.________/",
    " \\          ~           /",
    "  \\____________________/",
    "   ─                  ─",
];

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(26, 27, 38))),
        area,
    );

    let info_height = 3u16;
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
    let reserved = POT_HEIGHT + GROUND_HEIGHT;
    let tree_h = (height as usize).saturating_sub(reserved).max(6);
    let tree_w = (width as usize).min(120);

    let cfg = app.theme.turtle_config(tree_h);
    let grid = interpret(app.current_lstring(), tree_w, tree_h, &cfg);
    let scene = app.theme.render_grid(&grid, app.seed, &app.mode);

    let h_offset = (width as usize).saturating_sub(tree_w) / 2;

    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.extend(scene_to_lines(&scene, h_offset, app));
    lines.extend(pot_lines(width as usize));
    lines.extend(ground_lines(width as usize));

    Text::from(lines)
}

#[allow(clippy::needless_range_loop)]
fn scene_to_lines(
    scene: &crate::theme::Scene,
    h_offset: usize,
    app: &App,
) -> Vec<Line<'static>> {
    let leaf_chars = app.theme.leaf_chars();
    let mut lines = Vec::with_capacity(scene.height);

    for row in 0..scene.height {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if h_offset > 0 {
            spans.push(Span::raw(" ".repeat(h_offset)));
        }
        for col in 0..scene.width {
            let span = match &scene.cells[row][col] {
                None => Span::raw(" "),
                Some(cell) => {
                    let ch = if cell.layer == Layer::Leaf && app.is_idle() {
                        // Rustle: drift char index slowly via tick + position offset.
                        let jitter = (app.tick / 20)
                            .wrapping_add(row as u64 * 7)
                            .wrapping_add(col as u64 * 13) as usize;
                        leaf_chars
                            [(cell.variant_idx.wrapping_add(jitter)) % leaf_chars.len()]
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

fn pot_lines(width: usize) -> Vec<Line<'static>> {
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
                Style::default().fg(Color::Rgb(74, 154, 58)),
            )),
    )
}
