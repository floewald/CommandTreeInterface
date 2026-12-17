//! Two square pixels per character. The upper half uses the foreground and
//! the lower half uses the background, so no terminal graphics protocol is needed.
mod alley;
mod cabin;
mod cafe;
mod canvas;
mod forest;
mod fuji;
mod hillside;
mod islands;
mod meadows;
mod monstera;
mod plants;
mod rooftop;
mod sakura;
mod seaside;
mod shrine;
mod tram;

use crate::app::App;
use crate::cli::{Mode, Theme};
use crate::themes::{BonsaiTheme, FujiTheme, MonsteraTheme, TreeTheme};
use canvas::{mix, Canvas, Rgb};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

/// Older themes have bespoke character art. The new landscapes share a
/// single composition between colour rendering and plain-text exports.
pub enum Artwork {
    Classic(
        &'static dyn crate::theme::Theme,
        fn(&mut Canvas, &App, &Mode),
    ),
    Landscape(&'static str, &'static str, fn(&mut Canvas, u64, &Mode, u64)),
}

impl Artwork {
    pub fn info(&self) -> (&'static str, &'static str) {
        match self {
            Self::Classic(theme, _) => (theme.info_title(), theme.info_fact()),
            Self::Landscape(title, caption, _) => (title, caption),
        }
    }
}

impl Theme {
    pub fn artwork(self) -> Artwork {
        use Artwork::{Classic, Landscape};
        match self {
            Self::Bonsai => Classic(&BonsaiTheme, plants::draw),
            Self::Fuji => Classic(&FujiTheme, |c, app, mode| {
                fuji::draw(c, app.seed, mode, app.growth_step, app.tick)
            }),
            Self::Monstera => Classic(&MonsteraTheme, |c, app, mode| {
                monstera::draw(c, app.seed, mode, app.growth_step, app.tick)
            }),
            Self::Tree => Classic(&TreeTheme, hillside::draw),
            Self::LastTram => Landscape(
                "THE LAST TRAM",
                "One more stop before the sun slips behind the hills.",
                tram::draw,
            ),
            Self::RainyCafe => Landscape(
                "RAINY CAFÉ",
                "A corner table, a hot cup and time to wait out the rain.",
                cafe::draw,
            ),
            Self::SummerMeadows => Landscape(
                "SUMMER MEADOWS",
                "A breeze carries the scent of cut grass across the fields.",
                meadows::draw,
            ),
            Self::LanternAlley => Landscape(
                "LANTERN ALLEY",
                "The last shop is closing. The cat has already settled in.",
                alley::draw,
            ),
            Self::SeasideCottage => Landscape(
                "SEASIDE COTTAGE",
                "The sheets on the line will smell of salt by morning.",
                seaside::draw,
            ),
            Self::EnchantedForest => Landscape(
                "ENCHANTED FOREST",
                "Follow the fireflies to the clearing under the old trees.",
                forest::draw,
            ),
            Self::WinterCabin => Landscape(
                "WINTER CABIN",
                "Another log on the fire. The trail outside is filling with snow.",
                cabin::draw,
            ),
            Self::RooftopStargazing => Landscape(
                "ROOFTOP STARGAZING",
                "Count the shooting stars until the last window goes dark.",
                rooftop::draw,
            ),
            Self::ForgottenShrine => Landscape(
                "THE FORGOTTEN SHRINE",
                "Petals gather on the steps. A stream runs through the moss.",
                shrine::draw,
            ),
            Self::SkyIslands => Landscape(
                "ISLANDS ABOVE THE CLOUDS",
                "The mail goes by airship on days when the wind is kind.",
                islands::draw,
            ),
            Self::Sakura => Landscape(
                "SAKURA",
                "A few pale blossoms have landed in the little pool.",
                sakura::draw,
            ),
        }
    }
}

impl Canvas {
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

    fn ascii_lines(&self) -> Vec<Line<'static>> {
        // Average a pair of rows. Bright areas have the densest glyphs on a dark terminal.
        const RAMP: &[u8] = b" .:-=+*#%@";
        self.pixels
            .chunks_exact(self.width * 2)
            .map(|pair| {
                let (top, bottom) = pair.split_at(self.width);
                Line::from(
                    top.iter()
                        .zip(bottom)
                        .map(|(&(r, g, b), &(rr, gg, bb))| {
                            let (r, g, b) = (r.midpoint(rr), g.midpoint(gg), b.midpoint(bb));
                            let luma = (3 * r as usize + 6 * g as usize + b as usize) / 10;
                            let glyph = RAMP[luma * RAMP.len() / 256] as char;
                            Span::styled(
                                glyph.to_string(),
                                Style::default().fg(Color::Rgb(r, g, b)),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    }
}

pub fn lines(
    app: &App,
    artwork: Artwork,
    width: usize,
    height: usize,
    mode: &Mode,
) -> Vec<Line<'static>> {
    let pixel_height = 2 * height;
    // The procedural bonsai grows directly in the terminal grid. Scenic
    // compositions need room for their foreground even on a tiny viewport.
    let (w, h) = if app.theme == Theme::Bonsai {
        (width, pixel_height)
    } else {
        let w = width.clamp(64, 320);
        (
            w,
            pixel_height.clamp(36.max((w * 5).div_ceil(13)), w * 20 / 29),
        )
    };
    let mut scene = Canvas::new(w, h);
    match artwork {
        Artwork::Classic(_, draw) => draw(&mut scene, app, mode),
        Artwork::Landscape(_, _, draw) => {
            draw(&mut scene, app.seed, mode, app.tick);
            if app.growth_step < crate::app::MAX_ITER - 1 {
                // A gentle fade from indigo, with the key shapes visible immediately.
                let amount = (app.growth_step + 1) as f32 / crate::app::MAX_ITER as f32;
                for rgb in &mut scene.pixels {
                    *rgb = mix((19, 20, 42), *rgb, amount.sqrt());
                }
            }
        }
    }
    let canvas = scene.fit(width, pixel_height);
    if app.uses_pixels() {
        canvas.lines()
    } else {
        canvas.ascii_lines()
    }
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
    fn landscapes_animate_after_opening_and_replay_the_same_frame() {
        for &theme in Theme::value_variants() {
            if !matches!(theme.artwork(), Artwork::Landscape(..)) {
                continue;
            }
            let mut app = App::new(42, Mode::Standard, Style::Upright, Algorithm::Sca, theme);
            while !app.is_idle() {
                app.on_tick();
            }
            let still = crate::render::lines(&app, 80, 21);
            assert!(app.on_tick());
            app.tick += 16;
            assert!(still != crate::render::lines(&app, 80, 21), "{theme:?}");
            app.replay_growth();
            while !app.is_idle() {
                app.on_tick();
            }
            assert!(still == crate::render::lines(&app, 80, 21), "{theme:?}");
        }
    }

    #[test]
    fn landscapes_support_each_palette_and_extreme_aspect_ratios() {
        for &theme in Theme::value_variants() {
            let Artwork::Landscape(_, _, draw) = theme.artwork() else {
                continue;
            };
            for (w, h) in [(64, 36), (64, 44), (320, 124)] {
                let mut standard = Canvas::new(w, h);
                draw(&mut standard, u64::MAX, &Mode::Standard, u64::MAX);
                for mode in [Mode::Autumn, Mode::Blossom, Mode::Winter] {
                    let mut scene = Canvas::new(w, h);
                    draw(&mut scene, u64::MAX, &mode, u64::MAX);
                    assert!(scene.pixels != standard.pixels, "{theme:?} {mode:?}");
                }
            }
        }
    }

    #[test]
    fn foreground_and_reflections_leave_no_canvas_gaps() {
        for theme in [Theme::Fuji, Theme::LanternAlley, Theme::Tree] {
            let mut app = App::new(42, Mode::Standard, Style::Wide, Algorithm::Sca, theme);
            app.growth_step = MAX_ITER - 1;
            for (w, h) in [(64, 36), (100, 56), (160, 110)] {
                for tick in [0, 17, 58] {
                    app.tick = tick;
                    let render = |background| {
                        let mut scene = Canvas::new(w, h);
                        scene.pixels.fill(background);
                        match theme.artwork() {
                            Artwork::Classic(_, draw) => draw(&mut scene, &app, &app.mode),
                            Artwork::Landscape(_, _, draw) => {
                                draw(&mut scene, app.seed, &app.mode, tick)
                            }
                        }
                        scene.pixels
                    };
                    assert!(
                        render((0, 0, 0)) == render((255, 255, 255)),
                        "{theme:?}, {w}, {tick}"
                    );
                }
            }
        }
    }

    #[test]
    fn fireplace_stays_lit_and_flickers_inside_the_cabin() {
        for (w, h) in [(64, 36), (80, 42), (100, 56)] {
            let frame = |tick| {
                let mut scene = Canvas::new(w, h);
                cabin::draw(&mut scene, 42, &Mode::Winter, tick);
                // Only sample the hearth, away from the window and snowfall.
                scene
                    .pixels
                    .chunks_exact(w)
                    .take(h * 4 / 5)
                    .skip(h / 2)
                    .flat_map(|row| row[w / 4..w / 2].iter().copied())
                    .collect::<Vec<_>>()
            };
            let start = frame(0);
            let mut changed = false;
            for tick in 1..=20 {
                let fire = frame(tick);
                assert!(fire.iter().any(|&(r, g, b)| r == 255 && g > 170 && b < 150));
                changed |= fire != start;
            }
            assert!(changed);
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
