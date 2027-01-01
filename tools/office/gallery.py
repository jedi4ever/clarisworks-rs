#!/usr/bin/env python3
"""Side-by-side gallery of an office comparison run (ADR 0078), worst first:

  gallery.py OUT [PAGES]      writes OUT/gallery/index.html and OUT/gallery/img/*.jpg

One row per document: AppleWorks's print (when a golden exists) | our PDF | OnlyOffice's
render of our DOCX | of our XLSX (spreadsheets and databases), the first PAGES pages
(default 2) at 100 dpi. Rows are sorted by the DOCX render's layout difference against
AppleWorks, else against our PDF. Needs pdftoppm and Pillow (the cwk-visual image).
"""

import html
import json
import statistics
import subprocess
import sys
from pathlib import Path

from PIL import Image

DPI = 100


def scores(out: Path, folder: str, key_of) -> dict[str, float]:
    """Mean layout difference per document id of one comparison folder."""
    jsonl = out / folder / "compare.jsonl"
    result = {}
    if jsonl.exists():
        for line in jsonl.read_text().splitlines():
            record = json.loads(line)
            layouts = [p["layout"] for p in record["pages"] if "layout" in p]
            result[key_of(record["id"])] = round(statistics.mean(layouts), 3) if layouts else 1.0
    return result


def pdf_pages(pdf: Path, stem: Path, pages: int) -> list[Path]:
    """The first `pages` pages of `pdf` as JPEG files `stem-N.jpg`."""
    if not pdf.exists():
        return []
    subprocess.run(["pdftoppm", "-r", str(DPI), "-l", str(pages), "-jpeg", str(pdf), str(stem)], check=False)
    return sorted(stem.parent.glob(f"{stem.name}-*.jpg"))


def png_pages(folder: Path, stem: Path, pages: int) -> list[Path]:
    """AppleWorks's 150 dpi page images scaled to 100 dpi JPEG."""
    made = []
    for number, page in enumerate(sorted(folder.glob("page-[0-9][0-9][0-9].png"))[:pages], 1):
        with Image.open(page) as image:
            size = (image.width * DPI // 150, image.height * DPI // 150)
            target = stem.parent / f"{stem.name}-{number}.jpg"
            image.convert("RGB").resize(size, Image.Resampling.LANCZOS).save(target, quality=80)
            made.append(target)
    return made


def cell(images: list[Path], note: str) -> str:
    """One table cell of page images."""
    tags = "".join(f'<img src="img/{p.name}" loading="lazy">' for p in images) or "<em>none</em>"
    return f"<td>{tags}<div class=note>{html.escape(note)}</div></td>"


def main() -> None:
    """Entry point."""
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    pages = int(sys.argv[2]) if len(sys.argv) == 3 else 2
    img = out / "gallery" / "img"
    img.mkdir(parents=True, exist_ok=True)
    rows = [line.split("\t") for line in (out / "files.tsv").read_text().splitlines() if line]
    golden_of = {}
    if (out / "goldens.tsv").exists():
        golden_of = {d: g for g, d in (line.split("\t") for line in (out / "goldens.tsv").read_text().splitlines())}
    vs_aw = scores(out, "vs-aw-docx", lambda gid: next((d for d, g in golden_of.items() if g == gid), gid))
    vs_ours = scores(out, "vs-ours-docx", lambda f: f.replace("f", "d", 1))
    rows.sort(key=lambda r: (-(vs_aw.get(r[0], -1.0)), -(vs_ours.get(r[0], 0.0))))
    body = []
    for doc_id, path, kind, *_ in rows:
        gid = golden_of.get(doc_id)
        aw = png_pages(out / "vs-aw-docx" / gid, img / f"{doc_id}-aw", pages) if gid else []
        ours = pdf_pages(out / "ours" / f"{doc_id}.pdf", img / f"{doc_id}-ours", pages)
        docx = pdf_pages(out / "oo" / "docx" / f"{doc_id}.docx.pdf", img / f"{doc_id}-docx", pages)
        xlsx = pdf_pages(out / "oo" / "xlsx" / f"{doc_id}.xlsx.pdf", img / f"{doc_id}-xlsx", pages)
        notes = f"vs AppleWorks {vs_aw.get(doc_id, '-')}, vs our PDF {vs_ours.get(doc_id, '-')}"
        body.append(
            f"<tr><th>{html.escape(path)}<br><small>{kind}, {doc_id}<br>{notes}</small></th>"
            + cell(aw, "AppleWorks print" if gid else "no golden")
            + cell(ours, "our PDF")
            + cell(docx, "OnlyOffice: our DOCX")
            + cell(xlsx, "OnlyOffice: our XLSX" if xlsx else "")
            + "</tr>"
        )
    style = (
        "body{font:13px sans-serif} td,th{vertical-align:top;border-top:1px solid #ccc;padding:4px}"
        " th{width:14em;text-align:left} img{width:200px;border:1px solid #999;margin:2px;vertical-align:top}"
        " .note{color:#555}"
    )
    page = (
        f"<!doctype html><meta charset=utf-8><title>Office export gallery</title><style>{style}</style>"
        f"<h1>Office export: AppleWorks | our PDF | OnlyOffice renders ({len(rows)} documents, worst first)</h1>"
        f"<table>{''.join(body)}</table>"
    )
    (out / "gallery" / "index.html").write_text(page)
    print(f"gallery: {len(rows)} documents in {out / 'gallery' / 'index.html'}")


if __name__ == "__main__":
    main()
