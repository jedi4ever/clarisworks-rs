#!/usr/bin/env bash
# Runs the black-box oracles of docs/learnings/other-parsers.md on a folder of public files.
#
# Usage: tools/other-parsers/run_oracles.sh IMAGE FILES_DIR OUT_DIR [CWK]
#   IMAGE      Docker image with mwaw2text, abiword, file and java (Dockerfile in the doc)
#   FILES_DIR  flat folder of public ClarisWorks files (copies, not symlinks: the container
#              sees only this folder)
#   OUT_DIR    gets cwk/, mwaw/, abiword/, teacurran/ (one output per file), *.tsv statuses,
#              file.tsv (libmagic), sf.csv (siegfried) and tika-detect.txt
#   CWK        our binary (default: cwk on PATH)
# Expects OUT_DIR/../bin/{tika-app.jar,sf/sf}, OUT_DIR/../bin/sf/siegfried (signatures) and
# OUT_DIR/../bin/tc/*.jar (teacurran/appleworks-parser built with `mvn package` plus its
# dependencies from `mvn dependency:copy-dependencies`; run, never read).
# Only public files: the tools see the bytes, nothing leaves the box.
set -euo pipefail

image=$1
files=$(cd "$2" && pwd -P)
out=$(mkdir -p "$3" && cd "$3" && pwd -P)
cwk=${4:-cwk}
bin=$(cd "$out/.." && pwd -P)/bin

mkdir -p "$out/cwk" "$out/mwaw" "$out/abiword"
: > "$out/cwk.tsv"
for path in "$files"/*; do
  name=$(basename "$path")
  status=0
  "$cwk" text "$path" > "$out/cwk/$name.txt" 2> "$out/cwk/$name.err" || status=$?
  kind=$({ "$cwk" info "$path" 2> /dev/null || true; } | sed -n 's/^kind: //p' | head -1)
  printf '%s\t%s\t%s\n' "$name" "$status" "${kind:-none}" >> "$out/cwk.tsv"
done

# One container for all tools, capped like every scoring run on the shared box.
docker run --rm --cpus 4 --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$files:/in:ro" -v "$out:/out" -v "$bin:/bin-op:ro" "$image" bash -c '
    cd /tmp
    for path in /in/*; do
      name=$(basename "$path")
      status=0
      timeout 60 mwaw2text "$path" > "/out/mwaw/$name.txt" 2> /dev/null || status=$?
      printf "%s\t%s\n" "$name" "$status" >> /out/mwaw.tsv
      status=0
      cp "$path" "/tmp/in.cwk"
      timeout 60 abiword --to=txt --to-name="/out/abiword/$name.txt" /tmp/in.cwk \
        > /dev/null 2>&1 || status=$?
      printf "%s\t%s\n" "$name" "$status" >> /out/abiword.tsv
      printf "%s\t%s\n" "$name" "$(file -b "$path")" >> /out/file.tsv
    done
    mkdir -p /out/teacurran
    for path in /in/*; do
      name=$(basename "$path")
      timeout 60 java -cp "/bin-op/tc/*" com.wirelust.appleworks.Parser -f "$path" -p \
        > "/out/teacurran/$name.log" 2>&1 || true
    done
    /bin-op/sf/sf -home /bin-op/sf/siegfried -csv /in > /out/sf.csv 2> /dev/null || true
    java -jar /bin-op/tika-app.jar --detect /in/* > /out/tika-detect.txt 2> /dev/null || true
  '
echo "done: $out"
