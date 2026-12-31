#!/usr/bin/env python3
"""Spec files for the synthetic drawing-wrap and thick-line documents (ADR 0067), made and
printed by guest/wrap-shapes-documents.applescript (spec lines as `wrap_shapes_specs.py`).

Two sets, one thing varied per document:
- drawings (`dw_*`): a drawing whose text frame (72, 72)-(540, 700) is pasted and sent to the
  back behind an object with wrap set (K drawing), or made before the object (K drawing-late):
  regular, irregular or no wrap, a rectangle, an oval, a picture or a text frame in front.
  AppleWorks 6 wraps none of them, printed at once or saved, reopened and printed again (the
  print-documents job): a drawing without linked frames does not wrap its frames.
- linkable frames (`dl_*`, `wb_*`, ADR 0069): the same drawing with Options > Frame Links
  chosen before its frame is made (`L` line) or not, and word-processing documents with a text
  box at the drawing area and an object in front of it, wrap set or not, links chosen or not.
- thick lines (`ln_*`): a word-processing body with one line at its drawing area, irregular
  wrap, pen 1, 2, 4, 8 or 12, gutter 0 or 5, horizontal, vertical or diagonal (and two regular).

  drawing_wrap_specs.py OUT_DIR [drawings|links|lines ...]
"""

import sys
from pathlib import Path

from wrap_shapes_specs import bitmap, disc, obj
from wrap_specs import FRAME, paragraphs

LINES = {  # orientation -> (left, top, right, bottom): start and end point
    "h": (60, 200, 400, 200),
    "v": (250, 100, 250, 450),
    "d": (150, 150, 420, 400),
}


def drawings() -> dict[str, list[str]]:
    """Drawing documents: what a drawing's text frame wraps round."""
    rect = (200, 150, 320, 260)
    oval = (180, 140, 400, 330)
    pic = obj("picture", (200, 150, 328, 278), wrap="regular", pict=bitmap(disc).hex().upper())
    words = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron"
    return {
        "dw_01_rect_regular": ["K\tdrawing", obj("rectangle", rect, wrap="regular")],
        "dw_02_rect_regular_late": ["K\tdrawing-late", obj("rectangle", rect, wrap="regular")],
        "dw_03_oval_irregular": ["K\tdrawing", obj("oval", oval)],
        "dw_04_rect_none": ["K\tdrawing", obj("rectangle", rect, wrap="none")],
        "dw_05_pict_regular": ["K\tdrawing", pic],
        "dw_06_text_regular": ["K\tdrawing", obj("text", (200, 150, 340, 250), wrap="regular", text=words)],
        "dw_07_oval_irregular_late": ["K\tdrawing-late", obj("oval", oval)],
    }


def links() -> dict[str, list[str]]:
    """Linkable frames: a drawing's frame made after Frame Links was chosen, and word-processing
    text boxes with an object in front (the box keeps the body out with regular wrap)."""
    rect = (200, 150, 320, 260)
    oval = (180, 140, 400, 330)
    words = " ".join(["alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu"] * 6)
    box = obj("text", (150, 150, 450, 400), wrap="regular", text=words)
    front = (160, 170, 260, 260)
    return {
        "dl_01_rect_regular_links": ["K\tdrawing", "L\tlinks", obj("rectangle", rect, wrap="regular")],
        "dl_02_rect_regular": ["K\tdrawing", obj("rectangle", rect, wrap="regular")],
        "dl_03_oval_irregular_links": ["K\tdrawing", "L\tlinks", obj("oval", oval)],
        "dl_04_rect_none_links": ["K\tdrawing", "L\tlinks", obj("rectangle", rect, wrap="none")],
        "wb_01_box_rect_regular": ["K\twp-area", box, obj("rectangle", front, wrap="regular")],
        "wb_02_box_rect_none": ["K\twp-area", box, obj("rectangle", front, wrap="none")],
        "wb_03_box_rect_regular_links": ["K\twp-area", "L\tlinks", box, obj("rectangle", front, wrap="regular")],
        "wb_04_box_oval_irregular": ["K\twp-area", box, obj("oval", (160, 170, 300, 300))],
    }


def lines() -> dict[str, list[str]]:
    """Word-processing bodies with one thick line wrapped irregularly (and two regular)."""
    plan = {}
    for orient, box in LINES.items():
        for pen in (1, 2, 4, 8, 12):
            for gutter in (0, 5):
                plan[f"ln_{orient}_p{pen:02d}_g{gutter}"] = [obj("line", box, pen=f"{pen}.0", gutter=gutter)]
    for orient in ("v", "d"):
        plan[f"ln_{orient}_p08_g5_regular"] = [obj("line", LINES[orient], pen="8.0", wrap="regular")]
    return plan


SETS = {"drawings": drawings, "links": links, "lines": lines}


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    chosen = {}
    for name in sys.argv[2:] or list(SETS):
        chosen.update(SETS[name]())
    for seed, (name, objects) in enumerate(sorted(chosen.items()), start=1):
        kind = [] if objects[0].startswith("K\t") else ["K\twp-area"]
        lines_ = ["\t".join(["F", *FRAME]), *kind, *objects, *("P\t" + p for p in paragraphs(seed))]
        (out / name).write_text("\n".join(lines_) + "\n", encoding="ascii")
    print(f"{len(chosen)} spec file(s) in {out}")


if __name__ == "__main__":
    main()
