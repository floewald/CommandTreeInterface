pub mod bonsai;
pub mod fuji;
pub mod monstera;
pub mod tree;

pub use bonsai::BonsaiTheme;
pub use fuji::FujiTheme;
pub use monstera::MonsteraTheme;
pub use tree::TreeTheme;

// The CLI variants are the registry used by scene selection, cycling and help.
#[cfg(test)]
mod tests {
    use crate::{cli::Theme, pixel::Artwork};
    use clap::ValueEnum;

    #[test]
    fn every_theme_has_a_unique_cli_name_and_an_info_panel() {
        for &theme in Theme::value_variants() {
            let option = theme.to_possible_value().unwrap();
            assert_eq!(Theme::from_str(option.get_name(), false), Ok(theme));
            let art = theme.artwork();
            let (title, body) = art.info();
            assert!(!title.is_empty() && !body.is_empty());
            if let Artwork::Classic(classic, _) = art {
                assert_eq!(classic.name(), option.get_name());
            }
        }
    }
}
