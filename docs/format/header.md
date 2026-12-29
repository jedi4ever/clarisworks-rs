# File header

| Offset | Size | Meaning | Source |
|---|---|---|---|
| 0 | 1 | generation: 1 = CW1, 2/3 = CW2–3, 4 = CW4, 5 = CW5, 6 = AW6 | libmwaw `ClarisWksDocument::checkHeader`, OFV |
| 1 | 2 | unknown (`07e1` in AW 6.2.9 files) | libmwaw prints it as `unk` |
| 3 | 1 | unknown, usually 0 | libmwaw |
| 4 | 4 | ASCII `BOBO` (the Mac creator code) | libmwaw, OFV, PRONOM |
| 242 / 248 / 256 / 268 / 278 | 1 | document kind for generation 1 / 2–3 / 4 / 5 / 6 | libmwaw, OFV |

Kind values: 0 drawing, 1 word processing, 2 spreadsheet, 3 database, 4 painting,
5 presentation (AW6 only). libmwaw converts drawings as text documents.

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
