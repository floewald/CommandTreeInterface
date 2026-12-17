use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "bonsai-cli",
    about = "Animated pixel art scenes for your terminal",
    version
)]
pub struct Args {
    /// Colour palette or season (default: standard).
    #[arg(long, value_enum)]
    pub mode: Option<Mode>,

    #[arg(long, help = "Seed for reproducible scenes")]
    pub seed: Option<u64>,

    #[arg(long, help = "Render static final state, no animation")]
    pub static_mode: bool,

    /// Show character art (toggle with p).
    #[arg(long)]
    pub ascii: bool,

    /// Scene theme. Random when theme, style and algorithm are all omitted.
    #[arg(long, value_enum)]
    pub theme: Option<Theme>,

    #[arg(
        long,
        value_enum,
        default_value_t = ColorMode::Auto,
        help = "Color depth: auto|true|256|16|none"
    )]
    pub color: ColorMode,

    #[arg(
        long,
        value_name = "FILE",
        help = "Export plain text, always in ASCII mode"
    )]
    pub export: Option<std::path::PathBuf>,

    #[arg(long, value_name = "FILE", help = "Export ANSI-colored output to file")]
    pub export_ansi: Option<std::path::PathBuf>,

    /// Bonsai silhouette style.
    #[arg(long, value_enum, help = "Bonsai silhouette style")]
    pub style: Option<Style>,

    /// Bonsai growth algorithm.
    #[arg(long, value_enum, help = "Bonsai growth algorithm: sca | recursive")]
    pub algorithm: Option<Algorithm>,
}

/// Which growth algorithm the bonsai theme uses.
///   `Sca`       — Space Colonization toward attractor clouds (our default).
///   `Recursive` — pybonsai-style top-down recursive branching with width
///                 taper and angle jitter; produces delicate fractal trees.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Default)]
pub enum Algorithm {
    #[default]
    Sca,
    Recursive,
}

#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Default)]
pub enum Style {
    #[default]
    Upright,
    Wide,
    Cascade,
    Windswept,
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Standard,
    Blossom,
    Autumn,
    Winter,
    Season,
}

impl Mode {
    pub fn resolved(self) -> Self {
        match self {
            Self::Season => Self::for_month(crate::tree::day_and_month_today().1 as u8),
            other => other,
        }
    }

    pub fn for_month(month: u8) -> Self {
        match month {
            3..=5 => Self::Blossom,
            6..=8 => Self::Standard,
            9..=11 => Self::Autumn,
            _ => Self::Winter,
        }
    }
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq)]
pub enum Theme {
    Bonsai,
    Fuji,
    Monstera,
    Tree,
    #[value(alias = "tram", alias = "the-last-tram")]
    LastTram,
    #[value(alias = "cafe")]
    RainyCafe,
    #[value(alias = "meadows")]
    SummerMeadows,
    #[value(alias = "alley")]
    LanternAlley,
    #[value(alias = "seaside")]
    SeasideCottage,
    #[value(alias = "forest")]
    EnchantedForest,
    #[value(alias = "cabin")]
    WinterCabin,
    #[value(alias = "rooftop")]
    RooftopStargazing,
    #[value(alias = "shrine", alias = "the-forgotten-shrine")]
    ForgottenShrine,
    #[value(alias = "islands", alias = "islands-above-the-clouds")]
    SkyIslands,
    #[value(alias = "cherry-bonsai")]
    Sakura,
}

#[derive(ValueEnum, Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    Auto,
    True,
    #[value(name = "256")]
    C256,
    #[value(name = "16")]
    C16,
    #[value(name = "none")]
    Off,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Args {
        Args::parse_from(std::iter::once("bonsai-cli").chain(args.iter().copied()))
    }

    #[test]
    fn no_args_leaves_scene_selection_to_main() {
        let args = parse(&[]);
        assert!(args.mode.is_none());
        assert!(args.theme.is_none());
        assert!(args.style.is_none());
        assert!(args.algorithm.is_none());
        assert!(!args.static_mode);
        assert!(!args.ascii);
        assert!(args.seed.is_none());
    }

    #[test]
    fn mode_autumn_parses() {
        let args = parse(&["--mode", "autumn"]);
        assert_eq!(args.mode, Some(Mode::Autumn));
    }

    #[test]
    fn mode_blossom_parses() {
        let args = parse(&["--mode", "blossom"]);
        assert_eq!(args.mode, Some(Mode::Blossom));
    }

    #[test]
    fn mode_winter_parses() {
        let args = parse(&["--mode", "winter"]);
        assert_eq!(args.mode, Some(Mode::Winter));
    }

    #[test]
    fn mode_season_parses() {
        let args = parse(&["--mode", "season"]);
        assert_eq!(args.mode, Some(Mode::Season));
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

    #[test]
    fn default_color_is_auto() {
        let args = parse(&[]);
        assert_eq!(args.color, ColorMode::Auto);
    }

    #[test]
    fn color_256_flag_parses() {
        let args = parse(&["--color", "256"]);
        assert_eq!(args.color, ColorMode::C256);
    }

    #[test]
    fn color_none_flag_parses() {
        let args = parse(&["--color", "none"]);
        assert_eq!(args.color, ColorMode::Off);
    }

    #[test]
    fn color_true_flag_parses() {
        let args = parse(&["--color", "true"]);
        assert_eq!(args.color, ColorMode::True);
    }
}
