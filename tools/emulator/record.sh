#!/usr/bin/env bash
# Record a short demo video: AppleWorks 6 opens one document and prints it, in the emulator.
# Usage: record.sh CWK_BINARY DOCUMENT [OUT_DIR]   (OUT_DIR default $CWK_EMU_HOME/videos)
#   Prints DOCUMENT with print_batch.sh while capture.py grabs the guest screen every 0.2 s,
#   then video.py plans a timelapse (boot sped up 10x, opening to printed at real speed) and
#   appends AppleWorks's printed page 1 next to our `cwk pdf` page 1; ffmpeg (in the
#   cwk-emu image) encodes OUT_DIR/demo.mp4 (H.264, yuv420p, 1024x768) and demo.jpg.
# Public documents only: the video shows the document. Never commit videos or frames.
set -euo pipefail

cwk=$(realpath "${1:?usage: record.sh CWK_BINARY DOCUMENT [OUT_DIR]}")
doc=$(realpath "${2:?usage: record.sh CWK_BINARY DOCUMENT [OUT_DIR]}")
here=$(cd "$(dirname "$0")" && pwd -P)
home=$(realpath "${CWK_EMU_HOME:-$HOME/cwk-emu}")
out=${3:-$home/videos}
mkdir -p "$out" "$home/tmp"
out=$(realpath "$out")
run=$(mktemp -d "$home/tmp/record.XXXXXX")
name=cwk-emu-record-$$
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; rm -rf "$run"' EXIT

CWK_EMU_NAME=$name CWK_EMU_RUN_DIR=$run "$here/print_batch.sh" "$run/result" "$doc" \
  >"$run/print.log" 2>&1 &
printer=$!
for _ in $(seq 100); do
  [[ -S "$run/qmp-debug.sock" ]] && break
  sleep 0.2
done
docker exec -d -w /tools "$name" python3 /tools/capture.py /work/qmp-debug.sock /work/frames 0.2
wait "$printer" || true
cat "$run/print.log"
[[ -f "$run/result/d001.ps" ]] || { echo "nothing printed" >&2; exit 1; }

"$cwk" pdf --out "$run/ours.pdf" "$doc"
docker run --rm --network none --user "$(id -u):$(id -g)" -v "$run:/r" -w /r cwk-emu:latest \
  bash -c 'gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=png16m -r100 -dFirstPage=1 -dLastPage=1 \
             -sOutputFile=aw.png result/d001.ps && pdftoppm -r 100 -f 1 -l 1 -png -singlefile ours.pdf ours'
docker run --rm --network none --user "$(id -u):$(id -g)" -v "$run:/r" -v "$here:/tools:ro" \
  cwk-emu:latest python3 /tools/video.py /r
docker run --rm --network none --user "$(id -u):$(id -g)" -v "$run:/r" -w /r cwk-emu:latest \
  bash -c 'ffmpeg -loglevel error -y -f concat -safe 0 -i video.ffconcat \
             -vf "fps=25,scale=1024:768,format=yuv420p" -c:v libx264 -crf 22 -movflags +faststart demo.mp4 &&
           ffmpeg -loglevel error -y -i "$(cat poster.txt)" -q:v 3 demo.jpg'
cp "$run/demo.mp4" "$run/demo.jpg" "$out/"
docker run --rm --network none -v "$out:/o" cwk-emu:latest \
  ffprobe -v error -show_entries format=duration,size -of default=nw=1 /o/demo.mp4
echo "video: $out/demo.mp4"
