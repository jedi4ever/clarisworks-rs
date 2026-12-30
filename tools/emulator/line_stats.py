#!/usr/bin/env python3
"""Aggregates of line_offsets.py records: where our lines and line starts are off, counts only.

  line_stats.py LINES.jsonl [--top N] [--jumps]

Prints (no document text):
  - baseline offset (ours - AppleWorks) and line-start offset per line, bucketed;
  - the line advance error: for two consecutive AppleWorks lines of a page, both matched and
    under 3 font sizes apart, our advance minus AppleWorks's, by font and size (count, share
    exact, mean error, the commonest AppleWorks advance and error);
  - the offset of the first line of each page (top margin, first baseline);
  - the documents with the largest mean absolute offset;
  - with --jumps: where the offset changes by 0.75 pt or more between consecutive lines, by
    kind (a whole line, half a line, a point or two), with the lines after each (impact).
"""

import collections
import json
import statistics
import sys

BUCKETS = (0.5, 1.5, 3, 6, 12)


def bucket(value: float) -> str:
    """A label for an absolute offset."""
    for limit in BUCKETS:
        if abs(value) < limit:
            return f"<{limit:g}"
    return f">={BUCKETS[-1]:g}"


def histogram(name: str, values: list[float]) -> None:
    """Counts per offset bucket, and the mean and median offset."""
    if not values:
        return
    counts = collections.Counter(bucket(v) for v in values)
    order = [f"<{b:g}" for b in BUCKETS] + [f">={BUCKETS[-1]:g}"]
    cells = " ".join(f"{label} {counts[label] / len(values):5.1%}" for label in order)
    print(
        f"{name:24s} n {len(values):7d} mean {statistics.fmean(values):+6.2f} "
        f"median {statistics.median(values):+6.2f}  {cells}"
    )


def advances(records: list[dict]) -> dict:
    """(font, size) -> list of (AppleWorks advance, our advance) of consecutive lines."""
    out = collections.defaultdict(list)
    for a, b in zip(records, records[1:], strict=False):
        if (a["id"], a["page"]) != (b["id"], b["page"]) or b["line"] != a["line"] + 1:
            continue
        aw, ours = b["aw_y"] - a["aw_y"], b["our_y"] - a["our_y"]
        if 0 < aw < 3 * max(a["size"], 1) and (a["font"], a["size"]) == (b["font"], b["size"]):
            out[(a["font"], a["size"])].append((aw, ours))
    return out


def jump_kind(change: float, size: float) -> str:
    """A label for an offset change between two lines of a `size`-point font."""
    ratio = change / max(round(size * 1.15), 1)
    more = "more" if change > 0 else "less"
    if abs(change) < 3:
        return f"{round(change):+d} pt"
    if abs(abs(ratio) - 1) < 0.2:
        return f"one line {more}"
    if abs(abs(ratio) - 0.5) < 0.15:
        return f"half a line {more}"
    return f"{'several lines' if abs(ratio) > 1.2 else 'other'} {more}"


def jumps(records: list[dict], top: int) -> None:
    """Offset changes between consecutive matched lines of a page, by kind."""
    count, impact = collections.Counter(), collections.Counter()
    docs = collections.defaultdict(collections.Counter)
    pages = collections.defaultdict(list)
    for r in records:
        pages[(r["id"], r["page"])].append(r)
    for (doc, _page), lines in pages.items():
        for i in range(1, len(lines)):
            a, b = lines[i - 1], lines[i]
            change = (b["our_y"] - b["aw_y"]) - (a["our_y"] - a["aw_y"])
            if abs(change) >= 0.75 and b["line"] == a["line"] + 1:
                kind = jump_kind(change, b["size"])
                count[kind] += 1
                impact[kind] += len(lines) - i
                docs[kind][doc] += len(lines) - i
    print("\njumps: count, lines after them, documents")
    for kind, n in sorted(count.items(), key=lambda kv: -impact[kv[0]])[:top]:
        print(f"  {n:6d} {impact[kind]:7d}  {kind:20s} {' '.join(f'{d}:{c}' for d, c in docs[kind].most_common(6))}")


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    top = int(sys.argv[sys.argv.index("--top") + 1]) if "--top" in sys.argv else 15
    with open(sys.argv[1]) as lines:
        records = [json.loads(line) for line in lines]
    print(f"{len(records)} lines in {len({r['id'] for r in records})} documents")
    histogram("baseline (ours - AW)", [r["our_y"] - r["aw_y"] for r in records])
    histogram("line start x0", [r["our_x0"] - r["aw_x0"] for r in records if "our_x0" in r])
    histogram("line end x1", [r["our_x1"] - r["aw_x1"] for r in records if "our_x1" in r])
    firsts = {}
    for r in records:
        firsts.setdefault((r["id"], r["page"]), r)
    histogram("first line of page", [r["our_y"] - r["aw_y"] for r in firsts.values()])
    pairs = advances(records)
    flat = [ours - aw for values in pairs.values() for aw, ours in values]
    histogram("line advance error", flat)
    print(f"\nline advance by font and size (top {top} by count): n, exact, mean error, AW advance, error")
    for (font, size), values in sorted(pairs.items(), key=lambda kv: -len(kv[1]))[:top]:
        errors = [round(ours - aw, 1) for aw, ours in values]
        exact = sum(abs(e) < 0.3 for e in errors) / len(errors)
        aw_mode = collections.Counter(round(aw, 1) for aw, _ in values).most_common(2)
        err_mode = collections.Counter(errors).most_common(3)
        print(
            f"  {font[:28]:28s} {size:5g} {len(values):6d} {exact:5.1%} "
            f"{statistics.fmean(errors):+5.2f}  AW {aw_mode}  err {err_mode}"
        )
    per_doc = collections.defaultdict(list)
    for r in records:
        per_doc[r["id"]].append(abs(r["our_y"] - r["aw_y"]))
    worst = sorted(per_doc.items(), key=lambda kv: -statistics.fmean(kv[1]))[:top]
    print("\nlargest mean |baseline offset|:", " ".join(f"{d}:{statistics.fmean(v):.1f}" for d, v in worst))
    if "--jumps" in sys.argv:
        jumps(records, top)


if __name__ == "__main__":
    main()
