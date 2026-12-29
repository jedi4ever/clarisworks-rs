#!/usr/bin/env python3
"""Shows where `cwk text` first diverges from libmwaw for one file.

Usage: tools/research/first_divergence.py <corpus-file> [corpus-dir]
"""

import subprocess
import sys
from pathlib import Path


def normalise(text: str) -> str:
    return " ".join(text.split())


def main() -> int:
    path = Path(sys.argv[1])
    root = Path(sys.argv[2] if len(sys.argv) > 2 else "corpus")
    oracle = root / "oracle" / path.relative_to(root / "files").parent / (path.name + ".txt")
    ours = normalise(
        subprocess.run(["target/debug/cwk", "text", str(path)], check=False, capture_output=True, text=True).stdout
    )
    theirs = normalise(oracle.read_text(encoding="utf-8", errors="replace"))
    at = next((i for i, (a, b) in enumerate(zip(ours, theirs, strict=False)) if a != b), min(len(ours), len(theirs)))
    print(f"ours {len(ours)} chars, libmwaw {len(theirs)} chars, first difference at {at}")
    print(f"  ours:    {ours[max(0, at - 60) : at + 80]!r}")
    print(f"  libmwaw: {theirs[max(0, at - 60) : at + 80]!r}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
