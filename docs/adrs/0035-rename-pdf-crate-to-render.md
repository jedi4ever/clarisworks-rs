# 0035. Rename `clarisworks-pdf` to `clarisworks-render`

Status: accepted (2026-12-29)

## Context

The crate started as the PDF renderer (ADR 0016). It now holds the page layout and four
writers that share it: PDF, HTML (ADR 0018), SVG and Markdown (ADR 0026). The name made the
HTML and Markdown code look misplaced and hid where layout lives.

## Decision

Rename the crate and its directory to `clarisworks-render` (library `clarisworks_render`).
The public functions keep their names (`render_pdf`, `render_html`, `render_markdown`, ...).
Every path and reference in the repository was updated, ADRs included, so links keep working.

## Consequences

Code that depended on `clarisworks_pdf` changes one import. The crate was never published, so
no registry name is affected. Branches started before the rename merge cleanly with git's
rename detection, but new references to the old name must be updated by hand.
