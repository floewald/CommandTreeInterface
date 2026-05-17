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
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args = cli::Args::parse();

    let seed = args.seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    });

    let theme: Box<dyn theme::Theme> = match args.theme {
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
            &args.mode,
            args.style,
            args.algorithm,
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
            &args.mode,
            args.style,
            args.algorithm,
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
                &args.mode,
                args.style,
                args.algorithm,
                depth,
            )
        );
        return;
    }

    if let Err(e) = tui::run(seed, args.mode, args.style, args.algorithm, theme) {
        eprintln!("bonsai-cli: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
