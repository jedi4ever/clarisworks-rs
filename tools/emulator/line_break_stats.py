#!/usr/bin/env python3
"""Counts of line_breaks.py records (no text): by direction and fault, by font and size, by
feature (justified, tab, hyphen, non-ASCII), the width differences and the documents with the
most.

  line_break_stats.py BREAKS.jsonl [--top N] [--exclude IDS]
"""

import collections
import json
import sys


def load(path: str, exclude: set) -> list[dict]:
    """The records, without the excluded documents."""
    with open(path, encoding="utf-8") as lines:
        rows = [json.loads(line) for line in lines]
    return [r for r in rows if r["id"] not in exclude]


def width_bucket(width: float) -> str:
    """A label for our width minus AppleWorks's."""
    for limit in (-3, -1, -0.5, 0.5, 1, 3):
        if width < limit:
            return f"<{limit:g}"
    return ">=3"


def table(title: str, counter: collections.Counter, top: int) -> None:
    """One counted table, commonest first."""
    print(f"\n{title}")
    for key, n in counter.most_common(top):
        print(f"  {n:6d}  {key}")


def summary(rows: list[dict], top: int) -> None:
    """Every table."""
    docs = {r["id"] for r in rows}
    print(f"{len(rows)} differing breaks in {len(docs)} documents")
    table("direction, fault", collections.Counter((r["dir"], r["fault"]) for r in rows), top)
    table(
        "direction, feature",
        collections.Counter(
            (r["dir"], "justified" if r["justified"] else "tab" if r["tab"] else "hyphen" if r["hyphen"] else "plain")
            for r in rows
        ),
        top,
    )
    table("non-ASCII at the break", collections.Counter((r["dir"], not r["ascii"]) for r in rows), top)
    table("font, size, direction", collections.Counter((r["font"], r["size"], r["dir"]) for r in rows), top)
    table(
        "width (ours - AppleWorks), direction",
        collections.Counter((width_bucket(r["width"]), r["dir"]) for r in rows),
        top,
    )
    table(
        "later: next word, ours - AppleWorks",
        collections.Counter(width_bucket(r["next"]) for r in rows if "next" in r),
        top,
    )
    table(
        "later: AppleWorks's slack with its own widths",
        collections.Counter(width_bucket(r["slack"]) for r in rows if "slack" in r),
        top,
    )
    table("documents", collections.Counter(r["id"] for r in rows), top)


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    top = int(sys.argv[sys.argv.index("--top") + 1]) if "--top" in sys.argv else 15
    exclude = set(sys.argv[sys.argv.index("--exclude") + 1].split(",")) if "--exclude" in sys.argv else set()
    summary(load(sys.argv[1], exclude), top)


if __name__ == "__main__":
    main()
