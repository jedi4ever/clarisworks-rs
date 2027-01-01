#!/usr/bin/env bash
# Renders the DOCX/XLSX exports with OnlyOffice and scores them with the print scorer against
# our own PDF and, when GOLDENS is given, AppleWorks's print (ADR 0078, docs/office-export.md).
# Usage: score.sh OUT_DIR [GOLDENS_DIR]      (OUT_DIR made by export_corpus.sh)
# Writes OUT/oo/{docx,xlsx}/*.pdf, OUT/vs-{ours,aw}-{docx,xlsx}/compare.jsonl, OUT/summary.md.
# Env: CWK_EMU_CPUS (scoring containers run at once, one core each, default 6: the host is
# shared). The print scorer is serial, so each folder is split into that many shards (hard
# links) whose compare.jsonl are joined.
set -euo pipefail
out=$(realpath "${1:?usage: score.sh OUT_DIR [GOLDENS_DIR]}")
goldens=${2:-}
here=$(cd "$(dirname "$0")" && pwd -P)
tools=$(cd "$here/.." && pwd -P)
for fmt in docx xlsx; do
  [ -d "$out/$fmt" ] && bash "$here/onlyoffice_render.sh" "$out/$fmt" "$out/oo/$fmt"
done
if [ -n "$goldens" ]; then
  python3 "$here/pair_folders.py" "$out" "$(realpath "$goldens")"
else
  python3 "$here/pair_folders.py" "$out"
fi
docker image inspect cwk-visual >/dev/null 2>&1 || docker build -q -t cwk-visual "$tools/visual" >/dev/null
jobs=${CWK_EMU_CPUS:-6}
visual() {
  docker run --rm --network none --cpus=1 -e OMP_NUM_THREADS=1 -e OPENBLAS_NUM_THREADS=1 \
    -e MKL_NUM_THREADS=1 --user "$(id -u):$(id -g)" -v "$out:/out" -v "$tools:/tools:ro" cwk-visual "$@"
}
# compare DIR: the print scorer over OUT/DIR in $jobs shards, joined into OUT/DIR/compare.jsonl.
compare() {
  local dir=$1 k=0 shard
  rm -rf "$out/.shards/$dir"
  find "$out/$dir" -name 'ours-*.png' -delete # the scorer reuses page images it finds
  for folder in "$out/$dir"/*/; do
    shard=$out/.shards/$dir/$((k % jobs))
    mkdir -p "$shard"
    cp -al "$folder" "$shard/"
    k=$((k + 1))
  done
  for shard in "$out/.shards/$dir"/*; do
    visual python3 /tools/emulator/compare_pages.py "/out/.shards/$dir/$(basename "$shard")" >/dev/null &
  done
  wait
  cat "$out/.shards/$dir"/*/compare.jsonl >"$out/$dir/compare.jsonl"
  rm -rf "$out/.shards/$dir"
  echo "== $dir: $(wc -l <"$out/$dir/compare.jsonl") documents scored"
}
for fmt in docx xlsx; do
  for k in $(seq 0 $((jobs - 1))); do
    visual python3 /tools/office/reference_pages.py --pairs /out "$fmt" "$k" "$jobs" &
  done
  wait
  for against in ours aw; do
    [ -d "$out/vs-$against-$fmt" ] && compare "vs-$against-$fmt"
  done
done
visual python3 /tools/office/summary.py /out | tee "$out/summary.md"
