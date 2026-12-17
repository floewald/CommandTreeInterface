use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::app::App;
use crate::color::ColorDepth;
use crate::tree::day_and_month_today;

const BORDER: Color = Color::Rgb(132, 121, 177);
const ACCENT: Color = Color::Rgb(255, 202, 143);

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(26, 27, 38))),
        area,
    );

    let info_height: u16 = if app.show_info && area.height >= 8 {
        3
    } else {
        0
    };
    let tree_area_height = area.height.saturating_sub(info_height);

    let chunks = Layout::vertical([
        Constraint::Length(tree_area_height),
        Constraint::Length(info_height),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(crate::render::lines(
            app,
            area.width.into(),
            tree_area_height.into(),
        )),
        chunks[0],
    );

    if info_height > 0 {
        frame.render_widget(build_info_panel(app), chunks[1]);
    }

    if app.show_help {
        draw_help_overlay(frame, area, app);
    }

    // Apply the same depth to the art and all ratatui chrome.
    if app.depth != ColorDepth::True {
        for cell in &mut frame.buffer_mut().content {
            cell.fg = app.depth.map_color(cell.fg);
            cell.bg = app.depth.map_color(cell.bg);
        }
    }
}

fn build_info_panel<'a>(app: &App) -> Paragraph<'a> {
    let (day, month) = day_and_month_today();
    let fact = app.theme.definition().info_fact();
    let moon = crate::moon::current();

    let left_title = format!(
        " {:02}/{:02} {} ",
        day,
        month,
        app.theme.definition().info_title()
    );
    let right_title = format!(" {} {} ", moon.symbol, moon.name);
    let hints = if app.depth == ColorDepth::Off {
        " t theme · ? help "
    } else if app.uses_pixels() {
        " t theme · p ASCII · ? help "
    } else {
        " t theme · p pixels · ? help "
    };

    let border_style = Style::default().fg(BORDER);
    let title_style = Style::default().fg(ACCENT);
    let moon_style = Style::default().fg(Color::Rgb(180, 200, 220));

    Paragraph::new(Text::from(Line::from(Span::styled(
        fact,
        Style::default().fg(Color::Rgb(200, 200, 200)),
    ))))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(border_style)
            .title_bottom(Line::from(Span::styled(hints, moon_style)).alignment(Alignment::Right))
            .title_top(Line::from(Span::styled(left_title, title_style)).alignment(Alignment::Left))
            .title_top(
                Line::from(Span::styled(right_title, moon_style)).alignment(Alignment::Right),
            ),
    )
}

fn draw_help_overlay(frame: &mut Frame, area: Rect, app: &App) {
    let pixel_help = if app.depth == ColorDepth::Off {
        "pixel art requires colour"
    } else {
        "toggle pixel art / ASCII"
    };
    let controls = [
        ("p", pixel_help),
        ("t", "next theme"),
        ("r", "new seed"),
        ("m", "cycle colour mode"),
        ("v", "cycle style  (bonsai / tree)"),
        ("a", "cycle algorithm  (sca / recursive)"),
        ("g", "replay growth animation"),
        ("s", "toggle info panel"),
        ("?", "toggle this help"),
        ("q", "quit"),
    ];
    let w: u16 = 46;
    let is_tree = matches!(
        app.theme,
        crate::cli::Theme::Tree | crate::cli::Theme::Bonsai
    );
    let h: u16 = controls.len() as u16 + 5 + u16::from(is_tree);
    let popup = centered_rect(w, h, area);

    frame.render_widget(Clear, popup);

    let mut text: Vec<Line> = controls
        .iter()
        .map(|(key, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("  {key}  "),
                    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
                ),
                Span::styled(*desc, Style::default().fg(Color::Rgb(200, 200, 200))),
            ])
        })
        .collect();

    text.push(Line::raw(""));
    let renderer = if app.uses_pixels() { "" } else { " --ascii" };
    text.push(Line::raw(format!("  --seed {}{renderer}", app.seed)));
    text.push(Line::raw(
        format!(
            "  --theme {} --mode {:?}",
            app.theme.definition().name(),
            app.mode
        )
        .to_ascii_lowercase(),
    ));
    if is_tree {
        let mut flags = format!("  --style {:?}", app.style);
        if app.theme == crate::cli::Theme::Bonsai {
            flags.push_str(&format!(" --algorithm {:?}", app.algorithm));
        }
        text.push(Line::raw(flags.to_ascii_lowercase()));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER))
        .title(Span::styled(" controls ", Style::default().fg(ACCENT)))
        .style(Style::default().bg(Color::Rgb(26, 27, 38)));

    frame.render_widget(Paragraph::new(text).block(block), popup);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
