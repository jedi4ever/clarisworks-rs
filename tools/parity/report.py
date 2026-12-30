#!/usr/bin/env python3
"""Summary of a writer-parity run (parity.jsonl from compare.py), per writer.

Counts documents and pages, page-count and page-size mismatches, mean/median layout and fine
differences, the noise floor (fine of the non-blank pages of text-only documents: no picture,
shape, table or text effect but underlines, where the writers can only differ by rasteriser), pages over the floor
(--floor, else that p99), pages drawing less ink (ink < 0.9) or less colour; then, for the
documents over the floor, how often each census feature occurs among them versus among all
documents (the likely causes), and the worst documents.
With --before OLD.jsonl: documents that got better or worse (worst page fine, per writer).

Usage: report.py WORK/parity.jsonl [--floor F] [--worst 15] [--before OLD/parity.jsonl]
"""

import argparse
import json
import statistics
from pathlib import Path

CAUSES = (
    "pdf_pictures",
    "jpeg_pictures",
    "enlarged_images",
    "print_scale",
    "hairlines",
    "thin_lines",
    "gradients",
    "pattern_fills",
    "pattern_lines",
    "rotated_shapes",
    "rotated_text",
    "outline",
    "shadow",
    "underline",
    "double_underline",
    "strike_through",
    "letter_spacing",
    "squeezed",
    "raised",
    "fields",
    "notdef_segments",
    "spread_over_3pt",
    "table_grids",
    "clipped_cells",
)


# Census keys whose presence makes a document more than plain text (plain text may be
# underlined, hold page fields and be spread to its laid-out width).
TEXT_ONLY = ("spread_over_3pt", "underline", "fields")
NOT_PLAIN = (*(c for c in CAUSES if c not in TEXT_ONLY), "images", "shapes", "tables")


def quantile(values: list[float], share: float) -> float:
    ordered = sorted(values)
    return ordered[int(share * (len(ordered) - 1))] if ordered else 0.0


def noise(docs: list[dict], writer: str) -> list[float]:
    """Fine differences of the non-blank pages of text-only documents."""
    plain = [d for d in docs if d.get("census") and not any(d["census"].get(k) for k in NOT_PLAIN)]
    return [p["fine"] for d in plain for p in d.get(writer) or [] if p["fine"] > 0]


def load(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line]


def worst(doc: dict, writer: str) -> float | None:
    scored = doc.get(writer) or []
    return max((p["fine"] for p in scored), default=None)


def label(doc: dict) -> str:
    return doc["id"] + (f" {doc['source']}" if "source" in doc else "")


def writer_summary(docs: list[dict], writer: str, floor: float | None, count: int) -> list[str]:
    scored = [p for d in docs for p in d.get(writer) or []]
    if not scored:
        return [f"{writer}: nothing scored"]
    fine = [p["fine"] for p in scored]
    plain = noise(docs, writer)
    if floor is None:
        floor = round(quantile(plain, 0.99), 3) if plain else 0.05
    over = [d for d in docs if (worst(d, writer) or 0) > floor]
    count_off = sum(1 for d in docs if d["pages"]["pdf"] != d["pages"][writer])
    lines = [
        f"{writer}: {sum(1 for d in docs if d.get(writer))} documents, {len(scored)} pages",
        f"  page count differs: {count_off} documents; page size differs: "
        f"{sum(1 for p in scored if not p['size_match'])} pages",
        f"  layout mean {statistics.mean(p['layout'] for p in scored):.4f}; fine mean "
        f"{statistics.mean(fine):.4f}, median {statistics.median(fine):.4f}",
        f"  noise (pages of text-only documents: {len(plain)}): fine p50 {quantile(plain, 0.5):.3f}, "
        f"p90 {quantile(plain, 0.9):.3f}, p99 {quantile(plain, 0.99):.3f}",
        f"  pages over floor {floor}: {sum(1 for f in fine if f > floor)}; documents: {len(over)}",
        f"  pages with ink < 0.9: {sum(1 for p in scored if p['ink'] < 0.9)}; colour drop > 1 %: "
        f"{sum(1 for p in scored if p['colour_pdf'] - p['colour_other'] > 0.01)}",
        "  likely causes (documents over the floor with the feature / all with it):",
    ]
    for cause in CAUSES:
        having = [d for d in docs if (d.get("census") or {}).get(cause)]
        among = [d for d in over if (d.get("census") or {}).get(cause)]
        if having:
            lines.append(f"    {cause:18} {len(among):4} / {len(having):4}")
    lines.append(f"  worst {count}:")
    for doc in sorted(over, key=lambda d: -(worst(d, writer) or 0))[:count]:
        features = [c for c in CAUSES if (doc.get("census") or {}).get(c)]
        lines.append(f"    {worst(doc, writer):.3f} {label(doc)} [{' '.join(features)}]")
    return lines


def changes(docs: list[dict], before: list[dict], writer: str) -> list[str]:
    old = {d["id"]: worst(d, writer) for d in before}
    moved = []
    for doc in docs:
        new, was = worst(doc, writer), old.get(doc["id"])
        if new is not None and was is not None and abs(new - was) > 0.005:
            moved.append((new - was, doc))
    better = sorted((m for m in moved if m[0] < 0), key=lambda m: m[0])
    worse = sorted((m for m in moved if m[0] > 0), key=lambda m: -m[0])
    lines = [f"{writer} vs before: {len(better)} better, {len(worse)} worse (worst page fine)"]
    for delta, doc in worse[:10]:
        lines.append(f"    worse {delta:+.3f} {label(doc)}")
    return lines


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("parity", type=Path)
    parser.add_argument("--floor", type=float, help="default: the p99 of the noise pages")
    parser.add_argument("--worst", type=int, default=15)
    parser.add_argument("--before", type=Path)
    args = parser.parse_args()
    docs = load(args.parity)
    print(f"{len(docs)} documents; {sum(1 for d in docs if not d.get('pdf'))} without a PDF")
    for writer in ("html", "svg"):
        print("\n".join(writer_summary(docs, writer, args.floor, args.worst)))
        if args.before:
            print("\n".join(changes(docs, load(args.before), writer)))


if __name__ == "__main__":
    main()
