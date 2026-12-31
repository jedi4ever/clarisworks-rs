#!/usr/bin/env python3
"""MacBinary II files (data fork, resource fork, Finder type and creator in one file), so
hfsutils' `hcopy -m` can put a classic Mac application onto an emulator disk with its
resource fork. Format: the 128-byte header (name, type, creator, fork lengths, version
129, CRC-16/XMODEM of bytes 0-123), then each fork padded to 128 bytes.

Usage: macbinary.py NAME DATA_FORK RSRC_FORK FINDER_INFO OUT  (FINDER_INFO: the 32-byte
Infinite Mac `.finf` record: type, creator, flags)."""

import struct
import sys
from pathlib import Path

HEADER = 128
VERSION = 129


def crc16_xmodem(data: bytes) -> int:
    """CRC-16/XMODEM (polynomial 0x1021, initial 0), as MacBinary II uses."""
    crc = 0
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021) if crc & 0x8000 else crc << 1
            crc &= 0xFFFF
    return crc


def pad(fork: bytes) -> bytes:
    return fork + b"\0" * (-len(fork) % HEADER)


def macbinary(name: str, data: bytes, rsrc: bytes, finder_info: bytes) -> bytes:
    """One MacBinary II file; `finder_info` starts with type, creator and the flags word."""
    encoded = name.encode("mac_roman")
    if not 1 <= len(encoded) <= 63:
        raise ValueError("a Mac file name has 1 to 63 bytes")
    header = bytearray(HEADER)
    header[1] = len(encoded)
    header[2 : 2 + len(encoded)] = encoded
    header[65:73] = finder_info[:8]
    header[73] = finder_info[8]
    header[83:91] = struct.pack(">II", len(data), len(rsrc))
    header[101] = finder_info[9]
    header[122] = header[123] = VERSION
    header[124:126] = struct.pack(">H", crc16_xmodem(bytes(header[:124])))
    return bytes(header) + pad(data) + pad(rsrc)


def main() -> int:
    if len(sys.argv) != 6:
        print(__doc__, file=sys.stderr)
        return 2
    name, data, rsrc, finf, out = sys.argv[1:]
    blob = macbinary(name, Path(data).read_bytes(), Path(rsrc).read_bytes(), Path(finf).read_bytes())
    Path(out).write_bytes(blob)
    return 0


if __name__ == "__main__":
    sys.exit(main())
