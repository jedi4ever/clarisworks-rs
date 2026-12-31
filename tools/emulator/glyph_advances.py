#!/usr/bin/env python3
"""Glyph advances and line heights AppleWorks printed for the synthetic metrics documents.

Reads a print_docs.sh output dir of documents made from metrics_specs.py specs (sources.tsv:
id and spec name; <id>/page-NNN.txt from ghostscript's txtwrite). Each document's lines are,
in order: "I" x (n+2), "I" + n spaces + "I", "I" + the character n times + "I" for every Mac
Roman code 0x21-0xFF, "I" x (n+2). LaserWriter draws each line as one run spread to the width
QuickDraw laid it out with, so a line's width (first glyph's left to last glyph's right) is
the sum of its QuickDraw advances: adv(I) = width / (n+2), adv(c) = (width - 2 adv(I)) / n.
Line height: the most common baseline step; ascent: first baseline below the page's first
text line top is not known, so the first baseline's y is written as is.

  glyph_advances.py OUT_DIR > metrics.tsv
    rows: font, size, style, "adv", code, advance (2 decimals)
          font, size, style, "line", step, count of steps, first baseline y, lines found,
            lines out of order (226 lines are expected, none out of order)
          font, size, style, "tall", code, step above that character's line (taller lines)
"""

import collections
import html
import re
import sys
from pathlib import Path

from metrics_specs import parse_name, repeat_count

CHAR = re.compile(r'<char bbox="([^"]*)" c="((?:[^"]|&quot;)*)"/>')
CODES = [0x20, *range(0x21, 0x100)]


def page_lines(text: str) -> tuple[list[list[tuple[str, float, float]]], list[float]]:
    """Glyphs (char, x0, x1) of each baseline of one txtwrite page, top to bottom, and the
    baselines. Glyphs within 1.5 pt of a line's baseline belong to it: LaserWriter draws the
    bold of a substituted glyph (Symbol's math signs in Times bold) as a second copy a point
    higher; the baseline with the most glyphs is the line's."""
    rows: dict[float, list] = collections.defaultdict(list)
    for bbox, raw in CHAR.findall(text):
        x0, y, x1, _ = (float(v) for v in bbox.split())
        rows[y].append((html.unescape(raw), x0, x1))
    groups: list[list[float]] = []
    for y in sorted(rows):
        if groups and y - groups[-1][-1] <= 1.5:
            groups[-1].append(y)
        else:
            groups.append([y])
    lines = [sorted((g for y in ys for g in rows[y]), key=lambda g: g[1]) for ys in groups]
    return lines, [max(ys, key=lambda y: len(rows[y])) for ys in groups]


def advances(widths: list[float], n: int) -> dict[int, float]:
    """{code: advance} from the line widths in document order (see the module doc)."""
    if len(widths) < 2:
        return {}
    unit = widths[0] / (n + 2)
    return {code: (width - 2 * unit) / n for code, width in zip(CODES, widths[1:], strict=False)} | {0x49: unit}


def line_step(baselines: list[list[float]]) -> tuple[float, int]:
    """The most common baseline step within pages, and how often it occurs."""
    steps = collections.Counter(round(b - a, 2) for page in baselines for a, b in zip(page, page[1:], strict=False))
    return steps.most_common(1)[0] if steps else (0.0, 0)


def out_of_order(texts: list[str]) -> int:
    """Lines whose repeated character is not the Mac Roman character expected at that place
    (the text was put in in the wrong order); fonts with their own encodings count too."""
    expected = [bytes([code]).decode("mac_roman") for code in CODES]
    return sum(
        1
        for text, char in zip(texts[1:], expected, strict=False)
        if len(text) > 2 and char.strip() and char not in text[1:-1]
    )


def taller(baselines: list[list[float]], step: float) -> list[tuple[int, float]]:
    """(code, step above its line) for the lines placed further below the previous line than
    the usual step: their line is taller than the font's (document order as in CODES)."""
    out, index = [], 0
    for page in baselines:
        for i, y in enumerate(page):
            if i and y - page[i - 1] > step + 0.01 and 1 <= index <= len(CODES):
                out.append((CODES[index - 1], y - page[i - 1]))
            index += 1
    return out


def measure(doc: Path, n: int) -> dict:
    """Advances, line step, first baseline, lines found, lines out of order and taller lines
    of one printed document (pages in page order, as numbered by ghostscript)."""
    widths, baselines, texts = [], [], []
    for page in sorted(doc.glob("page-*.txt")):
        lines, ys = page_lines(page.read_text(errors="replace"))
        widths += [max(g[2] for g in line) - line[0][1] for line in lines if line]
        texts += ["".join(g[0] for g in line) for line in lines if line]
        baselines.append(ys)
    step = line_step(baselines)
    return {
        "adv": advances(widths, n),
        "step": step,
        "first": baselines[0][0] if baselines and baselines[0] else 0.0,
        "found": len(widths),
        "wrong": out_of_order(texts),
        "taller": taller(baselines, step[0]),
    }


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    for row in (out / "sources.tsv").read_text().splitlines():
        doc_id, name = row.split("\t")
        if not (out / doc_id).is_dir():
            continue
        font, size, style = parse_name(name)
        m = measure(out / doc_id, repeat_count(size, font))
        (step, count), key = m["step"], f"{font}\t{size}\t{style}"
        print(f"{key}\tline\t{step:g}\t{count}\t{m['first']:g}\t{m['found']}\t{m['wrong']}")
        for code, above in m["taller"]:
            print(f"{key}\ttall\t{code}\t{above:g}")
        for code in sorted(m["adv"]):
            print(f"{key}\tadv\t{code}\t{m['adv'][code]:.2f}")


if __name__ == "__main__":
    main()
