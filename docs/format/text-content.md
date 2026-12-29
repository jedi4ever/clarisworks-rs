# Control bytes inside text

From libmwaw `ClarisWksText::sendText`; how `plain_text.rs` renders them. A byte that
carries a token ([text-tokens.md](text-tokens.md)) is rendered from the token instead.

| Byte | Meaning | Plain text |
|---|---|---|
| 0x00 | end of text (only as the final byte) | removed |
| 0x01 | column break | removed |
| 0x02 | footnote anchor (token) | `[n]`, note text after the paragraph |
| 0x03 | graphic anchor (token) | text of its text boxes, or nothing |
| 0x04 | date field | removed |
| 0x05 | time field | removed |
| 0x06 | page-number field, or a merge field (token) | removed; merge field `«name»` |
| 0x07 | footnote index | removed |
| 0x08 | optional hyphen | removed |
| 0x09 | tab | tab |
| 0x0a | line break inside a paragraph | newline |
| 0x0b | page break | newline (libmwaw's text output writes one; corpus) |
| 0x0c | section break | removed |
| 0x0d | end of paragraph; the final one is dropped | newline |


## Headers and footers after a title page (libmwaw's text output)

libmwaw prints a header or footer's text when a page span that has it opens
(`ClarisWksText::updatePageSpanList`). A section with the title-page flag (section record
offset 56, bit 0; feat/graphics `TextSection::has_title_page`) gives page 1 no header or footer,
so the second span, and the header and footer text with it, starts at the first page break
(0x0b) of the body; libmwaw counts pages by 0x0b and 0x01 (`ClarisWksText::numPages`), and
with more pages from other zones but no page break in the body, the text comes after the body.
Without a title page it comes first. Private test set: all 47 word-processing files whose text
"differed" from libmwaw had a title-page section with a header or footer, the oracle's header
text sitting at the body's first 0x0b. `layout/header_footer.rs`
(`title_page_header_footer`, `Sender::send_body_after_title_page`) now sends those zones
there (no page break: after the body, as before); 39 of the 40 left became exact matches. One
file still gets the header text at the end in libmwaw although its body has a page break (not
explained yet). What we know of it (private 0926): of 504 title-page files with a header or
footer, 8 have a section break (0x0c) right before the first page break and a section that
starts at the break; 7 of them match (the header at the break, or at 0 when the first section
has no title page in effect), 0926 alone does not. Its sections all keep the header
(`continuous_header_footer`) and all have the title-page flag, later ones with `first_page`
values (up to 3) beyond the two pages its breaks give; 0605 has the same opening (0x0c then
0x0b, a title-page section at the break) and matches, but its later sections have no title
page. A rule built on that one difference would fit one file; it needs a run of the
full-debug libmwaw on a synthetic copy of that structure first (DEAD-ENDS).

## Column and section breaks in linked frames

An AppleWorks 6 body kept in linked frames (columns, chart boxes: [graphics.md](graphics.md))
moves to the next frame at a column break (0x01) or section break (0x0c). **private set:**
696 files have column breaks; charts give each box its own text this way (1168: 6 frames,
4 column and 1 section break). The PDF flow (`build/linked_frames.rs`) starts the next frame
there; when the text left has a break for every frame left, a frame that overflows keeps its
lines (our Liberation lines run taller than AppleWorks', so otherwise every later box shifts
one frame on); with fewer breaks than frames, text flows on into the next frame line by line.
Private visual check: 1034 -> 1117 of 1364 matches.
