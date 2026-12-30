#!/usr/bin/env python3
"""Words with positions from ghostscript's txtwrite output (-dTextFormat=0).

txtwrite writes, per page, <span bbox="x0 y0 x1 y1" font="..." size="..."> elements holding
one <char bbox="..." c="..."/> per glyph; coordinates are PostScript points from the
top-left of the page, y on the baseline. A word is a run of non-space characters in one
span whose boxes touch (gap under a third of the font size).

  words.py PAGE.txt...     writes PAGE.words.tsv next to each: text, x0, y, x1, font, size
"""

import html
import re
import sys
from pathlib import Path

SPAN = re.compile(r'<span bbox="([^"]*)" font="([^"]*)" size="([^"]*)">(.*?)</span>', re.S)
CHAR = re.compile(r'<char bbox="([^"]*)" c="((?:[^"]|&quot;)*)"/>')


def words_of_span(font: str, size: float, body: str) -> list[tuple]:
    """(text, x0, y, x1, font, size) for each word of one span."""
    words, current = [], None
    for bbox, raw in CHAR.findall(body):
        x0, y0, x1, _y1 = (float(value) for value in bbox.split())
        char = html.unescape(raw)
        gap_ok = current is not None and x0 - current[3] < size / 3
        if char.isspace():
            current = None
        elif gap_ok:
            current[0] += char
            current[3] = x1
        else:
            current = [char, x0, y0, x1]
            words.append(current)
    return [(w[0], w[1], w[2], w[3], font, size) for w in words]


def page_words(text: str) -> list[tuple]:
    """All words of one txtwrite page, in output order.

    A span that starts with a glyph touching the previous span's last glyph on the same
    baseline (gap under a tenth of the font size) continues its word: AppleWorks starts a new
    `show` at each style change, so a comma in another face became a word of its own (8,069
    such tokens on the private set, emulator.md / print-comparison.md).
    """
    words: list[tuple] = []
    ended_in_space = True
    for _bbox, font, size, body in SPAN.findall(text):
        found = words_of_span(font, float(size), body)
        chars = CHAR.findall(body)
        starts_with_glyph = bool(chars) and not html.unescape(chars[0][1]).isspace()
        if found and words and not ended_in_space and starts_with_glyph:
            prev, first = words[-1], found[0]
            gap = first[1] - prev[3]
            if abs(first[2] - prev[2]) < 0.5 and -0.2 * first[5] < gap < 0.1 * first[5]:
                words[-1] = (prev[0] + first[0], prev[1], prev[2], first[3], prev[4], prev[5])
                found = found[1:]
        words.extend(found)
        if chars:
            ended_in_space = html.unescape(chars[-1][1]).isspace()
    return words


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    for name in sys.argv[1:]:
        path = Path(name)
        rows = page_words(path.read_text("utf-8", "replace"))
        lines = [f"{w[0]}\t{w[1]:.1f}\t{w[2]:.1f}\t{w[3]:.1f}\t{w[4]}\t{w[5]:g}" for w in rows]
        path.with_suffix(".words.tsv").write_text("".join(line + "\n" for line in lines))


if __name__ == "__main__":
    main()
