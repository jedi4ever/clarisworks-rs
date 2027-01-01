"""Words that are in a PDF's text but not drawn (text_loss.py, ADR 0078): a word under an
opaque shape painted over it (Word draws anchored shapes above floating tables), or cut off
by a box, is still in the text layer pdftotext reads. A word is drawn when its box on the
page image (72 dpi, grey) holds ink: a spread of at least INK grey levels."""

import subprocess
import tempfile
from collections import Counter
from pathlib import Path

from PIL import Image

INK = 48

Word = tuple[str, float, float, float, float]


def page_images(pdf: Path) -> list[Image.Image]:
    """The pages of `pdf` as grey images, one pixel per point."""
    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["pdftoppm", "-r", "72", "-gray", "-png", str(pdf), f"{folder}/p"], check=False)
        images = []
        for path in sorted(Path(folder).glob("p-*.png"), key=lambda p: int(p.stem.split("-")[-1])):
            with Image.open(path) as image:
                images.append(image.convert("L"))
        return images


def inked(image: Image.Image, word: Word) -> bool:
    """Whether the word's box on `image` holds ink."""
    _, x0, y0, x1, y1 = word
    box = (max(0, int(x0)), max(0, int(y0)), min(image.width, int(x1) + 1), min(image.height, int(y1) + 1))
    if box[0] >= box[2] or box[1] >= box[3]:
        return False
    low, high = image.crop(box).getextrema()
    return high - low >= INK


def drawn(pdf: Path, pages: list[list[Word]]) -> tuple[Counter, list[str]]:
    """The words drawn on the pages (a multiset) and those in the text but not drawn."""
    images = page_images(pdf) if pdf.exists() else []
    shown, unseen = Counter(), []
    for number, words in enumerate(pages):
        image = images[number] if number < len(images) else None
        for word in words:
            if image is not None and inked(image, word):
                shown[word[0]] += 1
            else:
                unseen.append(word[0])
    return shown, unseen


def hidden(ours: Path, our_pages: list, theirs: Path, their_pages: list) -> list[str]:
    """Words the render has in its text but does not draw, while our PDF draws them."""
    our_shown, _ = drawn(ours, our_pages)
    _, their_unseen = drawn(theirs, their_pages)
    result = []
    for word in their_unseen:
        if our_shown[word] > 0:
            our_shown[word] -= 1
            result.append(word)
    return result
