use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "bonsai-cli",
    about = "Procedurally generated ASCII bonsai trees for your terminal",
    version
)]
pub struct Args {
    #[arg(long, value_enum, default_value_t = Mode::Standard)]
    pub mode: Mode,

    #[arg(long, help = "Seed for reproducible tree generation")]
    pub seed: Option<u64>,

    #[arg(long, help = "Render static final state, no animation")]
    pub static_mode: bool,

    #[arg(long, value_enum, default_value_t = Theme::Bonsai)]
    pub theme: Theme,
}

#[derive(ValueEnum, Debug, Clone, PartialEq)]
pub enum Mode {
    Standard,
    Blossom,
    Autumn,
    Winter,
    Season,
}

#[derive(ValueEnum, Debug, Clone, PartialEq)]
pub enum Theme {
    Bonsai,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Args {
        Args::parse_from(std::iter::once("bonsai-cli").chain(args.iter().copied()))
    }

    #[test]
    fn defaults_are_standard_mode_animated_bonsai() {
        let args = parse(&[]);
        assert_eq!(args.mode, Mode::Standard);
        assert_eq!(args.theme, Theme::Bonsai);
        assert!(!args.static_mode);
        assert!(args.seed.is_none());
    }

    #[test]
    fn mode_autumn_parses() {
        let args = parse(&["--mode", "autumn"]);
        assert_eq!(args.mode, Mode::Autumn);
    }

    #[test]
    fn mode_blossom_parses() {
        let args = parse(&["--mode", "blossom"]);
        assert_eq!(args.mode, Mode::Blossom);
    }

    #[test]
    fn mode_winter_parses() {
        let args = parse(&["--mode", "winter"]);
        assert_eq!(args.mode, Mode::Winter);
    }

    #[test]
    fn mode_season_parses() {
        let args = parse(&["--mode", "season"]);
        assert_eq!(args.mode, Mode::Season);
    }

    #[test]
    fn static_flag_disables_animation() {
        let args = parse(&["--static-mode"]);
        assert!(args.static_mode);
    }

    #[test]
    fn seed_flag_parses_u64() {
        let args = parse(&["--seed", "42"]);
        assert_eq!(args.seed, Some(42));
    }

    #[test]
    fn seed_flag_parses_large_value() {
        let args = parse(&["--seed", "18446744073709551615"]);
        assert_eq!(args.seed, Some(u64::MAX));
    }

    #[test]
    fn invalid_mode_returns_error() {
        let result = Args::try_parse_from(["bonsai-cli", "--mode", "invalid-mode-xyz"]);
        assert!(result.is_err(), "invalid mode should fail to parse");
    }
}
