#!/usr/bin/env bash
# Print a batch of documents with AppleWorks 6 in one emulator boot; collect the PostScript.
# Usage: print_batch.sh OUT_DIR FILE...     (print_docs.sh splits a folder into batches)
#   Each FILE is copied onto a fresh "Work" disk as in:dNNN (type CWWP, creator BOBO). The ready
#   image ($CWK_EMU_HOME/cache/ready.img, made by setup.sh) boots through a throw-away qcow2
#   overlay; the runner applet starts guest/print-documents.applescript, which opens one
#   document at a time and signals the host; print_loop.py answers with the print dialog
#   (Destination: File). Results: OUT_DIR/dNNN.ps, names.tsv (dNNN <TAB> original path),
#   print-log.txt (guest log), loop.log (host log), final-screen.png (keep it on this machine:
#   it shows document content).
# Env: CWK_EMU_HOME (default ~/cwk-emu; run dirs go to $CWK_EMU_HOME/tmp),
#      CWK_EMU_READY (default $CWK_EMU_HOME/cache/ready.img), CWK_EMU_NAME (container name),
#      CWK_EMU_TIMEOUT (seconds, default 180 + 90 per file), CWK_EMU_JOB (guest script),
#      CWK_EMU_RUN_DIR (use and keep this run dir instead of a temporary one),
#      CWK_EMU_KEEP_SAVED=1 (also copy what the job saved into Work:out: to OUT_DIR/saved/).
set -euo pipefail

out=${1:?usage: print_batch.sh OUT_DIR FILE...}
shift
here=$(cd "$(dirname "$0")" && pwd -P)
home=$(realpath "${CWK_EMU_HOME:-$HOME/cwk-emu}")
ready=$(realpath "${CWK_EMU_READY:-$home/cache/ready.img}")
job=$(realpath "${CWK_EMU_JOB:-$here/guest/print-documents.applescript}")
name=${CWK_EMU_NAME:-cwk-emu-print-$$}
timeout=${CWK_EMU_TIMEOUT:-$((180 + 90 * $#))}
mkdir -p "$out" "$home/tmp"
out=$(realpath "$out")
if [[ -n "${CWK_EMU_RUN_DIR:-}" ]]; then  # caller-owned run dir, kept (record.sh)
  mkdir -p "$CWK_EMU_RUN_DIR" && run=$(realpath "$CWK_EMU_RUN_DIR")
  trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
else
  run=$(mktemp -d "$home/tmp/run.XXXXXX")
  trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$run"' EXIT
fi

offline() {  # offline BASH: run in the container with the run dir and the ready image's dir
  docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$run:/work" -v "$(dirname "$ready"):/cache:ro" cwk-emu:latest bash -euo pipefail -c "$1"
}

mkdir -p "$run/in" "$run/ps"
: >"$out/names.tsv"
index=0
for file in "$@"; do
  index=$((index + 1))
  doc=$(printf 'd%03d' "$index")
  cp "$file" "$run/in/$doc"
  printf '%s\t%s\n' "$doc" "$file" >>"$out/names.tsv"
done
# AppleScript source must be Mac Roman with CR line ends (hcopy -t only converts line ends).
python3 -c 'import sys; open(sys.argv[2], "wb").write(open(sys.argv[1]).read().encode("mac_roman"))' \
  "$job" "$run/job.applescript"
python3 "$here/apm.py" "$(dirname "$ready")/all-drivers.hda" blank 200 "$run/data.img"
# shellcheck disable=SC2016  # ${doc...} expands inside the container
offline 'hformat -l Work /work/data.img 1 >/dev/null
  hmkdir :in; hmkdir :out
  for doc in /work/in/*; do
    hcopy -r "$doc" ":in:${doc##*/}"; hattrib -t CWWP -c BOBO ":in:${doc##*/}"
  done
  hcopy -t /work/job.applescript :job.applescript; humount
  qemu-img create -q -f qcow2 -F raw -b "/cache/'"$(basename "$ready")"'" /work/system.qcow2'

start=$(date +%s)
CWK_EMU_NAME=$name CWK_EMU_CACHE=$(dirname "$ready") "$here/boot.sh" "$run" >/dev/null
docker exec -w /tools "$name" python3 /tools/print_loop.py /work/qmp.sock /work/signals.log \
  "$timeout" >"$out/loop.log" 2>&1 || echo "print loop failed (see $out/loop.log)" >&2
echo "emulator time: $(($(date +%s) - start))s for $# file(s)"
# The guest shuts down after its last document (that flushes the disk); wait for QEMU to exit.
for _ in $(seq 120); do
  [[ $(docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null) == true ]] || break
  sleep 1
done
if docker exec "$name" python3 /tools/qmp.py /work/qmp.sock shot /work/final-screen.png 2>/dev/null; then
  cp "$run/final-screen.png" "$out/"
fi
cp "$run"/STUCK-*.png "$run/signals.log" "$out/" 2>/dev/null || true
docker rm -f "$name" >/dev/null

# Collect: the guest log from Work, the .ps files from the system overlay.
# shellcheck disable=SC2016  # $ps expands inside the container
offline 'hmount /work/data.img >/dev/null && hcopy -t :out:print-log.txt /work/print-log.txt
  if [ "'"${CWK_EMU_KEEP_SAVED:-}"'" = 1 ]; then  # documents a job saved into Work:out:
    mkdir -p /work/saved
    { hls -1 :out | grep -v -e "\.txt$" -e "^signal$" || true; } | while IFS= read -r f; do
      hcopy -r ":out:$f" "/work/saved/$f"
    done
  fi
  humount
  qemu-img convert -O raw /work/system.qcow2 /work/system.raw
  hmount /work/system.raw >/dev/null
  { hls -1 ":AppleWorks 6" | grep "^d[0-9][0-9][0-9].*\.ps$" || true; } | while IFS= read -r ps; do
    hcopy -r ":AppleWorks 6:$ps" "/work/ps/$ps"
  done' || echo "collecting results failed" >&2
cp "$run/print-log.txt" "$out/" 2>/dev/null || echo "no print log" >&2
[[ -d "$run/saved" ]] && cp -r "$run/saved" "$out/"
count=0
for ps in "$run"/ps/*.ps; do
  [[ -e "$ps" ]] || continue
  base=$(basename "$ps")
  cp "$ps" "$out/${base:0:4}.ps" # "d003 [v6.0].ps" (converted on open) -> d003.ps
  count=$((count + 1))
done
echo "PostScript files: $count of $#"
