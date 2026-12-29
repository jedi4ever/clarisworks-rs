# Prior art (checked 2026-12-29)

No official ClarisWorks/AppleWorks file-format specification was ever published. The only
Claris developer material found is the XTND Programmer's Guide and Developer's Kit 1.3 (1991),
which describes the import/export translator API, not the `.cwk` layout. The application's
source code has not been released.

| Source | What it is | Coverage | Notes |
|---|---|---|---|
| [libmwaw](https://sourceforge.net/projects/libmwaw/) | C++ import library (Document Liberation Project), used by LibreOffice | all generations and kinds | MPL-2.0/LGPL. ~20k lines in `src/lib/ClarisWks*`. Writer-style API (librevenge), no file model. Charts not converted; drawings converted as text documents; Shift-JIS not detected |
| [Old File Viewer](https://old-file-viewer.bobpritchett.com/docs/clarisworks-format) | browser viewer for retro formats | header, DSET text, CTAB spreadsheets (gen 1–4) and databases, ETBL, SNAP previews | closed source; the most rigorous published byte layout, with validation rules |
| [teacurran/appleworks-parser](https://github.com/teacurran/appleworks-parser) | Java reverse-engineering effort since 2013 | WP text, page size, margins, font list | no license; useful single-feature test files and `docs/index.adoc` |
| [dexvert](https://github.com/Sembiance/dexvert) | multi-format converter | delegates to LibreOffice and `mwaw2text` | hosts a sample collection |
| [PRONOM](https://www.nationalarchives.gov.uk/PRONOM/fmt/737) | format registry | signatures `0?{3}424F424F`, fmt/736–753, 845–849 | identification only |

## Gaps none of them fill

- a structured, documented model with source offsets
- encoding detection
- drawing content, charts, v4–6 formulas, database layouts outside libmwaw's source
- a browser/WASM build that is open source
