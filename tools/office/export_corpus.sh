#!/usr/bin/env bash
# Exports every document under SRC_DIR with our converters (ADR 0078, docs/office-export.md):
#   OUT/files.tsv        id <TAB> path under SRC_DIR <TAB> kind <TAB> docx status <TAB> xlsx status
#   OUT/ours/ID.pdf      cwk pdf (the reference "our PDF")
#   OUT/docx/ID.docx     cwk docx
#   OUT/xlsx/ID.xlsx     cwk xlsx (spreadsheets and databases only)
#   OUT/text/ID.txt      cwk text;  OUT/csv/ID.csv   cwk table (the main table's values)
#   OUT/xlsx/ID.report   what cwk xlsx said about formulas
# Usage: export_corpus.sh CWK_BINARY SRC_DIR OUT_DIR    (CWK_NOW defaults to 2026-01-01T00:00:00)
set -uo pipefail
cwk=$(realpath "${1:?usage: export_corpus.sh CWK SRC_DIR OUT_DIR}")
src=$(realpath "${2:?usage: export_corpus.sh CWK SRC_DIR OUT_DIR}")
out=$(realpath -m "${3:?usage: export_corpus.sh CWK SRC_DIR OUT_DIR}")
export CWK_NOW=${CWK_NOW:-2026-01-01T00:00:00}
mkdir -p "$out"/{ours,docx,xlsx,text,csv}
: >"$out/files.tsv"
n=0
while IFS= read -r -d '' file; do
  rel=${file#"$src"/}
  n=$((n + 1))
  id=$(printf 'd%04d' "$n")
  kind=$("$cwk" info "$file" 2>/dev/null | sed -n 's/^kind: //p' | head -1)
  [ -n "$kind" ] || continue
  "$cwk" pdf --out "$out/ours/$id.pdf" "$file" >/dev/null 2>&1
  "$cwk" text "$file" >"$out/text/$id.txt" 2>/dev/null
  docx=ok
  timeout 300 "$cwk" docx --out "$out/docx/$id.docx" "$file" >/dev/null 2>"$out/docx/$id.err" || docx=failed
  xlsx=-
  case $kind in
    Spreadsheet | Database)
      xlsx=ok
      timeout 300 "$cwk" xlsx --out "$out/xlsx/$id.xlsx" "$file" >"$out/xlsx/$id.report" 2>&1 || xlsx=failed
      "$cwk" table "$file" >"$out/csv/$id.csv" 2>/dev/null
      ;;
  esac
  printf '%s\t%s\t%s\t%s\t%s\n' "$id" "$rel" "$kind" "$docx" "$xlsx" >>"$out/files.tsv"
done < <(find "$src" -type f ! -name '.*' -print0 | sort -z)
find "$out/docx" -name '*.err' -empty -delete
echo "exported $(wc -l <"$out/files.tsv") files; docx failures $(grep -c $'\tfailed\t' "$out/files.tsv" || true)," \
  "xlsx failures $(grep -c $'\tfailed$' "$out/files.tsv" || true)"
