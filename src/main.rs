mod app;
mod cli;
mod color;
mod lsystem;
mod moon;
mod sca;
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

    // Export modes write to file and exit; they don't open the TUI.
    if let Some(path) = args.export {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        let content = tree::render(w, h, seed, args.mode, color::ColorDepth::Off);
        if let Err(e) = std::fs::write(&path, content) {
            eprintln!("bonsai-cli: cannot write {}: {e}", path.display());
            std::process::exit(1);
        }
        return;
    }

    if let Some(path) = args.export_ansi {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        let content = tree::render(w, h, seed, args.mode, color::ColorDepth::True);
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
        print!("{}", tree::render(width, height, seed, args.mode, depth));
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
