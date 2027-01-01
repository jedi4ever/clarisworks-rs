#!/usr/bin/env python3
"""Pair each export with what it is scored against (ADR 0078), as print-scorer folders:

  pair_folders.py OUT [GOLDENS]

For every line of OUT/files.tsv with an OnlyOffice render (OUT/oo/FORMAT/ID.FORMAT.pdf):
  OUT/vs-ours-FORMAT/fNNNN   our own PDF (made later by reference_pages.py in the container;
                             here only the list OUT/vs-ours-FORMAT/pairs.tsv)
  OUT/vs-aw-FORMAT/GID       AppleWorks's print from GOLDENS/GID (page images, words and
                             PostScript hard-linked, never copied) with the render as ours.pdf
GOLDENS is a goldens folder with manifest.jsonl (id, source, status); sources are matched
to files.tsv paths. Prints how many folders were made.
"""

import json
import os
import shutil
import sys
from pathlib import Path

FORMATS = ("docx", "xlsx")


def files(out: Path) -> list[list[str]]:
    """The rows of files.tsv: id, path, kind, docx status, xlsx status."""
    return [line.split("\t") for line in (out / "files.tsv").read_text().splitlines() if line]


def render(out: Path, fmt: str, doc_id: str) -> Path:
    """The OnlyOffice PDF of one export."""
    return out / "oo" / fmt / f"{doc_id}.{fmt}.pdf"


def link_golden(golden: Path, folder: Path, rendered: Path) -> None:
    """A scorer folder of hard links to `golden` plus the render as ours.pdf."""
    folder.mkdir(parents=True, exist_ok=True)
    for item in golden.iterdir():
        if item.name.startswith("page-") or item.suffix == ".ps":
            target = folder / item.name
            if not target.exists():
                os.link(item, target)
    shutil.copyfile(rendered, folder / "ours.pdf")


def main() -> None:
    """Entry point."""
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    rows = files(out)
    made = {}
    for fmt in FORMATS:
        pairs = [(row[0], row[0].replace("d", "f", 1)) for row in rows if render(out, fmt, row[0]).exists()]
        folder = out / f"vs-ours-{fmt}"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "pairs.tsv").write_text("".join(f"{a}\t{b}\n" for a, b in pairs))
        made[f"vs-ours-{fmt}"] = len(pairs)
    if len(sys.argv) == 3:
        goldens = Path(sys.argv[2])
        by_path = {row[1]: row[0] for row in rows}
        mapping = []
        for line in (goldens / "manifest.jsonl").read_text().splitlines():
            record = json.loads(line)
            doc_id = by_path.get(record["source"])
            if record.get("status") != "printed" or doc_id is None:
                continue
            mapping.append(f"{record['id']}\t{doc_id}\n")
            for fmt in FORMATS:
                rendered = render(out, fmt, doc_id)
                if rendered.exists():
                    link_golden(goldens / record["id"], out / f"vs-aw-{fmt}" / record["id"], rendered)
                    made[f"vs-aw-{fmt}"] = made.get(f"vs-aw-{fmt}", 0) + 1
        (out / "goldens.tsv").write_text("".join(mapping))
    print(json.dumps(made))


if __name__ == "__main__":
    main()
