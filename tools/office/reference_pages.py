#!/usr/bin/env python3
"""Make a print-scorer folder from our own PDF, so compare_pages.py can score an OnlyOffice
render against it as it scores ours against AppleWorks's print (ADR 0078).

  reference_pages.py REFERENCE.pdf CANDIDATE.pdf FOLDER
  reference_pages.py --pairs OUT FORMAT [K N]   every pair in OUT/vs-ours-FORMAT/pairs.tsv
                                                (or every Nth from the Kth: a shard)

FOLDER gets page-NNN.png (150 dpi) and page-NNN.words.tsv (one word per line, in drawing
order: pdftotext -raw, the order compare_pages.py reads the candidate in) from REFERENCE, and
CANDIDATE as ours.pdf. Needs pdftoppm and pdftotext (the cwk-visual image).
"""

import shutil
import subprocess
import sys
from pathlib import Path

DPI = 150


def page_count(pdf: Path) -> int:
    """Pages of `pdf` from pdfinfo (0 when it does not open)."""
    info = subprocess.run(["pdfinfo", str(pdf)], capture_output=True, text=True, check=False).stdout
    for line in info.splitlines():
        if line.startswith("Pages:"):
            return int(line.split()[1])
    return 0


def words(pdf: Path, page: int) -> list[str]:
    """Words of one page in drawing order."""
    command = ["pdftotext", "-raw", "-f", str(page), "-l", str(page), str(pdf), "-"]
    return subprocess.run(command, capture_output=True, text=True, check=False).stdout.split()


def make_folder(reference: Path, candidate: Path, folder: Path) -> int:
    """Fill `folder`; returns the reference's page count."""
    folder.mkdir(parents=True, exist_ok=True)
    subprocess.run(["pdftoppm", "-r", str(DPI), "-png", str(reference), str(folder / "ref")], check=False)
    pages = sorted(folder.glob("ref-*.png"))
    for number, image in enumerate(pages, 1):
        image.rename(folder / f"page-{number:03d}.png")
        (folder / f"page-{number:03d}.words.tsv").write_text("".join(f"{w}\n" for w in words(reference, number)))
    if candidate.exists():
        shutil.copyfile(candidate, folder / "ours.pdf")
    return len(pages)


def make_pairs(out: Path, fmt: str, shard: int = 0, shards: int = 1) -> None:
    """A folder per pair listed by pair_folders.py: our PDF against the OnlyOffice render."""
    folder = out / f"vs-ours-{fmt}"
    for line in (folder / "pairs.tsv").read_text().splitlines()[shard::shards]:
        doc_id, name = line.split("\t")
        make_folder(out / "ours" / f"{doc_id}.pdf", out / "oo" / fmt / f"{doc_id}.{fmt}.pdf", folder / name)


def main() -> None:
    """Entry point."""
    if len(sys.argv) in (4, 6) and sys.argv[1] == "--pairs":
        shard = (int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) == 6 else (0, 1)
        make_pairs(Path(sys.argv[2]), sys.argv[3], *shard)
    elif len(sys.argv) == 4:
        make_folder(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
