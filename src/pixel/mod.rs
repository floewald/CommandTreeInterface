//! Two square pixels per character. The upper half uses the foreground and
//! the lower half uses the background, so no terminal graphics protocol is needed.
mod fuji;
mod monstera;
mod plants;

use crate::app::App;
use crate::cli::{Mode, Theme};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

type Rgb = (u8, u8, u8);

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<Rgb>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![(0, 0, 0); width * height],
        }
    }

    fn set(&mut self, x: i32, y: i32, color: Rgb) {
        if (x as usize) < self.width && (y as usize) < self.height {
            self.pixels[y as usize * self.width + x as usize] = color;
        }
    }

    fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        ((x as usize) < self.width && (y as usize) < self.height)
            .then(|| self.pixels[y as usize * self.width + x as usize])
    }

    fn lines(&self) -> Vec<Line<'static>> {
        let rgb = |(r, g, b)| Color::Rgb(r, g, b);
        self.pixels
            .chunks_exact(2 * self.width)
            .map(|pair| {
                let (top, bottom) = pair.split_at(self.width);
                let mut spans = Vec::new();
                let mut x = 0;
                while x < self.width {
                    let style = Style::default().fg(rgb(top[x])).bg(rgb(bottom[x]));
                    // Long runs of sky need only a single span.
                    let start = x;
                    x += 1;
                    while x < self.width && top[x] == top[start] && bottom[x] == bottom[start] {
                        x += 1;
                    }
                    spans.push(Span::styled("▀".repeat(x - start), style));
                }
                Line::from(spans)
            })
            .collect()
    }
}

pub fn lines(app: &App, width: usize, height: usize, mode: &Mode) -> Vec<Line<'static>> {
    let mut canvas = Canvas::new(width, 2 * height);
    match app.theme {
        Theme::Fuji => fuji::draw(&mut canvas, app.seed, mode, app.growth_step, app.tick),
        _ => plants::draw(&mut canvas, app, mode),
    }
    canvas.lines()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::MAX_ITER;
    use crate::cli::{Algorithm, Style};
    use clap::ValueEnum;

    #[test]
    fn upper_and_lower_pixels_keep_independent_colours() {
        let mut canvas = Canvas::new(2, 2);
        for x in 0..2 {
            canvas.set(x, 0, (1, 2, 3));
            canvas.set(x, 1, (4, 5, 6));
        }
        let rows = canvas.lines();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].spans.len(), 1);
        let run = &rows[0].spans[0];
        assert_eq!(run.content, "▀▀");
        assert_eq!(run.style.fg, Some(Color::Rgb(1, 2, 3)));
        assert_eq!(run.style.bg, Some(Color::Rgb(4, 5, 6)));
    }

    #[test]
    fn every_theme_is_seeded_and_grows_within_the_viewport() {
        for &theme in Theme::value_variants() {
            let mut app = App::new(42, Mode::Blossom, Style::Upright, Algorithm::Sca, theme);
            let first = crate::render::lines(&app, 80, 21);
            app.growth_step = MAX_ITER - 1;
            let grown = crate::render::lines(&app, 80, 21);
            assert_ne!(first, grown, "{theme:?}");
            assert_eq!(grown, crate::render::lines(&app, 80, 21));
            app.seed = u64::MAX;
            assert_ne!(grown, crate::render::lines(&app, 80, 21));
            for (w, h) in [(0, 0), (1, 1), (12, 4), (81, 23), (140, 40)] {
                let frame = crate::render::lines(&app, w, h);
                assert_eq!(frame.len(), h);
                assert!(frame.iter().all(|row| row.width() == w));
            }
        }
    }

    #[test]
    fn pixel_bonsai_uses_style_algorithm_and_season() {
        let mut app = App::new(
            42,
            Mode::Standard,
            Style::Wide,
            Algorithm::Sca,
            Theme::Bonsai,
        );
        app.growth_step = MAX_ITER - 1;
        let wide = crate::render::lines(&app, 100, 28);
        app.style = Style::Upright;
        let upright = crate::render::lines(&app, 100, 28);
        assert_ne!(wide, upright);
        app.algorithm = Algorithm::Recursive;
        assert_ne!(upright, crate::render::lines(&app, 100, 28));
        app.algorithm = Algorithm::Sca;
        app.mode = Mode::Autumn;
        assert_ne!(upright, crate::render::lines(&app, 100, 28));
    }
}
