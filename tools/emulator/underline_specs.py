#!/usr/bin/env python3
"""Spec files for the synthetic underline documents (guest/inline-documents.applescript, ADR 0070).

Each document is word processing in one font and size: fourteen one-line paragraphs (a marker
word "qN" and synthetic words), single spaced, some of them underlined (whole paragraph or one
word), outlined or shadowed, so the printed line steps show how much deeper (or taller) a line
gets from its style. The spec format is inline_specs.py's ("H", "P", "S" lines).

  underline_specs.py OUT_DIR [FONTS [SIZES]] [--combos]
    FONTS: comma-separated Mac font names; SIZES: comma-separated points.
    --combos: styles together (underline with outline or shadow, outline with shadow, bold).
"""

import sys
from pathlib import Path

FONTS = ("Times New Roman", "Arial", "Helvetica", "Times", "Geneva", "Palatino", "Courier")
SIZES = (9, 10, 11, 12, 13, 14, 16, 18, 24)
WORDS = ("ab cd", "ef gh", "ij kl", "mn op", "rs tu", "vw ya", "bc de", "fg hi", "jk lm", "no pr", "st uv")
# (paragraph, word, style): word 0 styles the whole paragraph.
STYLES = (
    (3, 0, "underline"),
    (5, 2, "underline"),
    (7, 0, "underline"),
    (8, 0, "underline"),
    (10, 0, "outline"),
    (12, 0, "shadow"),
)
COMBOS = (
    (3, 0, "underline, outline"),
    (5, 0, "underline, shadow"),
    (7, 0, "outline, shadow"),
    (9, 0, "bold, underline"),
    (11, 0, "underline, outline, shadow"),
    (13, 2, "shadow"),
)


def spec_lines(font: str, size: int, styles: tuple) -> list[str]:
    """The spec of one document."""
    count = 14
    lines = [f"H\t{font}\t{size}"]
    lines += [f"P\t1\tq{n} {WORDS[(n - 1) % len(WORDS)]}" for n in range(1, count + 1)]
    return lines + [f"S\t{p}\t{w}\t{s}" for p, w, s in styles]


def main() -> None:
    """Entry point."""
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        raise SystemExit(__doc__)
    combos = "--combos" in sys.argv
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    fonts = args[1].split(",") if len(args) > 1 else FONTS
    sizes = [int(s) for s in args[2].split(",")] if len(args) > 2 else SIZES
    prefix, styles = ("uc", COMBOS) if combos else ("ul", STYLES)
    for font in fonts:
        for size in sizes:
            name = f"{prefix}_{font.lower().replace(' ', '')}_{size:02d}"
            (out / name).write_text("\n".join(spec_lines(font, size, styles)) + "\n", encoding="ascii")
    print(f"{len(fonts) * len(sizes)} spec file(s) in {out}")


if __name__ == "__main__":
    main()
