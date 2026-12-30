# 0052. Character styles, style inheritance, record pictures, AppleWorks 6 tables and section headers

Status: accepted (2026-12-30)

## Context

The libmwaw parity table (`docs/learnings/libmwaw-parity.md`) still had partial or missing
rows: character styles (`CHAR` decoded for spreadsheet cells only, named styles without their
parents, `HASH`/`KSEN` lists unread), sections (title pages and per-section headers unused by
the layout), record order, database pictures (`DataPict`), Zapf Dingbats / Wingdings,
wallpapers, AppleWorks 6 tables and presentations. Several had no corpus file. AppleWorks 6
runs in the emulator (ADR 0031): AppleScript there can make documents, and `select menu
item` opens dialogs the host can answer with keys, so synthetic documents can stand in for
missing evidence.

## Decision

1. **Styles keep their chain; runs keep their values.** `StyleDef::parent_id` (+16) is the
   lookup id of the style a definition is based on; `StyleSheet::chain` follows it with a
   cycle check and a depth limit of 16 (corpus maximum 3). `CHAR` records become
   `CharStyle` (font, mask of set attributes, reference count, free slot). Character runs
   keep their style reference (`CharRun::style`), but what prints is the run's own font,
   face, size and colour: 9,766 of 9,785 public runs equal their style's record, and the other
   19 differ only by a font id outside the font table, where AppleWorks prints the style's
   font. So only such an unknown font id is replaced from the chain.
2. **`HASH` is skipped, `KSEN` is read.** `HASH` lists are the application's lookup index of
   the list before them; `KSEN` records (AppleWorks 6) are decoded into `StyleSheet::ksen` for
   tables, though every corpus record is plain.
3. **Dingbat fonts get their own tables** from public sources (Apple's `DINGBATS.TXT`; the
   Unicode 7.0 Wingdings equivalents), like Symbol, in every writer: the PDF/HTML text now
   decodes runs per font too (it used the document encoding for Symbol runs).
4. **Record pictures count from 1.** A multimedia field's value *n* is `DataPict` entry
   *n* − 1 (public `Product Brochure`: the records valued 1–4 are the binoculars, photo,
   boots and sunglasses, entries 0–3). libmwaw indexes from 0 (logged upstream). Entries
   the file-wide picture scan misses (padded version-1 PICTs) are added to
   `Document::pictures`; a layout's multimedia field draws its picture at natural size,
   shrunk to fit, from the box's top-left corner (no print shows one: both public files print
   an introduction layout).
5. **Sections choose headers per page** as libmwaw's page spans do: a title page prints
   none; each run of pages up to the next non-continuous section uses that section's header
   and footer zones (left-page zones on even pages); a section without zones, or a zone that
   is no header/footer frame, keeps the document's own. In word processing a header or footer
   prints in a box as tall as its frame's stored page box, from the top of the text area
   (header) or up from its bottom (footer): public `Homework To Do List` prints its header's
   36-point title on baseline 100 (top margin 72) and its 15-point footer on baseline 716
   (bottom margin 72). The 24 public documents whose header or footer is named only by their
   section (their `DocInfo` names none) printed none before.
6. **AppleWorks 6 tables are decoded from synthetic documents** (`tools/emulator/
   make_docs.sh`, `guest/make-tables.applescript`, `make_tables.py`) and drawn where their
   inline graphic sits: fills, border segments, cell text 2 points inside the cell.
7. **Wallpapers keep their mean colour** (ADR 0030 stands): the textures are the
   application's artwork, not stored in the file, and no file uses a wallpaper.
8. **Not done, with reasons in the parity table and DEAD-ENDS:** presentations (a synthetic
   empty one now exists, but AppleScript cannot add slides or text: GUI generation needed),
   outline collapse (no file, libmwaw neither).

## Consequences

- `Document` gains `aw6_tables`, `Database` gains `record_pictures`, `CharRun` gains `style`
  (now `Default`: build new literals with `..CharRun::default()`), `StyleDef` gains
  `parent_id` and `ksen_id`, `StyleSheet` gains `characters` and `ksen`;
  `Styles::character_fonts` is gone (`StyleSheet::char_style_of`).
- The pictures numbering of `cwk images` shifts for the two public files with record
  pictures (four more pictures, first in the file).
- Print scores: measured before and after in `docs/learnings/print-comparison.md`.
