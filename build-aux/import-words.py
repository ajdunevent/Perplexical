#!/usr/bin/env python3
"""Rebuilds data/words/ from the word lists of Bill Farmer's Gridle for Android.

Usage: build-aux/import-words.py PATH/TO/gridle/src/main/assets

Each list is lowercased, stripped of accents, and has Greek final sigma folded into
sigma, so that every tile shows one plain letter. Words of the wrong length are dropped.
"""

import sys
import unicodedata
from pathlib import Path

# Gridle's file stem for each language code used here.
LANGUAGES = {
    "af": "Afrikaans",
    "ca": "Catalan",
    "da": "Danish",
    "de": "German",
    "el": "Greek",
    "en": "Words",
    "es": "Spanish",
    "fr": "French",
    "it": "Italian",
    "nl": "Dutch",
    "pt": "Portuguese",
    "sv": "Swedish",
}



def normalize(word):
    word = word.strip().lower().replace("ς", "σ")
    decomposed = unicodedata.normalize("NFD", word)
    return "".join(c for c in decomposed if not unicodedata.combining(c))


def main():
    assets = Path(sys.argv[1])
    out = Path(__file__).resolve().parent.parent / "data" / "words"
    out.mkdir(parents=True, exist_ok=True)
    for code, stem in LANGUAGES.items():
        for size, suffix, length in (("standard", "", 5), ("large", "-large", 7)):
            text = (assets / f"{stem}{suffix}.txt").read_text(encoding="utf-8")
            words = {normalize(w) for w in text.splitlines()}
            words = sorted(
                w for w in words
                if len(w) == length and w.isalpha()
            )
            (out / f"{code}-{size}.txt").write_text("\n".join(words) + "\n", encoding="utf-8")
            print(f"{code}-{size}: {len(words)} words")


if __name__ == "__main__":
    main()
