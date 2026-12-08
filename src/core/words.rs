use super::grid::Size;
use super::lang::Language;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

fn text(language: Language, size: Size) -> &'static str {
    match (language, size) {
        (Language::Afrikaans, Size::Standard) => include_str!("../../data/words/af-standard.txt"),
        (Language::Afrikaans, Size::Large) => include_str!("../../data/words/af-large.txt"),
        (Language::Catalan, Size::Standard) => include_str!("../../data/words/ca-standard.txt"),
        (Language::Catalan, Size::Large) => include_str!("../../data/words/ca-large.txt"),
        (Language::Danish, Size::Standard) => include_str!("../../data/words/da-standard.txt"),
        (Language::Danish, Size::Large) => include_str!("../../data/words/da-large.txt"),
        (Language::German, Size::Standard) => include_str!("../../data/words/de-standard.txt"),
        (Language::German, Size::Large) => include_str!("../../data/words/de-large.txt"),
        (Language::Greek, Size::Standard) => include_str!("../../data/words/el-standard.txt"),
        (Language::Greek, Size::Large) => include_str!("../../data/words/el-large.txt"),
        (Language::English, Size::Standard) => include_str!("../../data/words/en-standard.txt"),
        (Language::English, Size::Large) => include_str!("../../data/words/en-large.txt"),
        (Language::Spanish, Size::Standard) => include_str!("../../data/words/es-standard.txt"),
        (Language::Spanish, Size::Large) => include_str!("../../data/words/es-large.txt"),
        (Language::French, Size::Standard) => include_str!("../../data/words/fr-standard.txt"),
        (Language::French, Size::Large) => include_str!("../../data/words/fr-large.txt"),
        (Language::Italian, Size::Standard) => include_str!("../../data/words/it-standard.txt"),
        (Language::Italian, Size::Large) => include_str!("../../data/words/it-large.txt"),
        (Language::Dutch, Size::Standard) => include_str!("../../data/words/nl-standard.txt"),
        (Language::Dutch, Size::Large) => include_str!("../../data/words/nl-large.txt"),
        (Language::Portuguese, Size::Standard) => include_str!("../../data/words/pt-standard.txt"),
        (Language::Portuguese, Size::Large) => include_str!("../../data/words/pt-large.txt"),
        (Language::Swedish, Size::Standard) => include_str!("../../data/words/sv-standard.txt"),
        (Language::Swedish, Size::Large) => include_str!("../../data/words/sv-large.txt"),
    }
}

/// A word list with the lookups the generator needs to fit words down the grid.
pub struct Lexicon {
    pub words: Vec<Vec<char>>,
    /// Words keyed by the letters they show at even positions, where across words cross them.
    by_crossings: HashMap<u128, Vec<usize>>,
    /// Every leading run of those crossing letters that some word has.
    prefixes: HashSet<u128>,
}

/// Packs up to five letters, and how many there are, into one number.
fn pack(letters: &[char]) -> u128 {
    letters.iter().fold(letters.len() as u128, |acc, &l| {
        (acc << 21) | u128::from(u32::from(l))
    })
}

impl Lexicon {
    fn build(text: &'static str, n: usize) -> Self {
        let mut words: Vec<Vec<char>> = text
            .lines()
            .map(|w| w.trim().chars().collect::<Vec<char>>())
            .filter(|w| w.len() == n && w.iter().all(|c| c.is_alphabetic() && c.is_lowercase()))
            .collect();
        words.sort();
        words.dedup();
        let mut by_crossings: HashMap<u128, Vec<usize>> = HashMap::new();
        let mut prefixes = HashSet::new();
        for (i, w) in words.iter().enumerate() {
            let crossings: Vec<char> = w.iter().step_by(2).copied().collect();
            by_crossings.entry(pack(&crossings)).or_default().push(i);
            for len in 1..=crossings.len() {
                prefixes.insert(pack(&crossings[..len]));
            }
        }
        Self {
            words,
            by_crossings,
            prefixes,
        }
    }

    pub fn get(language: Language, size: Size) -> &'static Lexicon {
        static LISTS: [OnceLock<Lexicon>; 2 * Language::ALL.len()] =
            [const { OnceLock::new() }; 2 * Language::ALL.len()];
        let slot = language.index() * 2 + usize::from(size == Size::Large);
        LISTS[slot].get_or_init(|| Lexicon::build(text(language, size), size.n()))
    }

    /// Whether some word starts its crossing letters with these.
    pub fn has_prefix(&self, crossings: &[char]) -> bool {
        self.prefixes.contains(&pack(crossings))
    }

    /// Words whose crossing letters are exactly these.
    pub fn crossing(&self, crossings: &[char]) -> &[usize] {
        self.by_crossings
            .get(&pack(crossings))
            .map_or(&[], Vec::as_slice)
    }

    pub fn contains(&self, word: &[char]) -> bool {
        self.words
            .binary_search_by(|w| w.as_slice().cmp(word))
            .is_ok()
    }
}
