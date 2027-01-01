#!/usr/bin/env python3
"""Structural checks of an office comparison run (ADR 0078): every DOCX re-read with
python-docx and every XLSX with openpyxl (failures counted), the DOCX text against
`cwk text` (share of its words found in order), the main sheet's cells against `cwk table`
(matches and mismatches with reasons).

  uv run --with python-docx --with openpyxl structural.py OUT    writes OUT/structural.json
"""

import difflib
import json
import re
import statistics
import sys
import zipfile
from pathlib import Path

import docx
from structural_cells import compare_sheet

TEXT = re.compile(rb"<w:t(?: [^>]*)?>([^<]*)</w:t>|<w:(tab|br)/>|</w:(p)>")


def docx_words(path: Path) -> list[str]:
    """The words of every text part (body, text boxes, headers, footers, notes)."""
    words = []
    with zipfile.ZipFile(path) as package:
        parts = re.compile(r"word/(document|header\d+|footer\d+|footnotes)\.xml")
        names = sorted(n for n in package.namelist() if parts.fullmatch(n))
        for name in names:
            chunks = []
            for text, tag, end in TEXT.findall(package.read(name)):
                chunks.append(" " if tag or end else text.decode("utf-8"))
            words.extend(unescape("".join(chunks)).split())
    return words


def unescape(text: str) -> str:
    """XML entities back to characters."""
    return text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", '"').replace("&amp;", "&")


def word_share(expected: list[str], found: list[str]) -> float:
    """Share of `expected` words found in order in `found`."""
    if not expected:
        return 1.0
    matcher = difflib.SequenceMatcher(a=expected, b=found, autojunk=False)
    return sum(b.size for b in matcher.get_matching_blocks()) / len(expected)


def check_docx(out: Path, doc_id: str) -> dict:
    """python-docx opens it; its text against cwk text."""
    path = out / "docx" / f"{doc_id}.docx"
    try:
        document = docx.Document(str(path))
        _ = [p.text for p in document.paragraphs] + [c.text for t in document.tables for r in t.rows for c in r.cells]
    except Exception as error:  # noqa: BLE001 - any failure to read counts
        return {"id": doc_id, "read": False, "error": str(error)[:200]}
    expected = (out / "text" / f"{doc_id}.txt").read_text(errors="replace").split()
    return {"id": doc_id, "read": True, "words": round(word_share(expected, docx_words(path)), 4)}


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    rows = [line.split("\t") for line in (out / "files.tsv").read_text().splitlines() if line]
    docx_results = [dict(check_docx(out, r[0]), kind=r[2]) for r in rows if r[3] == "ok"]
    xlsx_results = [dict(compare_sheet(out, r[0], r[2]), kind=r[2]) for r in rows if r[4] == "ok"]
    words = [r["words"] for r in docx_results if r.get("read")]
    cells = {key: sum(r.get(key, 0) for r in xlsx_results) for key in ("cells", "matched")}
    reasons: dict[str, int] = {}
    for result in xlsx_results:
        for reason, count in result.get("reasons", {}).items():
            reasons[reason] = reasons.get(reason, 0) + count
    summary = {
        "docx": len(docx_results),
        "docx_read_failures": sum(not r["read"] for r in docx_results),
        "docx_text_mean": round(statistics.mean(words), 4) if words else None,
        "docx_text_below_0_95": sum(w < 0.95 for w in words),
        "xlsx": len(xlsx_results),
        "xlsx_read_failures": sum(not r["read"] for r in xlsx_results),
        "cells": cells,
        "mismatch_reasons": reasons,
    }
    report = {"summary": summary, "docx": docx_results, "xlsx": xlsx_results}
    (out / "structural.json").write_text(json.dumps(report, indent=1))
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    main()
