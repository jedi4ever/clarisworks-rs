#!/usr/bin/env python3
"""Fits AppleWorks's line-spacing rule to spacing_lines.py output (counts and numbers only).

Per document (font, size): the single line height h (step inside single-spaced paragraphs),
the ascent A (the extra step of a double-spaced paragraph: step(2) - h), then every printed
step checked against the rule

  proportional n lines: step = h + floor((n - 1) * A), the extra below each line;
  fixed P points:       step = P, floor(0.75 * P) above the baseline, the rest below;
  space before/after:   added in points (stored value) between the paragraphs.

  spacing_fit.py LINES.tsv            table per document, then every step the rule misses
"""

import collections
import csv
import math
import sys


def predicted_inner(row: dict, h: float, a: float) -> float | None:
    """The rule's step between two lines of one paragraph of the document's own size."""
    value = float(row["spacing"])
    if row["unit"] == "Line":
        return h + math.floor((value - 1) * a + 1e-3)
    return {"Pt": 1, "Inch": 72, "Pica": 12}[row["unit"]] * value


def above_below(row: dict, h: float, a: float) -> tuple[float, float]:
    """(above, below) the baseline of a line whose tallest run has height h and ascent a."""
    if row["unit"] == "Line":
        return a, h - a + math.floor((float(row["spacing"]) - 1) * a + 1e-3)
    step = predicted_inner(row, h, a)
    above = math.floor(0.75 * step + 1e-3)
    return above, step - above


def space(row: dict, key: str) -> float:
    """Space before/after in points as stored (lines become 16 points each, as saved)."""
    value = float(row[key])
    return value * 16 if row[key[0] + "unit"] == "Line" else value


def load(path: str) -> dict[str, list[dict]]:
    """Rows per document; tallest sizes back to nominal (Geneva prints as Helvetica at 104 %)."""
    with open(path, encoding="utf-8") as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    docs: dict[str, list[dict]] = collections.defaultdict(list)
    for row in rows:
        docs[row["spec"]].append(row)
    for lines in docs.values():
        common = collections.Counter(r["tallest"] for r in lines).most_common(1)[0][0]
        scale = float(common) / float(lines[0]["size"])
        for r in lines:
            r["tallest"] = f"{round(float(r['tallest']) / scale):g}"
    return dict(sorted(docs.items()))


def own_size_steps(lines: list[dict]) -> dict[tuple[str, str], list[float]]:
    """Steps inside paragraphs between two lines of the document's own size, by spacing."""
    size = float(lines[0]["size"])
    steps: dict[tuple[str, str], list[float]] = collections.defaultdict(list)
    for i, r in enumerate(lines):
        same = float(r["tallest"]) == size and float(lines[i - 1]["tallest"]) == size
        if r["step"] and r["line"] != "0" and same:
            steps[(r["spacing"], r["unit"])].append(float(r["step"]))
    return steps


def measure(docs: dict[str, list[dict]]) -> dict[tuple[str, float], tuple[float, float]]:
    """(h, A) per font and size, printing one table row per document."""
    metrics: dict[tuple[str, float], tuple[float, float]] = {}
    print("spec                       h    A   1.5  2    2.5  3    fixed")
    for spec, lines in docs.items():
        steps = own_size_steps(lines)
        if not steps.get(("1", "Line")):
            continue
        h = collections.Counter(steps[("1", "Line")]).most_common(1)[0][0]
        key = (lines[0]["font"], float(lines[0]["size"]))
        double = steps.get(("2", "Line"))
        a = collections.Counter(double).most_common(1)[0][0] - h if double else metrics.get(key, (0, None))[1]
        if a is None:
            continue
        metrics[key] = (h, a)
        cells = [
            "/".join(f"{v:g}" for v in sorted(set(steps.get((n, "Line"), [])))) or "-" for n in ("1.5", "2", "2.5", "3")
        ]
        fixed = [f"{k[0]}:{'/'.join(f'{v:g}' for v in sorted(set(v)))}" for k, v in steps.items() if k[1] != "Line"]
        print(f"{spec:26} {h:3g} {a:3g}  " + " ".join(f"{c:4}" for c in cells) + "  " + " ".join(fixed))
    return metrics


def step_kind(prev: dict, row: dict) -> str:
    """What a step crosses: inside a paragraph, or from one into the next (with spaces)."""
    if row["line"] != "0":
        kind = f"inner {row['spacing']}{row['unit']}"
    else:
        kind = f"enter {prev['spacing']}{prev['unit']}>{row['spacing']}{row['unit']}"
        if row["before"] != "0" or prev["after"] != "0":
            kind += f" b{row['before']}{row['bunit']} a{prev['after']}{prev['aunit']}"
    if float(row["tallest"]) != float(row["size"]) or float(prev["tallest"]) != float(row["size"]):
        kind += " mixed sizes"
    return kind


def main() -> None:
    """Entry point."""
    docs = load(sys.argv[1])
    metrics = measure(docs)
    misses: collections.Counter = collections.Counter()
    checked: collections.Counter = collections.Counter()
    for spec, lines in docs.items():
        for i, r in enumerate(lines[1:], 1):
            prev = lines[i - 1]
            pair = [metrics.get((x["font"], float(x["tallest"]))) for x in (prev, r)]
            if not r["step"] or None in pair:
                continue
            want = above_below(prev, *pair[0])[1] + above_below(r, *pair[1])[0]
            if r["line"] == "0":
                want += space(prev, "after") + space(r, "before")
            kind = step_kind(prev, r)
            checked[kind] += 1
            if abs(float(r["step"]) - want) > 0.01:
                misses[(kind, spec, float(r["step"]), want)] += 1
    print(f"\nchecked {sum(checked.values())} steps, missed {sum(misses.values())}")
    mixed = sum(n for k, n in checked.items() if k.endswith("mixed sizes"))
    print(f"  of them across lines with a word of another size: {mixed}")
    for (kind, spec, got, want), n in sorted(misses.items()):
        print(f"  {spec:26} {kind:40} printed {got:g} rule {want:g} x{n}")


if __name__ == "__main__":
    main()
