# Sample corpus (checked 2026-12-29)

Fetched by `make corpus` into `corpus/files/<source>/`; never committed (ADR 0004).

| Source | Files | Contents |
|---|---|---|
| `teacurran` ([test_files](https://github.com/teacurran/appleworks-parser/tree/master/test_files)) | 64 | single-feature WP/drawing/sheet files from ClarisWorks 5 (Mac OS 9, Windows) and AppleWorks 6.2.9 |
| `dexvert` ([samples](https://sembiance.com/fileFormatSamples/document/clarisWorks/)) | 28 | real-world documents and databases, generations 1, 2, 4, 5, 6, incl. Japanese |
| `infinite-mac` ([ClarisWorks.zip](https://github.com/mihaip/infinite-mac/tree/main/Library/Productivity)) | 257 | the stationery and scripts shipped with ClarisWorks 5.0: 92 drawings, 87 WP, 46 spreadsheets, 32 databases |

libmwaw converts 346 of the 349 to text (the 3 failures are blank spreadsheets).

The same zip holds ClarisWorks 5.0's 54 clip-art libraries (`ClarisWorks Libraries/`, signature
`CWLi`, 1,173 entries). `make corpus` keeps them apart in `corpus/libraries/infinite-mac/`, so
the document tests, the differential and the oracles never see them; `library_corpus_test.rs`
checks them (`docs/format/libraries.md`, ADR 0073).

The original ClarisWorks 5.0 runs in the browser at [Infinite Mac](https://infinitemac.org)
(System 7–9 emulation, Apache-2.0); its shared "Outside World" folder moves files in and out.
That is the planned way to generate new single-feature test files.
