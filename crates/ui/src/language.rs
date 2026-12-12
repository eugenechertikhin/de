use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Ru,
    #[default]
    #[serde(other)]
    Auto,
}

impl Language {
    pub fn resolve(self, locale: Option<&str>) -> Self {
        match self {
            Self::Auto => match locale.and_then(|s| s.split(['-', '_', '.']).next()) {
                Some(code) if !code.is_empty() && !code.eq_ignore_ascii_case("ru") => Self::En,
                _ => Self::Ru,
            },
            lang => lang,
        }
    }
    pub fn text(self, en: &'static str, ru: &'static str) -> &'static str {
        if self == Self::Ru { ru } else { en }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_priority() {
        assert_eq!(Language::En.resolve(Some("ru_RU")), Language::En);
        assert_eq!(Language::Auto.resolve(Some("ru-RU")), Language::Ru);
        assert_eq!(Language::Auto.resolve(Some("de-DE")), Language::En);
        assert_eq!(Language::Auto.resolve(None), Language::Ru);
    }
}
