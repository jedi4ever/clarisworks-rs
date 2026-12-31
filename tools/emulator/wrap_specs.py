#!/usr/bin/env python3
"""Spec files for the synthetic text-wrap documents (guest/wrap-documents.applescript, ADR 0061).

Each document is a drawing: one text frame (72, 72)-(540, 700) holding paragraphs of synthetic
words (each starting with a marker word "qN"), and objects with text wrap set in front of it
(or behind it), one thing varied per document: the gutter, the pen width, the side the object
is on, a stretch too narrow for most words, two objects, an oval with irregular wrap, the
object's top against the line grid. Spec lines (ASCII, TAB separated):
  F left top right bottom                                  the text frame
  O kind left top right bottom wrap gutter pen front       kind rectangle|oval, wrap none|regular|irregular
  P text                                                   one paragraph

  wrap_specs.py OUT_DIR
"""

import random
import sys
from pathlib import Path

FRAME = ("72", "72", "540", "700")


def words(count: int, seed: int) -> list[str]:
    """Synthetic lowercase words of 1 to 9 letters, the same for a seed."""
    rng = random.Random(seed)
    return ["".join(rng.choice("abcdefghijklmnoprstuvwy") for _ in range(rng.randint(1, 9))) for _ in range(count)]


def paragraphs(seed: int) -> list[str]:
    """Eight paragraphs of about four lines each (Helvetica 12 in 468 points)."""
    return [" ".join([f"q{n}", *words(60, seed * 100 + n)]) for n in range(1, 9)]


def obj(kind: str, box: tuple, **options: object) -> str:
    """One object line of a spec; options wrap (regular), gutter (5), pen ("1.0"), front ("1")."""
    opts = {"wrap": "regular", "gutter": 5, "pen": "1.0", "front": "1", **options}
    return "\t".join(["O", kind, *map(str, box), *(str(opts[k]) for k in ("wrap", "gutter", "pen", "front"))])


def plans() -> dict[str, list[str]]:
    """Document name -> its object lines."""
    middle = (200, 150, 320, 260)
    plan = {
        "wrap_01_middle_g5": [obj("rectangle", middle)],
        "wrap_02_middle_g0": [obj("rectangle", middle, gutter=0)],
        "wrap_03_middle_g12": [obj("rectangle", middle, gutter=12)],
        "wrap_04_middle_g24": [obj("rectangle", middle, gutter=24)],
        "wrap_05_middle_pen0": [obj("rectangle", middle, pen="0.0")],
        "wrap_06_middle_pen6": [obj("rectangle", middle, pen="6.0")],
        "wrap_07_left": [obj("rectangle", (40, 150, 250, 260))],
        "wrap_08_right": [obj("rectangle", (330, 150, 600, 260))],
        "wrap_09_narrow_left": [obj("rectangle", (110, 150, 500, 260))],
        "wrap_10_two": [obj("rectangle", (160, 150, 220, 260)), obj("rectangle", (360, 180, 420, 300))],
        "wrap_11_oval_irregular": [obj("oval", (180, 140, 400, 330), wrap="irregular")],
        "wrap_12_oval_regular": [obj("oval", (180, 140, 400, 330))],
        "wrap_13_behind": [obj("rectangle", middle, front="0")],
        "wrap_14_none": [obj("rectangle", middle, wrap="none")],
    }
    for top in (151, 155, 160, 163):  # the box's top against the 12-point line grid
        plan[f"wrap_2{top % 10}_top{top}"] = [obj("rectangle", (200, top, 320, top + 101))]
    return plan


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for seed, (name, objects) in enumerate(sorted(plans().items()), start=1):
        lines = ["\t".join(["F", *FRAME]), *objects, *("P\t" + p for p in paragraphs(seed))]
        (out / name).write_text("\n".join(lines) + "\n", encoding="ascii")
    print(f"{len(plans())} spec file(s) in {out}")


if __name__ == "__main__":
    main()
