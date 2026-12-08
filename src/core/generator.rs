use super::grid::{HOLE, Size};
use super::lang::Language;
use super::rng::Rng;
use super::words::Lexicon;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Bumped whenever a change alters which puzzle a seed produces.
pub const VERSION: u32 = 1;

/// Placement attempts before a search starts over from a fresh first word.
const BUDGET: usize = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed {
    pub version: u32,
    pub language: Language,
    pub size: Size,
    pub value: u64,
}

impl Seed {
    pub fn new(language: Language, size: Size, value: u64) -> Self {
        Self {
            version: VERSION,
            language,
            size,
            value,
        }
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}-{}-{}-{:016x}",
            self.version,
            self.language.code(),
            self.size.letter(),
            self.value
        )
    }
}

impl FromStr for Seed {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        let mut parts = s.trim().split('-');
        let version: u32 = parts.next().ok_or(())?.parse().map_err(|_| ())?;
        let mut letter = parts.next().ok_or(())?;
        // A seed without a language code is English.
        let language = match Language::from_code(letter) {
            Some(l) => {
                letter = parts.next().ok_or(())?;
                l
            }
            None => Language::English,
        };
        let mut chars = letter.chars();
        let size = Size::from_letter(chars.next().ok_or(())?).ok_or(())?;
        if chars.next().is_some() {
            return Err(());
        }
        let hex = parts.next().ok_or(())?;
        if parts.next().is_some() || hex.is_empty() || hex.len() > 16 {
            return Err(());
        }
        let value = u64::from_str_radix(hex, 16).map_err(|_| ())?;
        if version != VERSION {
            return Err(());
        }
        Ok(Self {
            version,
            language,
            size,
            value,
        })
    }
}

impl Serialize for Seed {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse()
            .map_err(|_| serde::de::Error::custom("invalid seed"))
    }
}

pub struct Generated {
    /// The finished grid, with `HOLE` where no letter sits.
    pub solution: Vec<char>,
    /// The grid the player starts from.
    pub start: Vec<char>,
    /// Across words top to bottom, then down words left to right.
    pub words: Vec<String>,
}

struct Search<'a> {
    lex: &'a Lexicon,
    k: usize,
    order: Vec<usize>,
    rows: Vec<usize>,
    cols: Vec<usize>,
    budget: usize,
}

impl Search<'_> {
    fn crossings(&self, col: usize, extra: Option<&[char]>) -> Vec<char> {
        let mut v: Vec<char> = self
            .rows
            .iter()
            .map(|&r| self.lex.words[r][2 * col])
            .collect();
        if let Some(w) = extra {
            v.push(w[2 * col]);
        }
        v
    }

    fn rows(&mut self, rng: &mut Rng) -> bool {
        if self.rows.len() == self.k {
            return self.columns(rng, 0);
        }
        let len = self.order.len();
        let start = rng.below(len);
        for step in 0..len {
            if self.budget == 0 {
                return false;
            }
            self.budget -= 1;
            let idx = self.order[(start + step) % len];
            if self.rows.contains(&idx) {
                continue;
            }
            let w = &self.lex.words[idx];
            if (0..self.k).all(|c| self.lex.has_prefix(&self.crossings(c, Some(w)))) {
                self.rows.push(idx);
                if self.rows(rng) {
                    return true;
                }
                self.rows.pop();
            }
        }
        false
    }

    fn columns(&mut self, rng: &mut Rng, c: usize) -> bool {
        if c == self.k {
            return true;
        }
        let mut options: Vec<usize> = self
            .lex
            .crossing(&self.crossings(c, None))
            .iter()
            .copied()
            .filter(|i| !self.rows.contains(i) && !self.cols.contains(i))
            .collect();
        rng.shuffle(&mut options);
        for o in options {
            self.cols.push(o);
            if self.columns(rng, c + 1) {
                return true;
            }
            self.cols.pop();
        }
        false
    }
}

/// Fills the grid with crossing words, the way Gridle builds its puzzles.
fn solution(language: Language, size: Size, rng: &mut Rng) -> (Vec<char>, Vec<String>) {
    let lex = Lexicon::get(language, size);
    let n = size.n();
    let k = size.words_per_side();
    let mut order: Vec<usize> = (0..lex.words.len()).collect();
    rng.shuffle(&mut order);
    let mut search = Search {
        lex,
        k,
        order,
        rows: Vec::new(),
        cols: Vec::new(),
        budget: 0,
    };
    loop {
        search.rows.clear();
        search.cols.clear();
        search.budget = BUDGET;
        if search.rows(rng) {
            break;
        }
    }
    let mut grid = vec![HOLE; size.cells()];
    for (j, &w) in search.rows.iter().enumerate() {
        for c in 0..n {
            grid[size.index(2 * j, c)] = lex.words[w][c];
        }
    }
    for (j, &w) in search.cols.iter().enumerate() {
        for r in 0..n {
            grid[size.index(r, 2 * j)] = lex.words[w][r];
        }
    }
    let words = search
        .rows
        .iter()
        .chain(&search.cols)
        .map(|&w| lex.words[w].iter().collect())
        .collect();
    (grid, words)
}

/// Mixes up every letter that can move, keeping as few as possible in their right place.
fn scramble(size: Size, solution: &[char], rng: &mut Rng) -> Vec<char> {
    let movable: Vec<usize> = (0..size.cells()).filter(|&i| size.is_movable(i)).collect();
    let letters: Vec<char> = movable.iter().map(|&i| solution[i]).collect();
    let mut best: Option<(usize, Vec<char>)> = None;
    for _ in 0..200 {
        let mut l = letters.clone();
        rng.shuffle(&mut l);
        let right = movable
            .iter()
            .zip(&l)
            .filter(|&(&i, &c)| solution[i] == c)
            .count();
        if best.as_ref().is_none_or(|(b, _)| right < *b) {
            best = Some((right, l));
            if right == 0 {
                break;
            }
        }
    }
    let mut grid = solution.to_vec();
    for (&i, c) in movable.iter().zip(best.unwrap().1) {
        grid[i] = c;
    }
    grid
}

pub fn generate(seed: Seed) -> Generated {
    let salt = (u64::from(seed.size.letter()) << 56) ^ ((seed.language.index() as u64) << 48);
    let mut rng = Rng::new(seed.value ^ salt);
    let (solution, words) = self::solution(seed.language, seed.size, &mut rng);
    let start = scramble(seed.size, &solution, &mut rng);
    Generated {
        solution,
        start,
        words,
    }
}
