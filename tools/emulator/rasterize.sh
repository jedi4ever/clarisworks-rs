#!/usr/bin/env bash
# Turn every OUT_DIR/<id>/<id>.ps into per-page images and text positions (ghostscript,
# offline container): <id>/page-NNN.png at 150 dpi (CWK_EMU_DPI) and <id>/page-NNN.txt,
# ghostscript's txtwrite output (-dTextFormat=0: XML-like <span bbox font size> with one
# <char bbox c> per glyph, in PostScript points from the top-left of the page) and
# <id>/page-NNN.words.tsv (words.py: text, x0, baseline y, x1, font, size).
# Usage: rasterize.sh OUT_DIR        Env: CWK_EMU_DPI (default 150), CWK_EMU_JOBS (default 8)
set -euo pipefail

out=$(realpath "${1:?usage: rasterize.sh OUT_DIR}")
dpi=${CWK_EMU_DPI:-150}
jobs=${CWK_EMU_JOBS:-8}
here=$(cd "$(dirname "$0")" && pwd -P)
docker run --rm --network none --user "$(id -u):$(id -g)" -v "$out:/out" -e DPI="$dpi" \
  -v "$here:/tools:ro" \
  cwk-emu:latest bash -c '
    cd /out
    ls -d f[0-9][0-9][0-9][0-9] 2>/dev/null | xargs -P '"$jobs"' -I{} sh -c "
      cd {} && [ -f {}.ps ] || exit 0
      gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=png16m -r\$DPI -sOutputFile=page-%03d.png {}.ps \
        >gs.log 2>&1 || echo {} png failed
      gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=txtwrite -dTextFormat=0 \
        -sOutputFile=page-%03d.txt {}.ps >>gs.log 2>&1 || echo {} text failed
      python3 /tools/words.py page-*.txt"
    echo "rasterized: $(ls f*/page-*.png 2>/dev/null | wc -l) page images"'
