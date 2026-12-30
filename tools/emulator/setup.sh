#!/usr/bin/env bash
# Build the ready AppleWorks 6 system image from an empty cache, unattended:
#   fetch (checksummed) -> prepare_system.sh -> install AppleWorks from the CD -> compile the
#   runner applet -> create the desktop printer (own PPD: default paper) -> configure "Save as
#   File" -> AppleWorks memory partition (set_memory.sh, offline) -> snapshot.
# Every GUI stage replays a step file (steps/*.txt) with colour checkpoints and stops on the
# first mismatch (screen saved as $CWK_EMU_HOME/setup/FAILED-<checkpoint>.png).
# Result: $CWK_EMU_HOME/cache/ready.img and ready.img.sha256. Timings go to setup/timings.txt.
# Usage: setup.sh
# Env: CWK_EMU_HOME (default ~/cwk-emu), CWK_EMU_PAPER (default paper: A4, default, or
#      Letter), CWK_EMU_AW_MEMORY (AppleWorks partition "PREFERRED_MB MINIMUM_MB", "320 64").
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd -P)
export CWK_EMU_HOME=${CWK_EMU_HOME:-$HOME/cwk-emu}
mkdir -p "$CWK_EMU_HOME"
home=$(realpath "$CWK_EMU_HOME")
cache=$home/cache
work=$home/setup
name=cwk-emu-setup
started=$(date +%s)

stamp() { echo "$(($(date +%s) - started))s $*" | tee -a "$work/timings.txt"; }

hfs() {  # run hfsutils commands (bash) against the setup disks, offline
  docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$work:/work" -v "$here:/tools:ro" cwk-emu:latest bash -euo pipefail -c "$1"
}

stage() {  # stage STEPS_FILE [CDROM]: boot, replay the steps, wait for the guest to shut down
  CWK_EMU_NAME=$name "$here/boot.sh" "$work" "${2:-}" >/dev/null
  docker exec -w /tools "$name" python3 /tools/replay.py /work/qmp.sock "/tools/steps/$1" \
    >>"$work/replay.log"
  for _ in $(seq 120); do
    [[ $(docker inspect -f '{{.State.Running}}' "$name") == true ]] || break
    sleep 1
  done
  [[ $(docker inspect -f '{{.State.Running}}' "$name") != true ]] || {
    echo "guest did not shut down after $1" >&2
    exit 1
  }
  docker rm "$name" >/dev/null
  stamp "stage $1"
}

job() {  # job SCRIPT: make Work:job.applescript (Mac Roman, CR) run at the next boot
  python3 -c 'import sys; open(sys.argv[2], "wb").write(open(sys.argv[1]).read().encode("mac_roman"))' \
    "$1" "$work/job.applescript"
  hfs 'hmount /work/data.img >/dev/null; hdel :job.applescript 2>/dev/null || true
       hcopy -t /work/job.applescript :job.applescript'
}

trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
mkdir -p "$work"
: >"$work/timings.txt"
docker build -q -t cwk-emu:latest "$here" >/dev/null
stamp "docker image"
"$here/fetch.sh"
stamp "fetch"
"$here/prepare_system.sh" "$cache" "$work" >/dev/null
hfs 'hmount /work/data.img >/dev/null; hmkdir :out'
stamp "prepare"

stage install-appleworks.txt "$cache/aw6/aw601.iso"

# shellcheck disable=SC2016  # $src expands inside the container
hfs 'hmount /work/system.img >/dev/null
     src=":System Folder:Startup Items:cwk-runner source"
     hcopy -t /tools/guest/runner.applescript "$src" && hattrib -t TEXT -c ToyS "$src"'
stage make-runner.txt
hfs 'hmount /work/system.img >/dev/null
     hrename ":Desktop Folder:cwk-runner" ":System Folder:Startup Items:"
     hdel ":System Folder:Startup Items:cwk-runner source"'

paper=${CWK_EMU_PAPER:-A4}
[[ $paper == A4 || $paper == Letter ]] || { echo "CWK_EMU_PAPER must be A4 or Letter" >&2; exit 2; }
sed "s/DEFAULT_PAPER/$paper/" "$here/guest/cwk.ppd" >"$work/cwk.ppd"
# shellcheck disable=SC2016  # $ppd expands inside the container
hfs 'hmount /work/system.img >/dev/null
     ppd=":System Folder:Extensions:Printer Descriptions:cwk PostScript"
     hcopy -t /work/cwk.ppd "$ppd" && hattrib -t TEXT -c ttxt "$ppd"'
job "$here/guest/open-printer-utility.applescript"
stage create-lpr-printer.txt
hfs 'hmount /work/data.img >/dev/null; hdel :job.applescript'

stage configure-print-to-file.txt

# shellcheck disable=SC2086  # two numbers
"$here/set_memory.sh" "$work/system.img" ${CWK_EMU_AW_MEMORY:-320 64} >>"$work/replay.log"
stamp "memory ${CWK_EMU_AW_MEMORY:-320 64}, paper $paper"

cp "$work/system.img" "$cache/ready.img"
(cd "$cache" && sha256sum ready.img >ready.img.sha256)
stamp "snapshot $(cut -c1-16 "$cache/ready.img.sha256")"
echo "ready image: $cache/ready.img"
