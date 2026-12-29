#!/usr/bin/env python3
"""Saves the pictures libmwaw's full-debug build dumps, as an image oracle.

Usage: tools/corpus/make_image_oracle.py [corpus-dir]
Writes corpus/oracle-images/<source>/<file>/<name> for every picture that
`mwaw2raw` (scripts/build-libmwaw-debug.sh) extracts: SNAP previews
(`SNAP<n>.pct`) and embedded pictures (`PICT-<n>`).
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

DEBUG_BUILD = Path("vendor-build/libmwaw-debug")
TOOL = DEBUG_BUILD / "src/conv/raw/.libs/mwaw2raw"
LIBRARY_PATH = DEBUG_BUILD / "src/lib/.libs"


def is_picture(name: str) -> bool:
    return name.startswith(("SNAP", "PICT-"))


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    if not TOOL.exists():
        print("full-debug libmwaw missing: run scripts/build-libmwaw-debug.sh", file=sys.stderr)
        return 1
    count = 0
    for path in sorted(p for p in (root / "files").rglob("*") if p.is_file()):
        target = root / "oracle-images" / path.relative_to(root / "files")
        shutil.rmtree(target, ignore_errors=True)
        with tempfile.TemporaryDirectory() as workdir:
            env = {"LD_LIBRARY_PATH": str(LIBRARY_PATH.resolve())}
            subprocess.run(
                [str(TOOL.resolve()), str(path.resolve())], check=False, cwd=workdir, env=env, capture_output=True
            )
            for picture in sorted(p for p in Path(workdir).iterdir() if is_picture(p.name)):
                target.mkdir(parents=True, exist_ok=True)
                shutil.copy(picture, target / picture.name)
                count += 1
    print(f"image oracle: {count} pictures")
    return 0


if __name__ == "__main__":
    sys.exit(main())
