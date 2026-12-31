#!/usr/bin/env bash
# Make synthetic documents with AppleWorks 6 in one emulator boot and copy them out.
# Usage: make_docs.sh JOB OUT_DIR [DRIVER]
#   JOB is a guest AppleScript (e.g. guest/probe-scripting.applescript) that writes documents
#   and logs into Work:out: and shuts the guest down at the end. DRIVER (optional) is a host
#   script in this folder, run inside the container as `python3 /tools/DRIVER QMP SIGNALS
#   TIMEOUT` to answer the job's signals with keys or clicks (GUI-only steps).
#   Every file of Work:out: lands in OUT_DIR (data fork; *.log/*.txt as text), plus
#   final-screen.png (synthetic documents only: no private content ever runs here).
# Env: CWK_EMU_HOME (default ~/cwk-emu), CWK_EMU_READY (default $CWK_EMU_HOME/cache/ready.img),
#      CWK_EMU_NAME (container name), CWK_EMU_TIMEOUT (seconds, default 600),
#      CWK_EMU_INPUT (a folder whose files are copied raw into Work:in: for the job; *.bin
#      files are MacBinary, copied with their resource fork: fetch_clarisworks5.py).
set -euo pipefail

job=$(realpath "${1:?usage: make_docs.sh JOB OUT_DIR [DRIVER]}")
out=${2:?usage: make_docs.sh JOB OUT_DIR [DRIVER]}
driver=${3:-}
here=$(cd "$(dirname "$0")" && pwd -P)
home=$(realpath "${CWK_EMU_HOME:-$HOME/cwk-emu}")
ready=$(realpath "${CWK_EMU_READY:-$home/cache/ready.img}")
name=${CWK_EMU_NAME:-cwk-emu-make-$$}
timeout=${CWK_EMU_TIMEOUT:-600}
mkdir -p "$out" "$home/tmp"
out=$(realpath "$out")
run=$(mktemp -d "$home/tmp/make.XXXXXX")
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$run"' EXIT

offline() {  # offline BASH: run in the container with the run dir and the ready image's dir
  docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$run:/work" -v "$(dirname "$ready"):/cache:ro" cwk-emu:latest bash -euo pipefail -c "$1"
}

python3 -c 'import sys; open(sys.argv[2], "wb").write(open(sys.argv[1]).read().encode("mac_roman"))' \
  "$job" "$run/job.applescript"
mkdir -p "$run/input"
if [[ -n "${CWK_EMU_INPUT:-}" ]]; then cp "$CWK_EMU_INPUT"/* "$run/input/"; fi
python3 "$here/apm.py" "$(dirname "$ready")/all-drivers.hda" blank 200 "$run/data.img"
# shellcheck disable=SC2016  # $f expands inside the container
offline 'hformat -l Work /work/data.img 1 >/dev/null
  hmkdir :in; hmkdir :out
  hcopy -t /work/job.applescript :job.applescript
  for f in /work/input/*; do
    case "$f" in
      *.bin) hcopy -m "$f" ":in:" ;;  # MacBinary: an application with its resource fork
      *) [ -e "$f" ] && hcopy -r "$f" ":in:$(basename "$f")" ;;
    esac
  done; humount
  qemu-img create -q -f qcow2 -F raw -b "/cache/'"$(basename "$ready")"'" /work/system.qcow2'

start=$(date +%s)
CWK_EMU_NAME=$name CWK_EMU_CACHE=$(dirname "$ready") "$here/boot.sh" "$run" >/dev/null
if [[ -n "$driver" ]]; then
  docker exec -w /tools "$name" python3 "/tools/$driver" /work/qmp.sock /work/signals.log \
    "$timeout" >"$out/driver.log" 2>&1 || echo "driver failed (see $out/driver.log)" >&2
fi
for _ in $(seq "$timeout"); do  # the job shuts the guest down (that flushes the disk)
  [[ $(docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null) == true ]] || break
  sleep 1
done
if docker exec "$name" python3 /tools/qmp.py /work/qmp.sock shot /work/final-screen.png 2>/dev/null; then
  cp "$run/final-screen.png" "$out/"
fi
cp "$run/signals.log" "$run"/*.png "$out/" 2>/dev/null || true
docker rm -f "$name" >/dev/null
echo "emulator time: $(($(date +%s) - start))s"

# shellcheck disable=SC2016  # $f expands inside the container
offline 'mkdir -p /work/got && hmount /work/data.img >/dev/null
  hls -1 :out | while IFS= read -r f; do
    case "$f" in
      *.txt|*.log) hcopy -t ":out:$f" "/work/got/$f" ;;
      *) hcopy -r ":out:$f" "/work/got/$f" ;;
    esac
  done
  humount' || echo "collecting results failed" >&2
cp "$run"/got/* "$out/" 2>/dev/null || echo "no output files" >&2
ls -l "$out"
