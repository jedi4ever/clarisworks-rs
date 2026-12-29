#!/usr/bin/env python3
"""Write libmwaw's CSV output for every spreadsheet and database to corpus/oracle-csv/.

Usage: tools/corpus/make_csv_oracle.py [corpus-dir]
Runs `mwaw2csv` from the full-debug libmwaw build (scripts/build-libmwaw-debug.sh)
on every corpus file whose header says spreadsheet (kind 2) or database (kind 3),
and keeps its standard output as corpus/oracle-csv/<source>/<file>.csv. Files
libmwaw cannot convert get no CSV. Note: libmwaw writes a `Col1,...,ColN` header
line instead of database field names.
"""

import subprocess
import sys
from pathlib import Path

DEBUG_BUILD = Path("vendor-build/libmwaw-debug")
TOOL = DEBUG_BUILD / "src/conv/csv/.libs/mwaw2csv"
LIBRARY_PATH = DEBUG_BUILD / "src/lib/.libs"

# Offset of the document-kind byte per generation byte (docs/format/header.md).
KIND_OFFSET = {1: 242, 2: 248, 3: 248, 4: 256, 5: 268, 6: 278}
TABLE_KINDS = {2, 3}


def is_table_document(path: Path) -> bool:
    head = path.read_bytes()[:300]
    if head[4:8] != b"BOBO" or not head:
        return False
    offset = KIND_OFFSET.get(head[0])
    return offset is not None and len(head) > offset and head[offset] in TABLE_KINDS


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    if not TOOL.exists():
        print("full-debug libmwaw missing: run scripts/build-libmwaw-debug.sh", file=sys.stderr)
        return 1
    written = failed = 0
    env = {"LD_LIBRARY_PATH": str(LIBRARY_PATH.resolve())}
    for path in sorted(p for p in (root / "files").rglob("*") if p.is_file()):
        if not is_table_document(path):
            continue
        relative = path.relative_to(root / "files")
        target = root / "oracle-csv" / relative.parent / (relative.name + ".csv")
        result = subprocess.run(
            [str(TOOL.resolve()), str(path.resolve())], check=False, env=env, capture_output=True, timeout=60
        )
        target.parent.mkdir(parents=True, exist_ok=True)
        if result.returncode == 0 and result.stdout:
            target.write_bytes(result.stdout)
            written += 1
        else:
            target.unlink(missing_ok=True)
            failed += 1
    print(f"csv oracle: {written} written, {failed} not convertible by libmwaw")
    return 0


if __name__ == "__main__":
    sys.exit(main())
