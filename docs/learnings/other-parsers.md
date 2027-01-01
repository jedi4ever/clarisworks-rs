# Other ClarisWorks / AppleWorks readers: inventory, licences, gaps

Surveyed 2026-12-31: every other parser, converter and identification tool for `.cwk`/`.cws`
files we could find, what each reads, how its licence lets us use it, and where it does
something we don't. Earlier notes: [prior-art.md](prior-art.md), [other-repos.md](other-repos.md),
[demand.md](demand.md); libmwaw feature by feature: [libmwaw-parity.md](libmwaw-parity.md).

**Rules applied** (clean room, ADR 0002): libmwaw only through its binaries' output.
Permissive licences (MIT, BSD, Apache-2.0, Unlicense, OGL data): docs and code read for format
facts only, each fact cited below, nothing copied or translated. Copyleft, no licence or
proprietary: documentation, feature lists and binary output only, run in a throwaway Docker
container on tatoine on public files only. Online services: public pages only, no uploads.
Licences were checked with `gh api repos/X` (`license.spdx_id`), crates.io/npm metadata and the
projects' own pages. Note: [other-repos.md](other-repos.md) (2026-12-29) records reading the
sources of libmwaw, unfair-office, ImHex-Patterns, pandoc and teacurran's Java code, which this
rule now limits to docs and binaries; this survey read none of them.

## Inventory

| Project | Form | Licence | Activity | Reads | Outputs | Use allowed | Used here |
|---|---|---|---|---|---|---|---|
| [libmwaw](https://sourceforge.net/projects/libmwaw/) | C++ library + `mwaw2*` tools | MPL-2.0 / LGPL-2.1+ | commits 2026-12 | gens 1–6, all six kinds | librevenge calls: text, ODF via LibreOffice, CSV, SVG | binaries only | `mwaw2text` 0.3.22 on all files below |
| LibreOffice filters `ClarisWorks`, `_Calc`, `_Draw`, `_Impress`, `Claris_Resolve_Calc` | office suite | MPL-2.0 | active | = libmwaw | ODF, PDF, DOCX | binary only | not run (= libmwaw); its test files are new samples (below) |
| filepeek.io, openoldfile.com ([repo](https://github.com/andrewnakas/openoldfile)), johnmcm.com viewer, libmwaw online converter | browser | closed; repo AGPL-3.0 | 2026 | = libmwaw (WASM) | PDF, ODF, XLSX, CSV, HTML | public pages only | read pages |
| dexvert ([Sembiance](https://github.com/Sembiance/dexvert)) | converter framework | Unlicense | 2026-12 | LibreOffice + `mwaw2text` | whatever those give | read for facts | `src/format/document/clarisWorks.js` |
| Filee ([mirror of KnifeLemon/Filee](https://github.com/WDHUS4G/Filee)) | desktop converter | MIT | 2026-10 | LibreOffice, as text documents only (`docs/ENGINES.md`) | DOCX, ODT, PDF, … | read for facts | docs |
| DenBeke/CWK-To-PDF, mamonu gist `appleworkstopdf.py` | batch scripts | none | 2019, 2023 | LibreOffice | PDF | README only | README |
| [Old File Viewer](https://old-file-viewer.bobpritchett.com/docs/clarisworks-documents) (OFV) | browser, own engine | closed | 2026 | gens 1–6 kinds; WP text frames, CTAB sheets and databases, 4–6 drawings, painting zones, SNAP | TXT, HTML, RTF, DOCX, CSV, XLSX, JSON, SVG, PNG, PDF | public docs; browser runs locally | read both format pages |
| [teacurran/appleworks-parser](https://github.com/teacurran/appleworks-parser) | Java CLI | **none** (`license: null`) | 2026-05 | WP text v4–6, page size, margins, kind, fonts, bold/italic/underline | text log, ODT | docs + binary output | built (`mvn package`), run on all files; `docs/*.adoc`, README read |
| AbiWord `clarisworks` import plugin | word processor plugin | GPL-2.0 | AbiWord 3.0.x | claims ClarisWorks WP | AbiWord formats | binary only | Debian `abiword` 3.0.6, `--to=txt` on all files |
| `unfair-codec-legacy-text` 0.1.1 (unfair-office) | Rust crate | MPL-2.0 | 2026-11 | its own minimal CW4 layout (crate description: "read + write") | CW4 bytes | docs only | not run (reads only what it writes) |
| [wemigrate.co.uk](https://wemigrate.co.uk/tools/open-a-cwk-file) | browser, own engine | closed | 2026-11 | version from the header (1–4, 5, 6); text runs ≥ 4 characters as Mac Roman | list, CSV, Excel | public page only | read |
| [thawfile.com](https://thawfile.com/about/) | browser, own engine | closed | 2026-11 | WP only ([demand.md](demand.md)); checked against libmwaw | text | public page only | read |
| [Legacy File Converter](https://legacyfileconverter.com/blog/appleworks-clarisworks-cwk) | Windows app | proprietary | 2026 | WP only | DOCX, PDF | public page only | read |
| [convert.guru](https://convert.guru/cwk-converter) | upload service | proprietary | 2026 | engine not stated | PDF, DOC(X), ODT, RTF, XLM, ODG, PPT, … | public page only | read (files are uploaded: not used) |
| [cwk-document-to-md](https://www.npmjs.com/package/cwk-document-to-md) | npm wrapper | MIT | 2026-03 | uploads to LlamaParse cloud | Markdown | docs only | read (uploads: not run) |
| [Siegfried](https://github.com/richardlehane/siegfried) 1.11.9 + PRONOM signatures | identification | Apache-2.0; PRONOM OGL | 2026 | header bytes: fmt/736 (v1, no kind), 845–849, 738–753 | PUID per file | run + read | run on all files |
| file(1) / libmagic 5.46 (`Magdir/claris`, `apple`) | identification | BSD-2-Clause | 2026 | `BOBO` documents v4–6 only | type string | run + read | run on all files |
| [Apache Tika](https://github.com/apache/tika) 3.2.3 | detection | Apache-2.0 | 2026 | `*.cwk` glob only, no magic (`tika-mimetypes.xml`) | MIME type | run + read | `--detect` on the new files |
| [quatric/AppleWorks-Universal2](https://github.com/quatric/AppleWorks-Universal2) | AppleWorks 6.2.9 recompiled for arm64/x86-64 macOS | none | 2026-12 | everything (it is AppleWorks) | print, Save As | not run: needs a Mac and the user's own AppleWorks | future native referee next to the emulator |
| CiderPress2 (Apache-2.0), ksherlock/aroff (none) | Apple II tools | – | 2026 | Apple II AppleWorks / AWGS: another format | – | – | out of scope |
| Calligra, StarOffice W4W, MacLinkPlus, Kaitai gallery, ImHex-Patterns, 010 templates | – | – | – | none reads `.cwk` (Calligra `filters/words`: no ClarisWorks; W4W read it as plain text per teacurran; MacLinkPlus is gone); no `.ksy`/`.hexpat`/`.bt` for it exists besides ours | – | – | trees checked |

So there are **three independent readers** besides libmwaw: OFV (closed), teacurran (Java,
unlicensed) and wemigrate (text runs only). Everything else is libmwaw under another name.

## Comparison on files (tatoine, Docker, public files only)

`tools/other-parsers/run_oracles.sh` runs every tool on a folder; `compare_words.py` counts per
file the words (lower-cased `\w+` multisets) a tool prints that `cwk text` lacks; "also in
libmwaw's" keeps only those that libmwaw prints too (a second reader agrees they are text).
`cwk` 1.0.0, commit `ef535dc`.

| Tool | Public corpus (349) | New samples (38) |
|---|---|---|
| `cwk text` | 349 open | 36 open; 2 refused: ClarisResolve and ClarisDraw (other Claris products, own formats) |
| libmwaw `mwaw2text` | 346 open; 336 of 605,074 words not in ours (0.1 %, 22 files) | 38 open; 93 of 8,471 words not in ours (8 files) |
| teacurran | text for 137 files (122 of 154 WP, 15 databases; no drawing, sheet or painting); 5,848 words not in ours, 2 of them in libmwaw's; never text where ours is empty | text for 23 files; 1,500 words not in ours, 2 in libmwaw's (the same glued pair) |
| AbiWord plugin | 340 exit 0, 9 errors; 4,317 words in all (ours 605k), 14 outputs are the raw file bytes; 0 words both it and libmwaw print that we lack | 22 of 38 outputs are raw bytes; of the 37 words it shares with libmwaw but not ours, 35 are in the two non-ClarisWorks files, 2 a word pair libmwaw glues |
| Siegfried | 345 same kind as ours, 4 v1 files only `fmt/736` (no kind) | 32 same kind, 4 v1 generic, 2 unknown (the two non-ClarisWorks) |
| file(1) | 332 v4–6 recognised, 17 v1–3 called `data` | 9 of 38 |
| Tika | by extension only | 9 of 38 (the `.cwk` names) |

What the words not in ours are:

- **Public corpus, libmwaw:** none is text we lack. libmwaw glues words across paragraph and
  frame boundaries (9 files: `forestssummarize`), prints the two Japanese files as Mac Roman
  (138 tokens), writes empty-text formula results as dates (L7, 2 files), writes `nan` (L18) and
  rounds a date up a day (2 files), prints its own `error: find no sheets` line (3 files) and
  page fields (4 files). All already reviewed in the
  differential ([table-parity.md](table-parity.md), `reports/libmwaw-quirks.tsv`).
- **teacurran and AbiWord:** junk, not text: raw zone bytes (`colm`, `chnk`), accented words
  split where it decodes Mac Roman wrongly (`d terminer`), and AbiWord's raw dumps. Its
  metadata (version, page size, margins, kind, fonts) is all in `cwk info` too; its "document
  type" is wrong for v5 (below).
- **New samples, libmwaw:** 53 words are the two non-ClarisWorks files; **30 are a real gap**
  (gap 2); 6 are libmwaw's `##### Page N` lines in presentations; 2 are `ℝ` (gap 7); 2 glued.

## New public sample files (not in our corpus)

sha256 against all 349 corpus files: 74 files, **38 unique, none already in the corpus**; 36 are
ClarisWorks (gen 1: 4, gen 2: 20, gen 4: 3, gen 5: 3, gen 6: 6). Generations 1–4 come as BinHex
(`.hqx`, type/creator kept): `tools/other-parsers/hqx_data_fork.py` writes the data fork.

| Source | Files | Licence | Adds |
|---|---|---|---|
| LibreOffice `writerperfect/qa/unit/data/{writer,calc,draw,impress}/libmwaw/pass/` | 18 (16 CW + ClarisResolve + ClarisDraw) | MPL-2.0 (repository) | one file per gen and kind: v1/v4/v5/v6 databases, v2/v4–6 paintings, **an AW6 presentation**, an AW6 Insert Table document |
| libmwaw `libmwaw-regression.tar.bz2` (SourceForge, 2016) `ClarisWorks/` | 20 + libmwaw's expected `.raw/.csv/.html/.svg` | not stated | **a second AW6 presentation** (`presNimp`), v1 French maths text; the expected outputs are libmwaw oracle data |
| libmwaw `corpus/clariswksfuzzer_seed_corpus.zip` (oss-fuzz seeds) | 36, of them 16 `added-2026-11/info-mac/CLARISWORKS/*.hqx` | not stated | 16 real Mac stationery files (`sWWP`, `sWGR`, `sWDB`, `CWWP`) from the Info-Mac archive, gen 2 |
| Infinite Mac `ClarisWorks.zip` (already fetched) | 54 `CWLi` libraries, 1 `Styl`, 18 resource-only `HDNI` assistants | as the corpus | **libraries** (gap 1); `make corpus` drops them because bytes 4–7 are not `BOBO` |

teacurran's 64 and dexvert's 28 files are all in the corpus already.

## Format facts from them, checked on the corpus

| Fact | Source | Check | Our docs |
|---|---|---|---|
| v5–6 bytes 8–11 repeat bytes 0–3 of the version that *created* the file | teacurran `docs/header.adoc` ("previous version") | v6 files converted from ClarisWorks 5.0v1 Windows: `05029900` (3 of 3); native 6.2.9: `0607e100`; 2 infinite-mac script docs `04078500` | `text-encoding.md` only; not shown by `cwk info` |
| byte 2 `0x99` = the ClarisWorks 5.0v1 **Windows** build | teacurran (`9900` Windows, `E100` OS X, `AD00` OS 9) | all 8 Windows files; but Mac 5.0 files use `0x81`–`0x88`, so it is a build code, not a platform flag | `text-encoding.md` |
| Windows ClarisWorks writes the header-block tag `LOM!` byte-reversed as `!MOL` | teacurran `docs/keywords.adoc` | `!MOL` in 8 of 8 Windows v5 files and 3 of 3 v6 files converted from them; `LOM!` in 264 Mac v5 and 52 v6 | **missing**: a second platform signal |
| "document type at 0x80" (`0202` WP, `0101` drawing, `1515` painting, `0303` sheet) | teacurran `docs/document_types.adoc` | **wrong**: 0 in all 273 v5 files; in v6 `0202` for 51 WP, `1515` for 1 painting, `0101`/`1416` for drawings. The kind byte at 242/248/256/268/278 is right (Siegfried/PRONOM agree on 345 of 345) | `header.md` is right |
| FNTM records are 69 bytes | teacurran `docs/fonts.adoc` | **wrong**: 68 (the size word `0x0044` precedes the tag; records 68 apart) | `styles.md` is right (332 of 332 = libmwaw) |
| v1–3 top-level `FNTM` "written by Windows ClarisWorks 1.0" | OFV format page | **partial**: in 13 v1–2 files, 10 of them Mac files from BinHex archives (8 Info-Mac stationery, 2 LibreOffice samples, Mac type codes) and the 2 Japanese Mac files; only the v1 `DANSE.CWK` (Arial, script 139) looks like Windows ClarisWorks 1.0 | `styles.md` ("some files") |
| PRONOM signatures end at the kind byte: the first 8 bytes (v1, no kind), 249, 257, 269 or 279 bytes | Siegfried basis column | matches our kind offsets 248/256/268/278 | `header.md` |
| password: not stored, content not encrypted | teacurran `docs/index.adoc` | no password sample | parity row "n/a" |
| Mac types: stationery `sWWP sWGR sWSS sWPT sWDB`, `lCLW`; creators `BOBO`, `CWKJ`, `CWKS` | dexvert `clarisWorks.js` (Unlicense); `sWDB` from the seed corpus | `.hqx` types above | **missing** (we detect by content; stationery is a Finder flag, not in the data fork as far as seen) |
| other Claris files: palette `.plt` (`10 E1 00 00 08 08`), dictionary `.msp`, clip-art PICT | file(1) `Magdir/claris` (BSD) | not in the corpus | not documents |

**`CWLi` libraries** (no project documents them; our own byte observation on the 54 Infinite Mac
files): byte 0 `05`, bytes 1–3 a 5.0 build code, `CWLi` at 4–7, creator `BOBO` (40) or `Bobo`
(14) at 8–11, a creating version at 12–15 (`04000000` or `0507xx00`); then zones like a v5
document (`DSET`, `STYL` with `CHAR`/`RULR`/`FNTM`/`NAME`/`LKUP`/`HASH`/`GRPH`/`CELL`), item
names as Pascal strings, and a `MARK` (`MRKS`/`MOBJ`) block at the end instead of the `ETBL`
end marker. 10 of 54 hold PICT v2 data. Neither we nor libmwaw (0 of 54) nor any other tool
opens them. Since ADR 0073 we do (`docs/format/libraries.md`).

## Ranked gaps (where another tool or sample shows something we don't do)

| # | Gap | Evidence | Who has it | Effort |
|---|---|---|---|---|
| 1 | **Read clip-art libraries (`CWLi`)**: list items with names, draw each as a drawing / extract its pictures | 54 public files; nobody else reads them | **done** (ADR 0073, `docs/format/libraries.md`): all 54 open, 1,173 named entries | M–L |
| 2 | **Dates and times in gen 1 and gen 4 databases come out empty** in text and CSV | LibreOffice `ClarisWorks_DB_2.0` (generation byte 1) and `_DB_4.0`: ours leaves 10 of their 12 date/time values empty (gen 1: all 6; gen 4: the 3 dates and 1 time), libmwaw prints `01/01/2004`, `03:00:00`, …; the documents' own notes list the values. Both of us print `00:00:00` for the two other gen-4 times, which the note gives as 3:00 and 4:00 (L19). The gen 5 and 6 copies of the same database come out right in both | libmwaw | S–M |
| 3 | Add the 36 new samples to `make corpus` (LibreOffice MPL-2.0 files first; ask about the unlabelled libmwaw sets) and decode `.hqx` there | 2 AW6 presentations (our corpora had 0 outside the emulator's templates and synthetic files; ours already prints libmwaw's words and 2 and 3 slides where libmwaw has 2 and 3 pages), 1 AW6 Insert Table file, 16 Info-Mac stationery, 4 paintings | – | S |
| 4 | `cwk info`: creating version and platform (bytes 8–11, byte 2, `!MOL`), "converted from ClarisWorks 5.0 (Windows)" | 11 Windows-made public files | teacurran prints raw version; wemigrate names the version | S |
| 5 | `cwk info` / JSON: PRONOM PUID per file (archives ask, [demand.md](demand.md)); a kind for v1 where PRONOM has only `fmt/736` | Siegfried agrees with our kind on 377 of 377 typed files | Siegfried, dexvert | S |
| 6 | Exports others offer: XLSX for sheets/databases, DOCX/RTF/ODT for WP | OFV (XLSX, RTF, DOCX), filepeek/LibreOffice (ODF, XLSX), Legacy File Converter (DOCX) | **DOCX and XLSX done** (ADR 0078, `docs/office-export.md`): every public file exports, checked with OnlyOffice renders; RTF/ODT not planned | M each |
| 7 | v1 symbol font: libmwaw maps `R` in Mac font 201 to `ℝ` | libmwaw-regression `1.0/dev15-4` (2 characters) | libmwaw | S, needs the font's name |
| 8 | Database calculated records and SUM summaries evaluated from definitions; sort definitions decoded | OFV docs (we show saved values; parity row "sort definitions: n/a") | OFV | M |
| 9 | Presentations: `cwk info` says `page: unknown` for both real AW6 presentations | `impress/ClarisWorks_6.0.cwk`, `presNimp.cwk` | – | S |
| 10 | Other Claris products in the same sets: ClarisResolve (`RsWs`/`Rslv`), ClarisDraw (`dDrw`/`CDrw`) | 2 files; libmwaw reads both | libmwaw | L, out of scope |

No tool opens a ClarisWorks file we fail to open, and none prints ClarisWorks text that both it and libmwaw
have and we lack, apart from gaps 2 and 7. Nothing found for ClarisWorks for Kids or AppleWorks
5 for Windows files specifically (AppleWorks 6 Help lists "ClarisWorks for Kids" as a save
format; no sample found).

**Closed (ADR 0072):** gap 2 (dates and times: an unnormal 80-bit number; AppleWorks 6's
print of both databases agrees, and the two `00:00:00` times are zero in the file, so L19 is
not a libmwaw bug), gap 3 for the LibreOffice files (`make corpus` source `libreoffice`, 16
files; the libmwaw sets wait for the maintainer), gaps 4, 5 and 9 (`cwk info`: `saved by:`,
`created by:` with the platform, `pronom:`, and the presentations' own page setup) and gap 7
(the Math font, font 201 in v1–3 files). Left from those files: the AW6 Insert Table
document reads its cells in zone order where libmwaw reads them row by row (and a page text
box first), and two tables anchored in consecutive paragraphs overlap in our layout; the
presentation's text differs from libmwaw's only by libmwaw's `##### Page N` line.

## Sources

teacurran: `README.md`, `notes.md`, `test_files/README.md`, `docs/*.adoc` at commit `0afcd60`
(2026-05-16), no licence file. OFV: `/docs/clarisworks-documents`, `/docs/clarisworks-format`
(read 2026-12-31). dexvert `src/format/document/clarisWorks.js` (Unlicense). Filee
`docs/ENGINES.md` (MIT, fork `freelancerdaud/Filee-file-converter`). file 5.48 `magic/Magdir/claris` (BSD-2-Clause). Tika
`tika-core/.../tika-mimetypes.xml` (Apache-2.0). Siegfried 1.11.9 with its bundled signatures.
PRONOM fmt/736–753, 845–849. Service pages as linked above. Licences: `gh api repos/X`
(`license.spdx_id`), crates.io API, npm page. The tatoine work dir was reduced to these counts.

The oracle image: `debian:trixie-slim` with `libmwaw-tools abiword file default-jre-headless
maven git`, Tika's `tika-app` jar and Siegfried's static Linux build beside it; removed after.
