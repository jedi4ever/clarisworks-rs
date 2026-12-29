#!/usr/bin/env bash
# Prepare a copy of Infinite Mac's Mac OS 9.2.2 disk for printing to a file, offline.
# Usage: prepare_system.sh CACHE_DIR RUN_DIR
#   CACHE_DIR holds macos922.dsk and all-drivers.hda (fetch.sh); RUN_DIR gets system.img.
# Edits are done on the HFS volume as data (hfsutils in the container):
#   - wrap the bare volume in a partition map with Apple's disk drivers (apm.py), so it boots;
#   - enable LaserWriter 8 and the desktop printing extensions Infinite Mac disables;
#   - remove the Stickies startup item (its notes cover the screen) and the web/mail apps;
#   - create data.img, an empty 600 MB HFS disk "Work" (AppleWorks, documents, output).
set -euo pipefail

cache=$(cd "${1:?usage: prepare_system.sh CACHE_DIR RUN_DIR}" && pwd)
run_dir=${2:?usage: prepare_system.sh CACHE_DIR RUN_DIR}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$run_dir"
run_dir=$(cd "$run_dir" && pwd)

python3 "$here/apm.py" "$cache/all-drivers.hda" wrap "$cache/macos922.dsk" "$run_dir/system.img"

docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$run_dir:/work" cwk-emu:latest bash -euo pipefail -c '
    hmount /work/system.img >/dev/null
    disabled=":System Folder:Extensions (Disabled)"
    for ext in "LaserWriter 8" "Desktop Printer Spooler" "Desktop PrintMonitor"; do
      hrename "$disabled:$ext" ":System Folder:Extensions:"
    done
    hdel ":System Folder:Startup Items:Stickies"
    rmtree() {  # hfsutils has no recursive delete; hls -F marks folders with ":"
      local entry
      while IFS= read -r entry; do
        if [[ "$entry" == *: ]]; then rmtree "$1:${entry%:}"; else hdel "$1:$entry" || true; fi
      done < <(hls -1aF "$1")
      hrmdir "$1" || true
    }
    apps=":Applications (Mac OS 9)"  # browsers and mail: about 45 MB the installer needs
    for folder in "$apps:Internet Explorer 5" "$apps:Outlook Express 5.02 Folder"; do
      rmtree "$folder"
    done
    rmtree "$(hls -1 "$apps" | grep "^Netscape" | sed "s/^/$apps:/")"
    hvol | tail -1
    humount
  '
python3 "$here/apm.py" "$cache/all-drivers.hda" blank 600 "$run_dir/data.img"
docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -v "$run_dir:/work" cwk-emu:latest hformat -l Work /work/data.img 1 >/dev/null
echo "prepared $run_dir/system.img"
