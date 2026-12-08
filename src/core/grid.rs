use serde::{Deserialize, Serialize};

/// A hole in the grid, where no letter sits.
pub const HOLE: char = '\0';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Size {
    #[default]
    Standard,
    Large,
}

impl Size {
    pub const ALL: [Size; 2] = [Size::Standard, Size::Large];

    /// Spaces along each side of the grid.
    pub fn n(self) -> usize {
        match self {
            Size::Standard => 5,
            Size::Large => 7,
        }
    }

    pub fn cells(self) -> usize {
        self.n() * self.n()
    }

    /// Words running across, and the same number running down.
    pub fn words_per_side(self) -> usize {
        self.n().div_ceil(2)
    }

    pub fn name(self) -> &'static str {
        match self {
            Size::Standard => "Standard",
            Size::Large => "Large",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Size::Standard => "standard",
            Size::Large => "large",
        }
    }

    pub fn letter(self) -> char {
        match self {
            Size::Standard => 'S',
            Size::Large => 'L',
        }
    }

    pub fn from_letter(c: char) -> Option<Self> {
        let c = c.to_ascii_uppercase();
        Self::ALL.into_iter().find(|s| s.letter() == c)
    }

    pub fn row_col(self, i: usize) -> (usize, usize) {
        (i / self.n(), i % self.n())
    }

    pub fn index(self, r: usize, c: usize) -> usize {
        r * self.n() + c
    }

    /// Spaces where an odd row meets an odd column hold no letter.
    pub fn is_hole(self, i: usize) -> bool {
        let (r, c) = self.row_col(i);
        r % 2 == 1 && c % 2 == 1
    }

    pub fn is_letter(self, i: usize) -> bool {
        i < self.cells() && !self.is_hole(i)
    }

    /// Letters that start in place and never move: the corners and middle of the
    /// standard grid, and every crossing but the corners in the large one.
    pub fn is_anchor(self, i: usize) -> bool {
        let (r, c) = self.row_col(i);
        if r % 2 == 1 || c % 2 == 1 {
            return false;
        }
        let last = self.n() - 1;
        let corner = (r == 0 || r == last) && (c == 0 || c == last);
        match self {
            Size::Standard => corner || (r == 2 && c == 2),
            Size::Large => !corner,
        }
    }

    pub fn is_movable(self, i: usize) -> bool {
        self.is_letter(i) && !self.is_anchor(i)
    }

    /// Every word line: rows first, then columns, each as its cell indices.
    pub fn lines(self) -> Vec<Vec<usize>> {
        let n = self.n();
        let mut out = Vec::new();
        for r in (0..n).step_by(2) {
            out.push((0..n).map(|c| self.index(r, c)).collect());
        }
        for c in (0..n).step_by(2) {
            out.push((0..n).map(|r| self.index(r, c)).collect());
        }
        out
    }
}
