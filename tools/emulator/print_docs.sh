#!/usr/bin/env bash
# Print every document in a folder with AppleWorks 6 (emulator), unattended, in batches.
# Usage: print_docs.sh SRC_DIR OUT_DIR
#   Files are numbered f0001... in sorted path order (OUT_DIR/sources.tsv); batches of
#   CWK_EMU_BATCH files (default 20) each boot one emulator (print_batch.sh), CWK_EMU_JOBS
#   boots at a time (default 4). A document that hangs AppleWorks takes the rest of its
#   batch down with it, so a second pass prints every file not printed yet one per boot
#   (batches r000...). Then manifest.py writes OUT_DIR/manifest.jsonl ({id, source, status,
#   pages, seconds, bytes}) and copies OUT_DIR/<id>/<id>.ps, and rasterize.sh adds
#   page-NNN.png (150 dpi), page-NNN.txt and page-NNN.words.tsv for every page.
# Env: CWK_EMU_HOME, CWK_EMU_READY (see print_batch.sh), CWK_EMU_BATCH, CWK_EMU_JOBS,
#      CWK_EMU_RETRY_ONLY=1 (skip the first pass: only reprint what OUT_DIR lacks).
set -euo pipefail

src=$(realpath "${1:?usage: print_docs.sh SRC_DIR OUT_DIR}")
out=${2:?usage: print_docs.sh SRC_DIR OUT_DIR}
here=$(cd "$(dirname "$0")" && pwd -P)
batch=${CWK_EMU_BATCH:-20}
jobs=${CWK_EMU_JOBS:-4}
mkdir -p "$out/batches"
out=$(realpath "$out")
started=$(date +%s)
export CWK_EMU_HOME CWK_EMU_READY

run_batches() {  # run_batches PREFIX SIZE TSV: split TSV (id, path) and print the batches
  rm -f "$out/batches/$1"*.list
  split -l "$2" -d -a 3 --additional-suffix=.list "$3" "$out/batches/$1"
  for list in "$out/batches/$1"*.list; do
    [[ -e "$list" ]] || return 0
    cut -f2- "$list" | sed "s|^|$src/|" >"$list.paths"
    mv "$list.paths" "$list"
  done
  # shellcheck disable=SC2016  # the batch command expands in the child bash
  find "$out/batches" -name "$1*.list" | sort | xargs -P "$jobs" -I{} bash -c '
    list=$1; dir=${list%.list}
    mapfile -t files <"$list"
    CWK_EMU_NAME="cwk-emu-$(basename "$dir")-$$" "$2/print_batch.sh" "$dir" "${files[@]}" \
      >"$dir.log" 2>&1 || echo "batch $dir failed" >&2
    tail -1 "$dir.log"' _ {} "$here"
}

if [[ "${CWK_EMU_RETRY_ONLY:-}" != 1 ]]; then
  # sources.tsv: id <TAB> path relative to SRC_DIR
  (cd "$src" && find -L . -type f ! -name '.*' | LC_ALL=C sort | sed 's|^\./||') |
    awk -F'\n' '{ printf "f%04d\t%s\n", NR, $0 }' >"$out/sources.tsv"
  echo "$(wc -l <"$out/sources.tsv") file(s), batches of $batch, $jobs at a time"
  [[ -s "$out/sources.tsv" ]] || { echo "no files under $src" >&2; exit 1; }
  run_batches b "$batch" "$out/sources.tsv"
fi
python3 "$here/manifest.py" "$src" "$out"

# Second pass: one document per boot for everything not printed.
python3 -c 'import json, sys
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["status"] != "printed":
        print(r["id"] + "\t" + r["source"])' "$out/manifest.jsonl" >"$out/retry.tsv"
if [[ -s "$out/retry.tsv" ]]; then
  echo "second pass: $(wc -l <"$out/retry.tsv") file(s), one per boot"
  run_batches r 1 "$out/retry.tsv"
  python3 "$here/manifest.py" "$src" "$out"
fi
"$here/rasterize.sh" "$out"
echo "total time: $(($(date +%s) - started))s"
