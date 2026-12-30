#!/usr/bin/env python3
"""Read or set an application's memory partition ('SIZE' resources) in a MacBinary file.

Classic Mac OS gives every application a fixed memory partition when it launches; the
Process Manager takes it from the application's 'SIZE' resource (ID 0 when present, which is
what Finder's Get Info writes, else ID -1). Each one is 10 bytes: flags (2), preferred size
(4), minimum size (4), big-endian. AppleWorks 6 ships with a small partition, and big
documents then fail with "There is not enough memory to complete this operation".

hfsutils copies a file with both forks out of and into an HFS volume as MacBinary
(`hcopy -m`), so the partition can be changed offline on the disk image:

  hcopy -m ":AppleWorks 6:AppleWorks 6" aw.bin
  size_resource.py aw.bin                       # print every SIZE resource
  size_resource.py aw.bin PREFERRED_MB MIN_MB   # set both sizes in every SIZE resource
  hdel ":AppleWorks 6:AppleWorks 6"; hcopy -m aw.bin ":AppleWorks 6:AppleWorks 6"

The edit is in place (same length), so the resource map is untouched; the MacBinary II
header CRC is recomputed. Layouts: Apple "Inside Macintosh: More Macintosh Toolbox"
(Resource Manager, resource fork format) and "Inside Macintosh: Processes" (SIZE resource);
MacBinary II header as published by its authors (CRC-16/XMODEM over bytes 0 to 123).
"""

import struct
import sys
from pathlib import Path

HEADER = 128
MB = 1 << 20


def crc16_xmodem(data: bytes) -> int:
    """CRC-16 with polynomial 0x1021 and start value 0 (MacBinary II header CRC)."""
    crc = 0
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            crc = ((crc << 1) ^ 0x1021) if crc & 0x8000 else crc << 1
            crc &= 0xFFFF
    return crc


def padded(length: int) -> int:
    """MacBinary pads each fork to a multiple of 128 bytes."""
    return (length + HEADER - 1) // HEADER * HEADER


def resource_fork_offset(data: bytes) -> tuple[int, int]:
    """(offset, length) of the resource fork inside a MacBinary file."""
    if len(data) < HEADER or data[0] != 0 or data[74] != 0 or not 1 <= data[1] <= 63:
        raise SystemExit("not a MacBinary file")
    data_len, rsrc_len = struct.unpack(">II", data[83:91])
    secondary = struct.unpack(">H", data[120:122])[0]
    start = HEADER + padded(secondary) + padded(data_len)
    if start + rsrc_len > len(data):
        raise SystemExit("MacBinary file is shorter than its forks")
    return start, rsrc_len


def size_resources(fork: bytes) -> list[tuple[int, int]]:
    """[(resource id, offset of its 10 data bytes in the fork)] for every 'SIZE' resource."""
    data_off, map_off = struct.unpack(">II", fork[0:8])
    type_list = map_off + struct.unpack(">H", fork[map_off + 24 : map_off + 26])[0]
    found = []
    types = struct.unpack(">H", fork[type_list : type_list + 2])[0] + 1
    for index in range(types):
        entry = type_list + 2 + 8 * index
        kind, count, refs = struct.unpack(">4sHH", fork[entry : entry + 8])
        if kind != b"SIZE":
            continue
        for ref in range(count + 1):
            at = type_list + refs + 12 * ref
            res_id = struct.unpack(">h", fork[at : at + 2])[0]
            offset = data_off + (struct.unpack(">I", fork[at + 4 : at + 8])[0] & 0xFFFFFF)
            length = struct.unpack(">I", fork[offset : offset + 4])[0]
            if length != 10:
                raise SystemExit(f"SIZE {res_id}: {length} bytes, expected 10")
            found.append((res_id, offset + 4))
    return found


def main() -> None:
    """Entry point."""
    args = sys.argv[1:]
    if len(args) not in (1, 3):
        raise SystemExit(__doc__)
    path = Path(args[0])
    data = bytearray(path.read_bytes())
    start, length = resource_fork_offset(bytes(data))
    fork = bytes(data[start : start + length])
    resources = size_resources(fork)
    if not resources:
        raise SystemExit("no SIZE resource")
    for res_id, offset in resources:
        at = start + offset
        flags, preferred, minimum = struct.unpack(">HII", data[at : at + 10])
        if len(args) == 3:
            preferred, minimum = int(float(args[1]) * MB), int(float(args[2]) * MB)
            if minimum > preferred:
                raise SystemExit("minimum is larger than preferred")
            struct.pack_into(">HII", data, at, flags, preferred, minimum)
        print(f"SIZE {res_id}: flags {flags:#06x} preferred {preferred // 1024} K minimum {minimum // 1024} K")
    if len(args) == 3:
        struct.pack_into(">H", data, 124, crc16_xmodem(bytes(data[:124])))
        path.write_bytes(bytes(data))


if __name__ == "__main__":
    main()
