use super::grid::Size;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    /// The letter is in its right place.
    Correct,
    /// The letter belongs somewhere else in a word that runs through its space.
    Present,
    /// The letter is not needed anywhere else in the words through its space.
    Absent,
}

impl Mark {
    pub fn describe(self) -> &'static str {
        match self {
            Mark::Correct => "in the right place",
            Mark::Present => "belongs elsewhere in its word",
            Mark::Absent => "not needed elsewhere in its word",
        }
    }
}

/// Scores the board the way Gridle does. Letters in their right place are marked first.
/// Then, in reading order, each other letter claims a space in its across word that still
/// wants that letter, or failing that one in its down word. Each space can be claimed once,
/// so a word needing one E outlines at most one stray E.
pub fn score(size: Size, solution: &[char], board: &[char]) -> Vec<Option<Mark>> {
    let n = size.n();
    let cells = size.cells();
    let mut marks: Vec<Option<Mark>> = vec![None; cells];
    let mut claimed = vec![false; cells];
    for i in (0..cells).filter(|&i| size.is_letter(i)) {
        if board[i] == solution[i] {
            marks[i] = Some(Mark::Correct);
            claimed[i] = true;
        } else {
            marks[i] = Some(Mark::Absent);
        }
    }
    for i in 0..cells {
        if marks[i] != Some(Mark::Absent) {
            continue;
        }
        let (r, c) = size.row_col(i);
        let mut lines: Vec<Vec<usize>> = Vec::new();
        if r % 2 == 0 {
            lines.push((0..n).map(|cc| size.index(r, cc)).collect());
        }
        if c % 2 == 0 {
            lines.push((0..n).map(|rr| size.index(rr, c)).collect());
        }
        'lines: for line in lines {
            for j in line {
                if !claimed[j] && solution[j] == board[i] {
                    claimed[j] = true;
                    marks[i] = Some(Mark::Present);
                    break 'lines;
                }
            }
        }
    }
    marks
}
