#!/usr/bin/env python3
"""Merge the batch results of print_docs.sh into one manifest and one folder per document.

Reads OUT_DIR/sources.tsv (id, path relative to SRC_DIR) and every OUT_DIR/batches/bNNN/
(first pass) and rNNN/ (second pass, which wins)
(names.tsv: dNNN and absolute path; dNNN.ps; signals.log: "<unix time> /<event>/dNNN").
Writes OUT_DIR/<id>/<id>.ps and OUT_DIR/manifest.jsonl, one line per source file:
  {"id", "source", "status", "pages", "seconds", "bytes"}
status: "printed" (PostScript with at least one page), "failed" (the guest reported a
failure or the file has no page), "not-run" (its batch never reached it).
pages: the number of "%%Page:" comments (Adobe DSC; LaserWriter 8 writes one per page).
seconds: from the guest's "opening" signal to its "printed"/"failed" signal.

Usage: manifest.py SRC_DIR OUT_DIR
"""

import json
import re
import shutil
import sys
from pathlib import Path


def page_count(postscript: bytes) -> int:
    """DSC page comments; LaserWriter 8 ends lines with CR."""
    return len(re.findall(rb"(?:^|[\r\n])%%Page:", postscript))


def signal_times(log: Path) -> dict[str, dict[str, float]]:
    """{doc: {event: first time}} from a batch's signals.log."""
    times: dict[str, dict[str, float]] = {}
    if not log.exists():
        return times
    for line in log.read_text().splitlines():
        stamp, _, path = line.partition(" ")
        parts = path.strip("/").split("/")
        if len(parts) == 2:
            times.setdefault(parts[1], {}).setdefault(parts[0], float(stamp))
    return times


def batch_results(batch: Path) -> dict[str, dict]:
    """{absolute source path: partial manifest record} for one batch."""
    results = {}
    names = batch / "names.tsv"
    times = signal_times(batch / "signals.log")
    for line in names.read_text().splitlines() if names.exists() else []:
        doc, path = line.split("\t", 1)
        events = times.get(doc, {})
        ps = batch / f"{doc}.ps"
        data = ps.read_bytes() if ps.exists() else b""
        pages = page_count(data)
        end = events.get("printed", events.get("failed"))
        start = events.get("opening")
        status = "printed" if pages else ("failed" if events else "not-run")
        results[path] = {
            "status": status,
            "pages": pages,
            "seconds": round(end - start, 1) if start and end else None,
            "bytes": len(data),
            "ps": ps if pages else None,
        }
    return results


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    src, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    results: dict[str, dict] = {}
    for batch in sorted((out / "batches").glob("[br][0-9]*")):
        if batch.is_dir():
            results.update(batch_results(batch))
    counts: dict[str, int] = {}
    with (out / "manifest.jsonl").open("w") as manifest:
        for line in (out / "sources.tsv").read_text().splitlines():
            doc_id, rel = line.split("\t", 1)
            record = results.get(str(src / rel), {"status": "not-run", "pages": 0})
            ps = record.pop("ps", None)
            if ps is not None:
                (out / doc_id).mkdir(exist_ok=True)
                shutil.copyfile(ps, out / doc_id / f"{doc_id}.ps")
            manifest.write(json.dumps({"id": doc_id, "source": rel, **record}) + "\n")
            counts[record["status"]] = counts.get(record["status"], 0) + 1
            counts["pages"] = counts.get("pages", 0) + record.get("pages", 0)
    print("manifest:", ", ".join(f"{key} {value}" for key, value in sorted(counts.items())))


if __name__ == "__main__":
    main()
