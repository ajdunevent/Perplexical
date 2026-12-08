use super::generator::{Seed, generate};
use super::grid::{HOLE, Size};
use super::lang::Language;
use super::score::{Mark, score};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Swap {
    pub a: usize,
    pub b: usize,
}

/// The next step: move the letter in `source` to `target`. When `mutual` is set, the
/// letter in `target` also belongs in `source`, so one swap places both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hint {
    pub target: usize,
    pub source: usize,
    pub mutual: bool,
}

pub struct Game {
    pub seed: Seed,
    pub size: Size,
    pub solution: Vec<char>,
    pub board: Vec<char>,
    pub words: Vec<String>,
    pub key: String,
    pub hints: u32,
    hinted: Vec<usize>,
    undo: Vec<Swap>,
    redo: Vec<Swap>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedGame {
    pub seed: Seed,
    /// Letters in reading order, with `.` for holes.
    pub board: String,
    pub undo: Vec<Swap>,
    pub redo: Vec<Swap>,
    pub hints: u32,
    #[serde(default)]
    pub hinted: Vec<usize>,
    pub elapsed_ms: u64,
}

/// The same set of words makes the same puzzle, whichever way round the grid is.
pub fn key(language: Language, words: &[String]) -> String {
    let mut w = words.to_vec();
    w.sort();
    format!("{}:{}", language.code(), w.join(","))
}

impl Game {
    pub fn new(seed: Seed) -> Self {
        let g = generate(seed);
        let key = key(seed.language, &g.words);
        Self {
            seed,
            size: seed.size,
            solution: g.solution,
            board: g.start,
            words: g.words,
            key,
            hints: 0,
            hinted: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn restore(saved: &SavedGame) -> Option<Self> {
        let mut g = Self::new(saved.seed);
        let board: Vec<char> = saved
            .board
            .chars()
            .map(|b| if b == '.' { HOLE } else { b })
            .collect();
        if board.len() != g.size.cells() {
            return None;
        }
        let mut have: Vec<char> = board.clone();
        let mut want: Vec<char> = g.solution.clone();
        have.sort_unstable();
        want.sort_unstable();
        if have != want
            || (0..board.len()).any(|i| {
                (g.size.is_hole(i) != (board[i] == HOLE))
                    || (g.size.is_anchor(i) && board[i] != g.solution[i])
            })
        {
            return None;
        }
        let valid = |s: &Swap| g.size.is_movable(s.a) && g.size.is_movable(s.b);
        if !saved.undo.iter().chain(&saved.redo).all(valid) {
            return None;
        }
        g.board = board;
        g.undo = saved.undo.clone();
        g.redo = saved.redo.clone();
        g.hinted = saved.hinted.clone();
        g.hints = saved.hints.max(g.hinted.len() as u32);
        Some(g)
    }

    pub fn save(&self, elapsed_ms: u64) -> SavedGame {
        SavedGame {
            seed: self.seed,
            board: self
                .board
                .iter()
                .map(|&b| if b == HOLE { '.' } else { b })
                .collect(),
            undo: self.undo.clone(),
            redo: self.redo.clone(),
            hints: self.hints,
            hinted: self.hinted.clone(),
            elapsed_ms,
        }
    }

    pub fn is_movable(&self, i: usize) -> bool {
        self.size.is_movable(i)
    }

    /// Swaps two letters. Swapping a letter with its twin changes nothing and is not counted.
    pub fn swap(&mut self, a: usize, b: usize) -> bool {
        if a == b || !self.is_movable(a) || !self.is_movable(b) || self.board[a] == self.board[b] {
            return false;
        }
        self.board.swap(a, b);
        self.undo.push(Swap { a, b });
        self.redo.clear();
        true
    }

    /// Swaps made so far, not counting any that were undone.
    pub fn swaps(&self) -> usize {
        self.undo.len()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> Option<Swap> {
        let s = self.undo.pop()?;
        self.board.swap(s.a, s.b);
        self.redo.push(s);
        Some(s)
    }

    pub fn redo(&mut self) -> Option<Swap> {
        let s = self.redo.pop()?;
        self.board.swap(s.a, s.b);
        self.undo.push(s);
        Some(s)
    }

    /// Takes back every swap, leaving them all on the redo stack.
    pub fn restart(&mut self) -> bool {
        let any = self.can_undo();
        while self.undo().is_some() {}
        any
    }

    pub fn marks(&self) -> Vec<Option<Mark>> {
        score(self.size, &self.solution, &self.board)
    }

    pub fn is_solved(&self) -> bool {
        self.board == self.solution
    }

    /// Counts a hint once per space it points at.
    pub fn note_hint(&mut self, cell: usize) {
        if !self.hinted.contains(&cell) {
            self.hinted.push(cell);
            self.hints += 1;
        }
    }

    /// Prefers a swap that places two letters at once, then the first misplaced space in
    /// reading order. A letter already in its right place is never moved.
    pub fn hint(&self) -> Option<Hint> {
        let wrong: Vec<usize> = (0..self.size.cells())
            .filter(|&i| self.is_movable(i) && self.board[i] != self.solution[i])
            .collect();
        for &t in &wrong {
            for &s in &wrong {
                if s != t && self.board[s] == self.solution[t] && self.board[t] == self.solution[s]
                {
                    return Some(Hint {
                        target: t,
                        source: s,
                        mutual: true,
                    });
                }
            }
        }
        let &t = wrong.first()?;
        let s = *wrong
            .iter()
            .find(|&&s| s != t && self.board[s] == self.solution[t])?;
        Some(Hint {
            target: t,
            source: s,
            mutual: false,
        })
    }
}
