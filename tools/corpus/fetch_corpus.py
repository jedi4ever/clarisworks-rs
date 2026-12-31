#!/usr/bin/env python3
"""Download the public ClarisWorks sample files into corpus/files/.

The files are third-party (see docs/learnings/corpus.md), so they are
fetched on demand and never committed. Only the standard library is used.
"""

import hashlib
import io
import subprocess
import sys
import urllib.parse
import urllib.request
import zipfile
from collections.abc import Callable
from pathlib import Path

import binhex4
from corpus_sources import (
    DEXVERT_DIRS,
    DEXVERT_ROOT,
    INFINITE_MAC_ZIP,
    LIBREOFFICE_FILES,
    LIBREOFFICE_ROOT,
    TEACURRAN_REPO,
)

USER_AGENT = {"User-Agent": "clarisworks-rs corpus fetcher"}


def fetch(url: str) -> bytes:
    with urllib.request.urlopen(urllib.request.Request(url, headers=USER_AGENT)) as response:
        return response.read()


def is_clarisworks(data: bytes) -> bool:
    return len(data) > 8 and data[4:8] == b"BOBO"


def is_library(data: bytes) -> bool:
    """A ClarisWorks 5 clip-art library (`CWLi`): kept apart in corpus/libraries/."""
    return len(data) > 8 and data[4:8] == b"CWLi"


def safe_name(name: str) -> str:
    return name.replace("/", "__").replace("*", "_")


def fetch_teacurran(target: Path) -> int:
    checkout = target.parent.parent / "_teacurran"
    if not checkout.exists():
        subprocess.run(["git", "clone", "-q", "--depth", "1", TEACURRAN_REPO, str(checkout)], check=True)
    count = 0
    for path in sorted((checkout / "test_files").glob("*.cwk")):
        (target / path.name).write_bytes(path.read_bytes())
        count += 1
    return count


def fetch_dexvert(target: Path) -> int:
    count = 0
    for directory in DEXVERT_DIRS:
        listing = fetch(f"{DEXVERT_ROOT}/{directory}/").decode("utf-8", "replace")
        for href in listing.split('href="')[1:]:
            name = href.split('"', 1)[0]
            if name.startswith(("?", "/", "..")):
                continue
            data = fetch(f"{DEXVERT_ROOT}/{directory}/{name}")
            if is_clarisworks(data):
                (target / safe_name(urllib.parse.unquote(name))).write_bytes(data)
                count += 1
    return count


def fetch_infinite_mac(target: Path) -> int:
    archive = zipfile.ZipFile(io.BytesIO(fetch(INFINITE_MAC_ZIP)))
    libraries = target.parent.parent / "libraries" / "infinite-mac"
    libraries.mkdir(parents=True, exist_ok=True)
    count = kept = 0
    for info in archive.infolist():
        if info.is_dir() or "/.finf/" in f"/{info.filename}" or "/.rsrc/" in f"/{info.filename}":
            continue
        data = archive.read(info)
        if is_clarisworks(data):
            (target / safe_name(info.filename)).write_bytes(data)
            count += 1
        elif is_library(data):
            (libraries / safe_name(info.filename)).write_bytes(data)
            kept += 1
    print(f"infinite-mac libraries: {kept} files in {libraries}")
    return count


def download_libreoffice(path: str) -> bytes:
    kind, name = path.split("/", 1)
    return fetch(f"{LIBREOFFICE_ROOT}/{kind}/libmwaw/pass/{name}")


def fetch_libreoffice(
    target: Path,
    files: list[tuple[str, str]] = LIBREOFFICE_FILES,
    download: Callable[[str], bytes] = download_libreoffice,
) -> int:
    """Pinned files (`<kind>/<name>`, sha256 as published); BinHex lands as its data fork."""
    count = 0
    for path, sha256 in files:
        kind, name = path.split("/", 1)
        data = download(path)
        if hashlib.sha256(data).hexdigest() != sha256:
            raise ValueError(f"libreoffice {path}: sha256 differs from the pinned one")
        if binhex4.is_binhex(data):
            data = binhex4.data_fork(data)[2]
            name = name.removesuffix(".hqx")
        if is_clarisworks(data):
            (target / f"{kind}__{name}").write_bytes(data)
            count += 1
    return count


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus")
    sources = {
        "teacurran": fetch_teacurran,
        "dexvert": fetch_dexvert,
        "infinite-mac": fetch_infinite_mac,
        "libreoffice": fetch_libreoffice,
    }
    for name, fetcher in sources.items():
        target = root / "files" / name
        target.mkdir(parents=True, exist_ok=True)
        print(f"{name}: {fetcher(target)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
