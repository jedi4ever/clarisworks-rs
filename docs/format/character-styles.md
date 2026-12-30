# Character styles, style inheritance and the other style lists (v4–6)

The `STYL` zone's lists beyond rulers and fonts ([styles.md](styles.md) has the zone, the
record-list layout and the named-style basics). Parser: `style/style_sheet.rs`,
`char_style.rs`, `style_chain.rs`, `ksen.rs`, `run_style.rs`. Decision:
[ADR 0052](../adrs/0052-character-styles-and-record-pictures.md).

Facts come from libmwaw's debug dump of every public v4–6 file (`mwaw2raw`, read for the
field positions only) and from counts over those dumps; "public" below means the 332 v4–6
corpus files.

## Style definitions (`STYL`)

28-byte records (30 in AppleWorks 6). libmwaw `ClarisWksStyleManager::readStylesDef` names
most fields:

| Offset | Field | Model |
|---|---|---|
| 0, 2, 4 | not decoded (+4 is often 1) | – |
| 6 | the definition's own index, or -1 | – |
| 8 | style id | – |
| 10–13 | not decoded | – |
| 14 | lookup id of the style whose ruler this one changes (libmwaw "ruler parent"; set in 488 public definitions) | – |
| 16 | **lookup id of the style this one is based on**, -1 for a root | `StyleDef::parent_id` |
| 18 | character style (`CHAR` index) | `char_style_id` |
| 20 | cell format (`CELL` index) | `cell_format_id` |
| 22 | graphic style (`GRPH` index) | `graphic_id` |
| 24 | ruler (`RULR` index) | `ruler_id` |
| 26 (v6) | `KSEN` index | `ksen_id` |
| 26 / 28 (v6) | name (`NAME` index) | `name_id` |

**Inheritance.** +16 is a lookup id: following it from every one of the 11,729 public
definitions always reaches a definition (never a dangling id), never loops, and stops after at
most 3 steps; 597 definitions (about two per file: "Default" and one more) are roots. Named
paragraph styles (Body, Header, Footer, Footnote, …) are based on Default; the unnamed
styles that paragraphs and character runs point to are based on a named style or on another
unnamed one (`example.cwk`: run style 9 → 8 → Body → Default). `StyleSheet::chain` walks the
chain (stopping at a cycle or after `MAX_STYLE_DEPTH` = 16 steps); `inherited_name` and
`inherited_char_style` take the nearest named style and character style in it. libmwaw uses
only +14 (and only to name a paragraph's style, behind a guard it calls a hack).

## Character styles (`CHAR`)

20-byte records, one per character style; a definition names one at +18. libmwaw
(`readStyleFonts`, `readFont`) reads the font, face, size and colour; the rest comes from
the corpus.

| Offset | Field |
|---|---|
| 0 | i16, -1 in 4,823 of 6,267 public records |
| 2 | -1 marks a free slot (1,026 records); no definition ever names one |
| 4 | reference count: how many definitions name the record (equal in 5,240 of the 5,241 live records) |
| 6 | not decoded |
| 8 | **mask of what the style sets over its parent** |
| 10, 12 | not decoded; +12 is the complement of +8 or 0xffff |
| 14 | font (font-table index) |
| 16 | face bits, as in character runs |
| 18 | size in points |
| 19 | colour (palette index) |

Mask bits, from comparing each child style's record with its parent's (public: 9,648 of 9,851
child styles change only attributes their mask names):

| Bit | Sets | Evidence (public child styles) |
|---|---|---|
| 0x1 | font | 832 styles with mask 0x1 alone, each changing the font |
| 0x2 | some face bit (with one of the bits below) | set with every face change |
| 0x4 | size | 568 styles with mask 0x4 alone, each changing the size |
| 0x8 | colour | 46 styles with mask 0x8 alone, each changing the colour |
| 0x10 | bold | 2,271 bold changes |
| 0x20 | italic | 603 italic changes |
| 0x40 | underline | 255 underline changes |
| 0x100, 0x800, 0x1000, 0x2000, 0x4000, 0x8000 | strike-through, condensed, extended, superscript (two kinds), subscript | 2 to 8 samples each, not confirmed |

The root style (Default) has mask 0xffff. A record keeps every attribute in full, not only the
ones its mask names, so a run never needs its chain to find a value. Model: `CharStyle`
(`font`, `defined`, `uses`, `in_use`) in `StyleSheet::characters`; `CharStyle::sets(SETS_*)`.

### Character runs and their style

Text runs of v4–6 store a style lookup id after the colour (+10; `CharRun::style`,
[text-frames.md](text-frames.md)). Over the 9,785 public runs libmwaw dumps (text and database
records), every id resolves, and 9,766 runs carry exactly their style's `CHAR` values (font,
face, size, colour). The other 19 are records of one stationery database (`Making a
Presentation`): the run holds font 20, the Mac font number of Times, outside the file's
three-entry font table, while its style's record names table entry 2, "Times"; AppleWorks
prints those words in Times-Bold. So the run's own values are what prints, and the style only
replaces a font id the table does not have (`resolve_run_font`, used for text frames and
AppleWorks 6 database field objects). No text run of the 1,367 private documents has a font
outside the table.

## Hash lists (`HASH`)

After each of `STYL`, `CHAR`, `CELL`, `GRPH`, `RULR` and `KSEN` comes a `HASH` list of 6-byte
records: a 32-bit key and an index into the list before it. In 907 of 1,710 public lists the
indexes are exactly the records of that list; in the others some records are left out (in
`example.cwk`'s character styles: the root and the free slot). It is the application's index for finding an identical record; nothing in it
shows on a page, so the parser skips it.

## Table cell lines (`KSEN`, AppleWorks 6)

14-byte records, named by a definition at +26: -1, a 32-bit count, two flag words, then the
line kind (+10: 0 plain, 1 dashed, 2 dotted, 3 double, 4 and 5 double with a thick outer or
inner line), vertical alignment (+11) and line count (+12) (libmwaw `readKSEN`; it uses them
for AppleWorks 6 table cells). All 55 public AppleWorks 6 files have the list, and every record
has kind, alignment and count 0. Model: `Ksen` in `StyleSheet::ksen`.

## Dingbat fonts

Runs in a font named `Zapf Dingbats` or `Wingdings` are decoded with the font's own table, as
`Symbol` runs are ([styles.md](styles.md), Font encodings), in plain text, Markdown and the
laid-out PDF/HTML text (`font_char`, `decode_font_text`, `style/dingbat_tables.rs`):

- Zapf Dingbats: Apple's `MAPPINGS/VENDORS/APPLE/DINGBATS.TXT` (unicode.org), 202 characters;
  `n` is ■, `4` is ✔, 0xa1 is ❡.
- Wingdings: the Unicode equivalents in Alan Wood's Wingdings table
  (alanwood.net/demos/wingdings.html, following the Unicode 7.0 encoding of the Wingdings
  symbols, WG2 N4363), 222 characters; `J` is ☺, `!` is 🖉.

No public or private file uses either font, so only synthetic tests check them.
