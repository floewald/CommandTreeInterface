mod cli;
mod color;
mod lsystem;
mod tree;

use clap::Parser;
use crossterm::terminal::size;

fn main() {
    let args = cli::Args::parse();
    let (width, height) = size().unwrap_or((80, 24));

    eprintln!(
        "mode={:?} seed={:?} static={} theme={:?}",
        args.mode, args.seed, args.static_mode, args.theme
    );

    print!("{}", tree::render(width, height));
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
