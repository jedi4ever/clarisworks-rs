#!/usr/bin/env python3
"""Download a prebuilt Infinite Mac system disk and reassemble it as a raw image.

Infinite Mac (https://infinitemac.org, source github.com/mihaip/infinite-mac) serves each
disk image as 256 KiB chunks named by their BLAKE2b digest (16 bytes, salt b"raw", see the
project's scripts/import-disks.py). The chunk list is in a JavaScript module of the site's
build (e.g. ``Mac OS 9.2.2 HD.dsk-<hash>.js``), which the main bundle imports. Every chunk is
verified against its name, so the result is byte-identical to the published disk.

Usage: fetch_infinite_mac_disk.py "Mac OS 9.2.2 HD" OUT.dsk
"""

import concurrent.futures
import hashlib
import re
import sys
import urllib.parse
import urllib.request
from pathlib import Path

SITE = "https://infinitemac.org"
CHUNK_SALT = b"raw"
USER_AGENT = "clarisworks-rs-emulator-fetch/1"


def fetch(url: str) -> bytes:
    """Return the body of ``url`` (raises on HTTP errors)."""
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def find_spec_module(disk_name: str) -> str:
    """Find the URL of the JS module that lists the chunks of ``disk_name``."""
    index = fetch(SITE + "/").decode("utf-8", "replace")
    pattern = r"\./" + re.escape(disk_name) + r"\.dsk-[A-Za-z0-9_-]+\.js"
    for script in sorted(set(re.findall(r"/assets/[^\"']+\.js", index))):
        body = fetch(SITE + script).decode("utf-8", "replace")
        match = re.search(pattern, body)
        if match:
            folder = script.rsplit("/", 1)[0]
            return SITE + folder + "/" + urllib.parse.quote(match.group(0)[2:])
    raise SystemExit(f"no spec module for {disk_name!r} on {SITE}")


def parse_spec(module: str) -> tuple[int, int, list[str]]:
    """Return (total size, chunk size, chunk names) from a spec module."""
    total = re.search(r"t=([0-9.e+]+),n=`", module)
    names = re.search(r"n=`([0-9a-f.]*)`", module)
    size = re.search(r"r=(\d+),i=\{", module)
    if not (total and names and size):
        raise SystemExit("spec module layout not recognised")
    return int(float(total.group(1))), int(size.group(1)), names.group(1).split(".")


def chunk_name(data: bytes) -> str:
    """The Infinite Mac name of a chunk: BLAKE2b-128 with salt b"raw"."""
    return hashlib.blake2b(data, digest_size=16, salt=CHUNK_SALT).hexdigest()


def fetch_chunk(name: str) -> bytes:
    """Download one chunk and check it against its name (3 tries)."""
    for _attempt in range(3):
        data = fetch(f"{SITE}/Disk/{name}.chunk")
        if chunk_name(data) == name:
            return data
    raise SystemExit(f"chunk {name} failed verification")


def assemble(total: int, chunk_size: int, names: list[str], out: Path) -> None:
    """Write the image: chunks in order, empty names are zero chunks (left sparse)."""
    unique = sorted({n for n in names if n})
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        blobs = dict(zip(unique, pool.map(fetch_chunk, unique), strict=True))
    with out.open("wb") as image:
        image.truncate(total)
        for index, name in enumerate(names):
            if name:
                image.seek(index * chunk_size)
                image.write(blobs[name])


def sha256_of(path: Path) -> str:
    """SHA-256 of a file, streamed."""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    disk_name, out = sys.argv[1], Path(sys.argv[2])
    spec_url = find_spec_module(disk_name)
    total, chunk_size, names = parse_spec(fetch(spec_url).decode("utf-8", "replace"))
    print(f"spec {spec_url}: {total} bytes, {len(names)} chunks")
    assemble(total, chunk_size, names, out)
    print(f"{out} {out.stat().st_size} bytes sha256 {sha256_of(out)}")


if __name__ == "__main__":
    main()
