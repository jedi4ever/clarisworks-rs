#!/usr/bin/env python3
"""Spec files for the synthetic metrics documents (guest/metrics-documents.applescript).

Each spec is one line "font<TAB>size<TAB>style<TAB>count" (ASCII, no newline): the guest job
makes a word-processing document with every Mac Roman character from 0x21 to 0xFF repeated
`count` times between two "I" on its own line (and a line of spaces), in that font, size and
style. `count` keeps the widest line inside a 440 pt text width. The files are named
`<font>_<size>_<style>` (spaces as "-"), sorted, so print_docs.sh numbers them in that order.

  metrics_specs.py OUT_DIR FONTS SIZES STYLES
    FONTS: comma-separated Mac font names; SIZES: comma-separated points or ranges (9-14);
    STYLES: comma-separated from plain, bold, italic, bolditalic.
  e.g. metrics_specs.py specs "Times New Roman,Arial" 6-14,18,24 plain,bold
"""

import sys
from pathlib import Path

STYLES = ("plain", "bold", "italic", "bolditalic")
TEXT_WIDTH = 440  # points: A4 or Letter with AppleWorks's default one-inch margins, less a bit


WIDE_FONTS = ("Geneva", "Verdana")  # glyphs up to 1.4 em: from 24 points on a line wrapped


def repeat_count(size: int, font: str = "") -> int:
    """How often each character is repeated: the line (count + 2 glyphs of up to 1 em, 1.4 em
    for the wide fonts from 24 points on) fits."""
    em = size * 14 // 10 if font in WIDE_FONTS and size >= 24 else size
    return max(4, min(20, TEXT_WIDTH // em - 2))


def sizes_of(text: str) -> list[int]:
    """Sizes from "6-14,18": ranges inclusive."""
    sizes: list[int] = []
    for part in text.split(","):
        low, _, high = part.partition("-")
        sizes += range(int(low), int(high or low) + 1)
    return sizes


def spec_name(font: str, size: int, style: str) -> str:
    """The spec file's name (also the printed document's source name)."""
    return f"{font.replace(' ', '-')}_{size}_{style}"


def parse_name(name: str) -> tuple[str, int, str]:
    """(font, size, style) back from a spec file name."""
    font, size, style = name.rsplit("_", 2)
    return font.replace("-", " "), int(size), style


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 5:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    styles = sys.argv[4].split(",")
    if any(style not in STYLES for style in styles):
        raise SystemExit(f"styles must be from {STYLES}")
    count = 0
    for font in sys.argv[2].split(","):
        if not font.isascii() or "_" in font or "\t" in font:
            raise SystemExit(f"font names must be ASCII without '_': {font!r}")
        for size in sizes_of(sys.argv[3]):
            for style in styles:
                line = f"{font}\t{size}\t{style}\t{repeat_count(size, font)}"
                (out / spec_name(font, size, style)).write_bytes(line.encode("ascii"))
                count += 1
    print(f"{count} spec file(s) in {out}")


if __name__ == "__main__":
    main()
