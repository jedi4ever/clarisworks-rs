#!/usr/bin/env python3
"""Spec files for the synthetic irregular-wrap documents (guest/wrap-shapes-documents.applescript,
ADR 0064).

Each document is a word-processing body of synthetic paragraphs (each starting with a marker
word "qN", as `wrap_specs.py`) and objects with text wrap set at its drawing area (bounds from
the body's top-left; a drawing without linked frames does not wrap its text frame, `K` line), one
thing varied per document: the object's kind (oval, rounded rectangle, arc, line, polygon,
picture, text frame), its rotation, size, side, gutter, pen and fill. Pictures carry their
PICT data as hex (`pict=`): a bitmap disc or triangle on white, or a QuickDraw oval. Spec lines
as `wrap_specs.py`, objects with extra `key=value` fields (rot, radius, start, angle, fill, pict,
text).

  wrap_shapes_specs.py OUT_DIR [--quick]
"""

import struct
import sys
from pathlib import Path

from wrap_specs import FRAME, paragraphs

SIDE = 64  # picture size in pixels (= points at 72 dpi)


def rect(top: int, left: int, bottom: int, right: int) -> bytes:
    """A QuickDraw rectangle."""
    return struct.pack(">4h", top, left, bottom, right)


def pict(body: bytes) -> bytes:
    """A version 1 PICT of SIDE x SIDE points around the opcodes `body`."""
    data = rect(0, 0, SIDE, SIDE) + b"\x11\x01" + body + b"\xff"
    return struct.pack(">H", (len(data) + 2) & 0xFFFF) + data


def bitmap(inside) -> bytes:
    """A PICT of one PackBitsRect bitmap: black where `inside(x, y)` holds."""
    row_bytes = SIDE // 8
    rows = b""
    for y in range(SIDE):
        bits = bytearray(row_bytes)
        for x in range(SIDE):
            if inside(x + 0.5, y + 0.5):
                bits[x // 8] |= 0x80 >> (x % 8)
        packed = bytes([row_bytes - 1]) + bits  # one literal run
        rows += bytes([len(packed)]) + packed
    box = rect(0, 0, SIDE, SIDE)
    return pict(b"\x98" + struct.pack(">H", row_bytes) + box + box + box + b"\x00\x00" + rows)


def disc(x: float, y: float) -> bool:
    """A disc of 3/4 the side in the middle (white round it)."""
    return (x - SIDE / 2) ** 2 + (y - SIDE / 2) ** 2 <= (SIDE * 3 / 8) ** 2


def triangle(x: float, y: float) -> bool:
    """A triangle: the full left edge, its tip at the middle of the right edge."""
    return abs(y - SIDE / 2) <= SIDE / 2 * (1 - x / SIDE)


def obj(kind: str, box: tuple, **options: object) -> str:
    """One object line: options wrap (irregular), gutter (5), pen ("1.0"), front ("1"), extras."""
    opts = {"wrap": "irregular", "gutter": 5, "pen": "1.0", "front": "1", **options}
    fixed = [str(opts.pop(k)) for k in ("wrap", "gutter", "pen", "front")]
    extras = [f"{k}={v}" for k, v in opts.items()]
    return "\t".join(["O", kind, *map(str, box), *fixed, *extras])


def quick() -> dict[str, list[str]]:
    """Which way of making the document wraps at all: a drawing or a word-processing body
    (objects at its drawing area), a pasted picture."""
    oval = obj("oval", (180, 140, 400, 330))
    disc_pict = obj("picture", (200, 150, 328, 278), pict=bitmap(disc).hex().upper())
    return {
        "k_3_wp_area": ["K\twp-area", oval],
        "k_5_drawing_pict": ["K\tdrawing", disc_pict],
        "k_6_drawing": ["K\tdrawing", oval],
    }


def plans() -> dict[str, list[str]]:
    """Document name -> its object lines."""
    big = (180, 140, 400, 330)
    pic = (200, 150, 328, 278)
    words = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron"
    return {
        "irr_01_rect": [obj("rectangle", (200, 150, 320, 260))],
        "irr_02_oval": [obj("oval", big)],
        "irr_03_oval_g0": [obj("oval", big, gutter=0)],
        "irr_04_oval_g15": [obj("oval", big, gutter=15)],
        "irr_05_oval_pen6": [obj("oval", big, pen="6.0")],
        "irr_06_oval_pen0": [obj("oval", big, pen="0.0")],
        "irr_07_oval_left": [obj("oval", (10, 150, 230, 360))],
        "irr_08_oval_right": [obj("oval", (240, 150, 460, 360))],
        "irr_29_oval_narrow_left": [obj("oval", (60, 150, 400, 330))],
        "irr_30_oval_narrow_both": [obj("oval", (40, 150, 430, 330))],
        "irr_09_oval_small": [obj("oval", (280, 200, 330, 250))],
        "irr_10_oval_tall": [obj("oval", (290, 120, 330, 420))],
        "irr_11_rounded": [obj("rounded", big, radius=40)],
        "irr_12_arc90": [obj("arc", big, start=0, angle=90)],
        "irr_13_arc180": [obj("arc", big, start=90, angle=180)],
        "irr_14_line": [obj("line", (150, 150, 420, 400))],
        "irr_15_line_pen8": [obj("line", (150, 150, 420, 400), pen="8.0")],
        "irr_16_line_flat": [obj("line", (100, 200, 500, 200), pen="2.0")],
        "irr_17_rect_rot30": [obj("rectangle", (200, 150, 360, 260), rot=30)],
        "irr_18_rect_rot30_regular": [obj("rectangle", (200, 150, 360, 260), rot=30, wrap="regular")],
        "irr_19_oval_rot45": [obj("oval", (150, 180, 450, 260), rot=45)],
        "irr_20_polygon": [obj("polygon", (200, 150, 350, 300))],
        "irr_21_pict_disc": [obj("picture", pic, pict=bitmap(disc).hex().upper())],
        "irr_22_pict_disc_regular": [obj("picture", pic, wrap="regular", pict=bitmap(disc).hex().upper())],
        "irr_23_pict_triangle": [obj("picture", pic, pict=bitmap(triangle).hex().upper())],
        "irr_24_pict_oval": [obj("picture", pic, pict=pict(b"\x51" + rect(8, 8, 56, 56)).hex().upper())],
        "irr_25_text": [obj("text", (200, 150, 340, 250), text=words)],
        "irr_26_oval_regular": [obj("oval", big, wrap="regular")],
        "irr_27_oval_nofill": [obj("oval", big, fill=1)],
        "irr_28_two_ovals": [obj("oval", (150, 150, 290, 330)), obj("oval", (320, 150, 460, 330))],
    }


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    chosen = quick() if "--quick" in sys.argv else plans()
    for seed, (name, objects) in enumerate(sorted(chosen.items()), start=1):
        kind = [] if objects[0].startswith("K\t") else ["K\twp-area"]
        lines = ["\t".join(["F", *FRAME]), *kind, *objects, *("P\t" + p for p in paragraphs(seed))]
        (out / name).write_text("\n".join(lines) + "\n", encoding="ascii")
    print(f"{len(chosen)} spec file(s) in {out}")


if __name__ == "__main__":
    main()
