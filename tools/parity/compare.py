#!/usr/bin/env python3
"""Stage 3 of the writer-parity check: score every HTML and SVG page against the PDF page.

Reads WORK/docs.jsonl and the page images of rasterize.py; writes WORK/parity.jsonl, one
line per document: id, page counts per writer and, per writer, the page metrics
(metrics.page_metrics) of the first pages both have; plus the census counts when
WORK/<id>/census.json exists.

Usage: compare.py WORK [--workers 4]
"""

import argparse
import json
from multiprocessing import Pool
from pathlib import Path

from metrics import page_metrics
from PIL import Image

Image.MAX_IMAGE_PIXELS = None  # pages are bounded by the DPI and the writers' page sizes
WRITERS = ("html", "svg")


def pages(folder: Path, prefix: str) -> list[Path]:
    return sorted(folder.glob(f"{prefix}-*.png"))


def score_document(job: tuple[str, dict]) -> dict:
    work, entry = job
    folder = Path(work) / entry["id"]
    result = dict(entry)
    pdf_pages = pages(folder, "pdf")
    result["pages"] = {"pdf": len(pdf_pages)}
    for writer in WRITERS:
        others = pages(folder, writer)
        result["pages"][writer] = len(others)
        scored = []
        for pdf, other in zip(pdf_pages, others, strict=False):
            with Image.open(pdf) as first, Image.open(other) as second:
                scored.append(page_metrics(first, second))
        result[writer] = scored
    census = folder / "census.json"
    if census.exists():
        try:
            result["census"] = json.loads(census.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            result["census"] = {"error": "unreadable"}
    result["browser_error"] = (folder / "browser-error.txt").exists()
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("work", type=Path)
    parser.add_argument("--workers", type=int, default=4)
    args = parser.parse_args()
    lines = (args.work / "docs.jsonl").read_text(encoding="utf-8").splitlines()
    jobs = [(str(args.work), json.loads(line)) for line in lines]
    with Pool(args.workers) as pool:
        results = pool.map(score_document, jobs)
    with (args.work / "parity.jsonl").open("w", encoding="utf-8") as out:
        for result in results:
            out.write(json.dumps(result) + "\n")
    print(f"scored {len(results)} documents")


if __name__ == "__main__":
    main()
