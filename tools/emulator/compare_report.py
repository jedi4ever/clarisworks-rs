#!/usr/bin/env python3
"""Summarise compare.jsonl (compare_pages.py) and manifest.jsonl (print_docs.sh) as text.

  compare_report.py OUT_DIR [--ids-only]

--ids-only prints document ids instead of source paths (for private sets: ids and counts
only leave the machine).
"""

import json
import statistics
import sys
from collections import Counter
from pathlib import Path


def load(path: Path) -> list[dict]:
    """Records of a JSONL file (empty when missing)."""
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


def mean_of(pages: list[dict], key: str) -> float | None:
    """Mean of a per-page score over scored pages."""
    values = [page[key] for page in pages if key in page]
    return statistics.mean(values) if values else None


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    out, ids_only = Path(sys.argv[1]), "--ids-only" in sys.argv
    manifest = {r["id"]: r for r in load(out / "manifest.jsonl")}
    compared = load(out / "compare.jsonl")
    status = Counter(r["status"] for r in manifest.values())
    print(f"printed by AppleWorks: {dict(status)}, pages {sum(r['pages'] for r in manifest.values())}")
    name = (lambda r: r["id"]) if ids_only else (lambda r: f"{r['id']} {manifest[r['id']]['source']}")
    same = [r for r in compared if r["aw_pages"] == r["our_pages"]]
    stored = [r for r in compared if r["stored_pages"] == r["aw_pages"]]
    print(f"compared {len(compared)} documents: same page count {len(same)}, ")
    print(f"  AppleWorks page count = page grid stored in the file {len(stored)}")
    pages = [p for r in compared for p in r["pages"] if "layout" in p]
    bands = Counter("<0.1" if p["layout"] < 0.1 else "0.1-0.3" if p["layout"] < 0.3 else ">=0.3" for p in pages)
    print(f"pages scored {len(pages)}: layout difference {dict(bands)}, ", end="")
    print(f"mean {statistics.mean(p['layout'] for p in pages):.3f}" if pages else "")
    if pages:
        print(f"  words found in order: mean {statistics.mean(p['words'] for p in pages):.3f}")
        print(f"  page size differs: {sum(not p['size_match'] for p in pages)}, turned: ", end="")
        print(sum(p.get("turned", False) for p in pages))
    print("page count differs (AppleWorks / ours / stored):")
    for r in compared:
        if r["aw_pages"] != r["our_pages"]:
            print(f"  {name(r)}: {r['aw_pages']} / {r['our_pages']} / {r['stored_pages']}")
    print("largest mean layout difference:")
    ranked = sorted(compared, key=lambda r: -(mean_of(r["pages"], "layout") or 0))
    for r in ranked[:15]:
        layout, words = mean_of(r["pages"], "layout"), mean_of(r["pages"], "words")
        if layout is not None:
            print(f"  {name(r)}: layout {layout:.3f}, words {words:.3f}")


if __name__ == "__main__":
    main()
