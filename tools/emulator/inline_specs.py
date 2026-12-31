#!/usr/bin/env python3
"""Spec files for the synthetic inline-graphics documents (guest/inline-documents.applescript,
ADR 0061).

Each document is word processing in Helvetica 12: seven one-line paragraphs (a marker word
"qN" and synthetic words), single, double and 1.5-line spaced, with one rectangle or oval of a
given size and pen pasted into paragraphs 2, 4 and 6 (an inline graphic each), so the printed
line steps show how tall AppleWorks counts the graphic. Spec lines (ASCII, TAB separated):
  H font size
  P spacing-in-lines text
  O paragraph word kind width height pen     kind rectangle|oval; pasted after that word
  S paragraph word style                     superscript|subscript; word 0: the paragraph
The "script" documents instead raise and lower whole paragraphs (an empty one too) and single
words, for the line height of superscript text (public "Press Release" title).

  inline_specs.py OUT_DIR
"""

import sys
from pathlib import Path

SPACINGS = ("1", "1", "1", "2", "2", "1.5", "1")
WORDS = ("ab cd ef", "gh ij kl", "mn op rs", "tu vw ya", "bc de fg", "hi jk lm", "no pr st")


def plans() -> dict[str, tuple]:
    """Document name -> (kind, width, height, pen)."""
    plan = {}
    for kind in ("rectangle", "oval"):
        for size in (5, 7, 10, 14, 20, 30):
            plan[f"inline_{kind[:4]}_{size:02d}_pen1"] = (kind, size, size, "1.0")
    for pen in ("0.0", "3.0"):
        plan[f"inline_oval_10_pen{pen[0]}"] = ("oval", 10, 10, pen)
    plan["inline_rect_40x8_pen1"] = ("rectangle", 40, 8, "1.0")
    return plan


def script_lines(font: str, size: int) -> list[str]:
    """Eleven paragraphs: raised and lowered whole paragraphs, one empty, and single words."""
    texts = ["ab cd", "ef gh", "ij kl", "", "mn op", "rs tu", "vw ya", "bc de", "fg hi", "jk lm", "no pr"]
    lines = [f"H\t{font}\t{size}"]
    lines += [f"P\t1\t{f'q{n} {t}' if t else ''}" for n, t in enumerate(texts, 1)]
    styles = [(2, 0, "superscript"), (4, 0, "superscript"), (6, 2, "superscript")]
    styles += [(8, 0, "subscript"), (10, 2, "subscript")]
    return lines + [f"S\t{p}\t{w}\t{s}" for p, w, s in styles]


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    sizes = (("Helvetica", 12), ("Helvetica", 18), ("Times", 12), *(("Helvetica", n) for n in (9, 10, 14, 24, 36)))
    for font, size in sizes:
        text = "\n".join(script_lines(font, size)) + "\n"
        (out / f"script_{font.lower()}_{size}").write_text(text, encoding="ascii")
    for name, (kind, width, height, pen) in sorted(plans().items()):
        lines = ["H\tHelvetica\t12"]
        paragraphs = enumerate(zip(SPACINGS, WORDS, strict=True), 1)
        lines += [f"P\t{spacing}\tq{n} {words}" for n, (spacing, words) in paragraphs]
        lines += [f"O\t{n}\t2\t{kind}\t{width}\t{height}\t{pen}" for n in (2, 4, 6)]
        (out / name).write_text("\n".join(lines) + "\n", encoding="ascii")
    print(f"{len(plans())} spec file(s) in {out}")


if __name__ == "__main__":
    main()
