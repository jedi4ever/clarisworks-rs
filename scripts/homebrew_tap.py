#!/usr/bin/env python3
"""Writes the Homebrew tap's formula and cask for one release (ADR 0058).

    scripts/homebrew_tap.py --tag v0.1.0 --sums dist/SHA256SUMS --out homebrew-tap

fills packaging/homebrew/cwk.rb.tmpl into OUT/Formula/cwk.rb and
clarisworks-viewer.rb.tmpl into OUT/Casks/clarisworks-viewer.rb with the version and the
SHA-256 of each release file, read from the release's SHA256SUMS (as `sha256sum` writes it,
names with or without `./`). A file missing from SHA256SUMS is an error: the tap never points
at an unchecked download. `--only formula` skips the cask (a release without the desktop
app). `--download-url` replaces the GitHub releases address, for tests with local files.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

REPO = "jedi4ever/clarisworks-rs"
RELEASES = f"https://github.com/{REPO}/releases/download"
TEMPLATES = Path(__file__).resolve().parent.parent / "packaging" / "homebrew"
TAG = re.compile(r"^v(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$")
DIGEST = re.compile(r"^[0-9a-f]{64}$")

# Placeholder -> release file name (TAG stands for the tag), per generated file.
FILES = {
    "formula": (
        "cwk.rb.tmpl",
        "Formula/cwk.rb",
        {
            "SHA256_MACOS_UNIVERSAL": "cwk-TAG-macos-universal.tar.gz",
            "SHA256_LINUX_X86_64": "cwk-TAG-linux-x86_64.tar.gz",
            "SHA256_LINUX_AARCH64": "cwk-TAG-linux-aarch64.tar.gz",
        },
    ),
    "cask": (
        "clarisworks-viewer.rb.tmpl",
        "Casks/clarisworks-viewer.rb",
        {"SHA256_DESKTOP_MACOS_DMG": "cwk-desktop-TAG-macos-universal.dmg"},
    ),
}


class TapError(Exception):
    """A release that cannot be described safely: bad tag, missing or bad checksum."""


def parse_sums(text: str) -> dict[str, str]:
    """File name -> lower-case SHA-256 from `sha256sum` output."""
    sums = {}
    for line in text.splitlines():
        parts = line.split(maxsplit=1)
        if len(parts) != 2:
            continue
        digest, name = parts[0].lower(), parts[1].strip()
        name = name.removeprefix("*").removeprefix("./")
        if not DIGEST.match(digest):
            raise TapError(f"SHA256SUMS: not a SHA-256 digest for {name}: {parts[0]}")
        sums[name] = digest
    return sums


def version_of(tag: str) -> str:
    """`v0.1.0` -> `0.1.0`; anything else is refused."""
    match = TAG.match(tag)
    if not match:
        raise TapError(f"not a release tag: {tag!r} (expected vX.Y.Z)")
    return match.group(1)


def fill(template: str, values: dict[str, str]) -> str:
    """Replaces every @NAME@; a placeholder without a value is an error."""
    out = re.sub(r"@([A-Z0-9_]+)@", lambda m: values.get(m.group(1), m.group(0)), template)
    left = sorted(set(re.findall(r"@([A-Z0-9_]+)@", out)))
    if left:
        raise TapError(f"no value for {', '.join(left)}")
    return out


def render(kind: str, tag: str, sums: dict[str, str], download: str = RELEASES) -> tuple[str, str]:
    """(path in the tap, file text) for `formula` or `cask`."""
    template, path, digests = FILES[kind]
    values = {"VERSION": version_of(tag), "TAG": tag, "DOWNLOAD": download.rstrip("/")}
    for placeholder, pattern in digests.items():
        name = pattern.replace("TAG", tag)
        if name not in sums:
            raise TapError(f"SHA256SUMS has no {name}")
        values[placeholder] = sums[name]
    return path, fill((TEMPLATES / template).read_text(encoding="utf-8"), values)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--tag", required=True, help="the release tag, e.g. v0.1.0")
    parser.add_argument("--sums", required=True, type=Path, help="the release's SHA256SUMS")
    parser.add_argument("--out", required=True, type=Path, help="the tap checkout")
    parser.add_argument("--only", choices=sorted(FILES), help="write just this one")
    parser.add_argument("--download-url", default=RELEASES, help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    try:
        sums = parse_sums(args.sums.read_text(encoding="utf-8"))
        rendered = [render(k, args.tag, sums, args.download_url) for k in FILES if args.only in (None, k)]
    except (TapError, OSError) as error:
        print(f"homebrew_tap: {error}", file=sys.stderr)
        return 1
    for path, text in rendered:
        target = args.out / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        print(f"wrote {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
