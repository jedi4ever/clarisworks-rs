#!/usr/bin/env bash
# Runs text_loss.py over an office comparison run in the cwk-visual image (pdftotext,
# pdftoppm, Pillow), without network: OUT/loss.txt (worst first, totals last) and
# OUT/loss.jsonl (every document). Usage: text_loss.sh OUT_DIR
set -euo pipefail
out=$(realpath "${1:?usage: text_loss.sh OUT_DIR}")
tools=$(cd "$(dirname "$0")/.." && pwd -P)
docker image inspect cwk-visual >/dev/null 2>&1 || docker build -q -t cwk-visual "$tools/visual" >/dev/null
docker run --rm --network none --cpus=2 --user "$(id -u):$(id -g)" -v "$out:/out" -v "$tools:/tools:ro" \
  cwk-visual python3 /tools/office/text_loss.py /out --json /out/loss.jsonl >"$out/loss.txt"
tail -1 "$out/loss.txt"
