#!/usr/bin/env python3
"""Compare AppleWorks's own printed pages with our `cwk pdf` render, page by page.

Inputs per document folder OUT_DIR/<id>/ (made by print_docs.sh and compare.sh):
  page-NNN.png, page-NNN.words.tsv   AppleWorks via LaserWriter 8 + ghostscript (150 dpi)
  ours.pdf, ours.info                `cwk pdf` and `cwk info` of the same source file
Per page pair (up to the smaller page count): `layout` = tools/visual/score.py's
layout_difference of the full pages' 32x32 darkness maps (0 same, 1 disjoint) after scaling
ours to AppleWorks's pixel size; `words` = share of AppleWorks's words found in the same
order on our page (difflib; both sides in drawing order: txtwrite and pdftotext -raw; a
word AppleWorks draws again at the same place counts once, one wholly off the page or below
the printable area the PostScript names not at all, nor one a clip hides inside the page,
``aw_page_words``/``print_area``/``ps_clips``);
`size_match` = same page size within 2 %, after turning a page LaserWriter printed
turned (`turned`, see ``orientation``).
Writes OUT_DIR/compare.jsonl (one line per document) and prints a summary.

Usage: compare_pages.py OUT_DIR      (needs numpy, Pillow, pdftoppm, pdftotext: cwk-visual)
"""

import difflib
import json
import re
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "visual"))
from aw_words import aw_page_words, print_area  # noqa: E402
from ps_clips import page_bodies, page_offset, visible_rows  # noqa: E402
from score import layout_difference  # noqa: E402

DPI = 150
MAX_PIXELS = 40_000_000  # a 150 dpi page over about 37 x 37 inches is flagged, not scored
Image.MAX_IMAGE_PIXELS = None  # sizes are checked by compare_page


def stored_pages(info: str) -> int | None:
    """Pages across x down from `cwk info` (the page grid the file stores)."""
    match = re.search(r"pages: (\d+) across x (\d+) down", info)
    return int(match.group(1)) * int(match.group(2)) if match else None


def our_pages(folder: Path) -> list[Path]:
    """Rasterise ours.pdf once at DPI; return the page images in order."""
    pages = sorted(folder.glob("ours-*.png"))
    if not pages and (folder / "ours.pdf").exists():
        subprocess.run(
            ["pdftoppm", "-r", str(DPI), "-png", str(folder / "ours.pdf"), str(folder / "ours")],
            check=False,
            capture_output=True,
        )
        pages = sorted(folder.glob("ours-*.png"))
    return pages


def pdftotext_command(pdf: Path, page: int) -> list[str]:
    """pdftotext for one page of ours, words in drawing order (``-raw``).

    ghostscript's txtwrite gives AppleWorks's words in the order the PostScript draws them;
    pdftotext's default reading-order analysis regroups ours into blocks and columns instead,
    which on the private set lost 18 % of the words found (0.957 with -raw, 0.775 without,
    the words being at the same place on both pages; docs/learnings/print-comparison.md).
    """
    return ["pdftotext", "-raw", "-f", str(page), "-l", str(page), str(pdf), "-"]


def our_words(folder: Path, page: int) -> list[str]:
    """Words of our page, in drawing order."""
    result = subprocess.run(
        pdftotext_command(folder / "ours.pdf", page),
        check=False,
        capture_output=True,
        text=True,
    )
    return result.stdout.split()


def orientation(aw_size: tuple[int, int], our_size: tuple[int, int]) -> tuple[bool, bool]:
    """(turned, size_match) for a page pair given as (width, height) in pixels.

    LaserWriter 8 prints a landscape page as portrait media with the drawing turned by 90
    degrees (A4 landscape becomes PageSize [595 842]); we write landscape pages. ``turned``
    is true when one page is portrait and the other landscape: the AppleWorks page is then
    compared turned back. ``size_match``: same size within 2 % after that turn (pixel sizes
    differ by rounding, so an exact comparison never matched).
    """
    aw_w, aw_h = aw_size
    our_w, our_h = our_size
    turned = aw_w != aw_h and our_w != our_h and (aw_w > aw_h) != (our_w > our_h)
    if turned:
        aw_w, aw_h = aw_h, aw_w
    size_match = abs(aw_w - our_w) <= 0.02 * aw_w and abs(aw_h - our_h) <= 0.02 * aw_h
    return turned, size_match


def compare_page(aw_png: Path, our_png: Path, aw_words: list[str], ours: list[str]) -> dict:
    """Scores for one page pair (pages over MAX_PIXELS are only flagged, not scored)."""
    aw, our = Image.open(aw_png), Image.open(our_png)
    if aw.width * aw.height > MAX_PIXELS or our.width * our.height > MAX_PIXELS:
        return {"skipped": f"page too large: {aw.size} / {our.size}"}
    aw, our = aw.convert("RGB"), our.convert("RGB")
    turned, size_match = orientation(aw.size, our.size)
    candidates = [aw.transpose(Image.Transpose.ROTATE_90), aw.transpose(Image.Transpose.ROTATE_270)]
    layouts = []
    for candidate in candidates if turned else [aw]:  # turned: the better of both directions
        resized = our.resize(candidate.size, Image.Resampling.BOX)
        layouts.append(
            layout_difference(np.asarray(candidate, dtype=np.float64), np.asarray(resized, dtype=np.float64))
        )
    layout = min(layouts)
    matcher = difflib.SequenceMatcher(a=aw_words, b=ours, autojunk=False)
    found = sum(block.size for block in matcher.get_matching_blocks())
    words = found / len(aw_words) if aw_words else (1.0 if not ours else 0.0)
    return {
        "layout": round(layout, 3),
        "words": round(words, 3),
        "size_match": size_match,
        "turned": turned,
    }


def compare_document(folder: Path) -> dict:
    """Page counts and per-page scores for one document folder."""
    aw_pages = sorted(folder.glob("page-[0-9][0-9][0-9].png"))
    ours = our_pages(folder)
    info = (folder / "ours.info").read_text() if (folder / "ours.info").exists() else ""
    postscript = folder / f"{folder.name}.ps"
    raw = postscript.read_bytes() if postscript.exists() else b""
    area = print_area(raw.decode("latin-1")) if raw else None
    offset = page_offset(raw.decode("latin-1")) if area and not area[0] else None
    bodies = page_bodies(raw) if offset else []
    pages = []
    for number, (aw_png, our_png) in enumerate(zip(aw_pages, ours, strict=False), 1):
        tsv = folder / f"page-{number:03d}.words.tsv"
        with Image.open(aw_png) as image:
            points = (image.width * 72 / DPI, image.height * 72 / DPI)
        rows = tsv.read_text().splitlines() if tsv.exists() else []
        visible = visible_rows(rows, bodies[number - 1], offset) if number <= len(bodies) else None
        aw_words = aw_page_words(rows, points, area, visible)
        pages.append(compare_page(aw_png, our_png, aw_words, our_words(folder, number)))
    return {
        "id": folder.name,
        "aw_pages": len(aw_pages),
        "our_pages": len(ours),
        "stored_pages": stored_pages(info),
        "pages": pages,
    }


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    results = []
    with (out / "compare.jsonl").open("w") as report:
        for folder in sorted(out.glob("f[0-9][0-9][0-9][0-9]")):
            if (folder / "ours.pdf").exists() and any(folder.glob("page-*.png")):
                result = compare_document(folder)
                results.append(result)
                report.write(json.dumps(result) + "\n")
    same = sum(r["aw_pages"] == r["our_pages"] for r in results)
    scored = [p for r in results for p in r["pages"] if "layout" in p]
    layout = np.mean([p["layout"] for p in scored]) if scored else float("nan")
    words = np.mean([p["words"] for p in scored]) if scored else float("nan")
    print(f"documents {len(results)}, same page count {same}, pages compared {len(scored)}, ")
    print(f"mean layout difference {layout:.3f}, mean words found {words:.3f}")


if __name__ == "__main__":
    main()
