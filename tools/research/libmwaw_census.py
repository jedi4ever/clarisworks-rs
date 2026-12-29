#!/usr/bin/env python3
"""Count which ClarisWorks features libmwaw reads and emits, per corpus file.

Runs the full-debug `mwaw2raw` on every file, scans its two outputs (stdout: the
librevenge calls libmwaw sends to the document; `main-1.ascii`: the zones it reads)
with the detectors below, and writes one JSON line per file: an id and the sorted
feature names found. The dumps are deleted after each file. Only ids and feature
names are written, never document text, so the output of a private set is safe to
summarise elsewhere.

    libmwaw_census.py scan --mwaw DIR_WITH_mwaw2raw --out census.jsonl FILE...
    libmwaw_census.py summary census.jsonl [more.jsonl]
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

# Features libmwaw emits (stdout of mwaw2raw: librevenge calls with properties).
EMITTED = {
    "meta.any": r"setDocumentMetaData\((?!\))",
    "meta.title": r"setDocumentMetaData\(.*dc:title",
    "meta.author": r"setDocumentMetaData\(.*dc:creator",
    "meta.keywords": r"setDocumentMetaData\(.*meta:keywords",
    "list.unordered": r"openUnorderedListLevel",
    "list.ordered": r"openOrderedListLevel",
    "field.page_number": r"field-type: text:page-number",
    "field.page_count": r"field-type: text:page-count",
    "field.date": r"field-type: text:date",
    "field.time": r"field-type: text:time",
    "footnote": r"openFootnote",
    "endnote": r"openEndnote",
    "header": r"openHeader",
    "footer": r"openFooter",
    "section.columns": r"openSection\(.*style:columns",
    "break.page": r"fo:break-before: page",
    "break.column": r"fo:break-before: column",
    "textbox.chain": r"next-frame-name",
    "link": r"openLink",
    "table.text": r"openTable",
    "chart": r"openChart",
    "slide": r"startSlide",
    "sheet": r"openSheet\(",
    "sheet.formula": r"librevenge:formula",
    "sheet.fmt.currency": r"defineSheetNumberingStyle\(.*currency",
    "sheet.fmt.percent": r"defineSheetNumberingStyle\(.*percentage",
    "sheet.fmt.scientific": r"defineSheetNumberingStyle\(.*scientific",
    "sheet.fmt.decimals": r"defineSheetNumberingStyle\(.*value-type: number, number:decimal-places",
    "sheet.fmt.grouping": r"defineSheetNumberingStyle\(.*number:grouping: true",
    "sheet.fmt.date": r"defineSheetNumberingStyle\(.*value-type: (month|day|year)",
    "sheet.fmt.time": r"defineSheetNumberingStyle\(.*value-type: hours",
    "sheet.fmt.boolean": r"defineSheetNumberingStyle\(.*boolean",
    "sheet.col_width": r"style:column-width: (?!36\.0000pt)",
    "sheet.row_height": r"style:row-height: (?!14\.0000pt)",
    "sheet.cell_align": r"openSheetCell\(.*fo:text-align",
    "sheet.cell_fill": r"openSheetCell\(.*fo:background-color",
    "sheet.cell_border": r"openSheetCell\(.*fo:border-(top|left|right|bottom): 0\.0[0-9]+in solid",
    "sheet.cell_bold": r"openSheetCell\(.*fo:font-weight: bold",
    "char.bold": r"openSpan\(.*fo:font-weight: bold",
    "char.italic": r"openSpan\(.*fo:font-style: italic",
    "char.underline": r"openSpan\(.*style:text-underline-type",
    "char.strike": r"openSpan\(.*style:text-line-through",
    "char.super_sub": r"openSpan\(.*style:text-position",
    "char.outline": r"openSpan\(.*style:text-outline",
    "char.shadow": r"openSpan\(.*fo:text-shadow",
    "char.small_caps": r"openSpan\(.*fo:font-variant: small-caps",
    "char.caps": r"openSpan\(.*fo:text-transform",
    "char.color": r"openSpan\(.*fo:color: #(?!000000)",
    "char.highlight": r"openSpan\(.*fo:background-color",
    "font.dingbats": r"style:font-name: (Zapf Dingbats|Wingdings)",
    "font.symbol": r"style:font-name: Symbol",
    "para.border": r"openParagraph\(.*fo:border",
    "para.background": r"openParagraph\(.*fo:background-color",
    "para.tab_leader": r"style:leader-text",
    "shape.rect": r"drawRectangle",
    "shape.ellipse": r"drawEllipse",
    "shape.polygon": r"drawPolygon|drawPolyline",
    "shape.path": r"drawPath",
    "shape.group": r"openGroup",
    "fill.gradient": r"draw:fill: gradient",
    "fill.pattern": r"draw:fill: bitmap",
    "shadow": r"draw:shadow: visible",
    "arrow": r"draw:marker-(start|end)",
    "object.pict": r"mime-type: image/pict",
    "object.jpeg": r"mime-type: image/jpeg",
    "object.png": r"mime-type: image/png",
    "object.embedded_drawing": r"mime-type: image/mwaw-odg",
    "object.embedded_sheet": r"mime-type: image/mwaw-ods",
    "object.postscript": r"mime-type: application/postscript",
    "page_spans.many": r"openPageSpan\(.*is-last-page-span: false",
}

# Structures libmwaw reads (main-1.ascii); every Entries(X) also counts as zone.X.
READ = {
    "ruler.label": r"label=",
    "ruler.label.numbered": r"label=(hardvard|legal|upperalpha|alpha|numeric|upperroman|roman)",
    "ruler.label.bullet": r"label=(diamond|bullet|checkbox|leader)",
    "para.collapsed": r"ParaPLC-R[0-9]+: [^]]*(collapsed|hidden)",
    "para.outline_level": r"ParaPLC-R[0-9]+: [^]]*level=",
    "token.date_time": r"Token-[0-9]+: [^]]*field\[(date|time)",
    "token.merge_field": r"Token-[0-9]+: [^]]*field\[linked",
    "section.many": r"TextSection-S[1-9]",
    "cell.style_nongeneral": r"CellStyle-[0-9]+:[^]]*(currency|percent|scientific|fixed|date\[|time\[)",
    "bookmark": r"MARK-[0-9]+:[^]]*LDOC",
    "url": r"MARK-[0-9]+:[^]]*LURL",
    "db.sort": r"Entries\(DatabaseSortFunction\)",
    "db.layout_parts": r"DatabaseLayout-Part[1-9]",
}

ENTRY = re.compile(r"Entries\(([A-Za-z0-9_]+)\)")
UNKNOWN_ZONE = re.compile(r"^UnknownA\d+A$")


def features_of(raw: str, ascii_dump: str) -> list[str]:
    """Feature names found in one file's two dumps."""
    found = {name for name, rx in EMITTED.items() if re.search(rx, raw)}
    found |= {name for name, rx in READ.items() if re.search(rx, ascii_dump)}
    for zone in set(ENTRY.findall(ascii_dump)):
        found.add("zone.Unknown" if UNKNOWN_ZONE.match(zone) else f"zone.{zone}")
    return sorted(found)


def scan_one(mwaw: Path, path: Path) -> list[str]:
    """Runs mwaw2raw on one file in a scratch folder and returns its features."""
    mwaw, path = mwaw.resolve(), path.resolve()
    env = dict(os.environ, LD_LIBRARY_PATH=str(mwaw))
    with tempfile.TemporaryDirectory() as work:
        try:
            done = subprocess.run(  # noqa: S603 - our own reference binary, fixed arguments
                [str(mwaw / "mwaw2raw"), str(path)],
                cwd=work,
                env=env,
                capture_output=True,
                timeout=180,
                check=False,
            )
            raw = done.stdout.decode("utf-8", "replace")
        except subprocess.TimeoutExpired:
            raw = ""
        dump = Path(work, "main-1.ascii")
        ascii_dump = dump.read_text("latin-1") if dump.exists() else ""
    return features_of(raw, ascii_dump)


def summary(paths: list[str]) -> None:
    """Prints, per feature, the number of files that have it."""
    for path in paths:
        counts: Counter[str] = Counter()
        rows = [json.loads(line) for line in Path(path).read_text().splitlines() if line]
        for row in rows:
            counts.update(row["features"])
        print(f"# {path}: {len(rows)} files")
        for name, count in sorted(counts.items()):
            print(f"{name}\t{count}")


def main() -> None:
    """Command line: `scan` or `summary`."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    scan = sub.add_parser("scan")
    scan.add_argument("--mwaw", required=True, type=Path)
    scan.add_argument("--out", required=True, type=Path)
    scan.add_argument("--root", type=Path, help="ids are paths relative to this folder")
    scan.add_argument("files", nargs="+", type=Path)
    summ = sub.add_parser("summary")
    summ.add_argument("census", nargs="+")
    args = parser.parse_args()
    if args.command == "summary":
        summary(args.census)
        return
    with args.out.open("w") as out:
        for path in args.files:
            name = str(path.relative_to(args.root)) if args.root else path.name
            out.write(json.dumps({"id": name, "features": scan_one(args.mwaw, path)}) + "\n")
            out.flush()
    print(f"{len(args.files)} files -> {args.out}", file=sys.stderr)


if __name__ == "__main__":
    main()
