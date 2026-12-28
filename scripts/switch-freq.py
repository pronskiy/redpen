#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.10"
# dependencies = ["wordfreq==3.1.1"]
# ///
"""Word frequencies for the switcher's tie table (Epic G, G2.11).

Writes every plain English and Russian word wordfreq knows with its Zipf frequency (log10 of
uses per billion words), as `word<TAB>zipf`, to evals/.out/switcher/freq-{en,ru}.tsv. The
folder is git-ignored: the lists are 16 MB, and only the words where they change a decision
are shipped (`cargo run --release --example switch_ties`).
"""

import math
import pathlib
import re

from wordfreq import get_frequency_dict

OUT = pathlib.Path(__file__).resolve().parent.parent / "evals" / ".out" / "switcher"
SHAPE = {
    "en": re.compile(r"^[a-z]+(?:['-][a-z]+)*$"),
    "ru": re.compile(r"^[а-яё]+(?:-[а-яё]+)*$"),
}

OUT.mkdir(parents=True, exist_ok=True)
for lang, shape in SHAPE.items():
    words = [(math.log10(f) + 9, w) for w, f in get_frequency_dict(lang, "large").items() if len(w) > 1 and shape.match(w)]
    words.sort(key=lambda p: (-p[0], p[1]))
    (OUT / f"freq-{lang}.tsv").write_text("".join(f"{w}\t{z:.2f}\n" for z, w in words), encoding="utf-8")
    print(f"{lang}: {len(words)} words")
