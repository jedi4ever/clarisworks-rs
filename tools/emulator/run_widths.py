#!/usr/bin/env python3
"""Run widths AppleWorks laid out, from its PostScript, against width models (aggregates only).

LaserWriter 8 draws each AppleWorks text run as `a (text) A` (ashow: the printer font's widths
plus `a` per character) or `(text) S` (show); the extra stretches the printer font to the width
QuickDraw laid the run out with. With the metric-compatible Liberation faces' linear widths,
that width is sum(linear) + n * a. Per printer font and size: runs, mean absolute error of the
unrounded widths and of each glyph rounded to a whole point (halves up), and the share of runs
the rounded widths give within 0.6 pt (docs/format/text-measure.md).

  run_widths.py FONT_DIR DOC.ps...        (fontTools: `uv run --with fonttools`)
"""

import collections
import math
import re
import sys

from fontTools.ttLib import TTFont

TOKEN = re.compile(rb"\((?:\\.|[^\\)])*\)|[^\s()]+")
SERIF = ("times", "palatino", "georgia", "newyork", "garamond", "bookman")
FACES: dict = {}


def face(font_dir: str, name: str):
    """(cmap, advances, units per em) of the Liberation face standing in for a printer font."""
    low = name.lower()
    family = "Mono" if "courier" in low or "monaco" in low else "Serif" if any(s in low for s in SERIF) else "Sans"
    style = ("Bold" if "bold" in low or "black" in low else "") + (
        "Italic" if "italic" in low or "oblique" in low else ""
    )
    key = f"Liberation{family}-{style or 'Regular'}"
    if key not in FACES:
        font = TTFont(f"{font_dir}/{key}.ttf")
        FACES[key] = (font.getBestCmap(), font["hmtx"].metrics, font["head"].unitsPerEm)
    return FACES[key]


def unescape(token: bytes) -> str:
    """A PostScript string literal's characters (Mac Roman)."""
    out, i = bytearray(), 1
    while i < len(token) - 1:
        if token[i] == 0x5C:
            octal = re.match(rb"[0-7]{1,3}", token[i + 1 : i + 4])
            if octal:
                out.append(int(octal.group(), 8) & 0xFF)
                i += 1 + len(octal.group())
                continue
            out += {b"n": b"\n", b"r": b"\r", b"t": b"\t"}.get(token[i + 1 : i + 2], token[i + 1 : i + 2])
            i += 2
            continue
        out.append(token[i])
        i += 1
    return out.decode("mac_roman")


def fonts_of(data: bytes) -> tuple[dict, dict]:
    """Font ids to printer font names, and sized font ids to (font id, size)."""
    names = {m[1].decode(): m[2].decode() for m in re.finditer(rb"/(f\d+)/([^\s/]+)\s+(?:findfont|:mre)", data)}
    for m in re.finditer(rb"/(f\d+) (f\d+)\s+:me", data):
        if m[2].decode() in names:
            names[m[1].decode()] = names[m[2].decode()]
    sized = {
        m[1].decode(): (m[2].decode(), float(m[3])) for m in re.finditer(rb"/(f\d+)\s+(f\d+)\s+([\d.]+)\s+scf", data)
    }
    return names, sized


def add_runs(font_dir: str, data: bytes, stats: dict) -> None:
    """Adds the runs of one PostScript file to `stats`."""
    names, sized = fonts_of(data)
    current, stack = None, []
    for token in TOKEN.findall(data):
        if token == b"sf" and stack:
            current = sized.get(stack[-1].decode("latin-1"))
            stack = []
        elif token in (b"A", b"S") and stack and stack[-1].startswith(b"(") and current and current[0] in names:
            try:
                extra = float(stack[-2]) if token == b"A" and len(stack) >= 2 else 0.0
            except ValueError:
                extra = None
            text, stack = unescape(stack[-1]), []
            if extra is None or not 4 <= len(text) <= 100:
                continue
            name, size = names[current[0]], current[1]
            cmap, metrics, units = face(font_dir, name)
            linear = [metrics[cmap[ord(c)]][0] / units * size if ord(c) in cmap else 0.0 for c in text]
            width = sum(linear) + len(text) * extra
            rounded = sum(math.floor(x + 0.5) if x >= 1 else x for x in linear)
            row = stats[(name, size)]
            row["runs"] += 1
            row["linear"] += abs(width - sum(linear))
            row["rounded"] += abs(width - rounded)
            row["exact"] += abs(width - rounded) < 0.6
        elif token in (b"J", b":M", b"gS", b"gR"):
            stack = []
        else:
            stack = [*stack[-3:], token]


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    stats: dict = collections.defaultdict(collections.Counter)
    for path in sys.argv[2:]:
        with open(path, "rb") as ps:
            add_runs(sys.argv[1], ps.read(), stats)
    total: collections.Counter = collections.Counter()
    print("font size runs |aw-linear| |aw-rounded| rounded-within-0.6")
    for (name, size), row in sorted(stats.items(), key=lambda kv: -kv[1]["runs"])[:30]:
        n = row["runs"]
        total.update(row)
        print(
            f"{name[:28]:28s} {size:5g} {n:6d} {row['linear'] / n:6.2f} "
            f"{row['rounded'] / n:6.2f} {row['exact'] / n:6.1%}"
        )
    n = max(total["runs"], 1)
    print(f"all {total['runs']} runs: {total['linear'] / n:.2f} {total['rounded'] / n:.2f} {total['exact'] / n:.1%}")


if __name__ == "__main__":
    main()
