#!/usr/bin/env python3
"""Explains picture mismatches with libmwaw (research helper).

Usage: tools/research/picture_mismatch.py <source/file> [corpus-dir]
For every picture libmwaw dumped but we did not find, prints where its bytes
sit in the file and the bytes just before it (length words, SNAP wrapper).
"""

import json
import subprocess
import sys
from pathlib import Path


def main() -> int:
    name = sys.argv[1]
    root = Path(sys.argv[2] if len(sys.argv) > 2 else "corpus")
    source = (root / "files" / name).read_bytes()
    out = subprocess.run(["target/debug/cwk", "json", str(root / "files" / name)], check=False, capture_output=True)
    ours = {p["offset"] for p in json.loads(out.stdout)["pictures"]} if out.stdout else set()
    print(f"we found pictures at offsets {sorted(ours)}")
    for picture in sorted((root / "oracle-images" / name).glob("*")):
        data = picture.read_bytes()
        at = source.find(data)
        status = "found by us" if at in ours else "MISSED"
        print(f"{picture.name}: {len(data)} bytes at {at} ({status})")
        if at >= 0 and at not in ours:
            print(f"  before: {source[max(0, at - 12) : at].hex(' ')}")
            print(f"  head:   {data[:16].hex(' ')}   tail: {data[-4:].hex(' ')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
