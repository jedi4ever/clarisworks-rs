#!/usr/bin/env bash
# Renders DOCX/XLSX files to PDF with OnlyOffice's x2t converter (tools/office/Dockerfile), a
# headless black-box oracle in a container without network (ADR 0078). OnlyOffice (AGPL-3.0) is
# only run, never linked or shipped.
# Usage: onlyoffice_render.sh IN_DIR OUT_DIR
#   every IN_DIR/**/*.docx|*.xlsx becomes OUT_DIR/<same relative path>.pdf
# Env: CWK_OFFICE_IMAGE (default cwk-onlyoffice, built from this folder when missing),
#      CWK_OFFICE_CPUS (default 4), CWK_OFFICE_TIMEOUT (seconds per file, default 120).
set -euo pipefail
in=$(realpath "${1:?usage: onlyoffice_render.sh IN_DIR OUT_DIR}")
out=$(realpath -m "${2:?usage: onlyoffice_render.sh IN_DIR OUT_DIR}")
here=$(cd "$(dirname "$0")" && pwd -P)
image=${CWK_OFFICE_IMAGE:-cwk-onlyoffice}
mkdir -p "$out"
docker image inspect "$image" >/dev/null 2>&1 || docker build -q -t "$image" "$here" >/dev/null
docker run --rm --network none --cpus="${CWK_OFFICE_CPUS:-4}" --user "$(id -u):$(id -g)" \
  -e HOME=/tmp -e CWK_OFFICE_TIMEOUT="${CWK_OFFICE_TIMEOUT:-120}" \
  -v "$in:/in:ro" -v "$out:/out" -v "$here/convert_all.sh:/opt/convert_all.sh:ro" \
  "$image" bash /opt/convert_all.sh
