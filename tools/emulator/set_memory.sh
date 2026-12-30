#!/usr/bin/env bash
# Give AppleWorks 6 a large memory partition on a system image, offline (no boot, no clicks).
# Usage: set_memory.sh SYSTEM_IMAGE [PREFERRED_MB [MINIMUM_MB]]   (defaults 320 and 64)
#   Classic Mac OS gives each application the fixed partition named in its 'SIZE' resource
#   (Finder's Get Info > Memory). AppleWorks 6.0.4 asks for 5,000 K (minimum 3,500 K), and
#   big documents fail with "There is not enough memory to complete this operation".
#   hfsutils copies the application out as MacBinary (both forks), size_resource.py sets the
#   sizes in place, and the file goes back under the same name with its Finder info.
#   Also removes "AppleWorks 6 copy", a duplicate an earlier setup step made by accident.
#   Measured (guest/memory-probe.applescript): with 512 MB of guest RAM the largest free block
#   before AppleWorks starts is 450 MB; with 320 MB AppleWorks gets 325 MB (its code adds to
#   the partition, virtual memory is off) and 135 MB stay free for the runner, URL Access
#   Scripting and the print driver. The minimum lets it start in less when RAM is short.
set -euo pipefail

image=$(realpath "${1:?usage: set_memory.sh SYSTEM_IMAGE [PREFERRED_MB [MINIMUM_MB]]}")
preferred=${2:-320}
minimum=${3:-64}
here=$(cd "$(dirname "$0")" && pwd -P)
dir=$(dirname "$image")
app=":AppleWorks 6:AppleWorks 6"

# shellcheck disable=SC2016  # $app etc. expand inside the container
docker run --rm --network none --user "$(id -u):$(id -g)" -e HOME=/tmp \
  -e APP="$app" -e PREFERRED="$preferred" -e MINIMUM="$minimum" \
  -v "$dir:/work" -v "$here:/tools:ro" cwk-emu:latest bash -euo pipefail -c '
    bin=$(mktemp /tmp/aw6.XXXXXX.bin)
    hmount "/work/'"$(basename "$image")"'" >/dev/null
    hcopy -m "$APP" "$bin"
    python3 /tools/size_resource.py "$bin" "$PREFERRED" "$MINIMUM"
    hdel "$APP"
    hcopy -m "$bin" "$APP"
    hattrib -t APPL -c BOBO "$APP"
    hdel "$APP copy" 2>/dev/null || true
    hcopy -m "$APP" "$bin"
    python3 /tools/size_resource.py "$bin"
    hvol | tail -1
    humount
    rm -f "$bin"'
