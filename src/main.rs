mod app;
mod cli;
mod color;
mod lsystem;
mod moon;
mod sca;
mod static_render;
mod theme;
mod themes;
mod tree;
mod tui;
mod turtle;
mod ui;

use clap::Parser;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args = cli::Args::parse();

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
            random_theme(&mut combo_rng),
            random_style(&mut combo_rng),
            random_algorithm(&mut combo_rng),
        )
    } else {
        (
            args.theme.unwrap_or(cli::Theme::Bonsai),
            args.style.unwrap_or(cli::Style::Upright),
            args.algorithm.unwrap_or(cli::Algorithm::Sca),
        )
    };

    let theme: Box<dyn theme::Theme> = match theme_kind {
        cli::Theme::Bonsai => Box::new(themes::BonsaiTheme),
        cli::Theme::Fuji => Box::new(themes::FujiTheme),
        cli::Theme::Monstera => Box::new(themes::MonsteraTheme),
        cli::Theme::Tree => Box::new(themes::TreeTheme),
    };

    // Static / export modes: route through static_render which respects
    // --theme / --style / --algorithm (the old tree::render path ignored them).
    if let Some(path) = args.export {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        let content = static_render::render(
            &*theme,
            w as usize,
            h as usize,
            seed,
            &mode,
            style,
            algorithm,
            color::ColorDepth::Off,
        );
        if let Err(e) = std::fs::write(&path, content) {
            eprintln!("bonsai-cli: cannot write {}: {e}", path.display());
            std::process::exit(1);
        }
        return;
    }

    if let Some(path) = args.export_ansi {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        let content = static_render::render(
            &*theme,
            w as usize,
            h as usize,
            seed,
            &mode,
            style,
            algorithm,
            color::ColorDepth::True,
        );
        if let Err(e) = std::fs::write(&path, content) {
            eprintln!("bonsai-cli: cannot write {}: {e}", path.display());
            std::process::exit(1);
        }
        return;
    }

    if args.static_mode {
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        let depth = match args.color {
            cli::ColorMode::Auto => color::detect_color_depth(),
            cli::ColorMode::True => color::ColorDepth::True,
            cli::ColorMode::C256 => color::ColorDepth::C256,
            cli::ColorMode::C16 => color::ColorDepth::C256,
            cli::ColorMode::Off => color::ColorDepth::Off,
        };
        print!(
            "{}",
            static_render::render(
                &*theme,
                width as usize,
                height as usize,
                seed,
                &mode,
                style,
                algorithm,
                depth,
            )
        );
        return;
    }

    if let Err(e) = tui::run(seed, mode, style, algorithm, theme) {
        eprintln!("bonsai-cli: {e}");
        std::process::exit(1);
    }
}

fn random_theme(rng: &mut StdRng) -> cli::Theme {
    const OPTS: [cli::Theme; 4] = [
        cli::Theme::Bonsai,
        cli::Theme::Fuji,
        cli::Theme::Monstera,
        cli::Theme::Tree,
    ];
    OPTS[rng.random_range(0..OPTS.len())].clone()
}

fn random_style(rng: &mut StdRng) -> cli::Style {
    const OPTS: [cli::Style; 4] = [
        cli::Style::Upright,
        cli::Style::Wide,
        cli::Style::Cascade,
        cli::Style::Windswept,
    ];
    OPTS[rng.random_range(0..OPTS.len())]
}

fn random_algorithm(rng: &mut StdRng) -> cli::Algorithm {
    const OPTS: [cli::Algorithm; 2] = [cli::Algorithm::Sca, cli::Algorithm::Recursive];
    OPTS[rng.random_range(0..OPTS.len())]
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
