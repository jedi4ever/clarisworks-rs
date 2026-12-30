#!/usr/bin/env bash
# Packs a built `cwk` binary with the README and every licence that applies to it into
# target/dist/<name>.tar.gz. Usage: scripts/package-dist.sh BINARY NAME
# The binary embeds the Liberation fonts, so the OFL 1.1 text ships with it (ADR 0016).
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: $0 BINARY NAME" >&2
    exit 2
fi
binary=$1
name=$2
dist=target/dist
stage="$dist/$name"

rm -rf "$stage"
mkdir -p "$stage"
cp "$binary" "$stage/cwk"
chmod 755 "$stage/cwk"
cp README.md CHANGELOG.md LICENSE NOTICE "$stage/"
cp crates/clarisworks-render/fonts/LICENSE-OFL-1.1.txt "$stage/LICENSE-OFL-1.1-fonts.txt"
python3 tools/licenses/third_party.py "$stage/THIRD-PARTY-LICENSES.md"
# A tiny synthetic document to try `cwk` on; the Homebrew formula's test converts it (ADR 0058).
cp crates/clarisworks/tests/fixtures/hello.cwk "$stage/hello.cwk"

# GNU tar: numeric owner 0 keeps the build user's name out of the archive; macOS bsdtar
# has no such flags, so it packs as is.
tar_flags=()
if tar --version 2>/dev/null | grep -q GNU; then
    tar_flags=(--owner=0 --group=0 --numeric-owner --sort=name)
fi
tar -C "$dist" ${tar_flags[@]+"${tar_flags[@]}"} -czf "$dist/$name.tar.gz" "$name"
rm -rf "$stage"
echo "built $binary and $dist/$name.tar.gz"
