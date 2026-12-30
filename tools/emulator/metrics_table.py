#!/usr/bin/env python3
"""Pack measured Mac font metrics into the renderer's table (crates/clarisworks-render/src/
fonts/mac_metrics/measured.bin, format in measured.rs; ADR 0046).

Input: glyph_advances.py output (one or more TSV files). A document counts only when all 226
lines were found and at most MAX_OUT_OF_ORDER of them hold another character than expected
(txtwrite names a few glyphs differently, e.g. the Apple logo). Advances are QuickDraw's
whole points: each measured value is rounded (halves up); values further than SLACK from a
whole point are listed on stderr and left unmeasured (classic fonts printed with LaserWriter's
own printer fonts can be off by a fraction where the driver's widths differ from the
printer's), so the renderer falls back to the rounded outline width for them. The ascent is
the first baseline below the top margin (AppleWorks's default document: 72 pt).

  metrics_table.py OUT.bin METRICS.tsv...   [--top 72]
  metrics_table.py --dump TABLE.bin         one line per entry: font size style ascent height
"""

import struct
import sys
from pathlib import Path

FIRST_CODE, CODE_COUNT, UNMEASURED = 0x20, 224, 0xFF
STYLE_BITS = {"plain": 0, "bold": 1, "italic": 2, "bolditalic": 3}
LINES_EXPECTED, MAX_OUT_OF_ORDER, SLACK = 226, 5, 0.3


def read_rows(paths: list[str], top: float) -> tuple[dict, list[str]]:
    """{(font, size, style): {"ascent", "height", "adv": {code: value}}} and complaints."""
    entries: dict = {}
    notes: list[str] = []
    for path in paths:
        for line in Path(path).read_text(encoding="utf-8").splitlines():
            font, size, style, kind, *rest = line.split("\t")
            key = (font, int(size), style)
            if kind == "line":
                step, _, first, found, wrong = rest[:5]
                if int(found) != LINES_EXPECTED or int(wrong) > MAX_OUT_OF_ORDER:
                    notes.append(f"skipped {key}: {found} lines, {wrong} out of order")
                    continue
                entries[key] = {"ascent": float(first) - top, "height": float(step), "adv": {}}
            elif kind == "adv" and key in entries:
                entries[key]["adv"][int(rest[0])] = float(rest[1])
    return entries, notes


def whole(value: float) -> int:
    """The nearest whole point, halves up."""
    return int(value + 0.5) if value >= 0 else 0


def pack(entries: dict, notes: list[str]) -> bytes:
    """The table's bytes."""
    fonts = sorted({font for font, _, _ in entries})
    out = bytearray(b"CWKM" + bytes([1, FIRST_CODE, CODE_COUNT, len(fonts)]))
    for font in fonts:
        name = font.encode("ascii")
        out += bytes([len(name)]) + name
    out += struct.pack("<H", len(entries))
    for (font, size, style), entry in sorted(entries.items()):
        head = [fonts.index(font), size, STYLE_BITS[style], whole(entry["ascent"]), whole(entry["height"])]
        advances = []
        for code in range(FIRST_CODE, FIRST_CODE + CODE_COUNT):
            value = entry["adv"].get(code)
            if value is None or not 0 <= value < UNMEASURED:
                advances.append(UNMEASURED)
                continue
            if abs(value - whole(value)) > SLACK:
                notes.append(f"{font} {size} {style} code {code}: {value} not near a whole point")
                advances.append(UNMEASURED)
                continue
            advances.append(whole(value))
        out += bytes(head + advances)
    return bytes(out)


def dump(data: bytes) -> list[str]:
    """A readable line per entry (for checks and tests)."""
    first, codes, count = data[5], data[6], data[7]
    pos, fonts = 8, []
    for _ in range(count):
        fonts.append(data[pos + 1 : pos + 1 + data[pos]].decode("ascii"))
        pos += 1 + data[pos]
    (entries,) = struct.unpack_from("<H", data, pos)
    pos += 2
    styles = {bits: name for name, bits in STYLE_BITS.items()}
    lines = []
    for _ in range(entries):
        font, size, style, ascent, height = data[pos : pos + 5]
        adv = data[pos + 5 : pos + 5 + codes]
        sample = " ".join(f"{chr(code)}={adv[code - first]}" for code in (0x41, 0x61))
        lines.append(f"{fonts[font]}\t{size}\t{styles[style]}\t{ascent}\t{height}\t{sample}")
        pos += 5 + codes
    return lines


def main() -> None:
    """Entry point."""
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "--dump":
        print("\n".join(dump(Path(args[1]).read_bytes())))
        return
    top = 72.0
    if "--top" in args:
        at = args.index("--top")
        top = float(args[at + 1])
        del args[at : at + 2]
    if len(args) < 2:
        raise SystemExit(__doc__)
    entries, notes = read_rows(args[1:], top)
    data = pack(entries, notes)
    Path(args[0]).write_bytes(data)
    for note in notes:
        print(note, file=sys.stderr)
    print(f"{len(entries)} entries, {len(data)} bytes, {len(notes)} note(s)", file=sys.stderr)


if __name__ == "__main__":
    main()
