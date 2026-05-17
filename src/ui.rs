use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;
use crate::theme::Layer;
use crate::tree::day_and_month_today;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(26, 27, 38))),
        area,
    );

    let info_height: u16 = if app.show_info { 3 } else { 0 };
    let tree_area_height = area.height.saturating_sub(info_height);

    let chunks = Layout::vertical([
        Constraint::Length(tree_area_height),
        Constraint::Length(info_height),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(build_tree_text(app, area.width, tree_area_height)),
        chunks[0],
    );

    if app.show_info {
        frame.render_widget(build_info_panel(app), chunks[1]);
    }

    if app.show_help {
        draw_help_overlay(frame, area);
    }
}

fn build_tree_text(app: &App, width: u16, height: u16) -> Text<'static> {
    // Theme-derived heights: a tree theme has a 4-row pot + 2-row ground;
    // Mt Fuji has 0-row pot + 2-row water; etc. The Decoration trait gives
    // us the actual sizes so the scene grid shrinks/grows accordingly.
    let dec = app.theme.decoration();
    let reserved = dec.pot_lines.len() + dec.ground_colors.len();
    let tree_h = (height as usize).saturating_sub(reserved).max(6);
    let tree_w = (width as usize).min(120);

    // generate_styled() respects --style / v-key for tree and bonsai themes.
    use crate::themes::bonsai::BonsaiTheme;
    use crate::themes::tree::{TreeStyle, TreeTheme};
    let scene = if let Some(tree) = app.theme.as_any().downcast_ref::<TreeTheme>() {
        let ts = match app.style {
            crate::cli::Style::Upright => TreeStyle::Upright,
            crate::cli::Style::Wide => TreeStyle::Wide,
            crate::cli::Style::Cascade => TreeStyle::Cascade,
            crate::cli::Style::Windswept => TreeStyle::Windswept,
        };
        tree.generate_styled(app.seed, tree_w, tree_h, &app.mode, app.growth_step, ts)
    } else if let Some(bonsai) = app.theme.as_any().downcast_ref::<BonsaiTheme>() {
        match app.algorithm {
            crate::cli::Algorithm::Sca => bonsai.generate_styled(
                app.seed,
                tree_w,
                tree_h,
                &app.mode,
                app.growth_step,
                app.style,
            ),
            crate::cli::Algorithm::Recursive => bonsai.generate_recursive(
                app.seed,
                tree_w,
                tree_h,
                &app.mode,
                app.growth_step,
                app.style,
            ),
        }
    } else {
        app.theme
            .generate(app.seed, tree_w, tree_h, &app.mode, app.growth_step)
    };

    let h_offset = (width as usize).saturating_sub(tree_w) / 2;

    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.extend(scene_to_lines(&scene, h_offset, app));
    lines.extend(pot_lines(width as usize, dec.pot_lines, dec.pot_color));
    let overlay = app
        .theme
        .ground_overlay(app.seed, &app.mode, width as usize);
    lines.extend(ground_lines(
        width as usize,
        dec.ground_chars,
        dec.ground_colors,
        &overlay,
    ));

    Text::from(lines)
}

#[allow(clippy::needless_range_loop)]
fn scene_to_lines(scene: &crate::theme::Scene, h_offset: usize, app: &App) -> Vec<Line<'static>> {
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
                        let jitter = (app.tick / 20)
                            .wrapping_add(row as u64 * 7)
                            .wrapping_add(col as u64 * 13)
                            as usize;
                        leaf_chars[(cell.variant_idx.wrapping_add(jitter)) % leaf_chars.len()]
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
    let pot_max = art.first().map(|l| l.chars().count()).unwrap_or(0);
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
            for col in 0..width {
                if let Some((ch, (or, og, ob))) = per_row[row_idx][col] {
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

fn build_info_panel<'a>(app: &App) -> Paragraph<'a> {
    let (day, month) = day_and_month_today();
    let fact = app.theme.info_fact();
    let moon = crate::moon::current();

    let left_title = format!(" {:02}/{:02} {} ", day, month, app.theme.info_title());
    let right_title = format!(" {} {} ", moon.symbol, moon.name);

    let border_style = Style::default().fg(Color::Rgb(74, 154, 58));
    let title_style = Style::default().fg(Color::Rgb(74, 154, 58));
    let moon_style = Style::default().fg(Color::Rgb(180, 200, 220));

    Paragraph::new(Text::from(Line::from(Span::styled(
        fact,
        Style::default().fg(Color::Rgb(200, 200, 200)),
    ))))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style)
            .title_top(Line::from(Span::styled(left_title, title_style)).alignment(Alignment::Left))
            .title_top(
                Line::from(Span::styled(right_title, moon_style)).alignment(Alignment::Right),
            ),
    )
}

fn draw_help_overlay(frame: &mut Frame, area: Rect) {
    const LINES: &[(&str, &str)] = &[
        ("r", "new tree  (random seed)"),
        ("m", "cycle colour mode"),
        ("v", "cycle tree style  (bonsai only)"),
        ("a", "cycle algorithm  (sca / recursive)"),
        ("g", "replay growth animation"),
        ("s", "toggle info panel"),
        ("?", "toggle this help"),
        ("q", "quit"),
    ];
    let w: u16 = 40;
    let h: u16 = LINES.len() as u16 + 2; // content + top/bottom borders
    let popup = centered_rect(w, h, area);

    frame.render_widget(Clear, popup);

    let text: Vec<Line> = LINES
        .iter()
        .map(|(key, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("  {key}  "),
                    Style::default()
                        .fg(Color::Rgb(180, 180, 60))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    desc.to_string(),
                    Style::default().fg(Color::Rgb(200, 200, 200)),
                ),
            ])
        })
        .collect();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(74, 154, 58)))
        .title(Span::styled(
            " controls ",
            Style::default().fg(Color::Rgb(180, 180, 60)),
        ))
        .style(Style::default().bg(Color::Rgb(26, 27, 38)));

    frame.render_widget(Paragraph::new(text).block(block), popup);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
