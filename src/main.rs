mod color;
mod tree;

use crossterm::terminal::size;

fn main() {
    let (width, height) = size().unwrap_or((80, 24));
    print!("{}", tree::render(width, height));
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
