"""Words found in any order (summary.py, ADR 0078): the print scorer's `words` counts a page's
reference words found in the same order, and OnlyOffice writes a floating table's text before
the text boxes drawn over it, so a sheet's row and column headings count as missing although
they are on the page. This measure counts each reference word found anywhere on the same
candidate page (as a multiset), so order alone does not lower it."""

import subprocess
from collections import Counter
from pathlib import Path


def candidate_words(pdf: Path, page: int) -> list[str]:
    """Words of one page of the candidate PDF."""
    command = ["pdftotext", "-raw", "-f", str(page), "-l", str(page), str(pdf), "-"]
    return subprocess.run(command, capture_output=True, text=True, check=False).stdout.split()


def reference_words(folder: Path, page: int) -> list[str]:
    """The reference page's words (the scorer's page-NNN.words.tsv: the word is the first
    tab-separated field, AppleWorks's files add its box and font)."""
    tsv = folder / f"page-{page:03d}.words.tsv"
    if not tsv.exists():
        return []
    return [line.split("\t")[0] for line in tsv.read_text(errors="replace").splitlines() if line.strip()]


def any_order(folder: Path, pages: int) -> list[float]:
    """Per compared page, the share of reference words on the candidate page."""
    shares = []
    for page in range(1, pages + 1):
        expected = Counter(reference_words(folder, page))
        if not expected:
            continue
        found = Counter(candidate_words(folder / "ours.pdf", page))
        shares.append(sum(min(count, found[word]) for word, count in expected.items()) / sum(expected.values()))
    return shares
