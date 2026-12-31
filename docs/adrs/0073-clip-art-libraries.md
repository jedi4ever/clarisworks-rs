# 0073. Clip-art libraries: read `CWLi` files, print them as a contact sheet

Status: accepted (2026-12-31). Builds on [ADR 0014](0014-graphics-zones-and-reading-order.md)
(zone graph), [ADR 0037](0037-library-api-shape.md) / [ADR 0038](0038-natural-library-flow.md)
(API layers) and [ADR 0059](0059-presentations.md) (a document model beside the pages).

## Context

ClarisWorks 4 and 5 keep clip art in libraries (File > Library), files with `CWLi` where
documents have `BOBO`. ClarisWorks 5.0 ships 54 of them; `make corpus` downloaded and dropped
them, and no tool reads them, libmwaw included (gap 1 of `docs/learnings/other-parsers.md`).
AppleWorks 6 replaced libraries with Clippings, folders of plain EPS/JPEG/PICT files, so the
emulator's AppleWorks 6 cannot make a library; ClarisWorks 5.0 (from the same public
archive) runs there and made five libraries one change apart (`tools/emulator/make_libraries.py`).

Decoding the 54 files (`docs/format/libraries.md`) showed a ClarisWorks 5 drawing without its
document header: a 358-byte library header, the style lists with no `STYL` wrapper or end
table, a list naming the entries, then the zones; zone 1 holds one object per entry and the
n-th name belongs to the n-th object (1,173 entries, all paired).

## Decision

1. **Same parse, one more model.** `parse_header` accepts `CWLi` for generation 5 (others are
   refused) and reports kind `Drawing`; the parse runs as for a drawing, reading the style
   lists from byte 358 (fonts, rulers, styles resolve as in documents) and skipping the page
   setup and Document Info a library lacks. `Document::library: Option<Library>` holds the
   entries (name, kind, stored bounds, the zone-1 object), beside `presentation`. `Document`
   is `#[non_exhaustive]`, so the field is not a breaking change; `Header` and
   `DocumentKind` are exhaustive in 1.0, so neither gets a new field or variant: the new
   `probe_kind(bytes) -> Option<FileKind>` (`#[non_exhaustive]`: `Document(kind)` or
   `Library`) says what a file is, and `Document::is_library()` what was opened.
2. **Caps.** `Limits::max_library_entries` (default 4,096; the public files hold 3 to 83)
   refuses a library with more zone-1 objects (`LimitKind::LibraryEntries`); names are read
   from fixed 34-byte records, at most 32 bytes each, and every list size is checked against
   the file.
3. **A contact sheet, not a print.** AppleWorks prints no library (it is a palette), so the
   pages every writer draws (PDF, HTML, SVG, the viewers) are a contact sheet:
   `Document::library_sheet()` places entries at their own size in palette order, in rows on
   US Letter pages (half-inch margins, 18-point gaps, cells at least 72 points wide and as
   large as all the art), each over its name; an entry too large for the printable area gets
   a page of its own sized to it. Natural size keeps every entry's lines, text and pictures
   as stored (no scaling of text or line widths) and needs no new transform in the layout
   model; `Document::layout()` returns these pages like any drawing's, so all writers follow.
   Only what the layout places is drawn (no flowing of unplaced text boxes or pictures).
4. **Entries as files.** `library_entry_svg` / `library_entry_files` (root of
   `clarisworks-render`) draw one entry alone (`Document::library_entry(i)`, a copy holding
   only that entry) and cut the SVG to its art; `picture_files`, `cwk images`, `cwk md` and
   the viewers' media lists include them. Pictures and paintings inside entries are also
   written as their own files, as for documents.
5. **Text and Markdown.** `plain_text` lists each entry's name, then the text of its text
   boxes; Markdown is a gallery (`## name`, the entry's SVG link, data URI or placeholder
   `\[entry N\]`, its text). `cwk info` adds a library section after the existing report.
6. **Test data.** The public libraries stay out of git (`corpus/libraries/`, corpus test with
   each file's entry count); `tests/support/library.rs` builds libraries for unit and
   integration tests and the committed fixture `tests/fixtures/libraries/builder-shapes`.
   Libraries stay out of the differential: libmwaw has no output for them.

## Consequences

- All 54 public libraries open, 1,173 entries named, 160 contact-sheet pages.
- Sizes on the sheet are true sizes: a 700-point map gets a 772-point-wide page.
- ClarisWorks 4 libraries (none seen) and the palette-state header fields are not read.
- The five emulator libraries (`tests/fixtures/libraries/cw5-*`) are ours and committed.
