#!/usr/bin/env bash
# Inside the cwk-onlyoffice container (onlyoffice_render.sh): converts every /in/**/*.docx and
# *.xlsx to /out/<relative path>.pdf with OnlyOffice's x2t converter (docbuilder stamps an
# "Unregistered Version" watermark on spreadsheets; x2t does not). x2t may crash on exit after
# writing the PDF, so success is a non-empty PDF; a file that fails or times out gets a .failed
# note instead. x2t puts its temp folder next to the output, so it writes into /tmp first.
set -u
x2t=/opt/onlyoffice/documentbuilder/x2t
fonts=/opt/onlyoffice/documentbuilder/sdkjs/common/AllFonts.js
cd /in || exit 1
find . -type f \( -name '*.docx' -o -name '*.xlsx' \) | sort | while read -r file; do
  rel=${file#./}
  target=/out/$rel.pdf
  mkdir -p "$(dirname "$target")"
  work=$(mktemp -d)
  mkdir -p "$work/out"
  cp "$file" "$work/in.${rel##*.}"
  cat >"$work/params.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<TaskQueueDataConvert>
<m_sFileFrom>$work/in.${rel##*.}</m_sFileFrom>
<m_sFileTo>$work/out/out.pdf</m_sFileTo>
<m_nFormatTo>513</m_nFormatTo>
<m_sFontDir>/usr/share/fonts</m_sFontDir>
<m_sAllFontsPath>$fonts</m_sAllFontsPath>
<m_bIsNoBase64>true</m_bIsNoBase64>
</TaskQueueDataConvert>
EOF
  timeout "${CWK_OFFICE_TIMEOUT:-120}" "$x2t" "$work/params.xml" >"$work/log" 2>&1
  status=$?
  if [ -s "$work/out/out.pdf" ]; then
    mv "$work/out/out.pdf" "$target"
    rm -f "$target.failed"
  else
    { echo "exit $status"; tail -5 "$work/log"; } >"$target.failed"
  fi
  rm -r "$work"
done
echo "converted $(find /out -name '*.pdf' | wc -l), failed $(find /out -name '*.failed' | wc -l)"
