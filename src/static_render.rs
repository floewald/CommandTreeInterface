//! Encode the same styled rows the TUI displays, without its panels.
use std::fmt::Write;

use crate::{app::App, color::ansi_reset, render};
use ratatui::style::Color;

pub fn render(app: &App, width: usize, height: usize) -> String {
    let mut out = String::new();
    for line in render::lines(app, width, height) {
        let mut fg = Color::Reset;
        let mut bg = Color::Reset;
        for span in line.spans {
            let next_fg = app.depth.map_color(span.style.fg.unwrap_or_default());
            let next_bg = app.depth.map_color(span.style.bg.unwrap_or_default());
            if next_fg != fg {
                set_color(&mut out, next_fg, 30);
                fg = next_fg;
            }
            if next_bg != bg {
                set_color(&mut out, next_bg, 40);
                bg = next_bg;
            }
            out.push_str(&span.content);
        }
        if fg != Color::Reset || bg != Color::Reset {
            out.push_str(ansi_reset());
        }
        out.push('\n');
    }
    out
}

// SGR uses 30–37 for foreground, 40–47 for background, +60 for bright colours.
fn set_color(out: &mut String, color: Color, base: u8) {
    match color {
        Color::Rgb(r, g, b) => write!(out, "\x1b[{};2;{r};{g};{b}m", base + 8),
        Color::Indexed(i @ 0..=7) => write!(out, "\x1b[{}m", base + i),
        Color::Indexed(i @ 8..=15) => write!(out, "\x1b[{}m", base + 60 + i - 8),
        Color::Indexed(i) => write!(out, "\x1b[{};5;{i}m", base + 8),
        _ => write!(out, "\x1b[{}m", base + 9),
    }
    .expect("writing to a String cannot fail");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::MAX_ITER;
    use crate::cli::{Algorithm, Mode, Style, Theme};
    use crate::color::ColorDepth;

    fn bonsai() -> App {
        let mut app = App::new(
            42,
            Mode::Standard,
            Style::Upright,
            Algorithm::Sca,
            Theme::Bonsai,
        );
        app.growth_step = MAX_ITER - 1;
        app.depth = ColorDepth::Off;
        app
    }

    #[test]
    fn render_respects_bonsai_style() {
        let mut app = bonsai();
        let up = render(&app, 120, 40);
        app.cycle_style();
        assert_ne!(up, render(&app, 120, 40));
    }

    #[test]
    fn render_respects_bonsai_algorithm() {
        let mut app = bonsai();
        let sca = render(&app, 120, 40);
        app.algorithm = Algorithm::Recursive;
        assert_ne!(sca, render(&app, 120, 40));
    }

    #[test]
    fn plain_text_export_preserves_original_art() {
        let mut app = bonsai();
        let ascii = render(&app, 80, 24);
        assert!(!ascii.contains('\x1b'));
        app.ascii = true;
        assert_eq!(ascii, render(&app, 80, 24));
    }

    #[test]
    fn every_landscape_has_distinct_plain_text_art() {
        use clap::ValueEnum;
        let mut app = bonsai();
        let mut seen = std::collections::HashSet::new();
        for &theme in Theme::value_variants() {
            if matches!(theme.artwork(), crate::pixel::Artwork::Landscape(..)) {
                app.theme = theme;
                let text = render(&app, 80, 24);
                assert!(text.is_ascii() && !text.contains('\x1b') && !text.trim().is_empty());
                assert_eq!(text.lines().count(), 24);
                assert!(text.lines().all(|l| l.len() == 80));
                assert!(seen.insert(text), "{theme:?}");
            }
        }
    }

    #[test]
    fn pixel_output_honours_color_depth_and_resets_each_row() {
        let mut app = bonsai();
        app.depth = ColorDepth::True;
        let rgb = render(&app, 80, 24);
        assert!(rgb.contains("\x1b[38;2;") && rgb.contains("\x1b[48;2;"));
        assert_eq!(rgb.lines().count(), 24);
        assert!(rgb
            .lines()
            .all(|l| l.ends_with(ansi_reset()) && l.matches('▀').count() == 80));
        app.depth = ColorDepth::C256;
        let indexed = render(&app, 80, 24);
        assert!(indexed.contains("38;5;") && indexed.contains("48;5;"));
        assert!(!indexed.contains("38;2;"));
        app.depth = ColorDepth::C16;
        let ansi = render(&app, 80, 24);
        assert!(ansi.contains("\x1b[") && !ansi.contains(';'));
    }
}
