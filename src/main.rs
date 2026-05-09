mod cli;
mod color;
mod lsystem;
mod tree;
mod turtle;

use clap::Parser;
use crossterm::terminal::size;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args = cli::Args::parse();
    let (width, height) = size().unwrap_or((80, 24));

    let seed = args.seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    });

    print!("{}", tree::render(width, height, seed));
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
