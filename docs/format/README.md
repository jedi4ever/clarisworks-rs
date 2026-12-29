# Format notes

What is known about the ClarisWorks / AppleWorks byte layout, one file per structure.
Every fact names its source: **libmwaw** (function in `src/lib/ClarisWks*.cxx`), **OFV**
(Old File Viewer's byte-layout note), or **corpus** (checked on our 349 sample files).

| File | Structure | Parser module |
|---|---|---|
| [header.md](header.md) | generation byte, `BOBO`, document kind | `header.rs` |
| [text-frames.md](text-frames.md) | text `DSET` zones, blocks, chunks, character runs | `text_frame.rs`, `text_blocks.rs`, `char_run.rs` |
| [text-content.md](text-content.md) | control bytes inside text | `plain_text.rs` |
| [pictures.md](pictures.md) | embedded PICT pictures and the saved preview | `picture.rs` |
| [page-setup.md](page-setup.md) | DocHeader, print record, DocInfo: page size, margins, header/footer ids | `style/page_setup.rs`, `style/print_info.rs` |
| [styles.md](styles.md) | record lists, end table, STYL zone, font names and encodings, colours, paragraph runs, rulers, named styles | `style/` |

All integers are big-endian unless noted.

libmwaw function names are citations of where a fact was first observed, not code that was
ported (ADR 0002). Each fact is checked on the corpus.
