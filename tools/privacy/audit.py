#!/usr/bin/env python3
"""Privacy audit: does anything in the repository contain private document names or text?

Run it on the machine that holds the private set, never copy the set elsewhere:

    git bundle create repo.bundle --all      # on the dev box; copy it over
    git clone --mirror repo.bundle repo.git
    python3 tools/privacy/audit.py repo.git [EXTRA_DIR] \
        --set ~/cwk-test/flat/files/private --mapping ~/cwk-test/flat/mapping.json \
        --cwk ~/cwk-test/clarisworks-rs/target/release/cwk

It checks every blob in the history of every ref (and the files in EXTRA_DIR, for
uncommitted work) for: byte-identical copies of a private file; files that look like
ClarisWorks documents; 48-character runs of a private document's text; private file
name stems (6+ chars) and folder names (5+ chars). It prints counts and repository
locations only, never the private names or text.
"""

import argparse
import bisect
import hashlib
import json
import re
import subprocess
import unicodedata
from pathlib import Path

WIN, STEP = 48, 16


def norm(text: str) -> str:
    """Case- and space-insensitive form used on both sides."""
    return re.sub(r"\s+", " ", unicodedata.normalize("NFKC", text).lower())


def private_names(mapping: Path) -> tuple[set[str], set[str]]:
    """File name stems and folder names of the private set."""
    stems, parts = set(), set()
    for name in json.loads(mapping.read_text()).values():
        path = Path(name)
        stem = norm(path.stem).strip()
        if len(stem) >= 6:
            stems.add(stem)
        for raw in path.parts[:-1]:
            part = norm(raw).strip()
            if len(part) >= 5:
                parts.add(part)
    return stems, parts


def private_windows(docs: list[Path], cwk: Path) -> set[int]:
    """Hashes of text windows (every STEP chars) of each private document's text."""
    index: set[int] = set()
    for doc in docs:
        out = subprocess.run([str(cwk), "text", str(doc)], capture_output=True, timeout=120, check=False)
        text = norm(out.stdout.decode("utf-8", "replace"))
        for i in range(0, max(len(text) - WIN, 0) + 1, STEP):
            window = text[i : i + WIN]
            if sum(c.isalpha() for c in window) >= 30:
                index.add(hash(window))
    return index


def repo_blobs(repo: Path):
    """Every blob reachable from any ref, with the first path it was seen at."""
    lines = subprocess.run(
        ["git", "-C", str(repo), "rev-list", "--all", "--objects"], capture_output=True, text=True, check=True
    ).stdout.splitlines()
    seen: dict[str, str] = {}
    for line in lines:
        sha, _, path = line.partition(" ")
        if path and sha not in seen:
            seen[sha] = path
    for sha, path in seen.items():
        git = ["git", "-C", str(repo), "cat-file"]
        if subprocess.run([*git, "-t", sha], capture_output=True, text=True, check=False).stdout.strip() == "blob":
            yield f"history:{path}", subprocess.run([*git, "blob", sha], capture_output=True, check=False).stdout


def extra_files(extra: Path | None):
    """Files of a working tree (uncommitted work), skipping build output."""
    if extra is None:
        return
    for f in extra.rglob("*"):
        if f.is_file() and "target" not in f.parts and ".git" not in f.parts:
            yield f"worktree:{f.relative_to(extra)}", f.read_bytes()


def normalised_lines(data: bytes) -> tuple[str, list[int]]:
    """Normalised text and the offset where each original line starts."""
    starts, pieces, pos = [], [], 0
    for line in data.decode("utf-8", "replace").split("\n"):
        piece = norm(line).strip() + " "
        starts.append(pos)
        pieces.append(piece)
        pos += len(piece)
    return "".join(pieces), starts


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("repo", type=Path)
    ap.add_argument("extra", type=Path, nargs="?")
    ap.add_argument("--set", type=Path, required=True, help="folder of private .cwk files")
    ap.add_argument("--mapping", type=Path, required=True, help="number to original name JSON")
    ap.add_argument("--cwk", type=Path, required=True, help="cwk binary")
    args = ap.parse_args()

    docs = sorted(args.set.glob("*.cwk"))
    stems, parts = private_names(args.mapping)
    index = private_windows(docs, args.cwk)
    hashes = {hashlib.sha256(d.read_bytes()).hexdigest() for d in docs}
    print(f"private: {len(docs)} docs, {len(stems)} name stems, {len(parts)} folder names, {len(index)} text windows")
    total = texts = 0
    for where, data in [*repo_blobs(args.repo), *extra_files(args.extra)]:
        total += 1
        if hashlib.sha256(data).hexdigest() in hashes:
            print(f"PRIVATE FILE COPY: {where}")
        if b"\0" in data[:8192] or len(data) > 20_000_000:
            if data[4:8] == b"BOBO":
                print(f"ClarisWorks-like file: {where} ({len(data)} bytes)")
            continue
        texts += 1
        text, starts = normalised_lines(data)
        offsets = [i for i in range(len(text) - WIN + 1) if hash(text[i : i + WIN]) in index]
        stem_hits = sum(1 for s in stems if s in text)
        part_hits = sum(1 for p in parts if re.search(r"\b" + re.escape(p) + r"\b", text))
        if offsets or stem_hits or part_hits:
            lines = sorted({bisect.bisect_right(starts, o) for o in offsets})[:5]
            print(
                f"HIT {where}: text-windows={len(offsets)} lines={lines} "
                f"name-stems={stem_hits} folder-words={part_hits}"
            )
    print(f"scanned {total} blobs/files ({texts} text)")


if __name__ == "__main__":
    main()
