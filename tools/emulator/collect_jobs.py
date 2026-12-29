#!/usr/bin/env python3
"""Rename captured LPR jobs after the documents they print.

lpd_receive.py writes job-<id>.ctl (RFC 1179 control file) and job-<id>-<n>.ps per job. The
control file's `J` (job name) or `N` (source name) line carries the AppleWorks window title,
which is the guest file name (dNNN, set by print_docs.sh). Output: OUT_DIR/dNNN.ps (a second
job for the same document becomes dNNN-2.ps); the end marker job (text CWK-DONE) is dropped.

Usage: collect_jobs.py JOBS_DIR OUT_DIR
"""

import re
import shutil
import sys
from pathlib import Path


def job_title(control: str) -> str:
    """The job name from a control file (J line, else N line, else empty)."""
    lines = {line[:1]: line[1:].strip() for line in control.splitlines() if line}
    return lines.get("J") or lines.get("N") or ""


def document_id(title: str) -> str | None:
    """The dNNN id inside a job title such as 'AppleWorks 6 - d003 (WP)'."""
    match = re.search(r"\bd\d{3}\b", title)
    return match.group(0) if match else None


def collect(jobs: Path, out: Path) -> list[str]:
    """Copy each job's PostScript to OUT_DIR under its document id; return report lines."""
    report = []
    for control_path in sorted(jobs.glob("job-*.ctl")):
        title = job_title(control_path.read_text("mac_roman", "replace"))
        for data_path in sorted(jobs.glob(control_path.stem + "-*.ps")):
            data = data_path.read_bytes()
            if b"CWK-DONE" in data:
                report.append(f"end marker {data_path.name}")
                continue
            doc = document_id(title) or data_path.stem
            target, copy = out / f"{doc}.ps", 2
            while target.exists():
                target, copy = out / f"{doc}-{copy}.ps", copy + 1
            shutil.copyfile(data_path, target)
            report.append(f"{target.name}\t{len(data)} bytes\ttitle {title!r}")
    return report


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    report = collect(Path(sys.argv[1]), out)
    (out / "jobs.txt").write_text("\n".join(report) + "\n")
    print("\n".join(report))


if __name__ == "__main__":
    main()
