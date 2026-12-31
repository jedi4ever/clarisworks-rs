# Styles: fonts, colours, rulers, paragraph runs, named styles

What a renderer needs to lay out text, apart from the page ([page-setup.md](page-setup.md)).
Parser folder: `style/`. Decisions: [ADR 0013](../adrs/0013-styles-and-page-setup-model.md).

## Record lists

Many tables share one layout (libmwaw `ClarisWksStruct::Struct::readHeader`):

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | size *n* of what follows |
| 4 | 2 | record count |
| 6 | 2 | type, usually −1 |
| 8 | 2 | unknown |
| 10 | 2 | record size |
| 12 | 2 | header size *h* |
| 14 | 2 | unknown |
| 16 | *h* | header; in the STYL zone the four-byte list tag |

Then the records. A size of 0 means an empty list. Lists in the STYL zone can be longer than
fixed fields + header + records. The parser then reads the records from the end of the list.
Module `style/record_list.rs`.

## End table (v2–6)

The last 20 bytes of the file start with the offset of the `ETBL` tag. At that offset: `ETBL`,
a 32-bit size, then (size − 16) / 8 entries, each a tag and a 32-bit offset. The last entry is
the table itself, and a zone ends at the next entry's offset. Source: libmwaw
`ClarisWksDocument::readEndTable`. Corpus: valid in all 332 v4–6 files and absent from the 17
v1–2 files. Module `style/end_table.rs`.

## STYL zone (v4–6)

The end-table entry `STYL` points to the tag `STYL`. In v5–6 a 32-bit length follows (v4 has
none), then record lists up to the next entry. Lists of 16 bytes or less have no room for a tag
and are skipped. Source: libmwaw `ClarisWksStyleManager::readStyles`. Corpus: the walk ends
exactly at the zone end in 332 of 332 files. Tag order in 262 files: `STYL HASH CHAR HASH CELL
HASH GRPH HASH RULR HASH LKUP NAME FNTM`. v6 adds `KSEN HASH` before `LKUP`. Module
`style/style_zone.rs`.

## Font names

Character runs store a font id ([text-frames.md](text-frames.md)).

- **v4–6:** the id is a position in the `FNTM` list of the STYL zone. Records are 68 bytes:
  word 1, word 2, then a Pascal name (OFV "Character runs and the font table"; libmwaw
  `readFontNames(N, dataSize)`). OFV calls word 1 the font number; libmwaw calls it the name
  encoding and treats 0x4000 as Japanese. Common values: 21, 3, 20, 2001, and 0xffff (89
  entries, always with word 2 = 4). Corpus: our list equals libmwaw's `FntNames` in 332 of
  332 files.
- **v1–3:** the id is a Mac font number. Some files also have a top-level `FNTM` zone: the tag,
  then an exact record list of 72-byte records (number, word 2, two unknown words, Pascal name
  at +8). Source: libmwaw `readFontNames()`; corpus: 5 of 22 v1–3 files, Mac files as well as
  Windows ones: the two Japanese Mac files (for example `書中見舞`), LibreOffice's v2
  `calc/ClarisWorks_2.0` and `draw/ClarisWorks_2.0` (BinHex with Mac type and creator codes) and
  the v1 `DANSE.CWK` (Arial, script 139, which looks like Windows ClarisWorks 1.0; OFV calls the
  zone a Windows ClarisWorks 1.0 table, but 10 of the 13 v1–2 files with it in the survey's
  samples are Mac files, [other-parsers.md](../learnings/other-parsers.md)).
  `Document::font_name` looks there first, then in the classic numbers: 0 Chicago,
  1 application font (Geneva), 2 New York, 3 Geneva, 4 Monaco, 5 Venice, 6 London, 7 Athens,
  8 San Francisco, 9 Toronto, 11 Cairo, 12 Los Angeles, 13 Zapf Dingbats, 14 Bookman,
  15 Helvetica Narrow, 16 Palatino, 18 Zapf Chancery, 20 Times, 21 Helvetica, 22 Courier,
  23 Symbol, 24 Taliesin, 33 Avant Garde, 34 New Century Schoolbook (Inside Macintosh: Text,
  Font Manager; same list in libmwaw `MWAWFontConverter`).

libmwaw writes Times as "Times New Roman" in its output. That is a renaming on output, not
what the file stores.

A stored font number is not always what AppleWorks 6 prints: in a generation 2–3 database
holding styled values, field values print in Helvetica 12 whatever their field object's
number (14, Bookman, in `Medical CW2DBase`); see `database.md`, "Field fonts" (ADR 0063).

### Font encodings

Text bytes are in the encoding of the run's font. `Document::font_encoding_hint(font_id)`
returns a `FontEncoding` so text decoding can switch per run (module `style/font_encoding.rs`):

| Evidence | Encoding | Source |
|---|---|---|
| font number 0x4000–0x41ff | `Japanese` (Shift-JIS) | Inside Macintosh: Text (script ranges); corpus: `0x4101`, `0x4140`, `0x4142` |
| font number 0x4000 + 512·(s − 1) … | Mac script *s*: 2 trad. Chinese, 3 Korean, 7 `Cyrillic`, 25 simpl. Chinese | Inside Macintosh: Text |
| name `Symbol` | `Symbol` (Greek and math glyphs) | libmwaw `MWAWFontConverter` |
| name `Zapf Dingbats` | `ZapfDingbats` | libmwaw `MWAWFontConverter` |
| name `Wingdings` | `Wingdings` | libmwaw `MWAWFontConverter` |
| name `Math`, or Mac font number 201 in a v1–3 file whose font table does not name it | the Math table (not a `FontEncoding`: decoded in `decode_runs`) | libmwaw's output (below) |
| names `Osaka`, `Osaka Tohaba`, `Heisei Mincho`, `Heisei KakuGothic`, `Hiragino …` | `Japanese` | libmwaw `MWAWFontConverter` (Osaka family) |
| names `APC Courier`, `Baston CYR`, `Latinskij`, `Priamoj`, `Priamoj Prop`, `Sistemnyj` | `Cyrillic` | libmwaw `MWAWFontConverter` |
| anything else | `Roman` (the document encoding) | |

The script range of the number takes priority over the name. 0xffff is not a script number.
In the corpus, Japanese font names are themselves Shift-JIS (`cwk info` decodes them that way).

`Document::plain_text` decodes runs in a `Symbol` font with the Symbol character set
(`style/symbol_charset.rs`, `symbol_char`, `decode_symbol`): `a` → α, `-` → − (U+2212),
`\xa3` → ≤. Table: Apple's Symbol mapping (unicode.org `MAPPINGS/VENDORS/APPLE/SYMBOL.TXT`,
its 0xe2–0xe4 sans-serif variants without the variant tag); bytes it leaves empty fall back to
the document encoding. Private test set: 7 documents with Symbol runs went from "differs" to
libmwaw's characters (libmwaw decodes Symbol runs the same way). Zapf Dingbats and Wingdings
runs get their own tables ([character-styles.md](character-styles.md), Dingbat fonts); the
PDF/HTML text decodes all three per run as plain text does (ADR 0052).

**Math font.** libmwaw-regression `1.0/dev15-4` (a v1 French maths text, no font table) sets
two `R` in Mac font 201, which `mwaw2raw` names `Math` and `mwaw2text` prints as ℝ. The table
(`style/math_charset.rs`) is libmwaw's as its output shows it: each byte 0x21–0xfe put in that
file's first Math run and the file converted with `mwaw2text` (21 bytes differ from Mac Roman:
`"`/`'` ∪, `(` ∩, `+` ≠, `1`/`9` ⊂, `3` ∧, `6` ⨯, `C` ℂ, `D` Ⅾ, `G` Γ, `I` Ⅰ, `N` ℕ, `R` ℝ, `Z` ℤ,
`c` ɕ, `d` δ, `e` ℯ, `h` ℎ, `p` ƿ, `v` ⅴ). Only `R` occurs in a real document; the rest is
unchecked against AppleWorks. The PDF writer draws a letterlike character its font lacks (ℝ, ℕ,
ℤ, ℂ, …; the Liberation fonts have none) with the plain letter's glyph and keeps the character
as the text.

## Colours

The byte after the size in every character run (offset 9 in the 10-, 12- and 18-byte runs) is a
colour index (libmwaw `ClarisWksStyleManager::readFontAndPos`). It indexes a default palette
(libmwaw `setDefaultColorList`). A document could store its own palette: in v4–6 the second
block after the print record (libmwaw `readColorList`, 16 bytes per colour). That block is empty
in all 332 v4–6 corpus files, so the parser always uses the defaults.

- **v1:** 81 colours. White, black, seven greys, then hues.
- **v2 and later:** 256 colours. First 16 named colours: white, black, 777777, 555555, yellow
  ffff00, ff6600, dd0000, ff0099, 660099, 0000dd, 0099ff, 00ee00, 006600, 663300, 996633,
  bbbbbb. Next, the 6×6×6 cube (levels ff cc 99 66 33 00, blue fastest) without the colours
  already listed. Then nine-step red, green and blue ramps (dd bb aa 88 77 55 44 22 11; blue
  starts at ee) and seven greys (ee dd aa 88 44 22 11).

Index 1 is black. Corpus: in all 153 word-processing files, every colour of a body run with
visible text appears in libmwaw's output.

## Paragraph runs

Block 0 after a text `DSET` zone ([text-frames.md](text-frames.md)): a 32-bit length, then
entries of start u32 and reference i16, plus a flags word in v2+. Entries are 6 bytes in v1 and
8 later. Starts never decrease. Source: libmwaw `ClarisWksText::readParagraphs`.

- v1–3: the reference is a ruler index.
- v4–6: the reference is a style lookup id: `LKUP[ref]` → style definition → its ruler.

`ParagraphRun.ruler_id` holds the resolved index into `Document.rulers`. Corpus: all 2876
paragraph-run lists we read equal libmwaw's (start and resolved ruler), and every run resolves.
libmwaw reads 24 more lists, from frames we do not find yet.

## Rulers

Where: v1–3 store an exact record list right before the print record (corpus: 17 of 17). v4–6
use the `RULR` list of the STYL zone. Record size: 92 (v1), 96 (v2–3), 108 (v4–6). Source:
libmwaw `ClarisWksText::readParagraph`.

| Offset (v1–3) | v4–6 | Size | Field |
|---|---|---|---|
| – | 0 | 12 | v4–6 prefix (bytes 10, 11: list label type and level) |
| 0 | 12 | 2 | use count |
| 2 | 14 | 2 | alignment and line spacing |
| 4 | 16 | 6 | first-line, left, right indent (i16 points) |
| 10 (v2–3) | 22 | 4 | space before u8, unit, space after u8, unit |
| 14 / 10 (v1) | 26 | 2 | unknown byte, tab count |
| 16 / 12 (v1) | 28 | 4 × n | tabs: position i16, flags, decimal character |

- **Alignment:** bits 14–15 (bits 13–14 in v6). Values: 0 left, 1 center, 2 right,
  3 justify.
- **Line spacing:**
  - v1: low byte = value; bit 0x2000 means points, otherwise half lines above single.
  - v2–6: bits 0–2 are the unit (0 proportional in half lines; 1–6 a length unit, the value
    always in points: AppleWorks 6 saved 0.5 in as 36 with unit 1, 20 pt with unit 2 and 2 pi
    as 24 with unit 6, ADR 0057) and the rest is the value. The word is masked with 0x3fff
    (0x9fff in v6). Unit 7, or values out of range, give `None`.
- **Space before/after:** the value byte is points whatever the unit byte next to it (0 when
  the dialog said lines, 2 points): AppleWorks saved "1 line" as 16 with unit 0 and prints
  16 pt (ADR 0057).
- **Tab flags:**
  - v1: alignment in bits 0–1.
  - v2–5: alignment in bits 6–7, leader in bits 0–1.
  - v6: alignment in bits 5–6, leader in bits 0–1.
  - Alignment values: 0 left, 1 center, 2 right, 3 decimal. Leader values: none, `.`, `-`, `_`.
  - A tab count that overruns the record (0xff in some v1–2 rulers) means no tabs.

Corpus, compared with libmwaw's debug dump of every ruler:

- Ruler count: equal in 349 of 349 files.
- Alignment and tab count and positions: equal for 3320 of 3320 rulers.
- Line spacing: equal for 3319. In the remaining one the word decodes to no defined unit, and
  that ruler is corrupt anyway (libmwaw gives it a 63.8 inch left margin).
- Indents and spacing: equal for 3103. The other 217 are list levels: libmwaw subtracts the
  label width (0.2 inch per level) from the left indent. We keep the stored value.

The model keeps stored values. libmwaw also subtracts 28 pt from a non-zero right indent on
output.

## Named styles (v4–6)

STYL-zone lists (libmwaw `readStylesDef`, `readLookUp`, `readStyleNames`):

- **`STYL`:** definitions of 28 bytes (30 in v6). The character style id is at +18, the ruler id
  at +24, the name id at +26 (+28 in v6).
- **`LKUP`:** one i16 per lookup id, an index into the definitions.
- **`NAME`:** lookup id i16, then a Pascal name in records over 4 bytes.

- **`GRPH`:** graphic styles of 24 bytes (28 from v5): line width at +10, line and fill
  colour indexes at +12 and +13, line and fill pattern i16 at +14 and +16 (1 none, 2 solid);
  records with a pattern outside 0–64 are refused. A definition's graphic style id is at +22
  (libmwaw `readGraphStyles`, `readStylesDef`). `StyleSheet::graphics`, `StyleDef::graphic_id`.
- **Gradient list:** untagged list of 40-byte records (see `graphics.md`, Gradients);
  `Document::gradients`.

`StyleSheet::style_name(lookup_id)` returns the name when the style is named directly. libmwaw
also uses a parent-style heuristic (`getRulerName`) that we do not copy. Style inheritance
(+16, the style a definition is based on), the `CHAR` character styles, the `HASH` and `KSEN`
lists and the style reference of character runs: [character-styles.md](character-styles.md).

## List labels (v4–6 rulers)

Bytes 10 and 11 of a 108-byte ruler (inside the 12 bytes v4–6 put before the common part) are
the list label style and the outline level (0–10). Styles: 1 diamond, 2 bullet, 3 checkbox,
4 Harvard (I., A., 1., a., then (1), (a), i) by level), 5 leader, 6 legal (1.2.3.), 7 A.,
8 a., 9 1., 10 I., 11 i.; other values: no label. A ruler with a label is at level stored + 1.
Source: libmwaw `ClarisWksText::readParagraph` and `Paragraph::updateListLevel` (style names,
the Harvard and legal patterns, bullet U+2022, diamond U+25C7, checkbox U+2610); corpus: 15
public files have labelled rulers, the same 15 libmwaw reports; private set: 9.

Model: `Ruler.list` (`ListLabel { style: ListStyle, level }`, `ListLabel::text(numbers)`).
The PDF and HTML put the label and a space before the paragraph text (diamond drawn as U+25CA
and checkbox as U+25A1, which the bundled fonts have); numbers count consecutive list
paragraphs of a frame per level, a paragraph without a label ends the list and a shallower
level restarts the deeper ones (our choice; ClarisWorks' own restart rule is not known).
Plain text has no labels, like libmwaw's text output.
