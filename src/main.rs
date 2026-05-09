mod app;
mod cli;
mod color;
mod lsystem;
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

    if args.static_mode {
        // Raw ANSI path — no alternate screen, suitable for scripts/pipes.
        let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
        let depth = match args.color {
            cli::ColorMode::Auto => color::detect_color_depth(),
            cli::ColorMode::True => color::ColorDepth::True,
            cli::ColorMode::C256 => color::ColorDepth::C256,
            cli::ColorMode::C16 => color::ColorDepth::C256,
            cli::ColorMode::Off => color::ColorDepth::Off,
        };
        print!("{}", tree::render(width, height, seed, args.mode, depth));
    } else if let Err(e) = tui::run(seed, args.mode) {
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
