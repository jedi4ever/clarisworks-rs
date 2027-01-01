#!/usr/bin/env bash
# Builds the side-by-side gallery of an office comparison run (gallery.py) in the cwk-visual
# image (pdftoppm, Pillow), without network. Usage: gallery.sh OUT_DIR [PAGES]
set -euo pipefail
out=$(realpath "${1:?usage: gallery.sh OUT_DIR [PAGES]}")
tools=$(cd "$(dirname "$0")/.." && pwd -P)
docker image inspect cwk-visual >/dev/null 2>&1 || docker build -q -t cwk-visual "$tools/visual" >/dev/null
docker run --rm --network none --cpus="${CWK_EMU_CPUS:-6}" --user "$(id -u):$(id -g)" -v "$out:/out" \
  -v "$tools:/tools:ro" cwk-visual python3 /tools/office/gallery.py /out "${2:-2}"
