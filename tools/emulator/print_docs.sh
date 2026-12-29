#!/usr/bin/env bash
# Print every document in a folder with AppleWorks 6 (emulator), unattended, in batches.
# Usage: print_docs.sh SRC_DIR OUT_DIR
#   Files are numbered f0001... in sorted path order (OUT_DIR/sources.tsv); batches of
#   CWK_EMU_BATCH files (default 20) each boot one emulator (print_batch.sh), CWK_EMU_JOBS
#   boots at a time (default 4). Then manifest.py writes OUT_DIR/manifest.jsonl
#   ({id, source, status, pages, seconds}) and copies OUT_DIR/<id>/<id>.ps, and rasterize.sh
#   adds page-NNN.png (150 dpi) and page-NNN.txt (ghostscript txtwrite: text spans with
#   position, font and size) for every page.
# Env: CWK_EMU_HOME, CWK_EMU_READY (see print_batch.sh), CWK_EMU_BATCH, CWK_EMU_JOBS.
set -euo pipefail

src=$(realpath "${1:?usage: print_docs.sh SRC_DIR OUT_DIR}")
out=${2:?usage: print_docs.sh SRC_DIR OUT_DIR}
here=$(cd "$(dirname "$0")" && pwd -P)
batch=${CWK_EMU_BATCH:-20}
jobs=${CWK_EMU_JOBS:-4}
mkdir -p "$out/batches"
out=$(realpath "$out")
started=$(date +%s)

# sources.tsv: id <TAB> path relative to SRC_DIR
(cd "$src" && find . -type f ! -name '.*' | LC_ALL=C sort | sed 's|^\./||') |
  awk -F'\n' '{ printf "f%04d\t%s\n", NR, $0 }' >"$out/sources.tsv"
total=$(wc -l <"$out/sources.tsv")
echo "$total file(s), batches of $batch, $jobs at a time"

# One list file per batch (absolute paths), then run the batches in parallel.
rm -f "$out"/batches/*.list
split -l "$batch" -d -a 3 --additional-suffix=.list "$out/sources.tsv" "$out/batches/b"
for list in "$out"/batches/b*.list; do
  cut -f2- "$list" | sed "s|^|$src/|" >"$list.paths"
  mv "$list.paths" "$list"
done
export CWK_EMU_HOME CWK_EMU_READY
# shellcheck disable=SC2016  # the batch command expands in the child bash
find "$out/batches" -name 'b*.list' | sort | xargs -P "$jobs" -I{} bash -c '
  list=$1; dir=${list%.list}
  mapfile -t files <"$list"
  CWK_EMU_NAME="cwk-emu-$(basename "$dir")-$$" "$2/print_batch.sh" "$dir" "${files[@]}" \
    >"$dir.log" 2>&1 || echo "batch $dir failed" >&2
  tail -2 "$dir.log"' _ {} "$here"

python3 "$here/manifest.py" "$src" "$out"
"$here/rasterize.sh" "$out"
echo "total time: $(($(date +%s) - started))s"
