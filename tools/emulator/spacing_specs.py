#!/usr/bin/env python3
"""Spec files for the synthetic line-spacing documents (guest/spacing-documents.applescript).

One spec per font and size: line 1 "font<TAB>size<TAB>style", then one line per paragraph
"spacing<TAB>unit<TAB>before<TAB>unit<TAB>after<TAB>unit<TAB>font<TAB>size<TAB>word<TAB>wordsize
<TAB>text" (units Line, Pt, Inch or Pica; font "-" and size 0 keep the document's; word is the index of a
word set to wordsize, 0 for none). Every paragraph starts with a marker word "qN" (its number)
and wraps to about four lines of synthetic words, so spacing_lines.py can tell paragraphs apart
and measure the steps inside a paragraph and across each change of spacing.

  spacing_specs.py OUT_DIR FONTS SIZES [--space]
    FONTS: comma-separated Mac font names; SIZES: comma-separated points or ranges (9-14).
    --space: the space-before/after documents instead (short paragraphs, sizes as given).
"""

import random
import sys
from pathlib import Path

from metrics_specs import sizes_of

TEXT_WIDTH = 468  # points: Letter with AppleWorks's default one-inch margins


def words(count: int, seed: int) -> list[str]:
    """Synthetic lowercase words, the same for a seed."""
    rng = random.Random(seed)
    return ["".join(rng.choice("abcdefghijklmnoprstuvwy") for _ in range(rng.randint(2, 7))) for _ in range(count)]


def paragraph_text(number: int, size: int, lines: float) -> str:
    """Marker word plus words for about `lines` lines at `size` (half an em per character)."""
    chars = int(lines * TEXT_WIDTH / (0.5 * size))
    out = [f"q{number}"]
    for word in words(400, number * 1000 + size):
        if sum(len(w) + 1 for w in out) > chars:
            break
        out.append(word)
    return " ".join(out)


def spacing_plan(size: int) -> list[tuple]:
    """(spacing, unit, before, unit, after, unit, word, wordsize) per paragraph: each spacing
    after a single-spaced one, fixed points below and above the line, and a word twice the
    size in single, 1.5, double and fixed-point paragraphs."""
    big = min(2 * size, 96)
    single = ("1", "Line", "0", "Pt", "0", "Pt", 0, 0)

    def line(v: str, word: int = 0) -> tuple:
        return (v, "Line", "0", "Pt", "0", "Pt", word, big if word else 0)

    def pts(v: int, word: int = 0) -> tuple:
        return (str(v), "Pt", "0", "Pt", "0", "Pt", word, big if word else 0)

    return [
        single,
        line("1.5"),
        single,
        line("2"),
        line("2.5"),
        line("3"),
        single,
        pts(max(4, round(size * 0.6))),
        pts(2 * size),
        single,
        line("1.5", 4),
        line("1", 4),
        line("2", 4),
        pts(2 * size, 4),
        single,
    ]


def space_plan(size: int) -> list[tuple]:
    """Space before/after in points and in lines (two-line paragraphs)."""
    plain = ("1", "Line")
    rows = [
        ("0", "Pt", "0", "Pt"),
        ("6", "Pt", "0", "Pt"),
        ("0", "Pt", "12", "Pt"),
        ("0", "Pt", "1", "Line"),
        ("0", "Pt", "0.5", "Line"),
        ("1", "Line", "0", "Pt"),
        ("2", "Line", "0", "Pt"),
        ("0", "Pt", "16", "Pt"),
        ("0", "Pt", "0", "Pt"),
    ]
    plan = [(*plain, *row, 0, 0) for row in rows]
    plan.insert(4, ("1.5", "Line", "0", "Pt", "1", "Line", 0, 0))
    plan.insert(5, ("1", "Line", "0", "Pt", "0", "Pt", 0, 0))
    plan += [
        ("0.5", "Inch", "0", "Pt", "0", "Pt", 0, 0),
        ("2", "Pica", "0", "Pt", "0", "Pt", 0, 0),
        ("1", "Line", "0", "Pt", "0", "Pt", 0, 0),
    ]
    del size
    return plan


def spec_text(font: str, size: int, plan: list[tuple], lines: float) -> str:
    """The spec file's text."""
    rows = [f"{font}\t{size}\tplain"]
    for number, (sp, su, bv, bu, av, au, word, wordsize) in enumerate(plan, 1):
        rows.append(
            "\t".join([sp, su, bv, bu, av, au, "-", "0", str(word), str(wordsize), paragraph_text(number, size, lines)])
        )
    return "\n".join(rows) + "\n"


def parse_spec(text: str) -> tuple[str, int, list[list[str]]]:
    """(font, size, paragraph fields) back from a spec file's text."""
    head, *rows = [r for r in text.split("\n") if r]
    font, size, _ = head.split("\t")
    return font, int(size), [r.split("\t") for r in rows]


def main() -> None:
    """Entry point."""
    args = [a for a in sys.argv[1:] if a != "--space"]
    space = "--space" in sys.argv
    if len(args) != 3:
        raise SystemExit(__doc__)
    out = Path(args[0])
    out.mkdir(parents=True, exist_ok=True)
    count = 0
    for font in args[1].split(","):
        if not font.isascii() or "_" in font:
            raise SystemExit(f"font names must be ASCII without '_': {font!r}")
        for size in sizes_of(args[2]):
            plan = space_plan(size) if space else spacing_plan(size)
            text = spec_text(font, size, plan, 1.6 if space else 3.6)
            name = f"{'sb' if space else 'ls'}_{font.replace(' ', '-')}_{size:02d}"
            (out / name).write_bytes(text.encode("ascii"))
            count += 1
    print(f"{count} spec file(s) in {out}")


if __name__ == "__main__":
    main()
