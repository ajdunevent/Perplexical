use perplexical::core::game::{Game, SavedGame};
use perplexical::core::generator::{Seed, generate};
use perplexical::core::grid::{HOLE, Size};
use perplexical::core::lang::Language;
use perplexical::core::score::{Mark, score};
use perplexical::core::words::Lexicon;

fn grid(size: Size, rows: &[&str]) -> Vec<char> {
    let mut g = vec![HOLE; size.cells()];
    for (r, line) in rows.iter().enumerate() {
        for (c, b) in line.chars().enumerate() {
            if b != '.' {
                g[size.index(r, c)] = b;
            }
        }
    }
    g
}

#[test]
fn word_lists_are_sorted_and_sized() {
    for language in Language::ALL {
        for size in Size::ALL {
            let lex = Lexicon::get(language, size);
            assert!(lex.words.len() > 1000, "{language:?} {size:?}");
            assert!(lex.words.windows(2).all(|w| w[0] < w[1]));
            assert!(lex.words.iter().all(|w| w.len() == size.n()));
        }
    }
}

#[test]
fn generated_grids_are_made_of_words() {
    for language in Language::ALL {
        for size in Size::ALL {
            let lex = Lexicon::get(language, size);
            for v in 0..8u64 {
                let g = generate(Seed::new(language, size, v));
                assert_eq!(g.words.len(), 2 * size.words_per_side());
                let mut seen = g.words.clone();
                seen.sort();
                seen.dedup();
                assert_eq!(seen.len(), g.words.len(), "{size:?} {v}: repeated word");
                for (line, word) in size.lines().iter().zip(&g.words) {
                    let spelled: Vec<char> = line.iter().map(|&i| g.solution[i]).collect();
                    assert_eq!(spelled, word.chars().collect::<Vec<_>>());
                    assert!(lex.contains(&spelled), "{word} not in the list");
                }
                for i in 0..size.cells() {
                    assert_eq!(size.is_hole(i), g.solution[i] == HOLE);
                    assert_eq!(size.is_hole(i), g.start[i] == HOLE);
                    if size.is_anchor(i) {
                        assert_eq!(g.start[i], g.solution[i]);
                    }
                }
                let mut a = g.start.clone();
                let mut b = g.solution.clone();
                a.sort_unstable();
                b.sort_unstable();
                assert_eq!(a, b, "the start must be a rearrangement");
                assert_ne!(g.start, g.solution);
            }
        }
    }
}

#[test]
fn anchors_match_gridle() {
    let s = Size::Standard;
    let anchors: Vec<_> = (0..s.cells()).filter(|&i| s.is_anchor(i)).collect();
    assert_eq!(anchors, vec![0, 4, 12, 20, 24]);
    let l = Size::Large;
    assert_eq!((0..l.cells()).filter(|&i| l.is_anchor(i)).count(), 12);
    assert!(!l.is_anchor(0) && l.is_anchor(2) && l.is_anchor(16));
}

#[test]
fn seeds_are_deterministic() {
    let s = Seed::new(Language::Greek, Size::Large, 0x0123_4567_89ab_cdef);
    assert_eq!(generate(s).start, generate(s).start);
    assert_eq!(s.to_string(), "1-el-L-0123456789abcdef");
    assert_eq!("1-EL-l-0123456789ABCDEF".parse::<Seed>(), Ok(s));
    let en = Seed::new(Language::English, Size::Standard, 0xff);
    assert_eq!("1-S-ff".parse::<Seed>(), Ok(en), "no code means English");
    assert_ne!(
        generate(en).words,
        generate(Seed::new(Language::German, Size::Standard, 0xff)).words
    );
    assert!("1-X-00".parse::<Seed>().is_err());
    assert!("2-S-00".parse::<Seed>().is_err());
}

#[test]
fn scoring_claims_each_space_once() {
    let size = Size::Standard;
    let solution = grid(size, &["crane", "a.l.x", "boost", "l.o.r", "ehhhd"]);
    // Two Es in the top row, but CRANE needs only one.
    let board = grid(size, &["eeanr", "a.l.x", "boost", "l.o.r", "chhhd"]);
    let m = score(size, &solution, &board);
    assert_eq!(
        m[0],
        Some(Mark::Present),
        "the first E claims the end of CRANE"
    );
    assert_eq!(m[1], Some(Mark::Absent), "the second E finds nothing left");
    assert_eq!(m[2], Some(Mark::Correct));
    assert_eq!(m[3], Some(Mark::Correct));
    assert_eq!(m[4], Some(Mark::Present), "R belongs in CRANE");
    assert_eq!(m[6], None, "holes have no mark");
}

#[test]
fn letters_off_a_word_line_check_only_their_word() {
    let size = Size::Standard;
    let solution = grid(size, &["abcde", "f.g.h", "ijklm", "n.o.p", "qrstu"]);
    // Swap B (row 0 only) with F (column 0 only).
    let board = grid(size, &["afcde", "b.g.h", "ijklm", "n.o.p", "qrstu"]);
    let m = score(size, &solution, &board);
    assert_eq!(m[1], Some(Mark::Absent), "F is not in ABCDE");
    assert_eq!(m[5], Some(Mark::Absent), "B is not in AFINQ");
}

#[test]
fn swaps_undo_redo_and_restart() {
    let mut g = Game::new(Seed::new(Language::English, Size::Standard, 11));
    let start = g.board.clone();
    let movable: Vec<usize> = (0..25).filter(|&i| g.is_movable(i)).collect();
    let (a, b) = movable
        .iter()
        .flat_map(|&a| movable.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| g.board[a] != g.board[b])
        .unwrap();
    assert!(!g.swap(0, a), "anchors stay put");
    assert!(!g.swap(6, a), "holes hold nothing");
    assert!(g.swap(a, b));
    assert_eq!(g.swaps(), 1);
    assert!(g.restart());
    assert_eq!(g.board, start);
    assert!(g.can_redo());
    g.redo();
    assert_eq!(g.swaps(), 1);
}

#[test]
fn following_hints_solves_every_puzzle() {
    for size in Size::ALL {
        for v in 0..20u64 {
            let language = Language::ALL[v as usize % Language::ALL.len()];
            let mut g = Game::new(Seed::new(language, size, v));
            let mut steps = 0;
            while let Some(h) = g.hint() {
                assert_ne!(g.board[h.target], g.solution[h.target]);
                assert_eq!(g.board[h.source], g.solution[h.target]);
                assert!(g.swap(h.target, h.source));
                steps += 1;
                assert!(steps < size.cells());
            }
            assert!(g.is_solved(), "{size:?} {v}");
            assert!(g.marks().iter().flatten().all(|&m| m == Mark::Correct));
        }
    }
}

#[test]
fn saves_round_trip() {
    let mut g = Game::new(Seed::new(Language::Greek, Size::Large, 5));
    let h = g.hint().unwrap();
    g.swap(h.target, h.source);
    g.note_hint(h.target);
    let json = serde_json::to_string(&g.save(1234)).unwrap();
    let saved: SavedGame = serde_json::from_str(&json).unwrap();
    let r = Game::restore(&saved).unwrap();
    assert_eq!(r.board, g.board);
    assert_eq!(r.swaps(), 1);
    assert_eq!(r.hints, 1);
    let mut bad = saved.clone();
    let first = bad.board.chars().next().unwrap().len_utf8();
    bad.board.replace_range(0..first, "?");
    assert!(Game::restore(&bad).is_none());
}

#[test]
fn transposed_puzzles_share_a_key() {
    let words: Vec<String> = ["ab", "cd", "ef"].map(String::from).to_vec();
    let mut rev = words.clone();
    rev.reverse();
    use perplexical::core::game::key;
    assert_eq!(key(Language::English, &words), key(Language::English, &rev));
    assert_ne!(key(Language::English, &words), key(Language::Dutch, &words));
}
