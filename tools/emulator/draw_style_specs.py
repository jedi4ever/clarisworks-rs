#!/usr/bin/env python3
"""Spec files for synthetic drawing-style documents (ADR 0077), made and printed by
guest/wrap-shapes-documents.applescript (same spec lines as `wrap_shapes_specs.py`, plus
`prop=TERM:VALUE` extras that set any other property). One thing varies per document:

- ds_frac_*: shapes and a picture at whole, half and quarter point bounds in a drawing (where
  does AppleWorks print fractional coordinates);
- ds_box_*: a text box with a coloured fill and border over a grey rectangle, in a drawing
  and in a word-processing document's drawing area (which kinds paint text-box fills);
- ds_pat_*: rectangles filled with patterns at offsets that are not multiples of 8 (pattern
  phase: page or object aligned);
- ds_lines: lines of pens 1, 3 and 6 (level and slanted), rounded rectangles, a patterned pen.

  draw_style_specs.py OUT_DIR [NAME_PREFIX...]
"""

import sys
from pathlib import Path

from wrap_shapes_specs import bitmap, disc, obj
from wrap_specs import paragraphs

WORDS = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho"
YELLOW = "fill color:{65535, 65535, 0}"
BLUE_PEN = "pen color:{0, 0, 65535}"
GREY = "fill color:{32768, 32768, 32768}"


def shape(kind: str, box: tuple, **options: object) -> str:
    """An object without text wrap."""
    return obj(kind, box, wrap="none", **options)


def fractions() -> dict[str, list[str]]:
    """Rectangles, an oval and a picture at whole, half and quarter points."""
    disc_hex = bitmap(disc).hex().upper()
    out = {}
    for name, d in (("whole", 0.0), ("half", 0.5), ("quarter", 0.25), ("threequarter", 0.75)):
        out[f"ds_frac_{name}"] = [
            "K\tdrawing",
            shape("rectangle", (100 + d, 120 + d, 200 + d, 170 + d)),
            shape("rectangle", (250 + d, 120 + d, 350 + d, 170 + d), pen="3.0"),
            shape("oval", (400 + d, 120 + d, 500 + d, 170 + d), pen="2.0"),
            shape("picture", (100 + d, 200 + d, 164 + d, 264 + d), pict=disc_hex),
        ]
    return out


def boxes() -> dict[str, list[str]]:
    """A text box with a yellow fill and a blue 3-point border over a grey rectangle (fill
    pattern 2: solid; a pasted text box's own fill pattern is none)."""
    under = shape("rectangle", (100, 300, 400, 420), prop1=GREY)
    box = shape("text", (150, 320, 350, 400), pen="3.0", fill=2, text=WORDS, prop1=YELLOW, prop2=BLUE_PEN)
    plain = shape("text", (150, 320, 350, 400), text=WORDS)
    return {
        "ds_box_drawing": ["K\tdrawing", under, box],
        "ds_box_wp": ["K\twp-area", under, box],
        "ds_box_wp_plain": ["K\twp-area", under, plain],
    }


def lines() -> dict[str, list[str]]:
    """Lines of pens 1, 3 and 6, level and slanted, at fractional ends; rounded rectangles of
    pens 1 and 3; a line with a patterned pen."""
    out = []
    for i, pen in enumerate(("1.0", "3.0", "6.0")):
        y = 120.25 + 40 * i
        out.append(shape("line", (100.5, y, 300.75, y), pen=pen))
        out.append(shape("line", (350.25, y - 20, 450.5, y + 10.5), pen=pen))
    out.append(shape("rounded", (100.5, 260.5, 200.5, 320.5), radius=20))
    out.append(shape("rounded", (250.5, 260.5, 350.5, 320.5), radius=20, pen="3.0"))
    out.append(shape("line", (100, 360, 400, 360), pen="8.0", prop1="pen pattern:22"))
    return {"ds_lines": ["K\tdrawing", *out]}


def patterns() -> dict[str, list[str]]:
    """Checkerboard (7) and diagonal (22) fills at x offsets 0, 3 and 5 from a multiple of 8."""
    out = []
    for i, dx in enumerate((0, 3, 5)):
        for j, pattern in enumerate((7, 22)):
            left, top = 96 + dx + 120 * i, 120 + 80 * j
            out.append(shape("rectangle", (left, top, left + 64, top + 48), fill=pattern, prop1=GREY))
    return {"ds_pat_phase": ["K\tdrawing", *out]}


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    chosen = {**fractions(), **boxes(), **lines(), **patterns()}
    prefixes = sys.argv[2:]
    chosen = {k: v for k, v in chosen.items() if not prefixes or k.startswith(tuple(prefixes))}
    for seed, (name, objects) in enumerate(sorted(chosen.items()), start=1):
        spec = ["F\t72\t620\t540\t700", *objects, *("P\t" + p for p in paragraphs(seed)[:2])]
        (out / name).write_text("\n".join(spec) + "\n", encoding="ascii")
    print(f"{len(chosen)} spec file(s) in {out}")


if __name__ == "__main__":
    main()
