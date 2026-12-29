#!/usr/bin/env python3
"""Give a bare HFS volume an Apple Partition Map with disk drivers so Mac OS 9 boots it in QEMU.

Infinite Mac publishes its system disks as bare HFS volumes. QEMU mac99's OpenBIOS finds the
blessed System Folder only inside a partitioned disk, and the Mac OS ROM then needs an ATA
driver partition (without one it shows the flashing "?" disk). Infinite Mac ships a device
header holding a partition map plus Apple's driver partitions
(src/Data/"Device Image Header (All Drivers).hda", 1824 blocks: map, Apple_Driver43,
Apple_Driver_ATA, FireWire, IOKit, patches, then one Apple_HFS entry). We copy that header,
resize its Apple_HFS entry to the volume and append the volume.
Layout facts: Apple "Inside Macintosh: Devices", SCSI Manager chapter, partition map.

  apm.py HEADER.hda wrap VOLUME.hfs OUT.img   partitioned copy of a volume
  apm.py HEADER.hda blank SIZE_MB OUT.img     empty HFS partition (then: hformat -l NAME OUT.img 0)
"""

import struct
import sys
from pathlib import Path

BLOCK = 512


def patched_header(header: bytes, volume_blocks: int) -> bytes:
    """The header with the disk size and the Apple_HFS entry resized to ``volume_blocks``."""
    data = bytearray(header)
    if data[:2] != b"ER" or len(data) % BLOCK:
        raise SystemExit("header: no driver descriptor block")
    entries = struct.unpack(">I", data[BLOCK + 4 : BLOCK + 8])[0]
    for index in range(1, entries + 1):
        entry = index * BLOCK
        if data[entry : entry + 2] != b"PM":
            raise SystemExit(f"header: entry {index} is not a partition map entry")
        kind = data[entry + 48 : entry + 80].split(b"\0")[0]
        start = struct.unpack(">I", data[entry + 8 : entry + 12])[0]
        if kind == b"Apple_HFS":
            if start * BLOCK != len(data):
                raise SystemExit("header: Apple_HFS does not start right after the header")
            struct.pack_into(">I", data, entry + 12, volume_blocks)
            struct.pack_into(">I", data, entry + 84, volume_blocks)
            struct.pack_into(">I", data, 4, start + volume_blocks)
            return bytes(data)
    raise SystemExit("header: no Apple_HFS entry")


def write_image(header: bytes, out: Path, volume_blocks: int, volume: Path | None) -> None:
    """Write header + volume (or an empty partition of ``volume_blocks``)."""
    head = patched_header(header, volume_blocks)
    with out.open("wb") as image:
        image.truncate(len(head) + volume_blocks * BLOCK)
        image.write(head)
        if volume is None:
            return
        with volume.open("rb") as source:
            for chunk in iter(lambda: source.read(1 << 20), b""):
                image.write(chunk)


def main() -> None:
    """Entry point."""
    args = sys.argv[1:]
    if len(args) != 4 or args[1] not in ("wrap", "blank"):
        raise SystemExit(__doc__)
    header = Path(args[0]).read_bytes()
    if args[1] == "wrap":
        volume = Path(args[2])
        write_image(header, Path(args[3]), volume.stat().st_size // BLOCK, volume)
    else:
        write_image(header, Path(args[3]), int(args[2]) * (1 << 20) // BLOCK, None)


if __name__ == "__main__":
    main()
