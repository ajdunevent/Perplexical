use serde::{Deserialize, Serialize};

/// The languages Gridle for Android offers words in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    Afrikaans,
    Catalan,
    Danish,
    German,
    #[default]
    English,
    Spanish,
    French,
    Italian,
    Dutch,
    Portuguese,
    Swedish,
    Greek,
}

impl Language {
    /// Sorted by each language's own name, as they appear in the menu.
    pub const ALL: [Language; 12] = [
        Language::Afrikaans,
        Language::Catalan,
        Language::Danish,
        Language::German,
        Language::English,
        Language::Spanish,
        Language::French,
        Language::Italian,
        Language::Dutch,
        Language::Portuguese,
        Language::Swedish,
        Language::Greek,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::Afrikaans => "af",
            Language::Catalan => "ca",
            Language::Danish => "da",
            Language::German => "de",
            Language::English => "en",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::Italian => "it",
            Language::Dutch => "nl",
            Language::Portuguese => "pt",
            Language::Swedish => "sv",
            Language::Greek => "el",
        }
    }

    /// The language's name for itself.
    pub fn name(self) -> &'static str {
        match self {
            Language::Afrikaans => "Afrikaans",
            Language::Catalan => "Català",
            Language::Danish => "Dansk",
            Language::German => "Deutsch",
            Language::English => "English",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::Italian => "Italiano",
            Language::Dutch => "Nederlands",
            Language::Portuguese => "Português",
            Language::Swedish => "Svenska",
            Language::Greek => "Ελληνικά",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&l| l == self).unwrap()
    }
}
