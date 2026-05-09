pub fn ansi_fg(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

pub fn ansi_reset() -> &'static str {
    "\x1b[0m"
}
