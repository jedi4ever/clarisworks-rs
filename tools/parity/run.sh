#!/usr/bin/env bash
# Writer-parity check: our HTML and SVG pages against our PDF pages (docs/learnings/writer-parity.md).
# Usage: tools/parity/run.sh CWK_BINARY CORPUS_DIR WORK_DIR [render.py options...]
#   e.g. tools/parity/run.sh target/release/cwk corpus/files /tmp/parity --public \
#          --census target/release/examples/writer_census
# Stage 1 (render.py) runs cwk on the host; stages 2-3 run in the cwk-parity image without
# network, capped at PARITY_CPUS (default 6) CPUs with one BLAS/OpenMP thread per process.
# PARITY_DPI (100), PARITY_MAX_PAGES (20), PARITY_WORKERS (4), PARITY_FLOOR (default: noise p99).
set -euo pipefail
cwk=$(realpath "$1"); corpus=$(realpath "$2"); work=$3
shift 3
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
mkdir -p "$work" && chmod 700 "$work" && work=$(realpath "$work")
python3 "$here/render.py" --cwk "$cwk" --work "$work" "$@" "$corpus"
docker build -q -t cwk-parity -f "$here/Dockerfile" "$repo" >/dev/null
workers=${PARITY_WORKERS:-4}
docker run --rm --network none --cpus "${PARITY_CPUS:-6}" --user "$(id -u):$(id -g)" \
  -e OMP_NUM_THREADS=1 -e OPENBLAS_NUM_THREADS=1 -e MKL_NUM_THREADS=1 \
  -v "$work":/work cwk-parity sh -c "
    python3 /tools/rasterize.py /work --dpi ${PARITY_DPI:-100} --max-pages ${PARITY_MAX_PAGES:-20} --workers $workers &&
    python3 /tools/compare.py /work --workers $workers &&
    python3 /tools/report.py /work/parity.jsonl ${PARITY_FLOOR:+--floor $PARITY_FLOOR}" | tee "$work/report.txt"
