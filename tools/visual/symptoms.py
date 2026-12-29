"""One structural symptom per file, from the scores and the structure counts.

Rules are checked in order; the first that matches names the file's cluster. They were
derived from looking at contact sheets of each flag combination (docs/learnings/
visual-checks.md), so each name says what the sheets showed, and the owner says which
part of the renderer is most likely responsible.
"""

from collections import Counter

import report

# (symptom, likely owner) in rule order
SYMPTOMS = {
    "no-page": "PDF writer",
    "preview-blank": "- (nothing to compare)",
    "page-1-blank": "graphics placement (page-anchored pictures/shapes)",
    "pictures-stacked": "picture placement (side-by-side pictures in one column)",
    "picture-black": "picture decoding",
    "picture-scale": "picture placement (frame size/crop)",
    "chart-graphics-missing": "graphics placement (page-anchored shapes, lines, fills)",
    "colour-missing": "pictures in text / fills",
    "text-flow": "text layout (columns, wrapping, sizes)",
    "match": "-",
}


def symptom(record: dict) -> str:
    found = set(report.flags(record))
    for name, test in (
        ("no-page", "no-page" in found),
        ("preview-blank", "preview-blank" in found),
        ("page-1-blank", "blank-ours" in found),
        ("pictures-stacked", stacked(record, found)),
        ("picture-black", "too-dark" in found),
        ("picture-scale", "colour-extra" in found),
        ("chart-graphics-missing", chart_missing(found)),
        ("colour-missing", "colour-missing" in found),
        ("text-flow", bool(found & {"too-light", "aspect", "layout"})),
    ):
        if test:
            return name
    return "match"


def stacked(record: dict, found: set) -> bool:
    """Our content box is much narrower and picture-dark or colourful: rows of pictures
    placed one under the other."""
    pictures = bool(found & {"too-dark", "colour-extra"}) or record.get("colour_ours", 0) >= 0.2
    return (record.get("narrower") or 0) > 1.0 and pictures


def chart_missing(found: set) -> bool:
    """The layout differs and ours lost most ink or colour, or its content box changed shape
    (the sheets show a chart's box texts stacked as a narrow list without boxes and lines)."""
    lost = bool(found & {"too-light", "colour-missing"})
    return "layout" in found and (lost or "aspect" in found)


def table(records: list[dict], examples: int = 3) -> list[tuple[str, int, list[str], str]]:
    """(symptom, count, first example ids by badness, owner), largest cluster first."""
    groups: dict[str, list[dict]] = {}
    for record in records:
        groups.setdefault(symptom(record), []).append(record)
    rows = []
    for name, count in Counter({k: len(v) for k, v in groups.items()}).most_common():
        worst = sorted(groups[name], key=report.badness, reverse=True)
        picks = worst[:examples] if name != "match" else worst[-examples:]
        rows.append((name, count, [r["id"] for r in picks], SYMPTOMS[name]))
    return rows
