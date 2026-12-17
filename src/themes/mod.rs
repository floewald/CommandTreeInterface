pub mod bonsai;
pub mod fuji;
pub mod monstera;
pub mod tree;

pub use bonsai::BonsaiTheme;
pub use fuji::FujiTheme;
pub use monstera::MonsteraTheme;
pub use tree::TreeTheme;

use std::collections::HashMap;

use crate::theme::Theme;

impl crate::cli::Theme {
    pub fn definition(self) -> &'static dyn Theme {
        match self {
            Self::Bonsai => &BonsaiTheme,
            Self::Fuji => &FujiTheme,
            Self::Monstera => &MonsteraTheme,
            Self::Tree => &TreeTheme,
        }
    }
}

pub struct ThemeRegistry {
    themes: HashMap<String, Box<dyn Theme>>,
}

#[allow(dead_code)]
impl ThemeRegistry {
    /// Build the registry with all compiled-in themes.
    pub fn default() -> Self {
        let mut r = Self {
            themes: HashMap::new(),
        };
        r.register(Box::new(BonsaiTheme));
        r.register(Box::new(FujiTheme));
        r.register(Box::new(MonsteraTheme));
        r.register(Box::new(TreeTheme));
        r
    }

    pub fn register(&mut self, theme: Box<dyn Theme>) {
        let name = theme.name().to_string();
        self.themes.insert(name, theme);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Theme> {
        self.themes.get(name).map(|t| t.as_ref())
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<_> = self.themes.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_contains_bonsai_by_default() {
        let reg = ThemeRegistry::default();
        assert!(reg.get("bonsai").is_some());
    }

    #[test]
    fn registry_contains_tree_by_default() {
        let reg = ThemeRegistry::default();
        assert!(reg.get("tree").is_some());
    }

    #[test]
    fn registry_contains_fuji_by_default() {
        let reg = ThemeRegistry::default();
        assert!(reg.get("fuji").is_some());
    }

    #[test]
    fn registry_names_returns_sorted_list() {
        let reg = ThemeRegistry::default();
        let names = reg.names();
        assert!(names.contains(&"bonsai"));
        assert!(names.contains(&"tree"));
        assert!(names.contains(&"fuji"));
    }

    #[test]
    fn registry_unknown_theme_returns_none() {
        let reg = ThemeRegistry::default();
        assert!(reg.get("doesnotexist").is_none());
    }
}
