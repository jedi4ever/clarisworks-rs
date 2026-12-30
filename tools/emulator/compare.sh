#!/usr/bin/env bash
# Render every printed document with our `cwk pdf` and compare it page by page with
# AppleWorks's own print (compare_pages.py, in the cwk-visual image from tools/visual).
# Usage: compare.sh CWK_BINARY SRC_DIR OUT_DIR    (OUT_DIR made by print_docs.sh)
# Env: CWK_VISUAL (tools/visual, default next to this folder), CWK_EMU_CPUS (cores for the
# comparison container, default 6: the host is shared).
# Writes OUT_DIR/<id>/ours.pdf, ours.info, ours-N.png and OUT_DIR/compare.jsonl.
set -euo pipefail

cwk=$(realpath "${1:?usage: compare.sh CWK_BINARY SRC_DIR OUT_DIR}")
src=$(realpath "${2:?usage: compare.sh CWK_BINARY SRC_DIR OUT_DIR}")
out=$(realpath "${3:?usage: compare.sh CWK_BINARY SRC_DIR OUT_DIR}")
here=$(cd "$(dirname "$0")" && pwd -P)
visual=$(realpath "${CWK_VISUAL:-$here/../visual}") # tools/visual (score.py, Dockerfile)

python3 - "$out/manifest.jsonl" <<'EOF' | while IFS=$'\t' read -r id source; do
import json, sys
for line in open(sys.argv[1]):
    record = json.loads(line)
    if record["status"] == "printed":
        print(f"{record['id']}\t{record['source']}")
EOF
  "$cwk" pdf --out "$out/$id/ours.pdf" "$src/$source" >/dev/null 2>&1 ||
    echo "$id: cwk pdf failed" >&2
  "$cwk" info "$src/$source" >"$out/$id/ours.info" 2>/dev/null || true
done
docker build -q -t cwk-visual "$visual" >/dev/null
docker run --rm --network none --cpus "${CWK_EMU_CPUS:-6}" --user "$(id -u):$(id -g)" -v "$out:/out" \
  -v "$here:/emulator:ro" -v "$visual:/visual:ro" \
  cwk-visual python3 /emulator/compare_pages.py /out
