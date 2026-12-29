#!/usr/bin/env python3
"""Write libmwaw's page layout for every corpus file to corpus/oracle-pages/.

Usage: tools/corpus/make_page_oracle.py [corpus-dir]
Runs `mwaw2raw` (Debian package libmwaw-tools) and keeps the first
`openPageSpan` call as one line: page width, height, margins top, left,
bottom, right, in points. No line when libmwaw opens no page span.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

FIELDS = (
    "fo:page-width",
    "fo:page-height",
    "fo:margin-top",
    "fo:margin-left",
    "fo:margin-bottom",
    "fo:margin-right",
)


def page_line(raw: str) -> str:
    """The six page values in points, or "" when there is no page span."""
    match = re.search(r"openPageSpan\(([^)]*)\)", raw)
    if not match:
        return ""
    values = dict(item.split(": ", 1) for item in match.group(1).split(", ") if ": " in item)
    if not all(field in values for field in FIELDS):
        return ""
    points = [float(values[field].removesuffix("in")) * 72 for field in FIELDS]
    return " ".join(f"{p:.2f}" for p in points) + "\n"


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    tool = shutil.which("mwaw2raw")
    if tool is None:
        print("mwaw2raw not found: install libmwaw-tools", file=sys.stderr)
        return 1
    written = 0
    for file in sorted(p for p in (root / "files").rglob("*") if p.is_file()):
        result = subprocess.run([tool, str(file)], check=False, capture_output=True, timeout=60)
        target = root / "oracle-pages" / file.relative_to(root / "files")
        target = target.with_name(target.name + ".txt")
        target.parent.mkdir(parents=True, exist_ok=True)
        line = page_line(result.stdout.decode("utf-8", "replace"))
        target.write_text(line)
        written += bool(line)
    print(f"page oracle: {written} files with a page span")
    return 0


if __name__ == "__main__":
    sys.exit(main())
