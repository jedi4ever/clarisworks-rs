# File header

| Offset | Size | Meaning | Source |
|---|---|---|---|
| 0 | 1 | generation: 1 = CW1, 2/3 = CW2–3, 4 = CW4, 5 = CW5, 6 = AW6 | libmwaw `ClarisWksDocument::checkHeader`, OFV |
| 1 | 3 | with byte 0, the version of the application that saved the file: a build code (`07 e1 00` AppleWorks 6.2.9 for OS X, `02 99 00` ClarisWorks 5.0v1 for Windows; Mac 5.0 builds `07 81 00`–`07 88 00`) | teacurran `docs/header.adoc`; libmwaw prints it as `unk` |
| 4 | 4 | ASCII `BOBO` (the Mac creator code) | libmwaw, OFV, PRONOM |
| 8 | 4 | v5–6: bytes 0–3 of the version that **created** the file; v1–4: `00 01 xx xx`, no version | teacurran ("previous version"); corpus below |
| 242 / 248 / 256 / 268 / 278 | 1 | document kind for generation 1 / 2–3 / 4 / 5 / 6 | libmwaw, OFV |

Kind values: 0 drawing, 1 word processing, 2 spreadsheet, 3 database, 4 painting,
5 presentation (AW6 only). libmwaw converts drawings as text documents.

## Creating version and platform

Model: `Document::origin` (`Origin`: `saved_version`, `created_version`, `platform`), shown by
`cwk info` (`saved by:`, `created by:`) and the viewers' info pane (ADR 0072).

- **Bytes 8–11** of a generation 5–6 file repeat bytes 0–3 of the version that created it
  (teacurran `docs/header.adoc`). Corpus (276 v5 and 60 v6 files): v5 files created by
  ClarisWorks 2 (6), 3 (1), 4 (187) and 5 (82, of them the 8 Windows files `05 02 99 00`); v6
  files created by AppleWorks 6 (54, e.g. 6.2.9 `06 07 e1 00`), ClarisWorks 4 (3) and the 3
  converted from ClarisWorks 5.0v1 for Windows (`05 02 99 00`). Generations 1–4 store `00 01`
  and a word there.
- **Platform tag.** The header block after the document summary holds `00 18 00 02` and a
  4-byte tag: `LOM!` from Mac ClarisWorks and AppleWorks, written byte-reversed as `!MOL` by
  Windows ClarisWorks (teacurran `docs/keywords.adoc`). AppleWorks 6 keeps the tag when it
  converts a file, so it names the creating platform. Corpus: `!MOL` in 8 of 8 Windows v5
  files and their 3 v6 conversions; `LOM!` in every other v5 and v6 file but one script
  document (at bytes 395–410 in v5, 1436–1440 in v6; after a large header picture in 2
  stationery files, still before the first zone); no tag in generations 1–4. Byte 2 `0x99`
  is the Windows 5.0v1 build, not a platform flag (Mac 5.0 builds use `0x81`–`0x88`).

## PRONOM ids

`Header::pronom_id` (shown by `cwk info` as `pronom:`): The National Archives' registry has one
id per generation and kind, matched on the header bytes up to the kind byte (Siegfried's basis
column: the first 8, 249, 257, 269 or 279 bytes): generation 1 `fmt/736` (any kind), 2–3
`fmt/845`–`849`, 4 `fmt/738`–`742`, 5 `fmt/743`–`747`, 6 `fmt/748`–`753`, in the order drawing,
word processing, spreadsheet, database, painting, (AW6) presentation; `fmt/737` is ClarisWorks
2–3 of an unknown kind. Checked against Siegfried 1.11.9 on the corpus
([other-parsers.md](../learnings/other-parsers.md)).

After the header come DocHeader and DocInfo (372 bytes, 352 in v1, 374 in v6), then the zones.
Their page setup is decoded ([page-setup.md](page-setup.md)); the summary follows.

## Document summary (v4–6)

AppleWorks' Document Info (title, category, description, author, version, keywords) sits in the
header area as six strings: a 32-bit length, then a Pascal string whose length byte is that
length minus one; a zero length is an empty string. Order and names: libmwaw
`ClarisWksDocument::readDSUM` (it maps them to `dc:title`, `librevenge:category`,
`dc:description`, `dc:creator`, `librevenge:version`, `meta:keywords`).

| Generation | Offset of the first string | Source |
|---|---|---|
| 4 | 0x14c | libmwaw debug dump; corpus: 4 of 4 files validate |
| 5 | 0x158 | libmwaw debug dump; corpus: 273 of 273 |
| 6 | 0x56c | libmwaw debug dump; corpus: 55 of 55, private set: 1367 of 1367 |

The end table may also hold a `DSUM` entry (tag, 32-bit length, the same six strings); the
parser reads the header copy only. Corpus: 281 public and 132 private files set at least one
string, the same files libmwaw gives metadata. Model: `Document.summary`
(`DocumentSummary`, raw bytes in the document encoding; `None` when every string is empty).
Shown by `cwk info`, as the PDF document information (title, author, subject = description,
keywords) and in the HTML `<head>` (`<title>`, `author`, `description`, `keywords` meta tags).
