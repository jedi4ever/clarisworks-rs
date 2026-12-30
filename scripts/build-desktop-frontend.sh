#!/usr/bin/env bash
# The desktop app's frontend (ADR 0043, docs/desktop.md): copies the built web viewer
# (web/dist, `make web`) into desktop/dist, which the Tauri build embeds. Two changes only:
# the page's meta Content-Security-Policy is removed, because tauri.conf.json sends the same
# policy (plus the IPC endpoints) as a header and the meta copy would block the IPC; and the
# licences of the desktop app's own crates are added. Runs on Linux, macOS and Git Bash.
set -euo pipefail
cd "$(dirname "$0")/.."

src=web/dist
out=desktop/dist
python=${PYTHON:-python3}

if [ ! -f "$src/index.html" ] || [ ! -f "$src/pkg/clarisworks_wasm_bg.wasm" ]; then
    echo "$src is missing or incomplete: run 'make web' first (docs/web-viewer.md)" >&2
    exit 1
fi

rm -rf "$out"
cp -R "$src" "$out"
page="$out/index.html"
if ! grep -q 'http-equiv="Content-Security-Policy"' "$page"; then
    echo "$page has no meta Content-Security-Policy; tauri.conf.json must match it" >&2
    exit 1
fi
sed -i.orig '/http-equiv="Content-Security-Policy"/d' "$page"
rm "$page.orig"
"$python" tools/licenses/third_party.py --desktop "$out/THIRD-PARTY-LICENSES-desktop.md"
echo "desktop/dist: $(find "$out" -type f | wc -l | tr -d ' ') files from $src"
