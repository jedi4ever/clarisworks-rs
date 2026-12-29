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
Those are not decoded yet; see the roadmap.
