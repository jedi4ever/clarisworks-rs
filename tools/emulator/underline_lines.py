#!/usr/bin/env python3
"""Line steps AppleWorks printed in the synthetic underline documents (underline_specs.py).

Reads each PostScript file AppleWorks printed (`print_docs.sh` batches or `<id>/<id>.ps`), finds
the baseline of every paragraph from its marker word "qN" (LaserWriter 8 moves to `x y :M`
before each line) and prints one row per document: the name, then the step from each
paragraph to the next (q1->q2, q2->q3, ...). With single spacing every step is the font's line
height, except where a paragraph's style makes AppleWorks's line deeper or taller.

  underline_lines.py PS...
"""

import re
import sys
from pathlib import Path

TOKEN = re.compile(rb"\((?:\\.|[^\\)])*\)|[^\s()]+")
MARKER = re.compile(rb"\(q(\d+)\b")


def marker_baselines(data: bytes) -> dict[int, float]:
    """Paragraph number -> y of the line its marker word starts (first page)."""
    page = data.split(b"%%EndPageSetup", 1)[-1].split(b"%%PageTrailer", 1)[0]
    out: dict[int, float] = {}
    y = None
    tokens = TOKEN.findall(page)
    for i, token in enumerate(tokens):
        if token == b":M" and i >= 1:
            try:
                y = float(tokens[i - 1])
            except ValueError:
                continue
        elif token.startswith(b"(") and y is not None:
            match = MARKER.match(token)
            if match:
                out.setdefault(int(match.group(1)), y)
    return out


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    for path in map(Path, sys.argv[1:]):
        ys = marker_baselines(path.read_bytes())
        steps = [ys[n + 1] - ys[n] if n in ys and n + 1 in ys else None for n in range(1, 14)]
        cells = " ".join("-" if s is None else f"{s:g}" for s in steps)
        print(f"{path.stem:28s} {cells}")


if __name__ == "__main__":
    main()
