# 0072. `cwk info` names the creator, platform and PRONOM id; small gaps from the survey

Status: accepted (2026-12-31)

## Context

The survey of other readers (`docs/learnings/other-parsers.md`) ranked gaps where another tool
or a new public sample shows something we do not do. The small ones: LibreOffice's MPL-2.0
test files are not in `make corpus` (gap 3); dates and times of generation 1 and 4 databases
come out empty (gap 2); `cwk info` does not say which version and platform made a file (gap 4)
or its PRONOM id (gap 5); presentations show `page: unknown` (gap 9); a v1 maths font
character comes out as `R` where libmwaw prints ℝ (gap 7). The library is at 1.0.0, so public
types may grow only where they are `#[non_exhaustive]` or new.

## Decision

- **Corpus:** a fourth `make corpus` source, `libreoffice`: 18 files pinned to a LibreOffice
  core commit with their sha256, BinHex decoded to the data fork by our own decoder; the 16
  ClarisWorks ones are kept. libmwaw's regression set and fuzzing seeds stay out (no stated
  licence) until the maintainer decides.
- **Origin:** `Document::origin` (new `#[non_exhaustive]` `Origin`, `Platform`) holds bytes
  0–3 (the saving version), bytes 8–11 of generation 5–6 files (the creating version) and the
  `LOM!`/`!MOL` header tag (Mac/Windows). `cwk info` prints `saved by:`, `created by:` and
  `pronom:`; the viewers' info facts gain `created_by` and `pronom` (rows "created by" and
  "PRONOM"); `clarisworks::product_name` names a generation byte for both, so the CLI and the
  viewers say the same thing.
- **PRONOM:** `Header::pronom_id()` maps generation and kind to fmt/736–753, 845–849 from the
  header alone, as Siegfried does (365 of 365 corpus files give Siegfried's id).
- **Dates in old databases:** an unnormal 80-bit number (integer bit clear) has its plain
  value, as SANE reads it; generation 1–4 databases store dates and times that way.
- **Math font:** v1–3 Mac font 201 without a name in the file, or a font named `Math`,
  decodes with libmwaw's Math table inside `decode_runs`, not as a new `FontEncoding` variant
  (the enum is not `#[non_exhaustive]`; a variant would break exhaustive matches downstream).
  The PDF writer draws a letterlike character its fonts lack with the plain letter.
- **Negative margins:** a `DocHeader` margin may be negative down to minus the paper size if
  the printable area stays positive, so AppleWorks 6 presentations whose slide is wider than
  their portrait paper get their own page setup.

## Evidence

AppleWorks 6 in the emulator printed LibreOffice's `ClarisWorks_DB_2.0` and `_DB_4.0`: `1/1/04`,
`1/31/04`, `12/1/89` and `3:00 AM`, `4:00 AM`, `5:00 AM`, except `12:00 AM` for the first two
times of `_DB_4.0`, whose bytes are zero (so L19 is the file, not libmwaw). Our words on those
two prints went from 0.914 to 1.000, layout difference 0.115 → 0.043. Every public (349) and
private (1,367) PDF is byte-identical before and after (`CWK_NOW` fixed), so the print scores
do not move; the differential gains the two databases' text and four databases' CSV.

## Consequences

`cwk json` gains an `origin` object. Files whose platform tag sits after a large header
picture are still read (the tag is searched for before the first zone). The Math table's
entries other than `R` follow libmwaw unchecked against AppleWorks. AW6 Insert Table
documents are left as they were: libmwaw reads the cells row by row and a page-level text box
first, we in zone order; and two tables anchored in consecutive paragraphs overlap in our
layout (`docs/learnings/other-parsers.md`).
