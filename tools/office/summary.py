#!/usr/bin/env python3
"""Per-kind numbers of an office comparison run (ADR 0078):

  summary.py OUT      prints Markdown tables and writes OUT/summary.json

For each format (docx, xlsx) and reference (our PDF, AppleWorks's print): documents, same
page count, mean layout difference, mean words in place and mean words in any order
(`summary_words.py`) over the compared pages, by document kind (from OUT/files.tsv).
"""

import json
import statistics
import sys
from pathlib import Path

from summary_words import any_order


def kinds(out: Path) -> dict[str, str]:
    """Scorer folder name → document kind, for our ids (fNNNN) and golden ids."""
    rows = [line.split("\t") for line in (out / "files.tsv").read_text().splitlines() if line]
    by_id = {row[0]: row[2] for row in rows}
    names = {row[0].replace("d", "f", 1): row[2] for row in rows}
    goldens = out / "goldens.tsv"
    if goldens.exists():
        for line in goldens.read_text().splitlines():
            gid, doc_id = line.split("\t")
            names[f"aw:{gid}"] = by_id.get(doc_id, "?")
    return names


COLUMNS = ("documents", "same_pages", "pages", "layout", "words", "words_any_order")


def mean(values: list[float]) -> float | None:
    """Rounded mean, None for no values."""
    return round(statistics.mean(values), 3) if values else None


def table(results: list[dict], names: dict[str, str], prefix: str, folder: Path) -> dict[str, dict]:
    """Numbers per kind (and 'all') for one comparison folder's results."""
    groups: dict[str, list[dict]] = {}
    for result in results:
        result["any"] = any_order(folder / result["id"], min(result["aw_pages"], result["our_pages"]))
        kind = names.get(prefix + result["id"], "?")
        for key in (kind, "all"):
            groups.setdefault(key, []).append(result)
    summary = {}
    for kind, group in sorted(groups.items()):
        pages = [p for r in group for p in r["pages"] if "layout" in p]
        summary[kind] = {
            "documents": len(group),
            "same_pages": sum(r["aw_pages"] == r["our_pages"] for r in group),
            "pages": len(pages),
            "layout": mean([p["layout"] for p in pages]),
            "words": mean([p["words"] for p in pages]),
            "words_any_order": mean([a for r in group for a in r["any"]]),
        }
    return summary


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    names = kinds(out)
    report = {}
    for folder in sorted(out.glob("vs-*-*")):
        jsonl = folder / "compare.jsonl"
        if not jsonl.exists():
            continue
        results = [json.loads(line) for line in jsonl.read_text().splitlines() if line]
        prefix = "aw:" if folder.name.startswith("vs-aw") else ""
        report[folder.name] = table(results, names, prefix, folder)
    (out / "summary.json").write_text(json.dumps(report, indent=1))
    for name, rows in report.items():
        print(f"\n### {name}\n\n| kind | documents | same page count | pages | layout | words | any order |")
        print("|---|---|---|---|---|---|---|")
        for kind, row in rows.items():
            cells = [kind, *(row[k] for k in COLUMNS)]
            print("| " + " | ".join(str(c) for c in cells) + " |")


if __name__ == "__main__":
    main()
