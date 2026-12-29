"""Scores a saved preview thumbnail against our render of page 1 (numpy + Pillow).

Previews are window thumbnails (128 px, at the window's zoom, often cropped by the
window), so both images are first cropped to their content box (non-white pixels) and
then compared at a common size. Every metric is a plain number with a fixed meaning:

- ink_preview / ink_ours: mean darkness (1 - luminance) inside the content box.
- colour_preview / colour_ours: share of coloured pixels (max - min channel >= 48) in
  the content box; a drop means coloured shapes or pictures are missing.
- layout: mean absolute difference of the two 32x32 darkness maps of the content boxes
  after scaling each map to the same mean darkness, divided by the sum of their means
  (0 = same, 1 = no overlap at all, also used when exactly one side is blank).
- aspect: |log(width/height of preview box) - log(same for ours)|; large when the page
  orientation differs or one side has content far outside the other's.
  narrower: the same without abs(); > 0 when our content box is narrower/taller.
- clipped: the preview's content touches its right or bottom edge (window crop).
"""

import math

import numpy as np
from PIL import Image

WHITE_LEVEL = 240
COLOUR_SPREAD = 48
MAP_SIZE = 32
COMMON_WIDTH = 96


def flatten(image: Image.Image) -> np.ndarray:
    """RGB array (float 0..255) with any transparency composited on white."""
    rgba = image.convert("RGBA")
    white = Image.new("RGBA", rgba.size, (255, 255, 255, 255))
    return np.asarray(Image.alpha_composite(white, rgba).convert("RGB"), dtype=np.float64)


def content_box(rgb: np.ndarray) -> tuple[int, int, int, int] | None:
    """(left, top, right, bottom) of non-white pixels, right/bottom exclusive."""
    mask = rgb.min(axis=2) < WHITE_LEVEL
    if not mask.any():
        return None
    rows = np.flatnonzero(mask.any(axis=1))
    cols = np.flatnonzero(mask.any(axis=0))
    return int(cols[0]), int(rows[0]), int(cols[-1]) + 1, int(rows[-1]) + 1


def common_crop(rgb: np.ndarray, box: tuple[int, int, int, int]) -> np.ndarray:
    """The content box resized (area average) to COMMON_WIDTH, aspect kept."""
    left, top, right, bottom = box
    crop = Image.fromarray(rgb[top:bottom, left:right].astype(np.uint8))
    height = max(1, round(COMMON_WIDTH * crop.height / crop.width))
    return np.asarray(crop.resize((COMMON_WIDTH, height), Image.Resampling.BOX), dtype=np.float64)


def darkness(rgb: np.ndarray) -> np.ndarray:
    luminance = rgb @ np.array([0.299, 0.587, 0.114]) / 255.0
    return 1.0 - luminance


def colour_share(rgb: np.ndarray) -> float:
    spread = rgb.max(axis=2) - rgb.min(axis=2)
    return float((spread >= COLOUR_SPREAD).mean())


def darkness_map(rgb: np.ndarray) -> np.ndarray:
    image = Image.fromarray(np.clip(darkness(rgb) * 255, 0, 255).astype(np.uint8))
    small = image.resize((MAP_SIZE, MAP_SIZE), Image.Resampling.BOX)
    return np.asarray(small, dtype=np.float64) / 255.0


def layout_difference(first: np.ndarray, second: np.ndarray) -> float:
    """Mean |a - b| of two darkness maps after equalising their mean darkness."""
    a, b = darkness_map(first), darkness_map(second)
    if a.mean() > 0 and b.mean() > 0:
        target = (a.mean() + b.mean()) / 2
        a, b = np.clip(a * target / a.mean(), 0, 1), np.clip(b * target / b.mean(), 0, 1)
    return float(np.abs(a - b).mean() / max(a.mean() + b.mean(), 1e-6))


def describe(rgb: np.ndarray) -> dict:
    box = content_box(rgb)
    if box is None:
        return {"box": None, "ink": 0.0, "colour": 0.0, "crop": None}
    crop = common_crop(rgb, box)
    return {"box": box, "ink": float(darkness(crop).mean()), "colour": colour_share(crop), "crop": crop}


def score_pair(preview: Image.Image, ours: Image.Image) -> dict:
    """All metrics for one preview / page-1 pair (rounded for JSON)."""
    first, second = flatten(preview), flatten(ours)
    p, o = describe(first), describe(second)
    result = {
        "ink_preview": round(p["ink"], 4),
        "ink_ours": round(o["ink"], 4),
        "colour_preview": round(p["colour"], 4),
        "colour_ours": round(o["colour"], 4),
        "layout": None,
        "aspect": None,
        "clipped": False,
        "ours_landscape": second.shape[1] > second.shape[0],
    }
    if p["box"] is not None:
        left, top, right, bottom = p["box"]
        result["clipped"] = right >= first.shape[1] - 1 or bottom >= first.shape[0] - 1
    if p["box"] is not None and o["box"] is not None:
        result["layout"] = round(layout_difference(p["crop"], o["crop"]), 4)
        signed = math.log(box_ratio(p["box"])) - math.log(box_ratio(o["box"]))
        result["aspect"], result["narrower"] = round(abs(signed), 4), round(signed, 4)
    elif p["box"] is None and o["box"] is None:
        result["layout"], result["aspect"] = 0.0, 0.0
    else:
        result["layout"] = 1.0
    return result


def box_ratio(box: tuple[int, int, int, int]) -> float:
    left, top, right, bottom = box
    return (right - left) / (bottom - top)
