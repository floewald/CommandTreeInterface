use crate::color::{ansi_fg, ansi_reset, Palette};

pub fn render(width: u16, height: u16) -> String {
    let palette = Palette::standard();
    build_scene(width, height, &palette)
}

fn build_scene(width: u16, height: u16, palette: &Palette) -> String {
    let mut out = String::new();

    // Clear to dark background
    out.push_str("\x1b[2J\x1b[H");
    out.push_str("\x1b[48;2;26;27;38m");

    let tree_lines = build_tree(palette);
    let pot_lines = build_pot();
    let info_line = build_info_panel(width);

    let total_art = tree_lines.len() + pot_lines.len();
    let top_pad = ((height as usize).saturating_sub(total_art + 3)) / 2;

    // vertical padding
    for _ in 0..top_pad {
        out.push('\n');
    }

    // center each line horizontally
    for line in &tree_lines {
        let visible_len = visible_width(line);
        let pad = ((width as usize).saturating_sub(visible_len)) / 2;
        out.push_str(&" ".repeat(pad));
        out.push_str(line);
        out.push('\n');
    }

    for line in &pot_lines {
        let visible_len = visible_width(line);
        let pad = ((width as usize).saturating_sub(visible_len)) / 2;
        out.push_str(&" ".repeat(pad));
        out.push_str(line);
        out.push('\n');
    }

    out.push('\n');
    out.push_str(&info_line);
    out.push_str(ansi_reset());

    out
}

fn visible_width(s: &str) -> usize {
    // strip ANSI escape sequences to count printable chars
    let mut count = 0;
    let mut in_escape = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_escape = true;
        } else if in_escape && ch == 'm' {
            in_escape = false;
        } else if !in_escape {
            count += 1;
        }
    }
    count
}

fn build_tree(palette: &Palette) -> Vec<String> {
    let leaf_chars = ['&', '@', '%', '#', ':', ';', '='];
    let trunk_chars = ['|', '/', '\\', '_'];

    let raw_lines: &[&str] = &[
        "        &&      &%   &&#",
        "     &@##& &@:  #&%;&#&&@",
        "   && @#%&&#= @ @&%#      &",
        "  & %&@&#&@  &# \\&  @|%&&#@%",
        "  %@&&##@= @ @&%#   ~ #@@#& &",
        "   %&@&    #@/_&_;_\\~   @ #  =|",
        "   # &:;&@~      |\\       |_:;|",
        "    &@   &@%% ://_;~\\_____///",
        "     &%  %@=//;_  :  /   =|",
        "         @",
    ];

    let trunk_raw: &[&str] = &[
        "             \\",
        "             =|\\",
        "             ||",
        "             ||",
        "           ~~|",
        "             ||",
        "             ||",
    ];

    let mut result = Vec::new();
    let mut leaf_idx = 0usize;

    for line in raw_lines {
        let mut colored = String::new();
        for ch in line.chars() {
            if leaf_chars.contains(&ch) {
                let (r, g, b) = palette.leaf_color(leaf_idx);
                colored.push_str(&ansi_fg(r, g, b));
                colored.push(ch);
                colored.push_str(ansi_reset());
                leaf_idx += 1;
            } else if trunk_chars.contains(&ch) {
                let (r, g, b) = palette.trunk_color(leaf_idx % 3);
                colored.push_str(&ansi_fg(r, g, b));
                colored.push(ch);
                colored.push_str(ansi_reset());
            } else {
                colored.push(ch);
            }
        }
        result.push(colored);
    }

    let mut trunk_idx = 0usize;
    for line in trunk_raw {
        let mut colored = String::new();
        for ch in line.chars() {
            if trunk_chars.contains(&ch) || ch == '~' {
                let (r, g, b) = palette.trunk_color(trunk_idx % 3);
                colored.push_str(&ansi_fg(r, g, b));
                colored.push(ch);
                colored.push_str(ansi_reset());
                trunk_idx += 1;
            } else {
                colored.push(ch);
            }
        }
        result.push(colored);
    }

    result
}

fn build_pot() -> Vec<String> {
    let pot_color = (160, 130, 100);
    let lines = [
        "\\________.-./|||.________/",
        " \\          ~           /",
        "  \\___________________/",
        "   ─────────────────",
    ];

    lines
        .iter()
        .map(|l| {
            format!(
                "{}{}{}",
                ansi_fg(pot_color.0, pot_color.1, pot_color.2),
                l,
                ansi_reset()
            )
        })
        .collect()
}

fn build_info_panel(width: u16) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // derive day-of-year from epoch seconds (approximate, ignores leap years)
    let day_of_year = ((secs / 86400) % 365) as usize;
    let months = [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut day = day_of_year as u32 + 1;
    let mut month = 1u32;
    for m in &months {
        if day <= *m {
            break;
        }
        day -= m;
        month += 1;
    }

    let fact = NATURE_FACTS[day_of_year % NATURE_FACTS.len()];

    let header = format!("{:02}/{:02} TODAY IN NATURE", day, month);
    let border = "─".repeat(width as usize - 2);

    format!(
        "{}┌{}┐\n│ {}{}{} │\n│ {}{}{} │\n└{}┘",
        ansi_fg(74, 154, 58),
        border,
        ansi_fg(180, 180, 60),
        header,
        ansi_reset(),
        ansi_fg(200, 200, 200),
        fact,
        ansi_reset(),
        border,
    )
}

static NATURE_FACTS: &[&str] = &[
    "Bonsai cultivation began in China over 1,000 years ago.",
    "A single oak tree can support over 500 species of insects.",
    "Cherry blossoms bloom for only one to two weeks each spring.",
    "Bamboo is the fastest-growing plant — up to 91 cm per day.",
    "The oldest known bonsai tree is over 1,000 years old.",
    "Moss grows on north-facing surfaces in the northern hemisphere.",
    "Honeysuckle berries start ripening in late summer.",
    "Maple leaves change color as chlorophyll breaks down in autumn.",
    "Pine trees release resin as a defense against bark beetles.",
    "Mistletoe is a parasitic plant that grows on tree branches.",
    "Ferns are among the oldest plant species, predating dinosaurs.",
    "Willows were used in traditional medicine for pain relief.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_output_contains_leaf_chars() {
        let output = render(80, 24);
        let has_leaf = ['&', '@', '%', '#'].iter().any(|c| output.contains(*c));
        assert!(has_leaf, "rendered output should contain leaf characters");
    }

    #[test]
    fn render_output_contains_reset_code() {
        let output = render(80, 24);
        assert!(
            output.contains("\x1b[0m"),
            "rendered output must reset colors to avoid terminal bleed"
        );
    }

    #[test]
    fn render_output_contains_ansi_color() {
        let output = render(80, 24);
        assert!(
            output.contains("\x1b[38;2;"),
            "rendered output should use truecolor escape codes"
        );
    }

    #[test]
    fn visible_width_strips_ansi_codes() {
        let colored = format!("{}hello{}", "\x1b[38;2;255;0;0m", "\x1b[0m");
        assert_eq!(visible_width(&colored), 5);
    }

    #[test]
    fn visible_width_plain_text() {
        assert_eq!(visible_width("hello"), 5);
    }

    #[test]
    fn info_panel_contains_today_in_nature() {
        let output = render(80, 24);
        assert!(
            output.contains("TODAY IN NATURE"),
            "info panel header must be present"
        );
    }
}
