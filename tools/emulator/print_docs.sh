#!/usr/bin/env bash
# Print documents with AppleWorks 6 in the emulator and collect the PostScript.
# Usage: print_docs.sh READY_IMAGE OUT_DIR FILE...
#   READY_IMAGE: system disk made by setup.sh (never modified: runs use a qcow2 overlay).
#   Each FILE is copied onto a fresh "Work" disk as in:dNNN (type CWWP, creator BOBO), the
#   print job (guest/print-documents.applescript) runs at startup, the LPR printer sends every
#   job to lpd_receive.py, and the jobs are renamed after their documents:
#   OUT_DIR/dNNN.ps, OUT_DIR/names.tsv (dNNN <TAB> original path), OUT_DIR/print-log.txt.
# Env: CWK_EMU_HOME (work root, default ~/cwk-emu; run dirs go to $CWK_EMU_HOME/tmp),
#      CWK_EMU_TIMEOUT (seconds, default 120 + 60 per file), CWK_EMU_NAME (container name),
#      CWK_EMU_JOB (guest script to run, default guest/print-documents.applescript).
set -euo pipefail

ready=$(realpath "${1:?usage: print_docs.sh READY_IMAGE OUT_DIR FILE...}")
out=${2:?usage: print_docs.sh READY_IMAGE OUT_DIR FILE...}
shift 2
here=$(cd "$(dirname "$0")" && pwd -P)
home=${CWK_EMU_HOME:-$HOME/cwk-emu}
job=$(realpath "${CWK_EMU_JOB:-$here/guest/print-documents.applescript}")
name=${CWK_EMU_NAME:-cwk-emu-print-$$}
timeout=${CWK_EMU_TIMEOUT:-$((120 + 60 * $#))}
mkdir -p "$out"
out=$(realpath "$out")
mkdir -p "$home/tmp"
run=$(mktemp -d "$(realpath "$home/tmp")/run.XXXXXX")
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$run"' EXIT

# Fresh documents disk: in:dNNN, out:, job.applescript.
mkdir -p "$run/in"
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
docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$run:/work" cwk-emu:latest bash -euo pipefail -c '
    hformat -l Work /work/data.img 1 >/dev/null
    hmkdir :in; hmkdir :out
    for doc in /work/in/*; do
      hcopy -r "$doc" ":in:$(basename "$doc")"
      hattrib -t CWWP -c BOBO ":in:$(basename "$doc")"
    done
    hcopy -t /work/job.applescript :job.applescript
    humount'

# Boot from an overlay of the ready image.
docker run --rm --network none --user "$(id -u):$(id -g)" \
  -v "$run:/work" -v "$(dirname "$ready"):/cache:ro" cwk-emu:latest \
  qemu-img create -q -f qcow2 -F raw -b "/cache/$(basename "$ready")" /work/system.qcow2
CWK_EMU_NAME=$name CWK_EMU_CACHE=$(dirname "$ready") "$here/boot.sh" "$run" >/dev/null
start=$(date +%s)
until grep -qs 'CWK-DONE' "$run"/out/*.ps; do
  if (($(date +%s) - start > timeout)); then
    echo "timeout after ${timeout}s (no CWK-DONE job)" >&2
    break
  fi
  if [[ $(docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null) != true ]]; then
    echo "emulator stopped before the CWK-DONE job" >&2
    break
  fi
  sleep 5
done
sleep 2
# Last screen, for debugging (it shows document content: keep it on this machine).
if docker exec "$name" python3 /tools/qmp.py /work/qmp.sock shot /work/final-screen.png; then
  cp "$run/final-screen.png" "$out/"
fi
docker rm -f "$name" >/dev/null
echo "emulator time: $(($(date +%s) - start))s"

# Collect: log from the Work disk, then jobs renamed by their LPR control file job name.
docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$run:/work" cwk-emu:latest bash -c '
    hmount /work/data.img >/dev/null && hcopy -t :out:print-log.txt /work/print-log.txt
    hcopy -t :out:runner-error.txt /work/runner-error.txt
    humount' >/dev/null || true
cp "$run/print-log.txt" "$out/print-log.txt" 2>/dev/null || echo "no print log" >&2
cp "$run/runner-error.txt" "$out/" 2>/dev/null && cat "$out/runner-error.txt" >&2
python3 "$here/collect_jobs.py" "$run/out" "$out"
