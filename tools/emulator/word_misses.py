#!/usr/bin/env python3
"""Why AppleWorks's words are missed on our pages: counts by cause, no document text.

For each page pair of a compare.sh result dir, the AppleWorks words not found in order
(difflib, both sides in drawing order as compare_pages.py scores them) get one cause:

  same page, out of order        the word is on our page, elsewhere in the sequence
  same page, punctuation differs same letters and digits, other punctuation or characters
  split differently              the start or end of a longer word of ours (two letters or
                                 more), or two of ours joined
  inside a longer word           found only inside a word of ours (`a` in `data`): glyph
                                 fragments of decorative fonts, or chance
  punctuation only               a token without letters or digits that ours lacks
  neighbour page                 on our page before or after (a page break moved)
  elsewhere in our document      on another of our pages
  missing                        nowhere in our document

Prints per cause the words lost, their share of all words and the mean share per page (the
page mean is what compare_pages.py reports), the most common fonts and the documents with
the most. Usage (needs pdftotext: run inside the cwk-visual image):

  word_misses.py OUT_DIR [--kind WordProcessing] [--ids N]
"""

import collections
import difflib
import re
import subprocess
import sys
import unicodedata
from pathlib import Path


def norm(word: str) -> str:
    """Lower-case letters and digits only."""
    word = unicodedata.normalize("NFKC", word).lower()
    return "".join(ch for ch in word if ch.isalnum())


def our_pages(pdf: Path) -> list[list[str]]:
    """Our words per page in drawing order (pdftotext -raw, as compare_pages.py)."""
    out = subprocess.run(["pdftotext", "-raw", str(pdf), "-"], capture_output=True, text=True, check=False)
    return [page.split() for page in out.stdout.split("\f")]


def aw_page(tsv: Path) -> list[tuple[str, str]]:
    """(word, font) per AppleWorks word of one page (words.py output)."""
    rows = [line.split("\t") for line in tsv.read_text("utf-8", "replace").splitlines()]
    return [(row[0], row[4].split("+")[-1]) for row in rows if len(row) >= 6]


def part_of(piece: str, word: str) -> bool:
    """Whether `piece` (normalised) starts or ends the longer `word`, as a word split in two
    at a line end, hyphen or style change does; single letters and digits match too often
    by chance (two thirds of the 'other' splits on the private set were one or two
    characters found inside an unrelated word)."""
    return len(piece) >= 2 and piece != word and (word.startswith(piece) or word.endswith(piece))


def on_our_page(word: str, n: str, pool: collections.Counter, norm_pool: collections.Counter) -> str | None:
    """The word, or its letters, left unmatched on our page (consumed when found)."""
    if pool[word] > 0:
        pool[word] -= 1
        norm_pool[n] -= 1
        return "same page, out of order"
    if n and norm_pool[n] > 0:
        norm_pool[n] -= 1
        return "same page, punctuation differs"
    return None


def cause_of(word: str, pool: collections.Counter, norm_pool: collections.Counter, ctx: dict) -> str:
    """The cause for one missed AppleWorks word (consumes the matched word of ours)."""
    n = norm(word)
    on_page = on_our_page(word, n, pool, norm_pool)
    if on_page:
        return on_page
    if not n:
        return "punctuation only, not on our page"
    if n in ctx["joined"] or any(part_of(n, other) for other in ctx["page"]):
        return "same page, split differently"
    if any(n in other for other in ctx["page"]):
        return "same page, inside a longer word"
    if ctx["near"][n] > 0:
        return "on the neighbour page (page break)"
    return "elsewhere in our document" if ctx["all"][n] > 0 else "missing from our document"


def classify(folder: Path, totals: dict) -> None:
    """Adds the causes of one document folder to `totals`."""
    ours = our_pages(folder / "ours.pdf")
    all_ours = collections.Counter(norm(w) for page in ours for w in page)
    for index, tsv in enumerate(sorted(folder.glob("page-[0-9][0-9][0-9].words.tsv"))):
        page = aw_page(tsv)
        if not page:
            continue
        mine = ours[index] if index < len(ours) else []
        words = [w for w, _font in page]
        matcher = difflib.SequenceMatcher(a=words, b=mine, autojunk=False)
        hit = {i for block in matcher.get_matching_blocks() for i in range(block.a, block.a + block.size)}
        pool = collections.Counter(mine)
        pool.subtract(words[i] for i in hit)
        norm_pool = collections.Counter(norm(w) for w in mine)
        norm_pool.subtract(norm(words[i]) for i in hit)
        ctx = {
            "joined": {norm(a + b) for a, b in zip(mine, mine[1:], strict=False)},
            "page": {norm(w) for w in mine if norm(w)},
            "near": collections.Counter(norm(w) for k in (index - 1, index + 1) if 0 <= k < len(ours) for w in ours[k]),
            "all": all_ours,
        }
        share = collections.Counter()
        totals["words"] += len(words)
        for i, (word, font) in enumerate(page):
            if i not in hit:
                cause = cause_of(word, pool, norm_pool, ctx)
                share[cause] += 1 / len(words)
                totals["count"][cause] += 1
                totals["fonts"][cause][font] += 1
                totals["docs"][cause][folder.name] += 1
        totals["pages"] += 1
        totals["share"].update(share)


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    kind = sys.argv[sys.argv.index("--kind") + 1] if "--kind" in sys.argv else None
    top = int(sys.argv[sys.argv.index("--ids") + 1]) if "--ids" in sys.argv else 5
    totals = {
        "words": 0,
        "pages": 0,
        "count": collections.Counter(),
        "share": collections.Counter(),
        "fonts": collections.defaultdict(collections.Counter),
        "docs": collections.defaultdict(collections.Counter),
    }
    for folder in sorted(Path(sys.argv[1]).glob("f[0-9][0-9][0-9][0-9]")):
        info = folder / "ours.info"
        found = re.search(r"kind: (\w+)", info.read_text()) if info.exists() else None
        if (folder / "ours.pdf").exists() and (kind is None or (found and found.group(1) == kind)):
            classify(folder, totals)
    words, pages = max(totals["words"], 1), max(totals["pages"], 1)
    print(f"{totals['words']} AppleWorks words on {totals['pages']} pages; words, % of words, % per page")
    for cause, n in totals["count"].most_common():
        print(f"{n:8d} {100 * n / words:5.1f}% {100 * totals['share'][cause] / pages:5.1f}%  {cause}")
        fonts = totals["fonts"][cause].most_common(3)
        print("          fonts:", ", ".join(f"{font} {c}" for font, c in fonts))
        print("          docs:", " ".join(f"{d}:{c}" for d, c in totals["docs"][cause].most_common(top)))


if __name__ == "__main__":
    main()
