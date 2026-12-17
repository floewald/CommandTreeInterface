use clap::ValueEnum;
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

    let info_height: u16 = if app.show_info && area.height >= 12 && area.width >= 36 {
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
        frame.render_widget(build_info_panel(app, area.width), chunks[1]);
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

fn build_info_panel(app: &App, width: u16) -> Paragraph<'static> {
    let (day, month) = day_and_month_today();
    let (title, fact) = app.theme.artwork().info();
    let moon = crate::moon::current();

    let left_title = Line::raw(format!(" {day:02}/{month:02} {title} "));
    let right_title = Line::raw(format!(" {} {} ", moon.symbol, moon.name));
    let hints = if app.depth == ColorDepth::Off {
        " ←/→ theme · ? help "
    } else if app.uses_pixels() {
        " ←/→ theme · p ASCII · ? help "
    } else {
        " ←/→ theme · p pixels · ? help "
    };

    let border_style = Style::default().fg(BORDER);
    let title_style = Style::default().fg(ACCENT);
    let moon_style = Style::default().fg(Color::Rgb(180, 200, 220));

    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title_bottom(Line::from(Span::styled(hints, moon_style)).alignment(Alignment::Right));
    if left_title.width() + right_title.width() + 4 <= usize::from(width) {
        block = block.title_top(right_title.style(moon_style).alignment(Alignment::Right));
    }
    block = block.title_top(left_title.style(title_style).alignment(Alignment::Left));
    Paragraph::new(Text::from(Line::from(Span::styled(
        fact,
        Style::default().fg(Color::Rgb(200, 200, 200)),
    ))))
    .block(block)
}

fn draw_help_overlay(frame: &mut Frame, area: Rect, app: &App) {
    let pixel_help = if app.depth == ColorDepth::Off {
        "pixel art requires colour"
    } else {
        "toggle pixel art / ASCII"
    };
    let controls = [
        ("p", pixel_help),
        ("t", "next theme  (←/→ to browse)"),
        ("r", "new seed"),
        ("m", "cycle colour mode"),
        ("v", "cycle style  (bonsai / tree)"),
        ("a", "cycle algorithm  (sca / recursive)"),
        ("g", "replay scene opening"),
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
    let choice = app.theme.to_possible_value().unwrap();
    let name = match app.theme.artwork() {
        crate::pixel::Artwork::Classic(theme, _) => theme.name(),
        crate::pixel::Artwork::Landscape(..) => choice.get_name(),
    };
    text.push(Line::raw(
        format!("  --theme {name} --mode {:?}", app.mode).to_ascii_lowercase(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{Algorithm, Mode, Style, Theme};
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn help_shows_reproducible_flags_over_every_scene() {
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        for &theme in Theme::value_variants() {
            let mut app = App::new(42, Mode::Standard, Style::Upright, Algorithm::Sca, theme);
            for depth in [ColorDepth::True, ColorDepth::Off] {
                app.depth = depth;
                app.show_help = false;
                terminal.draw(|frame| draw(frame, &app)).unwrap();
                app.show_help = true;
                terminal.draw(|frame| draw(frame, &app)).unwrap();
                let screen: String = terminal
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect();
                let option = theme.to_possible_value().unwrap();
                assert!(
                    screen.contains(&format!("--theme {} --mode standard", option.get_name())),
                    "{theme:?}"
                );
                assert!(screen.contains("--seed 42"));
                assert_eq!(screen.contains("--ascii"), depth == ColorDepth::Off);
            }
        }
    }
}
