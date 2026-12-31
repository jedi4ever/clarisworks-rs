# Format notes

What is known about the ClarisWorks / AppleWorks byte layout, one file per structure.
Every fact names its source: **libmwaw** (function in `src/lib/ClarisWks*.cxx`), **OFV**
(Old File Viewer's byte-layout note), or **corpus** (checked on our 349 sample files).

| File | Structure | Parser module |
|---|---|---|
| [header.md](header.md) | generation byte, `BOBO`, document kind | `header.rs` |
| [text-frames.md](text-frames.md) | text `DSET` zones, blocks, chunks, character runs | `text_frame.rs`, `text_blocks.rs`, `char_run.rs` |
| [text-content.md](text-content.md) | control bytes inside text | `plain_text/frame.rs` |
| [text-tokens.md](text-tokens.md) | token block: footnotes, fields, page numbers, inline graphics; graphics-group objects | `token/`, `zone_summary/`, `plain_text/` |
| [text-encoding.md](text-encoding.md) | which encoding the text bytes use, detection rules | `encoding_detection/` |
| [pictures.md](pictures.md) | embedded PICT pictures, the saved preview, QuickTime images (`$8200`, `QTIM`) | `picture/` |
| [graphics.md](graphics.md) | graphics zones, object records, patterns, polygons, pages, text sections | `graphics/`, `layout/`, `text_section.rs` |
| [clarisworks.ksy](clarisworks.ksy) | Kaitai Struct spec: header, `ETBL` end table, `SNAP`, text `DSET` (`make ksy-check`) | `header.rs`, `text_frame.rs`, `picture.rs` |
| [bitmaps.md](bitmaps.md) | painting bitmap zones, colour map, pixel rows | `bitmap/` |
| [postscript.md](postscript.md) | embedded EPS programs | `postscript.rs` |
| [tables.md](tables.md) | spreadsheet / database cell table, cells, formulas, fields, records | `table/` |
| [database.md](database.md) | database layouts, current layout, record list, field objects, how a layout prints, record pictures (`DataPict`) | `table/db_layout.rs`, `layout_field.rs`, `picture/record_pictures.rs` |
| [aw6-tables.md](aw6-tables.md) | AppleWorks 6 tables (Insert Table): table zone, cells, borders | `aw6_table.rs` |
| [page-setup.md](page-setup.md) | DocHeader, print record, DocInfo: page size, margins, header/footer ids | `style/page_setup.rs`, `style/print_info.rs` |
| [styles.md](styles.md) | record lists, end table, STYL zone, font names and encodings, colours, paragraph runs, rulers, named styles | `style/` |
| [character-styles.md](character-styles.md) | style inheritance, `CHAR` character styles, run style references, `HASH`, `KSEN`, dingbat fonts | `style/char_style.rs`, `style_chain.rs`, `ksen.rs`, `dingbats.rs` |
| [text-measure.md](text-measure.md) | how AppleWorks positions lines and glyphs on its prints: line advance, whole-point advances, pages | `fonts/advance.rs`, `build/trailing_pages.rs` (renderer) |
| [marks.md](marks.md) | `MARK` zone: bookmarks, URL links, document links | `marks/` |
| [libraries.md](libraries.md) | ClarisWorks 5 clip-art libraries (`CWLi`): header, list chain, entry names, entries, the contact sheet | `library/`, `layout/library_sheet.rs` |
| [presentations.md](presentations.md) | AppleWorks 6 presentations: presentation zone, slide lists, slides, master, notes pages, how they print | `presentation.rs`, `layout/slides.rs`, `layout/slide_text.rs` |

All integers are big-endian unless noted.

libmwaw function names are citations of where a fact was first observed, not code that was
ported (ADR 0002). Each fact is checked on the corpus.
