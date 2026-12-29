#!/usr/bin/env python3
"""Runs every `cwk` command on every file of a folder and reports counts only.

For private test files (never in git): the per-file log, which names files, goes to
--log outside the repository; stdout shows totals, so it can be pasted anywhere.

    tools/survey/survey.py --cwk target/release/cwk --log ~/survey.jsonl DIR
"""

import argparse
import json
import os
import re
import subprocess
import tempfile
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

COMMANDS = ("info", "text", "json", "table", "images", "pdf")
TIMEOUT_SECONDS = 60


def run(cwk: str, command: str, path: Path, scratch: Path) -> dict:
    """One command on one file: exit code, seconds, panic flag, output size."""
    args = [cwk, command]
    if command == "images":
        args += ["--out", str(scratch / "images")]
    if command == "pdf":
        args += ["--out", str(scratch / "out.pdf")]
    if command == "table":
        args += ["--out", str(scratch / "tables")]
    started = time.monotonic()
    try:
        done = subprocess.run([*args, str(path)], capture_output=True, timeout=TIMEOUT_SECONDS, check=False)
    except subprocess.TimeoutExpired:
        return {"code": "timeout", "seconds": TIMEOUT_SECONDS}
    stderr = done.stderr.decode("utf-8", "replace")
    return {
        "code": done.returncode,
        "seconds": round(time.monotonic() - started, 3),
        "panic": "panicked at" in stderr,
        "stdout_bytes": len(done.stdout),
        "stdout": done.stdout.decode("utf-8", "replace") if command in ("info", "pdf") else "",
        "stderr": stderr[:300],
    }


def survey_file(cwk: str, path: Path) -> dict:
    with tempfile.TemporaryDirectory() as scratch:
        results = {command: run(cwk, command, path, Path(scratch)) for command in COMMANDS}
    info = results["info"].pop("stdout", "")
    pdf = results["pdf"].pop("stdout", "")
    for result in results.values():
        result.pop("stdout", None)
    pages = re.search(r"\((\d+) pages?", pdf)
    return {
        "path": str(path),
        "size": path.stat().st_size,
        "generation": field(info, "generation"),
        "kind": field(info, "kind"),
        "pdf_pages": int(pages.group(1)) if pages else None,
        "results": results,
    }


def field(info: str, name: str) -> str:
    match = re.search(rf"^{name}: (\S+)", info, re.M)
    return match.group(1) if match else "-"


def summarise(records: list[dict]) -> str:
    lines = [f"files: {len(records)}"]
    lines.append("generations: " + format_counter(Counter(r["generation"] for r in records)))
    lines.append("kinds: " + format_counter(Counter(r["kind"] for r in records)))
    for command in COMMANDS:
        codes = Counter(str(r["results"][command]["code"]) for r in records)
        panics = sum(r["results"][command].get("panic", False) for r in records)
        slowest = max(r["results"][command]["seconds"] for r in records)
        lines.append(f"{command}: exit {format_counter(codes)}; panics {panics}; slowest {slowest:.2f}s")
    pages = [r["pdf_pages"] for r in records if r["pdf_pages"]]
    lines.append(f"pdf pages: {sum(pages)} in {len(pages)} files")
    empty = sum(r["results"]["text"]["stdout_bytes"] <= 1 for r in records)
    lines.append(f"empty text: {empty}")
    return "\n".join(lines)


def format_counter(counter: Counter) -> str:
    return ", ".join(f"{key} {count}" for key, count in counter.most_common())


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--cwk", default="target/release/cwk")
    parser.add_argument("--log", type=Path, required=True, help="per-file JSON lines (keep outside git)")
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    options = parser.parse_args()
    files = sorted(p for p in options.folder.rglob("*") if p.is_file() and not p.name.startswith("._"))
    with ThreadPoolExecutor(options.jobs) as pool:
        records = list(pool.map(lambda path: survey_file(options.cwk, path), files))
    with options.log.open("w", encoding="utf-8") as log:
        for record in records:
            log.write(json.dumps(record, ensure_ascii=False) + "\n")
    print(summarise(records))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
