#!/usr/bin/env python3
"""Where our line breaks differ from AppleWorks's, one record per difference (no text).

For each page pair of a compare.sh result dir (pages of the same size), AppleWorks's words
(page-NNN.words.tsv) and ours (ours.pdf, PyMuPDF) are matched in drawing order (difflib, as
line_offsets.py does). A break differs where AppleWorks ends a line between two matched words
that sit on one line of ours ("later": we kept more on the line), or where two matched words
of one AppleWorks line sit on two of our lines ("earlier"). Only lines that start where one of
ours starts count, so the lines a difference pushes along are not counted again. Each record:

  id, page, dir         the document, the page, "earlier" or "later"
  font, size            AppleWorks's font and size at the break
  width                 our width minus AppleWorks's over the words the two lines share
  fault                 "widths" when that difference explains the break (we are narrower
                        and break later, or wider and break earlier, by half a point or more),
                        else "rule"
  justified, tab        AppleWorks's line spreads its spaces / has a gap wider than 1.5 sizes
  hyphen, ascii         the break follows a hyphen; every word at the break is plain ASCII
  end                   points between AppleWorks's line end and its widest on the page
  next, slack           for "later": our width of the next word minus AppleWorks's, and the
                        points AppleWorks's line plus a space and its own next word would
                        still leave before its widest line end on the page (the column's
                        edge, at least): positive when its own widths would have fitted it

Usage (`uv run --with pymupdf --with pillow`):  line_breaks.py OUT_DIR [IDS...] > breaks.jsonl
"""

import difflib
import json
import sys
from pathlib import Path


def aw_lines(words: list[tuple]) -> list[list[int]]:
    """AppleWorks's words grouped into lines, as line_offsets.py groups them."""
    lines: list[list[int]] = []
    for i, word in enumerate(words):
        if lines and abs(words[lines[-1][-1]][2] - word[2]) < 0.5 and word[1] >= words[lines[-1][-1]][1]:
            lines[-1].append(i)
        else:
            lines.append([i])
    return lines


def our_line_ids(words: list[tuple]) -> list[int]:
    """A line number per word of ours: consecutive words on one baseline share it."""
    ids, current = [], -1
    for i, word in enumerate(words):
        if i == 0 or abs(word[2] - words[i - 1][2]) >= 0.5 or word[1] < words[i - 1][1]:
            current += 1
        ids.append(current)
    return ids


def spread(aw: list[tuple], line: list[int]) -> tuple[bool, bool]:
    """(justified, tab) of an AppleWorks line from its word gaps."""
    size = max(aw[line[0]][5], 1)
    gaps = [aw[b][1] - aw[a][3] for a, b in zip(line, line[1:], strict=False)]
    tab = any(g > 1.5 * size for g in gaps)
    plain = [g for g in gaps if g <= 1.5 * size]
    justified = bool(plain) and min(plain) > 0.45 * size
    return justified, tab


def record(kind: str, page: tuple, line: list[int], at: int, right: float) -> dict:
    """The record of a differing break at AppleWorks word index `at` (last word kept); `page`:
    AppleWorks's words, ours, the matched pairs and our line ids."""
    aw, ours, pair, ids = page
    shared = [i for i in line if i in pair and ids[pair[i]] == ids[pair[line[0]]]]
    width = 0.0
    if len(shared) >= 1 and line[0] in pair:
        first, last = shared[0], shared[-1]
        width = (ours[pair[last]][3] - ours[pair[first]][1]) - (aw[last][3] - aw[first][1])
    explains = width <= -0.5 if kind == "later" else width >= 0.5
    justified, tab = spread(aw, line)
    words = [aw[at][0]] + ([aw[at + 1][0]] if at + 1 < len(aw) else [])
    out = {
        "dir": kind,
        "font": aw[at][4],
        "size": aw[at][5],
        "width": round(width, 2),
        "fault": "widths" if explains else "rule",
        "justified": justified,
        "tab": tab,
        "hyphen": aw[at][0].endswith("-"),
        "ascii": all(w.isascii() for w in words),
        "end": round(right - aw[line[-1]][3], 2),
    }
    if kind == "later" and at + 1 < len(aw) and at + 1 in pair:
        nxt, mine = aw[at + 1], ours[pair[at + 1]]
        out["next"] = round((mine[3] - mine[1]) - (nxt[3] - nxt[1]), 2)
        space = mine[1] - ours[pair[at]][3]
        out["slack"] = round(right - (aw[at][3] + space + nxt[3] - nxt[1]), 2)
    return out


def page_breaks(aw: list[tuple], ours: list[tuple]) -> list[dict]:
    """Every differing break of one page pair."""
    matcher = difflib.SequenceMatcher(a=[w[0] for w in aw], b=[w[0] for w in ours], autojunk=False)
    pair = {}
    for block in matcher.get_matching_blocks():
        for k in range(block.size):
            pair[block.a + k] = block.b + k
    ids = our_line_ids(ours)
    lines = aw_lines(aw)
    out = []
    for n, line in enumerate(lines):
        if line[0] not in pair:
            continue
        start = pair[line[0]]
        if start > 0 and ids[start - 1] == ids[start]:
            continue  # starts inside a line of ours: a consequence of a break before it
        column = [aw[i][3] for ln in lines for i in ln[-1:] if abs(aw[ln[0]][1] - aw[line[0]][1]) < 40]
        right = max(column)
        inside = [(a, b) for a, b in zip(line, line[1:], strict=False) if a in pair and b in pair]
        split = [a for a, b in inside if pair[b] == pair[a] + 1 and ids[pair[a]] != ids[pair[b]]]
        if split:
            out.append(record("earlier", (aw, ours, pair, ids), line, split[0], right))
            continue
        nxt = lines[n + 1] if n + 1 < len(lines) else None
        last = line[-1]
        if not nxt or last not in pair or nxt[0] not in pair or pair[nxt[0]] != pair[last] + 1:
            continue
        below = aw[nxt[0]][2] > aw[last][2] and abs(aw[nxt[0]][1] - aw[line[0]][1]) < 40
        if below and ids[pair[last]] == ids[pair[nxt[0]]]:
            out.append(record("later", (aw, ours, pair, ids), line, last, right))
    return out


def document_breaks(folder: Path) -> list[dict]:
    """Records of every same-size page pair of one document folder."""
    # PyMuPDF and Pillow only where PDFs are read: the tests import this module without them.
    import pymupdf  # noqa: PLC0415
    from line_offsets import DPI, aw_words, our_words  # noqa: PLC0415
    from PIL import Image  # noqa: PLC0415

    pdf = folder / "ours.pdf"
    if not pdf.exists():
        return []
    out = []
    with pymupdf.open(pdf) as doc:
        for index, page in enumerate(doc):
            tsv, png = folder / f"page-{index + 1:03d}.words.tsv", folder / f"page-{index + 1:03d}.png"
            if not tsv.exists() or not png.exists():
                continue
            with Image.open(png) as image:
                size = (image.width * 72 / DPI, image.height * 72 / DPI)
            if abs(size[0] - page.rect.width) > 3 or abs(size[1] - page.rect.height) > 3:
                continue
            for rec in page_breaks(aw_words(tsv), our_words(page)):
                out.append({"id": folder.name, "page": index + 1} | rec)
    return out


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    ids = set(sys.argv[2:])
    for folder in sorted(Path(sys.argv[1]).glob("f[0-9][0-9][0-9][0-9]")):
        if not ids or folder.name in ids:
            for rec in document_breaks(folder):
                print(json.dumps(rec))


if __name__ == "__main__":
    main()
