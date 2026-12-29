# Other repositories: what we can learn from them

Studied 2026-12-29. Every repository was checked with `gh api repos/OWNER/REPO` (stars, last push,
licence) or, for SourceForge, a shallow clone (last commit). Paths are files we read. Nothing was
copied: copyleft code (libmwaw, libwps, libetonyek, unfair-office, ImHex, pandoc) was read for
ideas and facts only (ADR 0002). Branch areas name the parallel feature branches:
**core** (this branch / lead), **tokens** (tokens + encoding detection), **tables** (spreadsheets,
databases, `cwk table`), **layout** (page setup, fonts, rulers), **graphics** (frame layout,
`cwk svg`), **bitmaps** (bitmaps, EPS, fuzzing), **pdf** (`clarisworks-render`, `cwk pdf`).

## Reference decoders (Document Liberation Project)

**libmwaw** — SourceForge `git.code.sf.net/p/libmwaw/libmwaw`, last commit 2026-12-28, MPL-2.0 /
LGPL-2.1+. Read: `src/lib/MWAWInputStream.hxx`, `MWAWEntry.hxx`, `MWAWFontConverter.hxx/.cxx`,
`ClarisWksDocument.cxx` (`checkHeader`, `readEndTable`, `readZone`), `ClarisWksStruct.hxx`,
`inc/libmwaw/MWAWDocument.hxx`, `src/fuzz/*.cpp`, `src/fuzz/fuzzerlimits.hxx`, `HACKING`.

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| Every read checks `checkPosition(end)` before reading; `pushLimit`/`popLimit` confine a sub-parser to its zone | `MWAWInputStream.hxx` (`checkPosition`, `pushLimit`) | Already have it in spirit (`ByteReader` returns `Option`); add a `ByteReader::sub(range)` so a zone parser cannot read past its zone | S | core |
| `MWAWEntry`: begin, length, type, id and an `isParsed` flag per zone | `MWAWEntry.hxx` | A `Zone { offset, len, tag, parsed }` list lets `cwk info --zones` report which bytes nobody decoded (coverage without libmwaw) | M | core |
| Font-name driven code pages: Symbol, Zapf Dingbats, Osaka → Shift-JIS, CP1250 fonts | `MWAWFontConverter.cxx` (`m_convertMap`, `m_familyMap`) | Encoding detection from the font table, per run, not per document; "Symbol" text needs its own table | M | tokens, layout |
| `Confidence` (none / unsupported encryption / excellent) and `Kind` from the header check | `MWAWDocument.hxx` | `probe` returning kind + confidence for dexvert-style identification | S | core |
| `WMBT` zone is a likely password record ("crypt password?") | `ClarisWksDocument.cxx` comment near the `WMBT` reader | Report "password protected" in `cwk info`; content is not encrypted (also teacurran) | S | core |
| One libFuzzer target per format, all inputs capped at 64 KiB "the same as most LibreOffice fuzzers" | `src/fuzz/clariswksfuzzer.cpp`, `fuzzerlimits.hxx` | Same cap in our `cargo fuzz` targets; dispatch on kind like their fuzzer does | S | bitmaps |
| Regression suite = sample files + expected `mwaw2raw` dumps, kept in a separate repo | SourceForge files page: `libmwaw-regression` | We already do this with the oracle; add `mwaw2raw`-style structural dumps (`cwk json`) as golden files per sample | M | core |

**libwps** — SourceForge `git.code.sf.net/p/libwps/code`, last commit 2026-12-17, MPL-2.0 / LGPL.
Read: `src/fuzz/` (one fuzzer per format, as libmwaw). **libetonyek** — LibreOffice/libetonyek,
20 stars, pushed 2026-11-28, MPL-2.0. Read: `src/test/*Test.cpp`, `src/test/data/`,
`src/fuzz/fuzzerlimits.hxx`, `FEATURES.md`.

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| Unit tests per tokenizer/reader plus tiny real files in `src/test/data` | libetonyek `src/test/` | We generate fixtures in `tests/support`; add 3–5 tiny real-world-shaped files we author ourselves | S | core |
| `FEATURES.md`: supported / unsupported per feature | libetonyek `FEATURES.md` | A feature matrix in README (text, runs, pictures, tables, …) per generation | S | core |

## Earlier ClarisWorks work

**teacurran/appleworks-parser** — 11 stars, pushed 2026-05-16, no licence (read only). Read:
`docs/index.adoc`, `docs/etbl.adoc`, `docs/keywords.adoc`, `notes.md`, `parser/src/main/java/...`.

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| End table `ETBL` at the end lists `DSUM HDNI STYL MCRO oBlN MARK WMBT SNAP TNAM CPRT`; file ends with `FF FE … F7` | `docs/etbl.adoc` | Verified on our corpus: all 332 v4–6 files; 12-byte marker fixed, last 4 bytes vary (289 × `f4f5f6f7`). Now in `clarisworks.ksy` | done | core |
| `DSUM` holds title, author, version, keywords, category, description | `docs/index.adoc` "Document Info" | `Document.summary` metadata; PDF info dictionary | S | core, pdf |
| Footnote marker `0x02` in text | `docs/index.adoc` "Document Content" | Matches libmwaw; handled with tokens | S | tokens |
| `CPRT` is an XML plist with print settings in v6 | `docs/keywords.adoc` | Paper size/orientation for v6 without decoding print records | S | layout |

**Old File Viewer docs** (old-file-viewer.bobpritchett.com `/docs/clarisworks-format`,
`/docs/clarisworks-documents`, `/docs/flowdoc/`). Read the three pages.

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| Every output carries "evidence" and marks what is "unavailable" instead of guessing | flowdoc page | `Document.diagnostics: Vec<Diagnostic { offset, what, severity }>` for skipped zones and rejected candidates | M | core |
| Documented bounds (file size, text size, zone count) | clarisworks-format page | Done: `Limits` (ADR 0017) | done | core |
| FlowDoc: one reading-order model shared by every renderer | flowdoc page | An intermediate document model (below, pandoc) before text/SVG/PDF writers | L | pdf, graphics |

**Sembiance/dexvert** — 179 stars, pushed 2026-12-23, Unlicense. Read:
`src/format/document/clarisWorks.js`, `clarisWorksDatabase.js`, `src/program/text/mwaw2text.js`,
`src/Program.js` (`verify`), `test/testdexvert.js`.

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| Identification by magic, PRONOM ids `fmt/736–753, 845–849` and Mac type/creator (`CWWP`, `CWSS`, `CWDB`, `CWGR`, `CWPT`, `CWPR`, creator `BOBO`) | `clarisWorks.js` | Use Finder info from the corpus `.finf` files to cross-check our kind byte; PRONOM ids in `cwk info` | S | core |
| Each converter has a `verify(output)` that rejects junk results (e.g. 32-byte error text) | `Program.js`, `mwaw2text.js` | `cwk` exits non-zero when it produced nothing useful, so chaining tools can fall back | S | core |
| Golden results with per-format size tolerance instead of exact hashes for unstable outputs | `testdexvert.js` | PDF/SVG golden tests compare structure or size ± n %, not bytes | S | pdf, graphics |

**unfair-office** (crate `unfair-codec-legacy-text` 0.1.1, repo `taunio/unfair-office` not
reachable, MPL-2.0). Read `src/cwk.rs`, `tests/cwk_codecs.rs` from the published crate. It is a
ClarisWorks **4 writer** plus a reader for its own minimal layout: fixed offsets, one `DSET`,
version 4 only, no runs, no other generations. Nothing to adopt; its writer idea (round-trip a
synthetic file) is what our `tests/support` already does.

## Rust binary-format parsers

| Repo | Stars | Licence | Pushed | Read |
|---|---|---|---|---|
| tafia/calamine | 2500 | MIT | 2026-12-24 | `src/datatype.rs` (`Data`), `src/lib.rs` (`Range`, `MAX_CELLS`), `src/xlsb/mod.rs`, `tests/OOM_alloc*.xls`, `examples/excel_to_csv.rs` |
| image-rs/image | 5954 | Apache-2.0 | 2026-12-29 | `src/io/limits.rs`, `tests/limits.rs`, `fuzz/fuzzers/` |
| image-rs/image-png | 538 | Apache-2.0 | 2026-12-10 | `src/decoder/mod.rs` (`Limits`), `fuzz/fuzz_targets/buf_independent.rs`, `.github/workflows/rust.yml`, `cifuzz.yml` |
| OxideAV/oxideav-pict | 2 | MIT | 2026-12-27 | `src/api.rs`, `src/options.rs` (`DecodeOptions`), `src/decoder.rs` (`MAX_RASTER_BYTES`), `fuzz/` |
| mdsteele/rust-cfb | 65 | MIT | 2026-12-20 | `src/internal/directory.rs` (visited set, "loop in tree") |
| m4b/goblin | 1586 | MIT | 2026-12-14 | `src/options.rs` (`ParseMode::Strict/Permissive`), `src/elf/mod.rs` (count checks) |
| gimli-rs/object | 886 | Apache-2.0 | 2026-12-23 | read API (`ReadRef`), unified `File` over formats |
| jam1garner/binrw | 865 | MIT | 2026-07-23 | `binrw/src/helpers.rs` (`count`: capped `reserve_exact` + `take`) |
| sharksforarms/deku | 1448 | Apache-2.0 | 2026-12-28 | `src/impls/vec.rs`, MSRV 1.88 |
| m4b/scroll | 194 | MIT | 2026-08-30 | `Pread` offset-based reads |
| kaitai-io/kaitai_struct | 4760 | compiler GPL-3.0, runtimes MIT | 2026-12-28 | compiler 0.11, Python runtime 0.11 |
| WerWolv/ImHex-Patterns | 1063 | GPL-2.0 | 2026-12-20 | `patterns/apple_single_double.hexpat`, `tests/patterns/` |
| jgm/pandoc | 47439 | GPL-2.0 | 2026-12-29 | `src/Text/Pandoc/` layout (readers → AST → writers, `Logging.hs`) |
| LaurenzV/krilla | 520 | MIT OR Apache-2.0 | 2026-12-21 | `crates/krilla/src/configure/validate.rs` (PDF/A, PDF/UA), `check_gs.py`, `refs/` |
| EmbarkStudios/cargo-deny | 2547 | Apache-2.0 | 2026-12-08 | config reference |
| rust-fuzz/cargo-fuzz, google/oss-fuzz | 1956, 13068 | Apache-2.0 | 2026-12 | CIFuzz action |

| Idea | Where | How we would apply it | Effort | Area |
|---|---|---|---|---|
| Typed cell enum `Data { Int, Float, String, Bool, DateTime, Error, Empty }` + dense `Range<T>` with a cell cap | calamine `datatype.rs`, `lib.rs` | Same shape for spreadsheet/database cells; cap rows × columns before allocating | M | tables |
| Keep crash inputs as named regression files (`OOM_alloc.xls`) | calamine `tests/` | `tests/regressions/<name>.cwk` replayed by one test, for every fuzz find | S | bitmaps, core |
| Allocation budget passed through the decoder (`reserve`, `free`) | image `io/limits.rs`; png `Limits::reserve_bytes` | Done in simple form (`Limits` caps); a running byte budget when tables/bitmaps allocate | done/M | core, bitmaps |
| Check limits from the header *before* allocating | oxideav-pict `options.rs` | Bitmap width × height × depth checked against `Limits` before `Vec` | S | bitmaps |
| `probe` / `inspect` / `decode` / `decode_with(options)` vocabulary | oxideav-pict `api.rs` | Done: `probe`, `parse_header`, `parse`, `parse_with` | done | core |
| Fuzz a 1-byte-at-a-time reader to find buffering bugs; CIFuzz on every PR | png `buf_independent.rs`, `cifuzz.yml` | We parse slices, so not needed; CIFuzz once the repo is public | S | bitmaps |
| MSRV build in CI, `-Zminimal-versions` lockfile | png `rust.yml` | Done: `make msrv` (1.95 was the real minimum, not 1.80) | done | core |
| Visited set against loops in chained structures | cfb `directory.rs` | Needed once we follow zone ids (father/child, groups); keep a visited bitset | S | graphics |
| Strict vs permissive parse mode | goblin `options.rs` | `Limits`-like `strict: bool`: strict rejects what permissive repairs; differential uses permissive | M | core |
| Declarative parsing (binrw/deku derive) | binrw, deku | Not now: our zones are found by validation chains, lengths come from other zones, and we want `Option` everywhere; derive macros add proc-macro deps and hide reads. Revisit for fixed records (print record, rulers) | – | layout |
| Kaitai `.ksy` as an executable spec | kaitai_struct | Done: `docs/format/clarisworks.ksy` + `make ksy-check` | done | core |
| Reader → AST → writer split with a log of warnings | pandoc `Logging.hs`, readers/writers | `Document` stays the AST; text/SVG/PDF writers consume it; diagnostics collected, not printed | M | pdf, graphics |
| Validate generated PDFs (PDF/A, Ghostscript re-write check, reference snapshots) | krilla `validate.rs`, `check_gs.py`, `refs/` | `clarisworks-render` could use krilla (MIT/Apache) or at least its snapshot + validator approach | M | pdf |

## Findings from implementing

- The Kaitai spec found a parser gap libmwaw did not point at: **23 text zones in 14 files**
  (ClarisWorks 5 stationery) are dropped because their character-run block has decreasing run
  starts; libmwaw prints all 23 texts. Fix: keep the frame and drop or sort the bad runs.
- A 65 KB file of nested frames makes `parse` copy 31 MB of text in 949 frames; `parse_with`
  stops at the 16 MiB text cap.
- `rust-version = "1.80"` did not build (`oxideav-pict` needs 1.95, `encoding_rs` 1.88).
- **systemless** (`github.com/benletchford/systemless`, GPL-3.0-or-later, read 2026-12-29 on
  docs.rs): `src/systems/macintosh/quickdraw/fonts/classic_metrics.rs` publishes
  `GetFontInfo` ascent/descent/leading measured on Mac OS 9.0 for the built-in families at
  6–48 points. We use the numbers as facts for line heights (ADR 0023,
  `clarisworks-render/src/fonts/mac_metrics.rs`, own code); nothing was copied. Area: layout.

## Top 10 improvements, ranked

1. **Keep frames whose character runs are out of order** (drop/sort the runs, record a
   diagnostic): recovers 23 texts in 14 corpus files. Area: core (`char_run.rs`). S.
2. **Make `parse` use `Limits::default()`** and have CLI and WASM call `parse_with`, after the
   branches merge (ADR 0017). Area: core, CLI. S.
3. **Every new allocator checks a cap first**: table cells (rows × cols), bitmap pixels, EPS
   size, token counts; add each to `Limits`. Areas: tables, bitmaps, tokens. S each.
4. **Diagnostics list** (`Document.diagnostics`: offset, structure, why skipped) following OFV's
   evidence/unavailable model; `cwk info` prints it. Area: core. M.
5. **Use the ETBL directory**: `DSUM` metadata (title, author, keywords) into `Document` and the
   PDF info dictionary; `SNAP` preview found by directory instead of heuristics. Areas: core,
   pdf. S–M.
6. **Fuzzing with a 64 KiB input cap and a `tests/regressions/` replay test** for every crash
   found (libmwaw, calamine). Area: bitmaps (fuzzing). S.
7. **Font-driven encoding per run**: Symbol, Zapf Dingbats and Japanese fonts select their own
   tables (libmwaw `MWAWFontConverter` idea, own tables from Unicode mappings). Area: tokens. M.
8. **Calamine-style cell model** `Cell { Empty, Number, Text, Date, Bool, Error, Formula }` and
   `Range` with `MAX_CELLS` for `cwk table`. Area: tables. M.
9. **Zone coverage without libmwaw**: track parsed byte ranges (`MWAWEntry::isParsed` idea) and
   report undecoded zones per file. Area: core. M.
10. **Run `make deny`, `make msrv` and `make ksy-check` in CI** (and CIFuzz once public); extend
    the `.ksy` with each newly understood structure so the spec stays executable. Area: core. S.
