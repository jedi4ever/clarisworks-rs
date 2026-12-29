#!/usr/bin/env python3
"""Tries text-frame orderings against libmwaw's output (research helper).

Usage: tools/research/frame_order.py [corpus-dir]
Needs `cargo build -p cwk-cli` first. Prints how many word-processing
files each ordering of frame positions reproduces exactly.
"""

import json
import subprocess
import sys
from pathlib import Path

CWK = "target/debug/cwk"

ORDERINGS = {
    "main": ["Main"],
    "frames+main": ["Frame", "Main"],
    "header+frames+main": ["Header", "Frame", "Main"],
    "header+footer+frames+main": ["Header", "Footer", "Frame", "Main"],
    "header+frames+main+footer": ["Header", "Frame", "Main", "Footer"],
}


def normalise(text: str) -> str:
    return " ".join(text.split())


def render(raw: list[int]) -> str:
    data = bytes(raw)
    data = data[:-1] if data.endswith(b"\r") else data
    text = data.decode("mac_roman")
    return "".join("\n" if c == "\r" else c for c in text if c in "\t\n\r" or ord(c) >= 32)


def ordered_text(frames: list[dict], positions: list[str]) -> str:
    chosen = [f for p in positions for f in frames if f["position"] == p]
    return normalise("\n".join(render(f["text"]) for f in chosen))


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    scores = {name: 0 for name in ORDERINGS}
    misses: dict[str, list[str]] = {name: [] for name in ORDERINGS}
    total = 0
    for path in sorted(p for p in (root / "files").rglob("*") if p.is_file()):
        oracle = root / "oracle" / path.relative_to(root / "files").parent / (path.name + ".txt")
        if not oracle.exists():
            continue
        out = subprocess.run([CWK, "json", str(path)], check=False, capture_output=True).stdout
        doc = json.loads(out) if out else None
        if not doc or doc["header"]["kind"] != "WordProcessing":
            continue
        total += 1
        expected = normalise(oracle.read_text(encoding="utf-8", errors="replace"))
        for name, positions in ORDERINGS.items():
            if ordered_text(doc["text_frames"], positions) == expected:
                scores[name] += 1
            else:
                misses[name].append(path.name)
    print(f"{total} word-processing files")
    for name, score in scores.items():
        print(f"  {score:4d}  {name}")
    best = max(scores, key=lambda name: scores[name])
    print(f"misses for {best}: {misses[best][:30]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
