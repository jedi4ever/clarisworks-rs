#!/usr/bin/env python3
"""How far each word of a reference PDF moved in a candidate PDF (the spike's geometry check,
ADR 0078): words matched in order (difflib over pdftotext -bbox words), then the median and
largest horizontal and vertical offset of their boxes in points, per page.

  word_offsets.py REFERENCE.pdf CANDIDATE.pdf      prints one JSON line
"""

import difflib
import json
import re
import statistics
import subprocess
import sys

WORD = re.compile(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">([^<]*)</word>')
PAGE = re.compile(r"<page ")


def boxed_words(pdf: str) -> list[list[tuple[str, float, float]]]:
    """Per page, (word, left, bottom) in points from the top-left corner."""
    html = subprocess.run(["pdftotext", "-bbox", pdf, "-"], capture_output=True, text=True, check=False).stdout
    pages = []
    for chunk in PAGE.split(html)[1:]:
        pages.append([(m[4], float(m[0]), float(m[3])) for m in WORD.findall(chunk)])
    return pages


def offsets(reference: list, candidate: list) -> dict:
    """Matched share and offsets of one page pair."""
    matcher = difflib.SequenceMatcher(a=[w[0] for w in reference], b=[w[0] for w in candidate], autojunk=False)
    dx, dy = [], []
    for block in matcher.get_matching_blocks():
        for k in range(block.size):
            ref, cand = reference[block.a + k], candidate[block.b + k]
            dx.append(abs(cand[1] - ref[1]))
            dy.append(abs(cand[2] - ref[2]))
    if not dx:
        return {"matched": 0.0}
    return {
        "matched": round(len(dx) / max(len(reference), 1), 3),
        "dx_median": round(statistics.median(dx), 2),
        "dx_max": round(max(dx), 2),
        "dy_median": round(statistics.median(dy), 2),
        "dy_max": round(max(dy), 2),
    }


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    reference, candidate = boxed_words(sys.argv[1]), boxed_words(sys.argv[2])
    pages = [offsets(r, c) for r, c in zip(reference, candidate, strict=False)]
    print(json.dumps({"reference_pages": len(reference), "candidate_pages": len(candidate), "pages": pages}))


if __name__ == "__main__":
    main()
