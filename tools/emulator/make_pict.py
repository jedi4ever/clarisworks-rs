#!/usr/bin/env python3
"""Write a small PICT of our own for the library experiments (make_library_art.py): version 1,
frame 0,0-20,40, one black PaintRect 0,0-20,40 (Inside Macintosh: Imaging With QuickDraw,
picture opcodes). No 512-byte file header: AppleScript reads the data as a picture.

Usage: make_pict.py OUT
"""

import struct
import sys

FRAME = (0, 0, 20, 40)  # top, left, bottom, right


def pict() -> bytes:
    """The picture: size word, frame, version 1, clip region, PaintRect, end."""
    body = struct.pack(">4h", *FRAME)
    body += bytes([0x11, 0x01])  # picVersion 1
    body += bytes([0x01]) + struct.pack(">h4h", 10, *FRAME)  # clipRgn: the frame
    body += bytes([0x31]) + struct.pack(">4h", *FRAME)  # paintRect
    body += bytes([0xFF])  # end of picture
    if len(body) % 2:
        body += b"\0"  # word-aligned, as the committed fixtures were made
    return struct.pack(">H", len(body) + 2) + body


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    with open(sys.argv[1], "wb") as out:
        out.write(pict())
