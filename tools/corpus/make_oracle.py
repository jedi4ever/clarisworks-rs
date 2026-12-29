#!/usr/bin/env python3
"""Write libmwaw's text output for every corpus file to corpus/oracle/.

libmwaw (`mwaw2text`, Debian package libmwaw-tools) is the reference
implementation; the differential test compares our output against it.
"""

import shutil
import subprocess
import sys
from pathlib import Path


def oracle_path(root: Path, file: Path) -> Path:
    relative = file.relative_to(root / "files")
    return root / "oracle" / relative.parent / (relative.name + ".txt")


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    tool = shutil.which("mwaw2text")
    if tool is None:
        print("mwaw2text not found: install libmwaw-tools", file=sys.stderr)
        return 1
    written = failed = 0
    for file in sorted(p for p in (root / "files").rglob("*") if p.is_file()):
        result = subprocess.run([tool, str(file)], check=False, capture_output=True, timeout=60)
        target = oracle_path(root, file)
        target.parent.mkdir(parents=True, exist_ok=True)
        if result.returncode == 0:
            target.write_bytes(result.stdout)
            written += 1
        else:
            target.unlink(missing_ok=True)
            failed += 1
    print(f"oracle: {written} written, {failed} not convertible by libmwaw")
    return 0


if __name__ == "__main__":
    sys.exit(main())
