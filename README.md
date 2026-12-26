<p align="center">
  <img src="data/icons/hicolor/scalable/apps/net.dunevent.Perplexical.svg" width="128" alt="Perplexical icon">
</p>

# Perplexical

A crossing-words puzzle for GNOME and Phosh, built with Rust and libadwaita

Every full row and every full column spells a word, but the letters start mixed up. Swap them two at a time to put them back. After each swap, every letter shows whether it's in its right place, belongs somewhere else in its word, or isn't needed there at all.

It's a GNOME and Phosh take on Bill Farmer's [Gridle](https://github.com/billthefarmer/gridle) for Android, with the same kind of puzzle in a quieter style.

## Screenshots

<p align="center">
  <img src="docs/screenshots/game.png" height="600" alt="A standard puzzle in progress">
  <img src="docs/screenshots/hint.png" height="600" alt="A hint pointing out the next swap in dark mode">
  <img src="docs/screenshots/help.png" height="600" alt="The How to Play dialog">
  <img src="docs/screenshots/solved.png" height="600" alt="A solved puzzle">
</p>

<p align="center">
  <img src="docs/screenshots/wide.png" width="800" alt="A large puzzle in a wide desktop window">
</p>

## Features

### Endless puzzles

- A fresh puzzle generated whenever you want one
- A standard 5×5 grid of six words, or a large 7×7 grid of eight
- Words in Afrikaans, Català, Dansk, Deutsch, English, Español, Français, Italiano, Nederlands, Português, Svenska, or Ελληνικά, with accents left off as in a crossword
- A few letters start fixed in place to get you going, as in the original
- Puzzles whose words you have already solved are skipped
- Every puzzle has a seed you can share, so a friend can play the same one

### Honest help

- Letters on a solid tile are in their right place; ringed letters belong elsewhere in a word through their space; plain ones aren't needed there
- Each letter counts once, so a word needing one E outlines at most one stray E
- Hints name the next swap in plain words and mark both spaces on the board
- Unlimited undo and redo, and a restart that keeps your swaps on the redo stack
- Your swaps are counted under the title

### Phone and desktop

- Built for phone screens first: drag a letter onto another, or tap one and then the other
- Play entirely from the keyboard: arrows to move, Space to pick up and swap, Escape to put down
- Every space is a labeled control for screen readers
- Tiles are told apart by shape (solid, ringed, plain), not by color alone
- Follows the system light and dark style
- Your puzzle in progress is saved when you close the window

## Installing

### Flatpak (recommended)

| <a href="https://ajdunevent.github.io/AJHub/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://ajdunevent.github.io/AJHub/badges/button-dark.svg"><img src="https://ajdunevent.github.io/AJHub/badges/button-light.svg" alt="AJHub, published with FrogPak" height="48"></picture></a> | <a href="https://furihub.github.io/repo/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://furihub.github.io/repo/badges/button-dark.svg"><img src="https://furihub.github.io/repo/badges/button-light.svg" alt="FuriHub, published with FrogPak" height="48"></picture></a> |
| --- | --- |
| x86_64 & aarch64 | aarch64 only |

### Building from source

Flatpak builds use `build-aux/dev.sh`, which asks for the architecture, the output, and the build profile.

To run straight from the source tree, you need GTK 4.14 and libadwaita 1.5 or newer:

```sh
cargo run
cargo test
```

`cargo test` checks the puzzle generator and scoring: every grid is made of distinct listed words, every start is a rearrangement of its answer with the fixed letters in place, scoring claims each space once, and following the hints always solves the puzzle.

## Word lists

The word lists in `data/words/` come from Gridle for Android (GPL-3.0). `build-aux/import-words.py` rebuilds them from Gridle's `src/main/assets`: it lowercases them, strips accents, and folds Greek final sigma into sigma. The words are otherwise as Gridle has them.

## Feedback and support

Bugs and ideas are welcome in the [issue tracker](https://dev.dunevent.net/aj/Perplexical/issues). If you would like to support the work, [donations](https://dunevent.net/donate) are appreciated.

## AI Disclaimer

This project has relied extensively on AI-assisted development, primarily Anthropic's Claude (various models), under human direction and manual testing.


## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

This app is based on [Gridle](https://github.com/billthefarmer/gridle) for Android by Bill Farmer, GPL-3.0.

The hint icon is “lightbulb-modern” by Jakub Steiner from the GNOME icon-development-kit, CC0.
