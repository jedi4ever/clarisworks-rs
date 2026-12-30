"""Page-pair metrics of the writer-parity check (numpy + Pillow), PDF page as the reference.

- size_match: same pixel size within 2 % (else the other page is resized to the PDF's size
  before scoring, and the pair counts as a size mismatch).
- layout: tools/visual/score.py's layout_difference of the full pages (32x32 darkness maps;
  the metric of the visual and print comparisons).
- fine: the same formula on 128x128 maps, which sees a missing line or a shifted word.
- ink: mean darkness of the other page over the PDF page's (< 1: the other draws less).
- colour: share of coloured pixels on each page (a drop: a coloured picture or fill missing).
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

# In the repository score.py lives in tools/visual; in the cwk-parity image beside this file.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "visual"))
from score import colour_share, darkness, flatten, layout_difference  # noqa: E402

FINE_SIZE = 128
SIZE_TOLERANCE = 0.02
MAX_SIDE = 2000


def darkness_map(rgb: np.ndarray, size: int) -> np.ndarray:
    image = Image.fromarray(np.clip(darkness(rgb) * 255, 0, 255).astype(np.uint8))
    small = image.resize((size, size), Image.Resampling.BOX)
    return np.asarray(small, dtype=np.float64) / 255.0


def fine_difference(first: np.ndarray, second: np.ndarray, size: int = FINE_SIZE) -> float:
    """layout_difference's formula on size x size maps."""
    a, b = darkness_map(first, size), darkness_map(second, size)
    if a.mean() > 0 and b.mean() > 0:
        target = (a.mean() + b.mean()) / 2
        a, b = np.clip(a * target / a.mean(), 0, 1), np.clip(b * target / b.mean(), 0, 1)
    return float(np.abs(a - b).mean() / max(a.mean() + b.mean(), 1e-6))


def same_size(first: tuple[int, int], second: tuple[int, int]) -> bool:
    return all(abs(a - b) <= SIZE_TOLERANCE * max(a, b) for a, b in zip(first, second, strict=True))


def page_metrics(pdf: Image.Image, other: Image.Image) -> dict:
    """All metrics of one page pair (rounded for JSON)."""
    size_match = same_size(pdf.size, other.size)
    # Poster-sized pages: both scored at most MAX_SIDE pixels wide or tall (box filter, so the
    # 128x128 maps barely change), instead of gigabytes of float pixels.
    shrink = max(pdf.size) / MAX_SIDE
    if shrink > 1:
        pdf = pdf.resize((max(1, round(pdf.width / shrink)), max(1, round(pdf.height / shrink))), Image.Resampling.BOX)
    if other.size != pdf.size:
        other = other.resize(pdf.size, Image.Resampling.BOX)
    first, second = flatten(pdf), flatten(other)
    ink_pdf, ink_other = float(darkness(first).mean()), float(darkness(second).mean())
    blank = ink_pdf < 1e-4 and ink_other < 1e-4
    return {
        "size_match": size_match,
        "layout": 0.0 if blank else round(layout_difference(first, second), 4),
        "fine": 0.0 if blank else round(fine_difference(first, second), 4),
        "ink": round(ink_other / ink_pdf, 3) if ink_pdf > 1e-4 else (1.0 if blank else 99.0),
        "colour_pdf": round(colour_share(first), 4),
        "colour_other": round(colour_share(second), 4),
    }
