# Marks: bookmarks, URL links, document links

ClarisWorks 5 keeps bookmarks and links in one zone listed in the end table (`ETBL`, see
[styles.md](styles.md)) under the tag `MARK`. Parser: `crates/clarisworks/src/marks/`.
libmwaw reads the zone header only (`ClarisWksDocument::readMARKList` stops for files
before version 6) and emits nothing; everything below the list header is from the corpus.

## Zone

| Offset | Size | Field | Source |
|---|---|---|---|
| 0 | 4 | `MARK` | libmwaw `readMARKList` |
| 4 | 4 | size of the rest of the zone (zone length − 8) | libmwaw; corpus: 328 / 328 zones |
| 8 | 4 | `MRKS` | libmwaw |
| 12 | 2 | 3 | libmwaw; corpus |
| 14 | 2 | number of lists | libmwaw (`N`); corpus: 49 files have lists |
| 16 | 22 | rest of the 30-byte `MRKS` header (ends with `MOBJ`) | libmwaw skips it |
| 38 | | the lists, one per kind | libmwaw; corpus |

## List

| Offset | Size | Field | Source |
|---|---|---|---|
| 0 | 4 | `MARK` | libmwaw |
| 4 | 2 | 2 | corpus (libmwaw calls it `f0`) |
| 6 | 2 | number of marks | libmwaw (`N1`) |
| 8 | 4 | kind: `Book` bookmark, `LURL` URL link, `LDOC` document link | libmwaw |
| 12 | 32 | plural name (`Book Marks`, `URL Links`), Pascal string, padded | corpus |
| 44 | 32 | singular name, Pascal string, padded | corpus |
| 76 | 8 | `0000 80c6 0000 0000` (`8050` for bookmarks) | corpus, not used |

AppleWorks 6 adds a word after the kind and stores the kind data differently (libmwaw
`readBookmark`, `readURL`, `readDocumentMark`). No public or private file has a v6 list
(private set: 1367 v6 files, every `MARK` zone has zero lists), so v6 lists are not read.

## Mark

| Offset | Size | Field | Source |
|---|---|---|---|
| 0 | 2 | `ffff` or a small number | corpus (libmwaw expects −1 in v6) |
| 12 | 2 | flags (`8000`, `8040` on links to other files) | corpus, not used |
| 16 | 2 | mark id; a document link names its bookmark by it | corpus: 54 / 54 links |
| 22 | 32 | name, Pascal string (< 32 bytes) | libmwaw (`tSz < 32`); corpus |
| 54 | 4 | length of the kind data | corpus: all 438 marks |
| 58 | n | kind data | corpus |
| 58 + n | 8 or 14 | anchor | corpus |

Kind data: a bookmark has none; a URL link has the URL bytes (no length byte); a document
link to a bookmark of the same document has 294 bytes, zero except the bookmark id at 290; a
link to another file has 545–637 bytes holding a Mac alias of that file (not decoded).

Anchor: a word, then

- 0: nothing placed (6 more bytes, zero), corpus: 35 links;
- 2: a text range: zone id (32 bits), start and end character positions (32 bits each,
  start ≤ end), corpus: 52 bookmarks, 24 URL links, 53 document links, all in zone 1;
- 3: an object: zone id (32 bits) and object index (16 bits), corpus: 273 document links
  and 1 bookmark.

Positions count bytes of the frame's text, like token positions
([text-tokens.md](text-tokens.md)). A bookmark covers one character; a link covers its text.

Public corpus (all v5 stationery): 49 files, 53 bookmarks, 24 URL links, 361 document links
(54 to a bookmark of the same file).
