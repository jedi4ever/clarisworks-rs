#!/usr/bin/env python3
"""Summarises scores.jsonl from compare_previews.py: one summary line, symptom counts,
the distribution of each metric, and the worst files per metric (ids only).

    tools/visual/report.py WORK/scores.jsonl [--worst 10]

Symptom flags (a file can carry several; 'match' = no problem flag):
    no-page        our PDF failed or has no page 1
    blank-ours     preview has ink, our page 1 has none
    preview-blank  the preview is empty (nothing to compare)
    colour-missing preview has >= 5 points more coloured area than ours
    colour-extra   ours has >= 5 points more coloured area than the preview
    too-dark       ours is >= 0.15 darker (e.g. a picture rendered black)
    too-light      ours has < half the preview's ink (shapes, fills or pictures missing)
    aspect         content boxes differ in shape by > 1.65x (orientation, extra/missing parts)
    layout         layout difference >= 0.45 (content arranged differently)
    multi-page     our PDF has more than one page (a hint, not a problem flag)
"""

import argparse
import json
import random
from collections import Counter
from pathlib import Path

PROBLEMS = ("no-page", "blank-ours", "colour-missing", "colour-extra", "too-dark", "too-light", "aspect", "layout")
LAYOUT_BAD = 0.45


def flags(record: dict) -> list[str]:
    if record.get("status") != "scored":
        return ["no-page"]
    ink_p, ink_o = record["ink_preview"], record["ink_ours"]
    found = []
    if ink_p < 0.003:
        found.append("preview-blank")
    elif ink_o < 0.003:
        found.append("blank-ours")
    if record["colour_preview"] - record["colour_ours"] >= 0.05:
        found.append("colour-missing")
    if record["colour_ours"] - record["colour_preview"] >= 0.05:
        found.append("colour-extra")
    if ink_o - ink_p >= 0.15:
        found.append("too-dark")
    if ink_p >= 0.03 and 0.003 <= ink_o < ink_p / 2:
        found.append("too-light")
    if (record["aspect"] or 0) > 0.5:
        found.append("aspect")
    if (record["layout"] or 0) >= LAYOUT_BAD and "blank-ours" not in found:
        found.append("layout")
    if (record.get("pages") or 0) > 1:
        found.append("multi-page")
    return found


def badness(record: dict) -> float:
    """One number for ranking: layout difference plus penalties for the flags."""
    if record.get("status") != "scored":
        return 3.0
    found = flags(record)
    extra = 1.0 if "blank-ours" in found else 0.0
    extra += abs(record["colour_preview"] - record["colour_ours"]) + abs(record["ink_preview"] - record["ink_ours"])
    return (record["layout"] or 0) + min(record["aspect"] or 0, 1.0) / 2 + extra


def is_match(record: dict) -> bool:
    return not any(flag in PROBLEMS for flag in flags(record)) and "preview-blank" not in flags(record)


def load(path: Path) -> list[dict]:
    with path.open(encoding="utf-8") as lines:
        return [json.loads(line) for line in lines if line.strip()]


def select(records: list[dict], how: str, count: int, seed: int = 1) -> list[dict]:
    """'worst' by badness, or a seeded random sample of 'good' (matching) files or of one
    flag combination (e.g. 'too-light+layout', as report.py prints them)."""
    judged = [r for r in records if "preview-blank" not in flags(r)]
    if how == "worst":
        return sorted(judged, key=badness, reverse=True)[:count]
    pool = [r for r in judged if (is_match(r) if how == "good" else combo(r) == how)]
    return sorted(random.Random(seed).sample(pool, min(count, len(pool))), key=lambda r: r["id"])


def combo(record: dict) -> str:
    """The record's flags joined with '+' (without the multi-page hint), or 'match'."""
    return "+".join(f for f in flags(record) if f != "multi-page") or "match"


def summary_line(records: list[dict]) -> str:
    scored = [r for r in records if r.get("status") == "scored"]
    judged = [r for r in records if "preview-blank" not in flags(r)]
    matches = sum(is_match(r) for r in judged)
    layouts = sorted(r["layout"] for r in scored if "preview-blank" not in flags(r))
    median = layouts[len(layouts) // 2] if layouts else 0.0
    counts = Counter(flag for r in judged for flag in flags(r))
    parts = [f"visual score: {matches}/{len(judged)} match ({100 * matches / max(len(judged), 1):.1f}%)"]
    parts.append(f"median layout {median:.3f}")
    parts += [f"{flag} {counts[flag]}" for flag in PROBLEMS]
    return "; ".join(parts)


def quantiles(values: list[float]) -> str:
    values = sorted(values)
    if not values:
        return "-"
    pick = [values[min(len(values) - 1, int(q * len(values)))] for q in (0.1, 0.25, 0.5, 0.75, 0.9)]
    return "p10/25/50/75/90 " + " / ".join(f"{v:.3f}" for v in pick)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("scores", type=Path)
    parser.add_argument("--worst", type=int, default=10)
    options = parser.parse_args()
    records = load(options.scores)
    print(summary_line(records))
    print(f"pairs: {len(records)}; kinds: {dict(Counter(r.get('kind', '-') for r in records))}")
    print("flags: " + ", ".join(f"{f} {n}" for f, n in Counter(x for r in records for x in flags(r)).most_common()))
    combos = Counter(combo(r) for r in records)
    for flagset, count in combos.most_common(15):
        print(f"  {count:5d}  {flagset}")
    scored = [r for r in records if r.get("status") == "scored"]
    for metric in ("layout", "aspect", "ink_preview", "ink_ours", "colour_preview", "colour_ours"):
        print(f"{metric}: {quantiles([r[metric] for r in scored if r[metric] is not None])}")
    pages = Counter(r.get("pages") for r in records)
    print("pages: " + ", ".join(f"{k} {v}" for k, v in sorted(pages.items(), key=lambda kv: str(kv[0]))))
    for metric in ("layout", "aspect"):
        worst = sorted(scored, key=lambda r: r[metric] or 0, reverse=True)[: options.worst]
        print(f"worst {metric}: " + " ".join(r["id"] for r in worst))
    for name, key in (("colour lost", "colour_preview"), ("ink lost", "ink_preview")):
        other = key.replace("preview", "ours")
        worst = sorted(scored, key=lambda r: r[key] - r[other], reverse=True)[: options.worst]
        print(f"worst {name}: " + " ".join(r["id"] for r in worst))
    darker = sorted(scored, key=lambda r: r["ink_ours"] - r["ink_preview"], reverse=True)[: options.worst]
    print("worst too dark: " + " ".join(r["id"] for r in darker))
    import symptoms  # noqa: PLC0415 (symptoms imports this module)

    print("clusters (symptom | files | worst examples | likely owner):")
    for name, count, examples, owner in symptoms.table(records):
        print(f"  {name} | {count} | {' '.join(examples)} | {owner}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
