#!/usr/bin/env python3
"""Text lost or moved in the OnlyOffice render of our DOCX (ADR 0078), per document:

  text_loss.py OUT [--json FILE]      OUT made by export_corpus.sh + score.sh

For every exported document it compares the words of our PDF (OUT/ours/ID.pdf) with the
words of OnlyOffice's render of the DOCX (OUT/oo/docx/ID.docx.pdf), read with
`pdftotext -bbox`:

- missing: words of our PDF that the render does not have anywhere (as a multiset, so a
  word our PDF prints twice and the render once counts once), unless the render's unmatched
  words hold its letters (pdftotext splits and joins letter-spaced words differently:
  "C O M P A N Y" in one PDF, "COMPANY" in the other);
- hidden: words the render has in its text but does not draw (no ink in their box: under
  an opaque shape, or cut off by their box) while our PDF draws them (`text_ink.py`);
- extra: words of the render that our PDF does not have (text written twice shows here);
- moved (fixed pages only, where the DOCX is text boxes and floating tables at our
  positions): words of our PDF whose nearest same word on the same page of the render is
  more than MOVED points away, as text clipped, wrapped or pushed out of its box shows.

Prints the documents with missing or moved words, worst first, and the totals. Words are
compared lower-case with punctuation removed. Needs pdftotext, pdftoppm and Pillow (the
cwk-visual image).
"""

import argparse
import html
import json
import re
import subprocess
import zipfile
from collections import Counter
from pathlib import Path

from text_ink import Word, hidden

MOVED = 12.0
WORD = re.compile(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">([^<]*)</word>')
PAGE = re.compile(r"<page [^>]*>(.*?)</page>", re.S)


def token(word: str) -> str:
    """A word as compared: lower case, letters and digits only."""
    return re.sub(r"[^\w]", "", html.unescape(word).lower())


def pages(pdf: Path) -> list[list[Word]]:
    """Each page's words with their boxes."""
    if not pdf.exists():
        return []
    command = ["pdftotext", "-bbox", str(pdf), "-"]
    text = subprocess.run(command, capture_output=True, text=True, check=False, errors="replace").stdout
    result = []
    for page in PAGE.findall(text):
        words = []
        for x0, y0, x1, y1, word in WORD.findall(page):
            if key := token(word):
                words.append((key, float(x0), float(y0), float(x1), float(y1)))
        result.append(words)
    return result


def fixed_pages(docx: Path) -> bool:
    """Whether the DOCX holds its text only in text boxes and floating tables (fixed pages)."""
    try:
        with zipfile.ZipFile(docx) as archive:
            xml = archive.read("word/document.xml").decode("utf-8", "replace")
    except (OSError, KeyError, zipfile.BadZipFile):
        return False
    body = re.sub(r"<w:txbxContent>.*?</w:txbxContent>", "", xml, flags=re.S)
    body = re.sub(r"<w:tbl>.*?</w:tbl>", "", body, flags=re.S)
    return not re.search(r"<w:t(?: [^>]*)?>[^<]*\w", body)


def unexplained(missing: Counter, extra: Counter) -> list[str]:
    """The missing words whose letters the extra words do not hold (longest first)."""
    pool = Counter("".join(extra.elements()))
    lost = []
    for word in sorted(missing.elements(), key=len, reverse=True):
        letters = Counter(word)
        if all(pool[c] >= n for c, n in letters.items()):
            pool -= letters
        else:
            lost.append(word)
    return sorted(lost)


def moved_words(ours: list, theirs: list) -> list[str]:
    """Words of our pages with no same word within MOVED points on the same render page."""
    moved = []
    for number, page in enumerate(ours):
        other = theirs[number] if number < len(theirs) else []
        spots: dict[str, list[tuple[float, float]]] = {}
        for key, x0, y0, x1, y1 in other:
            spots.setdefault(key, []).append(((x0 + x1) / 2, (y0 + y1) / 2))
        for key, x0, y0, x1, y1 in page:
            x, y = (x0 + x1) / 2, (y0 + y1) / 2
            near = [abs(x - ox) + abs(y - oy) for ox, oy in spots.get(key, [])]
            if not near or min(near) > MOVED:
                moved.append(key)
    return moved


def document(out: Path, ident: str) -> dict:
    """The comparison of one document."""
    our_pdf, their_pdf = out / "ours" / f"{ident}.pdf", out / "oo" / "docx" / f"{ident}.docx.pdf"
    ours, theirs = pages(our_pdf), pages(their_pdf)
    wanted = Counter(word[0] for page in ours for word in page)
    found = Counter(word[0] for page in theirs for word in page)
    unseen = hidden(our_pdf, ours, their_pdf, theirs)
    missing = unexplained(wanted - found, found - wanted)
    extra = found - wanted
    fixed = fixed_pages(out / "docx" / f"{ident}.docx")
    moved = moved_words(ours, theirs) if fixed else []
    return {
        "id": ident,
        "words": sum(wanted.values()),
        "missing": len(missing),
        "missing_words": missing[:40],
        "extra": sum(extra.values()),
        "hidden": len(unseen),
        "hidden_words": unseen[:40],
        "fixed": fixed,
        "moved": len(moved),
        "moved_words": moved[:40],
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out", type=Path)
    parser.add_argument("--json", type=Path, help="write every document's record here")
    args = parser.parse_args()
    records = []
    for line in (args.out / "files.tsv").read_text().splitlines():
        ident, path, kind, docx = line.split("\t")[:4]
        if docx == "ok":
            records.append(document(args.out, ident) | {"path": path, "kind": kind})
    if args.json:
        args.json.write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in records) + "\n")
    lossy = sorted(
        (r for r in records if (r["missing"] or r["hidden"] or r["moved"]) and r["kind"] != "Database"),
        key=lambda r: -(r["missing"] + r["hidden"] + r["moved"]),
    )
    for r in lossy:
        sample = " ".join((r["missing_words"] + r["hidden_words"])[:8] or r["moved_words"][:8])
        counts = f"missing {r['missing']}\thidden {r['hidden']}\tmoved {r['moved']}"
        print(f"{r['id']}\t{r['kind']}\t{counts}\t{r['path']}\t{sample}")
    kept = [r for r in records if r["kind"] != "Database"]  # a table of the records by design
    fixed = [r for r in kept if r["fixed"]]
    print(
        f"documents {len(kept)} (databases left out); with missing words "
        f"{sum(1 for r in kept if r['missing'])} ({sum(r['missing'] for r in kept)} of "
        f"{sum(r['words'] for r in kept)} words); with hidden words {sum(1 for r in kept if r['hidden'])} "
        f"({sum(r['hidden'] for r in kept)} words); extra words {sum(r['extra'] for r in kept)}; "
        f"fixed-page {len(fixed)}, with moved words {sum(1 for r in fixed if r['moved'])} "
        f"({sum(r['moved'] for r in fixed)} words)"
    )


if __name__ == "__main__":
    main()
