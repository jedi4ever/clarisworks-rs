#!/usr/bin/env python3
"""Line positions AppleWorks printed for the synthetic line-spacing documents.

Reads a print_docs.sh output dir of documents made from spacing_specs.py specs (sources.tsv:
id and spec name; <id>/page-NNN.words.tsv) and the spec dir. AppleWorks's words are grouped
into lines (one baseline per page); a line whose first word is a paragraph marker "qN" starts
paragraph N. Writes one TSV row per printed line:

  spec, font, size, page, baseline, paragraph, line in paragraph, last line of paragraph (0/1),
  tallest word size on the line, the paragraph's spacing, unit, before, unit, after, unit, step
  (baseline minus the previous line's on the same page, else empty)

  spacing_lines.py OUT_DIR SPEC_DIR > lines.tsv
"""

import re
import sys
from pathlib import Path

from spacing_specs import parse_spec

MARKER = re.compile(r"q(\d+)$")


def page_lines(tsv: Path) -> list[tuple[float, list[tuple[str, float]]]]:
    """(baseline, [(word, size)]) per printed line of one page, top to bottom."""
    rows: dict[float, list[tuple[float, str, float]]] = {}
    for line in tsv.read_text(encoding="utf-8", errors="replace").splitlines():
        parts = line.split("\t")
        if len(parts) < 6:
            continue
        rows.setdefault(float(parts[2]), []).append((float(parts[1]), parts[0], float(parts[5])))
    return [(y, [(w, s) for _, w, s in sorted(words)]) for y, words in sorted(rows.items())]


def document_lines(doc: Path) -> list[dict]:
    """Every printed line of one document with its paragraph and line number."""
    out: list[dict] = []
    paragraph, index = 0, 0
    for number, tsv in enumerate(sorted(doc.glob("page-*.words.tsv")), 1):
        previous = None
        for y, words in page_lines(tsv):
            marker = MARKER.match(words[0][0])
            if marker:
                paragraph, index = int(marker.group(1)), 0
            else:
                index += 1
            out.append(
                {
                    "page": number,
                    "y": y,
                    "paragraph": paragraph,
                    "line": index,
                    "tallest": max(s for _, s in words),
                    "step": "" if previous is None else f"{y - previous:g}",
                }
            )
            previous = y
    for i, row in enumerate(out):
        nxt = out[i + 1] if i + 1 < len(out) else None
        row["last"] = int(nxt is None or nxt["paragraph"] != row["paragraph"])
    return out


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    out_dir, spec_dir = Path(sys.argv[1]), Path(sys.argv[2])
    print("spec\tfont\tsize\tpage\ty\tparagraph\tline\tlast\ttallest\tspacing\tunit\tbefore\tbunit\tafter\taunit\tstep")
    for row in (out_dir / "sources.tsv").read_text().splitlines():
        doc_id, name = row.split("\t")[:2]
        name = Path(name).name
        font, size, paragraphs = parse_spec((spec_dir / name).read_text())
        for line in document_lines(out_dir / doc_id):
            if not 1 <= line["paragraph"] <= len(paragraphs):
                continue
            fields = paragraphs[line["paragraph"] - 1]
            print(
                "\t".join(
                    str(v)
                    for v in [
                        name,
                        font,
                        size,
                        line["page"],
                        f"{line['y']:g}",
                        line["paragraph"],
                        line["line"],
                        line["last"],
                        f"{line['tallest']:g}",
                        *fields[:6],
                        line["step"],
                    ]
                )
            )


if __name__ == "__main__":
    main()
