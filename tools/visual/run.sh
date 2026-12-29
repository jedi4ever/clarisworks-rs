#!/usr/bin/env bash
# Full visual comparison of saved previews against our PDF page 1 (see README.md here).
# Usage: tools/visual/run.sh CWK_BINARY CORPUS_DIR WORK_DIR
# Stage 1 runs cwk on the host; stages 2-3 run in the cwk-visual Docker image, or on the
# host when VISUAL_NATIVE=1 (needs pdftoppm, python3-numpy, python3-pil).
set -euo pipefail
cwk=$(realpath "$1"); corpus=$(realpath "$2"); work=$3
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$work" && chmod 700 "$work" && work=$(realpath "$work")
python3 "$here/compare_previews.py" render --cwk "$cwk" --work "$work" "$corpus"
if [ "${VISUAL_NATIVE:-0}" = 1 ]; then
  python3 "$here/compare_previews.py" score --work "$work" --out "$work/scores.jsonl"
  python3 "$here/report.py" "$work/scores.jsonl" | tee "$work/report.txt"
  exit 0
fi
docker build -q -t cwk-visual "$here" >/dev/null
docker run --rm --user "$(id -u):$(id -g)" -v "$work":/work cwk-visual sh -c \
  'python3 /tools/compare_previews.py score --work /work --out /work/scores.jsonl &&
   python3 /tools/report.py /work/scores.jsonl' | tee "$work/report.txt"
