#!/usr/bin/env python3
"""Where our lines sit against AppleWorks's: per printed line, the offset of our matched words.

For each page pair of a compare.sh result dir, AppleWorks's words (page-NNN.words.tsv: text,
x0, baseline, x1, font, size, from txtwrite) are grouped into lines (consecutive words on one
baseline) and matched with our words (ours.pdf read with PyMuPDF: each glyph's origin) in
drawing order (difflib, as compare_pages.py scores words). Writes one JSON line per
AppleWorks line with a matched word, numbers and font names only (no text):

  id, page, line, aw_y, our_y   AppleWorks's baseline and our matched words' median baseline
  aw_x0, our_x0                 left edge of the line's first word, when that word matched
  aw_x1, our_x1                 right edge of the line's last word, when that word matched
  font, size, words, matched    the line's first word's font and size; word counts

Usage (PyMuPDF and Pillow: `uv run --with pymupdf --with pillow`):  line_offsets.py OUT_DIR [IDS...] > lines.jsonl
"""

import difflib
import json
import statistics
import sys
from pathlib import Path

import pymupdf
from PIL import Image

DPI = 150  # AppleWorks's pages as print_docs.sh rasterised them


def aw_words(tsv: Path) -> list[tuple]:
    """(text, x0, baseline, x1, font, size) per AppleWorks word."""
    rows = [line.split("\t") for line in tsv.read_text("utf-8", "replace").splitlines()]
    return [
        (r[0], float(r[1]), float(r[2]), float(r[3]), r[4].split("+")[-1], float(r[5])) for r in rows if len(r) >= 6
    ]


def our_words(page: pymupdf.Page) -> list[tuple]:
    """(text, x0, baseline, x1) per word of ours, a word continuing across touching spans."""
    words: list[list] = []
    current = None
    for block in page.get_text("rawdict")["blocks"]:
        for line in block.get("lines", []):
            for span in line["spans"]:
                for char in span["chars"]:
                    c, (x, y), x1 = char["c"], char["origin"], char["bbox"][2]
                    if c.isspace():
                        current = None
                        continue
                    touching = (
                        current is not None and abs(y - current[2]) < 0.5 and -1 < x - current[3] < span["size"] / 3
                    )
                    if touching:
                        current[0] += c
                        current[3] = x1
                    else:
                        current = [c, x, y, x1]
                        words.append(current)
            current = None
    return [tuple(w) for w in words]


def aw_lines(words: list[tuple]) -> list[list[int]]:
    """Indices of AppleWorks's words grouped into lines: consecutive words on one baseline."""
    lines: list[list[int]] = []
    for i, word in enumerate(words):
        if lines and abs(words[lines[-1][-1]][2] - word[2]) < 0.5 and word[1] >= words[lines[-1][-1]][1]:
            lines[-1].append(i)
        else:
            lines.append([i])
    return lines


def page_records(doc_id: str, number: int, aw: list[tuple], ours: list[tuple]) -> list[dict]:
    """One record per AppleWorks line with at least one matched word."""
    matcher = difflib.SequenceMatcher(a=[w[0] for w in aw], b=[w[0] for w in ours], autojunk=False)
    pair = {}
    for block in matcher.get_matching_blocks():
        for k in range(block.size):
            pair[block.a + k] = block.b + k
    records = []
    for index, line in enumerate(aw_lines(aw)):
        hits = [i for i in line if i in pair]
        if not hits:
            continue
        first, last = aw[line[0]], aw[line[-1]]
        record = {
            "id": doc_id,
            "page": number,
            "line": index,
            "aw_y": first[2],
            "our_y": round(statistics.median(ours[pair[i]][2] for i in hits), 2),
            "font": first[4],
            "size": first[5],
            "words": len(line),
            "matched": len(hits),
        }
        if line[0] in pair:
            record |= {"aw_x0": first[1], "our_x0": round(ours[pair[line[0]]][1], 2)}
        if line[-1] in pair:
            record |= {"aw_x1": last[3], "our_x1": round(ours[pair[line[-1]]][3], 2)}
        records.append(record)
    return records


def document_records(folder: Path) -> list[dict]:
    """Records of every page pair of one document folder whose page sizes agree."""
    pdf = folder / "ours.pdf"
    if not pdf.exists():
        return []
    records = []
    with pymupdf.open(pdf) as doc:
        for index, page in enumerate(doc):
            tsv = folder / f"page-{index + 1:03d}.words.tsv"
            png = folder / f"page-{index + 1:03d}.png"
            if not tsv.exists() or not png.exists():
                continue
            with Image.open(png) as image:
                aw_w, aw_h = image.width * 72 / DPI, image.height * 72 / DPI
            if abs(aw_w - page.rect.width) > 3 or abs(aw_h - page.rect.height) > 3:
                continue  # another paper or a turned page: positions are not comparable
            records.extend(page_records(folder.name, index + 1, aw_words(tsv), our_words(page)))
    return records


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    ids = set(sys.argv[2:])
    for folder in sorted(out.glob("f[0-9][0-9][0-9][0-9]")):
        if not ids or folder.name in ids:
            for record in document_records(folder):
                print(json.dumps(record))


if __name__ == "__main__":
    main()
