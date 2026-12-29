# Roadmap

Each version is gated by `make check` plus the differential baseline. Rows are marked with the
version that turned them green.

| Version | Scope | Gate | State |
|---|---|---|---|
| 0.1 | header, text frames, character runs, encodings, CLI, WASM build, differential + coverage tooling | 144/154 WP bodies match libmwaw | done |
| 0.2 | token block: footnotes, mail-merge fields, page-number/date fields as model nodes; footnote text attached | the 6 word-processing files listed as "Differs" (footnotes, merge fields, inline graphics) match | next |
| 0.3 | DocHeader/DocInfo (page size, margins, header/footer ids), font-name table (FNTM and v4–6 style font names), paragraph rulers (alignment, indents, tabs) | DOCX/HTML export of body with styles | planned |
| 0.4 | graphics groups (`GroupDef`): frame boxes, z-order, page anchoring; place text boxes, headers, footers (by tag scan, ADR 0014) | "Contained" files become "Match" | done (249/346) |
| 0.5 | spreadsheets (CTAB/COLM/CHNK cells, formulas v1–3) and databases (field directory, records) | CSV equal to libmwaw `mwaw2csv` | planned |
| 0.1 | pictures: embedded PICT + preview, `cwk images` to PNG/PICT | 142/143 libmwaw pictures found | done |
| 0.6 | drawings to SVG (shapes, polygons, styles) | contact sheet against saved previews | done (`cwk svg`) |
| 0.6 | painting bitmaps to PNG, embedded EPS, real text metrics in SVG | visual diff against LibreOffice renders | planned |
| 0.7 | v4–6 formulas, charts, AW6 presentations, encoding detection | test files generated in ClarisWorks 5 (Infinite Mac) | planned |

Supporting work:

- Generate single-feature test files with the original ClarisWorks 5 (Infinite Mac) to name
  the fields that `reports/coverage.md` lists as unknown.
- Fuzz the parser (`cargo fuzz`) once the zone walk lands.
