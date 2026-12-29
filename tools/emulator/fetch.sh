#!/usr/bin/env bash
# Download (once) and verify everything the emulator needs into $CWK_EMU_HOME/cache.
# Every file is pinned by SHA-256 (tools/emulator/SOURCES.md lists the sources); a mismatch
# stops the setup. Nothing downloaded here is executed on Linux: disk images are read as data.
# Usage: fetch.sh        Env: CWK_EMU_HOME (default ~/cwk-emu)
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd -P)
cache=${CWK_EMU_HOME:-$HOME/cwk-emu}/cache
mkdir -p "$cache"
cache=$(realpath "$cache")

MACOS_SHA=7346ea9e3f9f6fb4a7926cb38fe142a09cff6cdb96654655c0f8623d57e9f42b
DRIVERS_URL="https://raw.githubusercontent.com/mihaip/infinite-mac/main/src/Data/Device%20Image%20Header%20(All%20Drivers).hda"
DRIVERS_SHA=6f0e41c1f9694d25a9620e8d150c267bb07dca2ce06e85d51e3e3d53eab7b17b
AW_URL="https://archive.org/download/Z691-2722-A/AppleWorks%206%20-%20For%20Mac%20OS%20%5BZ691-2722-A%5D.7z"
AW_SHA=7342b8fc526e0ede7331ba6a81f9d505877ac195520031d91044891067e15fdd
ISO_SHA=3229cb98252b5705b58a8e6eafb2d2ed5cf11210b89a02f39c2b0b0cf0833674

check() {  # check FILE SHA256
  echo "$2  $1" | sha256sum -c --quiet - || {
    echo "checksum mismatch for $1 (upstream changed? see SOURCES.md)" >&2
    exit 1
  }
}

if [[ ! -f "$cache/macos922.dsk" ]]; then
  python3 "$here/fetch_infinite_mac_disk.py" "Mac OS 9.2.2 HD" "$cache/macos922.dsk.part"
  mv "$cache/macos922.dsk.part" "$cache/macos922.dsk"
fi
check "$cache/macos922.dsk" "$MACOS_SHA"

if [[ ! -f "$cache/all-drivers.hda" ]]; then
  curl -fsSL -o "$cache/all-drivers.hda" "$DRIVERS_URL"
fi
check "$cache/all-drivers.hda" "$DRIVERS_SHA"

if [[ ! -f "$cache/aw6/aw601.iso" ]]; then
  if [[ ! -f "$cache/aw6.7z" ]]; then
    curl -fsSL -o "$cache/aw6.7z.part" "$AW_URL"
    mv "$cache/aw6.7z.part" "$cache/aw6.7z"
  fi
  check "$cache/aw6.7z" "$AW_SHA"
  # BIN/CUE (MODE1/2352) to a 2048-byte-sector ISO, inside the offline container.
  docker run --rm --network none --user "$(id -u):$(id -g)" -v "$cache:/c" -w /c \
    cwk-emu:latest bash -euo pipefail -c '
      7z x -y -oaw6 aw6.7z >/dev/null
      cd aw6 && bchunk ./*.bin ./*.cue aw6 >/dev/null && rm -f ./*.bin ./*.cue'
fi
check "$cache/aw6/aw601.iso" "$ISO_SHA"
echo "cache ready: $cache"
