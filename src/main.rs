mod app;
mod cli;
mod color;
mod lsystem;
mod moon;
mod pixel;
mod render;
mod sca;
mod static_render;
mod theme;
mod themes;
mod tree;
mod tui;
mod turtle;
mod ui;

use clap::{Parser, ValueEnum};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args = cli::Args::parse();

    let mut app = make_app(&args);
    let path = args.export.or(args.export_ansi);
    if args.static_mode || path.is_some() {
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        app.growth_step = app::MAX_ITER - 1;
        let content = static_render::render(&app, width.into(), height.into());
        if let Some(path) = path {
            if let Err(e) = std::fs::write(&path, content) {
                eprintln!("bonsai-cli: cannot write {}: {e}", path.display());
                std::process::exit(1);
            }
        } else {
            print!("{content}");
        }
        return;
    }

    if let Err(e) = tui::run(app) {
        eprintln!("bonsai-cli: {e}");
        std::process::exit(1);
    }
}

fn make_app(args: &cli::Args) -> app::App {
    let seed = args.seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    });

    // Randomisation policy:
    //   • Mode always defaults to Standard ("the green one"). Never randomised.
    //   • Theme/Style/Algorithm: randomised ONLY when ALL THREE are unset.
    //     If the user provides ANY of those flags, we use static defaults for
    //     the rest (Bonsai / Upright / Sca) — not random. The intent: a bare
    //     `bonsai-cli` invocation is surprise-me, but the moment you specify
    //     anything, everything else is predictable.
    let mode = args.mode.unwrap_or(cli::Mode::Standard);
    let none_specified = args.theme.is_none() && args.style.is_none() && args.algorithm.is_none();
    let (theme_kind, style, algorithm) = if none_specified {
        let mut combo_rng = StdRng::seed_from_u64(seed.wrapping_add(0xC0_FFEE));
        (
            random_option(&mut combo_rng),
            random_option(&mut combo_rng),
            random_option(&mut combo_rng),
        )
    } else {
        (
            args.theme.unwrap_or(cli::Theme::Bonsai),
            args.style.unwrap_or(cli::Style::Upright),
            args.algorithm.unwrap_or(cli::Algorithm::Sca),
        )
    };

    let mut app = app::App::new(seed, mode, style, algorithm, theme_kind);
    app.ascii = args.ascii;
    app.depth = match args.color {
        _ if args.export.is_some() => color::ColorDepth::Off,
        cli::ColorMode::Auto if args.export_ansi.is_some() => color::ColorDepth::True,
        mode => mode.into(),
    };
    app
}

fn random_option<T: ValueEnum + Copy>(rng: &mut StdRng) -> T {
    let choices = T::value_variants();
    choices[rng.random_range(0..choices.len())]
}

#[cfg(test)]
mod tests {
    use super::*;
    use color::ColorDepth;

    #[test]
    fn pixel_art_is_the_default_and_ascii_keeps_the_seeded_selection() {
        let ascii = make_app(&cli::Args::parse_from([
            "bonsai-cli",
            "--seed",
            "42",
            "--ascii",
            "--color",
            "true",
        ]));
        let pixel = make_app(&cli::Args::parse_from([
            "bonsai-cli",
            "--seed",
            "42",
            "--color",
            "true",
        ]));
        assert!(!ascii.uses_pixels());
        assert!(pixel.uses_pixels());
        assert_eq!(ascii.theme, pixel.theme);
        assert_eq!(ascii.style, pixel.style);
        assert_eq!(ascii.algorithm, pixel.algorithm);
        assert_eq!(pixel.mode, cli::Mode::Standard);
    }

    #[test]
    fn export_defaults_and_color_override() {
        let app =
            |args: &[&str]| make_app(&cli::Args::parse_from(["bonsai-cli"].iter().chain(args)));
        assert_eq!(app(&["--export-ansi", "art.ans"]).depth, ColorDepth::True);
        assert_eq!(
            app(&["--export-ansi", "art.ans", "--color", "256"]).depth,
            ColorDepth::C256
        );
        assert!(!app(&["--export", "art.txt", "--color", "true"]).uses_pixels());
    }
}
