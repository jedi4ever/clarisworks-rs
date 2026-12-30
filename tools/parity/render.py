#!/usr/bin/env python3
"""Stage 1 of the writer-parity check: our PDF, HTML and SVG renders of every document.

For each file under CORPUS: WORK/<id>/ours.pdf, ours.html, svg/<stem>-page-<n>.svg and, with
--census, census.json (writer_census's feature counts). Ids come from --manifest (the
emulator goldens' manifest.jsonl: id + source relative to CORPUS), else n0001, n0002, ... in
sorted path order. WORK/docs.jsonl lists id and status; the source path only with --public
(private documents are reported by id only).

Usage: render.py --cwk BIN [--census BIN] [--manifest FILE] [--public] [--jobs N]
                 [--limit N] [--only IDS] --work DIR CORPUS
"""

import argparse
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TIMEOUT = 180
NOW = "2001-01-01T00:00:00"


def documents(corpus: Path, manifest: Path | None) -> list[tuple[str, Path]]:
    """(id, path) of every document, in a stable order."""
    files = sorted(p for p in corpus.rglob("*") if p.is_file() and not p.name.startswith("."))
    known: dict[str, str] = {}
    if manifest:
        for line in manifest.read_text(encoding="utf-8").splitlines():
            entry = json.loads(line)
            known[entry["source"]] = entry["id"]
    out = []
    for number, path in enumerate(files, 1):
        source = path.relative_to(corpus).as_posix()
        out.append((known.get(source, f"n{number:04d}"), path))
    return out


def run(command: list[str], folder: Path) -> bool:
    env = dict(os.environ, CWK_NOW=NOW)
    try:
        result = subprocess.run(command, cwd=folder, env=env, capture_output=True, timeout=TIMEOUT, check=False)
    except subprocess.TimeoutExpired:
        return False
    return result.returncode == 0


def render(args: argparse.Namespace, doc_id: str, path: Path) -> dict:
    folder = args.work / doc_id
    (folder / "svg").mkdir(parents=True, exist_ok=True)
    cwk, src = str(args.cwk), str(path)
    status = {
        "pdf": run([cwk, "pdf", "--out", str(folder / "ours.pdf"), src], folder),
        "html": run([cwk, "html", "--out", str(folder / "ours.html"), src], folder),
        "svg": run([cwk, "svg", "--out", str(folder / "svg"), src], folder),
    }
    if args.census:
        result = subprocess.run([str(args.census), src], capture_output=True, timeout=TIMEOUT, check=False, text=True)
        line = result.stdout.strip() or '{"error": "no output"}'
        (folder / "census.json").write_text(line + "\n", encoding="utf-8")
    entry = {"id": doc_id, **status}
    if args.public:
        entry["source"] = path.relative_to(args.corpus).as_posix()
    return entry


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--cwk", type=Path, required=True)
    parser.add_argument("--census", type=Path)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--public", action="store_true")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--limit", type=int, default=0)
    parser.add_argument("--only", help="comma-separated ids")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("corpus", type=Path)
    args = parser.parse_args()
    args.cwk, args.corpus = args.cwk.resolve(), args.corpus.resolve()
    args.census = args.census.resolve() if args.census else None
    args.work.mkdir(parents=True, exist_ok=True)
    os.chmod(args.work, 0o700)
    docs = documents(args.corpus, args.manifest)
    if args.only:
        wanted = set(args.only.split(","))
        docs = [d for d in docs if d[0] in wanted]
    if args.limit:
        docs = docs[: args.limit]
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        entries = list(pool.map(lambda d: render(args, *d), docs))
    with (args.work / "docs.jsonl").open("w", encoding="utf-8") as out:
        for entry in entries:
            out.write(json.dumps(entry) + "\n")
    failed = sum(1 for e in entries if not (e["pdf"] and e["html"]))
    print(f"rendered {len(entries)} documents ({failed} without a PDF or HTML)")


if __name__ == "__main__":
    main()
