#!/usr/bin/env python3
"""Writes the data fork of BinHex 4.0 (.hqx) files and prints their Finder type and creator.

Usage: tools/other-parsers/hqx_data_fork.py OUT_DIR FILE.hqx...

Sample sets (LibreOffice's writerperfect tests, libmwaw's regression files) ship ClarisWorks
1-4 documents as BinHex so the Mac type/creator survives; our parser reads the data fork.
Own code after RFC 1741 (6-bit alphabet, 0x90 run-length marker, header layout).
"""

import sys
from pathlib import Path

ALPHABET = "!\"#$%&'()*+,-012345689@ABCDEFGHIJKLMNPQRSTUVXYZ[`abcdefhijklmpqr"
MARKER = 0x90


def six_bit_payload(text: str) -> bytes:
    """Decodes the characters between the first and second ':' after the banner."""
    start = text.index(":", text.index("BinHex")) + 1
    end = text.index(":", start)
    values = [ALPHABET.index(c) for c in text[start:end] if c not in "\r\n\t "]
    out = bytearray()
    for i in range(0, len(values) - 3, 4):
        a, b, c, d = values[i : i + 4]
        out += bytes([(a << 2 | b >> 4) & 0xFF, (b << 4 | c >> 2) & 0xFF, (c << 6 | d) & 0xFF])
    tail = values[len(values) - len(values) % 4 :]
    if len(tail) >= 2:
        out.append((tail[0] << 2 | tail[1] >> 4) & 0xFF)
    if len(tail) == 3:
        out.append((tail[1] << 4 | tail[2] >> 2) & 0xFF)
    return bytes(out)


def expand_runs(data: bytes) -> bytes:
    """Undoes the 0x90 run-length coding (0x90 0x00 is a literal 0x90)."""
    out = bytearray()
    i = 0
    while i < len(data):
        byte = data[i]
        if byte == MARKER and i + 1 < len(data):
            count = data[i + 1]
            if count == 0:
                out.append(MARKER)
            elif out:
                out += bytes([out[-1]]) * (count - 1)
            i += 2
            continue
        out.append(byte)
        i += 1
    return bytes(out)


def split_forks(data: bytes) -> tuple[str, str, str, bytes]:
    """Returns name, type, creator and the data fork."""
    name_len = data[0]
    name = data[1 : 1 + name_len].decode("mac_roman")
    pos = 1 + name_len + 1  # name, version byte
    file_type = data[pos : pos + 4].decode("mac_roman")
    creator = data[pos + 4 : pos + 8].decode("mac_roman")
    pos += 8 + 2  # flags
    data_len = int.from_bytes(data[pos : pos + 4], "big")
    pos += 8 + 2  # data and resource lengths, header CRC
    return name, file_type, creator, data[pos : pos + data_len]


def main() -> int:
    out_dir = Path(sys.argv[1])
    out_dir.mkdir(parents=True, exist_ok=True)
    for arg in sys.argv[2:]:
        path = Path(arg)
        raw = expand_runs(six_bit_payload(path.read_text(encoding="latin-1")))
        name, file_type, creator, fork = split_forks(raw)
        target = out_dir / path.name.removesuffix(".hqx")
        target.write_bytes(fork)
        print(f"{path.name}\t{file_type}\t{creator}\t{len(fork)}\t{name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
