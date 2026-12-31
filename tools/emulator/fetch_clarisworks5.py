#!/usr/bin/env python3
"""Fetch ClarisWorks 5.0 for the emulator: the application from Infinite Mac's public
`ClarisWorks.zip` (the same archive `make corpus` reads), pinned by SHA-256, written as a
MacBinary II file (`macbinary.py`) that `make_docs.sh` copies onto the Work disk with its
resource fork. Only QEMU runs it; nothing is executed on Linux and nothing goes in git.

Usage: fetch_clarisworks5.py CACHE_DIR   (writes CACHE_DIR/ClarisWorks.bin)"""

import hashlib
import io
import sys
import urllib.request
import zipfile
from pathlib import Path

from macbinary import macbinary

ZIP_URL = "https://raw.githubusercontent.com/mihaip/infinite-mac/main/Library/Productivity/ClarisWorks.zip"
ZIP_SHA256 = "411a94dba7b20c69f58d35f05940118e790cf5618088da03b55d91ae6475eb28"
APP = "ClarisWorks"


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    archive_path = cache / "ClarisWorks.zip"
    if not archive_path.exists():
        request = urllib.request.Request(ZIP_URL, headers={"User-Agent": "clarisworks-rs emulator"})
        with urllib.request.urlopen(request) as response:
            archive_path.write_bytes(response.read())
    data = archive_path.read_bytes()
    if hashlib.sha256(data).hexdigest() != ZIP_SHA256:
        print(f"checksum mismatch for {archive_path} (upstream changed?)", file=sys.stderr)
        return 1
    archive = zipfile.ZipFile(io.BytesIO(data))
    app = macbinary(APP, archive.read(APP), archive.read(f".rsrc/{APP}"), archive.read(f".finf/{APP}"))
    (cache / f"{APP}.bin").write_bytes(app)
    print(f"wrote {cache / f'{APP}.bin'} ({len(app)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
