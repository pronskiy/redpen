#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq==3.1.1"]
# ///
"""Word lists for the switcher's detector probe (Epic G, G1.3).

Writes the most common English and Russian words, most frequent first, one per line, to
evals/.out/switcher/{en,ru}.txt. That folder is git-ignored: the lists come from wordfreq,
whose data is CC BY-SA 4.0, so they are fetched rather than committed.

    scripts/switch-corpus.py            # 5,000 words per language
    scripts/switch-corpus.py 10000
"""

import pathlib
import re
import sys

from wordfreq import top_n_list

N = int(sys.argv[1]) if len(sys.argv) > 1 else 5000
OUT = pathlib.Path(__file__).resolve().parent.parent / "evals" / ".out" / "switcher"

# Only plain words of each language's own letters. wordfreq also lists contraction pieces
# ("n't"), numbers and the odd word in another script; none of those can be typed as one word
# on one layout.
SHAPE = {
    "en": re.compile(r"^[a-z]+(?:['-][a-z]+)*$"),
    "ru": re.compile(r"^[а-яё]+(?:-[а-яё]+)*$"),
}

OUT.mkdir(parents=True, exist_ok=True)
for lang, shape in SHAPE.items():
    words = [w for w in top_n_list(lang, N * 2) if shape.match(w)][:N]
    (OUT / f"{lang}.txt").write_text("\n".join(words) + "\n", encoding="utf-8")
    print(f"{lang}: {len(words)} words → {OUT / f'{lang}.txt'}")
