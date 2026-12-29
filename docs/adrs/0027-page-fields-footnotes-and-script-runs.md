# 0027. Page fields filled after pagination, footnotes at the page bottom, script runs

Status: accepted (2026-12-29)

## Context

Three things AppleWorks prints that the renderer did not (libmwaw census in
`docs/learnings/libmwaw-parity.md`, files public / private):

- **Page-number fields in text that flows** (19 / 536): page number, page count, section
  number and page-in-section tokens in the body. Headers and footers are laid out once per page
  and already showed them; body text was laid out before its page was known, so they were
  dropped.
- **Footnotes** (3 / 46): the notes flowed as end notes after the body. AppleWorks prints each
  note at the bottom of the page of its mark. libmwaw sends every ClarisWorks note as a
  footnote (`ClarisWksParser::sendFootnote`); no endnote setting is read by libmwaw or known to
  us.
- **Superscript / subscript** (4 / 21): face bits 0x100–0x800 were kept in the model but drawn
  on the baseline at full size. libmwaw (`ClarisWksStyleManager::readFontAndPos`) maps 0x100 to "up
  20 %" and 0x200 to "down 20 %" at full size, 0x400 / 0x800 to up / down 33 % at 58 % size
  (a later bit wins).

## Options

| | page fields | footnotes |
|---|---|---|
| Two full layout passes (lay out, count pages, lay out again with numbers) | exact widths; doubles layout time; numbers still shift lines in the second pass | – |
| Placeholder runs filled after pagination | one pass; the field keeps the placeholder's room | – |
| End notes (as before) | – | simple; pages differ from AppleWorks |
| Notes reserved at the bottom of the mark's page while the body flows | – | matches the print-out; the flow must know the notes |

## Decision

1. **Page fields** in text that flows become runs carrying a `RunField`
   (`clarisworks_render::run_field`): `PageNumber`, `PageCount`, `SectionPage { first_page }`. They
   are laid out with a placeholder of zeros as wide as the stored page count's digits
   (`PageSetup.pages_across × pages_down`, at least one digit); `fill_page_fields` then writes the
   number of the page each segment landed on (and its real width) into every placed
   `TextSegment`. The section number is known from the text (sections up to the token) and is
   written directly. The page in a section counts from the section's stored first page
   (`TextSection.first_page`, the page AppleWorks last started it on); no "first page number"
   setting is known in the file, so pages count from 1. Plain text (`cwk text`) keeps libmwaw's
   behaviour (nothing) and Markdown keeps the fields empty: they use `reading_order`, which still
   drops them; the page layout uses `reading_order_for_pages` / `frame_paragraphs_for_layout`.
2. **Footnotes** go to the bottom of the page of their mark (`layout::PageNotes`). A footnote
   mark run carries `RunField::NoteAnchor { number }`; when a line holding marks is placed, the
   notes' lines must fit below it together with the page's earlier notes and a 9 pt separator
   (a rule a third of the width), else the line moves to the next column or page. The body of
   each page stops above its notes (`PageCursor::set_reserve` in the single flow, a lower limit
   per frame in linked AppleWorks 6 frame chains). A note longer than the room left continues at
   the bottom of the next page. Notes no mark cites stay at the end. Every document is treated
   as "footnotes" (no endnote setting is known); plain text and Markdown are unchanged.
3. **Script runs**: `TextStyle.rise` (points, up positive) and the shrunk size come from the face
   bits as libmwaw maps them, rounded to whole points (QuickDraw draws whole sizes and moves the
   pen by whole points). A raised run adds its rise to its ascent, a lowered one to its descent,
   so the line makes room for it (ADR 0023's line heights otherwise unchanged); the PDF and HTML
   writers draw the run `rise` above the baseline.

## Consequences

Measured on the private set (1,364 previews, 1,360 files with a stored page count) and the
public corpus after each step (`docs/learnings/visual-checks.md`):

| step | private visual | private pages = stored | public visual | public pages = stored |
|---|---|---|---|---|
| main (`dc56b74`) | 1,208 | 1,173 | 41 / 41 | 146 / 154 |
| page fields in flowing text | 1,208 | 1,173 | – | – |
| superscript / subscript | 1,208 | 1,173 | – | – |
| footnotes at the page bottom | 1,210 | 1,202 (29 won, 0 lost) | 41 / 41 | 149 / 154 (main: 146) |
| tab leaders | 1,210 | 1,202 | 41 / 41 | 149 / 154 |

Differential unchanged (298 text, 143 / 0 pictures, 90 tables, 341 pages). Tab leaders (one
public file, a newsletter's contents box) repeat the stop's leader character from the tab up to
the text after it, whole characters ending at the text. A page number
shorter than its placeholder leaves the placeholder's room; one longer (more pages than the
file stored) pushes nothing aside and may touch the next word. Footnotes inside text boxes,
notes in several columns, and an endnote setting are not handled.
