# Sample corpus (checked 2026-12-31)

Fetched by `make corpus` into `corpus/files/<source>/`; never committed (ADR 0004).

| Source | Files | Licence | Contents |
|---|---|---|---|
| `teacurran` ([test_files](https://github.com/teacurran/appleworks-parser/tree/master/test_files)) | 64 | none stated | single-feature WP/drawing/sheet files from ClarisWorks 5 (Mac OS 9, Windows) and AppleWorks 6.2.9 |
| `dexvert` ([samples](https://sembiance.com/fileFormatSamples/document/clarisWorks/)) | 28 | dexvert: Unlicense | real-world documents and databases, generations 1, 2, 4, 5, 6, incl. Japanese |
| `infinite-mac` ([ClarisWorks.zip](https://github.com/mihaip/infinite-mac/tree/main/Library/Productivity)) | 257 | as Infinite Mac's library | the stationery and scripts shipped with ClarisWorks 5.0: 92 drawings, 87 WP, 46 spreadsheets, 32 databases |
| `libreoffice` ([writerperfect tests](https://github.com/LibreOffice/core/tree/3a75f4177b52553357635839b6b6772d339b270e/writerperfect/qa/unit/data)) | 16 | MPL-2.0 | LibreOffice's libmwaw import tests: one file per generation and kind (v1 WP and database, v2 WP, sheet, database, drawing, v4 sheet, database, drawing, v5 and v6 sheet, database, drawing; an AppleWorks 6 presentation, an AppleWorks 6 document with three Insert Table tables) |

The `libreoffice` files are pinned to commit `3a75f41` with each file's sha256 as published
(`tools/corpus/corpus_sources.py`); a changed file stops the fetch. Generations 1–4 come as
BinHex 4.0 (`.hqx`, keeping the Mac type and creator); the fetcher writes their data fork
(`tools/corpus/binhex4.py`, own decoder after RFC 1741). Of the 18 ClarisWorks-named files,
`ClarisResolve_1.0` and `ClarisDraw` are other Claris products (no `BOBO` at bytes 4–7) and are
dropped, as the Infinite Mac zip's clip-art libraries are. Files land as
`libreoffice/<kind folder>__<name>` without `.hqx`.

Not fetched, on purpose: libmwaw's `libmwaw-regression.tar.bz2` (SourceForge, 2016) and its
oss-fuzz seed corpus `clariswksfuzzer_seed_corpus.zip` state no licence; the maintainer has not
decided on them ([other-parsers.md](other-parsers.md) lists what they hold). Single files from
them may be looked at on tatoine (e.g. `1.0/dev15-4` for the Math font, `6.0/presNimp.cwk`),
never committed or added to `make corpus`.

libmwaw converts 362 of the 365 to text (the 3 failures are blank spreadsheets). Oracles:
`make oracle` (text), `make page-oracle`, and with the full-debug libmwaw build `make
image-oracle` and `tools/corpus/make_csv_oracle.py`; libmwaw's output is used only as the
oracle.

The same zip holds ClarisWorks 5.0's 54 clip-art libraries (`ClarisWorks Libraries/`, signature
`CWLi`, 1,173 entries). `make corpus` keeps them apart in `corpus/libraries/infinite-mac/`, so
the document tests, the differential and the oracles never see them; `library_corpus_test.rs`
checks them (`docs/format/libraries.md`, ADR 0073).

The original ClarisWorks 5.0 runs in the browser at [Infinite Mac](https://infinitemac.org)
(System 7–9 emulation, Apache-2.0); its shared "Outside World" folder moves files in and out.
That is the planned way to generate new single-feature test files.
