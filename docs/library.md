# Using clarisworks-rs as a library

The command line ([cli.md](cli.md)) and the web viewer ([web-viewer.md](web-viewer.md)) are
thin layers over two Rust crates you can use directly. This guide starts with the short way
(open a file, ask it for what you need), then the tasks one by one, the options, and at the
end the low-level layer underneath. For JavaScript, see [javascript.md](javascript.md). Every
item named here has rustdoc: run `cargo doc --no-deps --open -p clarisworks -p clarisworks-render`.

> [!NOTE]
> The crates are 0.x and not on crates.io. The API follows the parser, so names and fields
> may change between versions; pin a git revision. Changes are listed in
> [CHANGELOG.md](../CHANGELOG.md).

## Quick start

```rust,no_run
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("letter.cwk")?; // safe for any file: default limits
    println!("{:?} document from {:?}", doc.kind(), doc.generation());
    println!("{}", doc.text());
    std::fs::write("letter.pdf", doc.to_pdf()?)?;
    std::fs::write("letter.html", doc.to_html()?)?;
    std::fs::write("letter.md", doc.to_markdown())?;
    Ok(())
}
```

`open` reads and parses the file under `Limits::default()`; the `prelude` brings in the
conversions (`DocumentExt`: `to_pdf`, `to_html`, `to_markdown`, `to_svg`, `page_count`,
`picture_files`) and the options builder (`Converter`). Text comes out in the encoding the
document most likely uses (`doc.encoding()`), date and time fields stay empty (reproducible
output), pictures keep full resolution. Change any of that with `doc.convert()` (below).

## Which crate

| You want | Use | Brings in |
| --- | --- | --- |
| Text, tables as CSV, the document model, JSON (serde) | `clarisworks` | `encoding_rs`, `serde` |
| All of that plus PDF, HTML, SVG, Markdown, pictures as PNG | `clarisworks-render` (re-exports `clarisworks`) | `krilla`, fonts (about 4 MB), PICT/JPEG decoders, `png` |
| Word (DOCX) and Excel (XLSX) files | `clarisworks-office` (see [office-export.md](office-export.md)) | `clarisworks-render`, `rust_xlsxwriter`, `zip` |
| A browser or Node | `clarisworks-wasm` (see [javascript.md](javascript.md)) | `wasm-bindgen` |

`clarisworks` never draws anything and stays small; `clarisworks-render` holds the layout and
the writers, bundles the Liberation fonts (SIL OFL, see `NOTICE`) and re-exports the parser as
`clarisworks_render::clarisworks`, so one dependency is enough. Without rendering,
`clarisworks::open` and the same inspection methods work on the parser crate alone.

## Add to Cargo.toml

Nothing is published to a registry, so depend on the git repository (it is private: cargo
needs access through your git credentials, e.g. `CARGO_NET_GIT_FETCH_WITH_CLI=true`):

```toml
[dependencies]
clarisworks-render = { git = "https://github.com/jedi4ever/clarisworks-rs", rev = "<commit>" }
# or, for text, tables and the model only:
# clarisworks = { git = "https://github.com/jedi4ever/clarisworks-rs", rev = "<commit>" }
```

The workspace needs Rust 1.95 or later (`rust-version` in `Cargo.toml`). Neither crate has
cargo features; the wasm crate has one (`pdf`, see [javascript.md](javascript.md)).

## Tasks

### Open a file and look at it

```rust,no_run
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("upload.cwk")?; // or bytes from anywhere
    let doc = open_bytes(&bytes)?;
    println!("kind {:?}, version {:?}", doc.kind(), doc.generation());
    println!("title {:?}, author {:?}", doc.title(), doc.author());
    println!("encoding {:?}, {} page(s)", doc.encoding(), doc.page_count()?);
    println!("tables: {}, pictures: {}", doc.has_tables(), doc.has_pictures());
    Ok(())
}
```

`open(path)` and `open_bytes(bytes)` fail with `clarisworks::Error`: `Io` (cannot read the
file), `Parse` (not a ClarisWorks file) or `Limit` (a safety cap was passed; `open` checks the
file size before reading it).

### Get the text

```rust,no_run
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("letter.cwk")?;
    println!("{}", doc.text()); // detected encoding
    println!("{}", doc.plain_text(Encoding::Windows1252)); // or force one
    Ok(())
}
```

The body in reading order with headers, footers and footnotes, as `cwk text` prints it.

### Tables as CSV

```rust,no_run
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("budget.cwk")?;
    for table in doc.tables() {
        // budget-sheet1.csv, budget-db3.csv, ... as `cwk table --out` names them
        std::fs::write(table.file_name("budget"), table.to_csv(doc.encoding()))?;
    }
    if let Some(main) = doc.main_table() {
        println!("{}", main.to_csv(doc.encoding())); // what `cwk table` prints
    }
    Ok(())
}
```

`tables()` lists every spreadsheet, then every database (`Table::Spreadsheet(&Spreadsheet)` /
`Table::Database(&Database)` when you need the cells: `Spreadsheet::rows`, `Cell::shown_text`).

### Pictures as files

```rust,no_run
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("report.cwk")?;
    for file in doc.picture_files("report") {
        println!("{} ({}): {}", file.name, file.mime, file.note);
        std::fs::write(&file.name, &file.bytes)?;
    }
    Ok(())
}
```

What `cwk images --bitmaps` writes, at full resolution: `report-picture-1.png`,
`report-preview.jpg`, `report-bitmap-1.png`, `report-eps-1.eps`. PICT pictures become PNG,
QuickTime JPEG records stay `.jpg`, a picture with no decoder is kept as stored (`.pct`,
`.pdf`, `.bin`; the `note` says why), never drawn black. `file.extension()` gives the
extension.

### PDF, HTML, Markdown, SVG

```rust,no_run
use clarisworks_render::prelude::*;
use clarisworks_render::HTML_CONTENT_SECURITY_POLICY;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("flyer.cwk")?;
    std::fs::write("flyer.pdf", doc.to_pdf()?)?;
    std::fs::write("flyer.html", doc.to_html()?)?; // serve with the CSP below
    std::fs::write("flyer.md", doc.to_markdown())?;
    for (number, svg) in (1..).zip(doc.to_svg()) {
        std::fs::write(format!("flyer-page-{number}.svg"), svg)?;
    }
    println!("Content-Security-Policy: {HTML_CONTENT_SECURITY_POLICY}");
    Ok(())
}
```

- PDF and HTML show the same laid-out pages; HTML is one self-contained page with selectable
  text, pictures as `data:` URIs and no script.
- Markdown (CommonMark + GFM tables and footnotes) follows the reading order, not the page;
  pictures are `\[picture N\]` placeholders unless the options say otherwise.
- SVG gives one document per page of `doc.layout()`, in points, as `cwk svg`: drawing objects
  with their line and fill, text boxes with estimated wrapping, pictures as PNG. A quick view
  of the objects; for real fonts use PDF or HTML.

### Word and Excel

The `clarisworks-office` crate: `doc.to_docx()`, `doc.to_xlsx()` (`OfficeExt`), or
`clarisworks_office::docx` / `xlsx` with `OfficeOptions`; the example and every mapping are in
[office-export.md](office-export.md) (its Rust block is compiled as a doctest of that crate).

- The DOCX flows word processing as Word paragraphs (rulers, styles, columns, header,
  footer, footnotes) and places everything else at its page position; `xlsx` fails with
  `OfficeError::NoTables` for a document without spreadsheets or databases
  (`clarisworks_office::has_tables` tells beforehand). Mappings: [office-export.md](office-export.md).
- `OfficeOptions::now` sets the conversion moment (date fields, creation time); without it
  the output is byte-for-byte reproducible.

### Clip-art libraries

```rust,no_run
use clarisworks::FileKind;
use clarisworks_render::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("Animals")?; // ClarisWorks 5 libraries have no extension
    if clarisworks::probe_kind(&bytes) == Some(FileKind::Library) {
        let doc = open_bytes(&bytes)?;
        let library = doc.library.as_ref().expect("a library");
        for (index, entry) in library.entries.iter().enumerate() {
            println!("{}: {} ({})", index + 1, entry.name_text(doc.encoding()), entry.kind.name());
            let svg = clarisworks_render::library_entry_svg(&doc, index, doc.encoding());
            std::fs::write(format!("animals-{}.svg", index + 1), svg.unwrap_or_default())?;
        }
        std::fs::write("animals.pdf", doc.to_pdf()?)?; // a contact sheet
    }
    Ok(())
}
```

A ClarisWorks 5 library (`CWLi`, File > Library) opens like a document: `doc.is_library()`,
`doc.library` holds the entries in palette order (name, `LibraryEntryKind`, bounds, the drawing
object), `doc.library_entry_objects(i)` an entry's objects placed from its corner. PDF, HTML
and SVG draw a contact sheet (entries at their own size, each over its name), `text()` lists
the names and the entries' text, Markdown is a gallery, `picture_files` adds one SVG per entry
(`docs/format/libraries.md`, ADR 0073).

## Options

`doc.convert()` (or `Converter::new(&doc)`) starts from the defaults; set only what differs,
then ask for a format (`pdf()`, `html()`, `markdown()`, `markdown_document()`, `svg()`,
`pages()`, `page_count()`, `warnings()`, `text()`).

```rust,no_run
use clarisworks_render::prelude::*;
use clarisworks_render::{ConversionTime, FrontMatter, HtmlImages, MarkdownOptions, MediaMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("letter.cwk")?;
    let now = ConversionTime { year: 2026, month: 7, day: 3, hour: 9, minute: 5, second: 0 };
    let converter = doc.convert().encoding(Encoding::Windows1252).now(now);
    std::fs::write("letter.pdf", converter.pdf()?)?;
    // Smaller pictures for an on-screen preview only; never for a file people keep.
    let preview = converter.clone().html_images(HtmlImages::FitToFrame).html()?;
    println!("{} bytes of preview", preview.len());

    let options = MarkdownOptions::default()
        .media(MediaMode::Embed)
        .headers(true)
        .front_matter(FrontMatter::new("letter").source("letter.cwk"));
    let markdown = doc.convert().markdown_options(options).markdown_document();
    std::fs::write("letter.md", markdown.text)?;
    for warning in markdown.warnings.iter().chain(&converter.warnings()) {
        eprintln!("warning: {warning}");
    }
    Ok(())
}
```

| Option | Builder call | Default |
| --- | --- | --- |
| Text encoding | `.encoding(Encoding::MacRoman / Windows1252 / ShiftJis)` | `doc.encoding()` (detected) |
| Date and time fields (PDF, HTML) | `.now(ConversionTime { .. })` | empty |
| HTML pictures | `.html_images(HtmlImages::FitToFrame)` | `HtmlImages::Original` (full resolution) |
| Markdown | `.markdown_options(MarkdownOptions::default().media(..).headers(..).guess_headings(..).html_inline(..).front_matter(..))` | placeholders, headings guessed, no headers, no front matter |
| All PDF/HTML options | `.render_options(RenderOptions::default().now(..).images(..))` | as above |
| Safety caps | `open_with(path, &limits)` | `Limits::default()` |

### Encodings

ClarisWorks never records the text encoding. `Encoding` is `MacRoman` (Mac files),
`Windows1252` (ClarisWorks for Windows) or `ShiftJis`; `doc.encoding()` looks at the text and
picks one. `EncodingChoice::from_name("auto" | "mac-roman" | "windows-1252" | "shift-jis")`
parses the names the CLI and JavaScript use, and `resolve(&doc)` turns `auto` into a
detection. Symbol, Zapf Dingbats and Wingdings runs are mapped per font, whatever the encoding.

### Date and time fields, reproducible output

AppleWorks date and time fields show the current moment. Without `.now(..)` they stay empty,
so library output is reproducible unless you pass a clock. Plain text and Markdown always
leave them empty (as libmwaw does). The CLI passes the system clock, or `CWK_NOW`
(`2026-07-03T09:05:00`) for reproducible runs (ADR 0024).

### Tighter limits for a server

```rust,no_run
use clarisworks::{open_with, Error, Limits};

fn main() {
    let mut limits = Limits::default();
    limits.max_file_bytes = 20 << 20; // 20 MiB
    match open_with("upload.cwk", &limits) {
        Ok(doc) => println!("{} text frames", doc.text_frames.len()),
        Err(Error::Limit(cap)) => eprintln!("refused: {cap}"),
        Err(Error::Parse(err)) => eprintln!("not a ClarisWorks file: {err}"),
        Err(other) => eprintln!("{other}"),
    }
}
```

## Safety with untrusted files

- `open`, `open_bytes` and `parse_with(bytes, &Limits::default())` are the entry points for
  files you did not create. `parse` applies no limits and is meant for trusted input. The
  defaults ([limits.rs](../crates/clarisworks/src/limits.rs), ADR 0017): file 512 MiB, 4096
  text frames, 16 MiB of text in total, 4096 pictures, 262144 graphic objects, 2^28 pixels per
  QuickTime image, 4096 marks. `Limits` is `non_exhaustive`: start from `Limits::default()`
  and change fields.
- No `unsafe` anywhere (`unsafe_code = "forbid"` for the workspace). Every read is
  bounds-checked; a structure that does not validate is skipped, never guessed.
- Bad input must not panic. The parser is fuzzed with cargo-fuzz ([fuzzing.md](fuzzing.md))
  and every crash found became a regression test. A panic is a bug: please report it with the
  file.
- Output is safe to show: HTML has no script and carries `HTML_CONTENT_SECURITY_POLICY`
  (send it as a header too); only `http`, `https` and `mailto` links become links in any
  writer (`safe_url` is the check).

## Errors

| Call | Error | When |
| --- | --- | --- |
| `open`, `open_with`, `open_bytes` | `clarisworks::Error` (`Io`, `Parse(ParseError)`, `Limit(LimitExceeded)`) | the file cannot be read, is not ClarisWorks, or passes a cap |
| `parse_header`, `parse` | `ParseError` (`Truncated`, `NotClarisWorks`, `UnknownGeneration`) | the header is unusable; damaged zones further on are skipped, not errors |
| `parse_with` | `LimitedParseError::Parse(ParseError)` or `::Limit(LimitExceeded { kind, limit, reached })` | as `parse`, or a cap in `Limits` was passed |
| `to_pdf`, `to_html`, `page_count`, `render_pdf*`, `render_html*`, `build_pages*` | `RenderError` (`Fonts`, `Pdf`) | a bundled font fails to load or the PDF library rejects content (not expected in practice) |
| `picture_png`, `encode_png`, `bitmap_png` | `RenderError` (`UndecodablePicture`, `Png`) | the picture does not decode (or its QuickTime codec has no decoder), or the pixel buffer does not match the size |

All implement `std::error::Error` and `Display`, so `?` into `Box<dyn Error>` works. Every
error enum (and `LimitKind`, `HtmlImages`, `MediaMode`) is `#[non_exhaustive]`: a `match`
needs a `_` arm, and new variants are not breaking changes. Option structs (`RenderOptions`,
`MarkdownOptions`, `FrontMatter`, `MediaLinks`) are built with `Default` plus builder calls
or constructors, not struct literals. Problems that are not fatal (a picture that cannot be
decoded) are warnings: `Converter::warnings`, `MarkdownDocument::warnings`.

## The low-level layer

The flow above is built from plain functions you can call directly; they stay supported:

```text
bytes ─ parse_with(bytes, &Limits::default()) ─▶ Document
          Document ─ plain_text(encoding) ─▶ String
          Document ─ spreadsheets / databases ─ to_csv(encoding) ─▶ CSV
          Document ─ pictures ─ data / quicktime_payload() / decode_picture() / picture_png() ─▶ files, pixels, PNG
          Document ─ render_pdf[_with] / render_html[_with] / render_markdown[_with] ─▶ PDF, HTML, Markdown
          Document ─ render_svg[_with] ─▶ one SVG per laid-out page
          Document ─ build_pages[_with_options] ─▶ Vec<RenderPage> ─ write_pdf[_with_info] / write_html* / write_svg ─▶ PDF, HTML, SVG
          RenderPage ─ write_svg_page(page, print scale, HtmlImages) ─▶ one page as SVG (thumbnails: FitToFrame)
          Document ─ viewer_summary_json / viewer_info_json(doc, encoding, page count) ─▶ the viewers' info facts as JSON
```

```rust,no_run
use clarisworks::{parse_with, Limits};
use clarisworks_render::{render_markdown, render_pdf_with, RenderOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("letter.cwk")?;
    let doc = parse_with(&bytes, &Limits::default())?;
    let encoding = doc.detect_encoding();
    let pdf = render_pdf_with(&doc, encoding, &RenderOptions::default())?;
    std::fs::write("letter.pdf", pdf)?;
    std::fs::write("letter.md", render_markdown(&doc, encoding))?;
    Ok(())
}
```

Anything else public in `clarisworks-render` sits in the `internals` module, hidden from the
docs: the layout stages, fonts and Markdown pieces the CLI, the wasm crate and the tests use.
It is unstable and changes without notice; if you need something from it, open an issue so it
can get a supported entry point.

### The document model

`Document` ([document.rs](../crates/clarisworks/src/document.rs)) is plain data: public
fields, everything in file order, raw text bytes kept as stored. It derives `serde::Serialize`
(that is what `cwk json` prints) and is `non_exhaustive` (read and change fields; new fields
are not breaking).

| Field or method | What it holds |
| --- | --- |
| `header: Header` | `generation` (`Generation::ClarisWorks1` … `AppleWorks6`), `generation_byte`, `kind` (`DocumentKind::WordProcessing`, `Drawing`, `Spreadsheet`, `Database`, `Painting`, `Presentation`); also `kind()`, `generation()` |
| `text_frames: Vec<TextFrame>` | `zone_id`, `position` (`FramePosition::Main` body, `Header`, `Footer`, `Footnote`, `Frame` text box, `Table` cell), `text` bytes, `runs: Vec<CharRun>` (font, size, `Face`, colour), `paragraphs` (ruler references), `tokens` (footnotes, page numbers, fields), `sections` |
| `main_text_frame()` | the body frame (zone 1) |
| `plain_text(encoding)` / `text()` | the body in reading order with headers, footers and footnotes, as `cwk text` |
| `rulers`, `styles`, `fonts` | paragraph formats (`Ruler`: alignment, indents, tabs, list labels), named styles, the font table (`Document::font_name`) |
| `spreadsheets`, `databases` | `Spreadsheet` (`cells`, `rows()`, `to_csv`, column widths, row heights) and `Database` (`fields`, `records`, `to_csv`); `main_spreadsheet()` / `main_database()` give the document's own; `tables()` / `main_table()` both kinds |
| `pictures: Vec<Picture>` | `kind` (`Embedded` or the saved `Preview`), `format` (PICT or a QuickTime `QTIM` record), `frame`, `data`, `quicktime` (codec and size) |
| `bitmaps`, `postscript` | painting bitmaps (`Bitmap::to_rgba`) and embedded EPS programs |
| `graphics: Vec<GraphicsZone>` | drawing objects: `GraphicObject { bounds, kind: ObjectKind, style, z_order, rotation, .. }` |
| `layout()` | `Vec<PageLayout>`: the graphics placed on pages (`PlacedObject`), the input of the page layout (a presentation: one page per slide) |
| `library: Option<Library>` | ClarisWorks 5 clip-art libraries: `entries` in palette order (`name`, `kind`, `bounds`, `object`), `creator`, `shown`; `library_entry_objects(i)`, `library_entry_text(i, encoding)`, `library_entry(i)` (a copy holding one entry), `library_sheet()` (the contact sheet's cells) |
| `presentation: Option<Presentation>` | AppleWorks 6 presentations: `slides` in show order (`entry.name`, `entry.zone_id`, `notes_zone`), `masters`, `background_zone`, `master_zone`; `slide_text_zones(zone)` lists a slide's text boxes. Notes pages print with `RenderOptions::default().slide_notes(true)` |
| `page: Option<PageSetup>` | paper size, margins, header/footer zones, print record |
| `marks: Vec<Mark>` | bookmarks and links (`MarkKind::Bookmark`, `Url`, `DocumentLink`) and where they sit |
| `summary: Option<DocumentSummary>` | title, author, description, keywords, category, version (raw bytes); `title()` / `author()` decoded |

Sources: [header.rs](../crates/clarisworks/src/header.rs),
[text_frame.rs](../crates/clarisworks/src/text_frame.rs),
[table/](../crates/clarisworks/src/table/), [picture/](../crates/clarisworks/src/picture/),
[graphics/](../crates/clarisworks/src/graphics/), [marks/](../crates/clarisworks/src/marks/).
The byte layouts behind the fields are in [format/](format/).

### Tell the kind and version without parsing everything

```rust,no_run
use clarisworks::{parse_header, probe};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("unknown.bin")?;
    if probe(&bytes) {
        let header = parse_header(&bytes)?; // reads the first 279 bytes at most
        println!("{:?}, {:?}", header.generation, header.kind);
    }
    // A document of some kind, or a ClarisWorks 5 clip-art library:
    println!("{:?}", clarisworks::probe_kind(&bytes));
    Ok(())
}
```

### Pictures as stored, as pixels, as PNG

```rust,no_run
use clarisworks::{open, PictureKind};
use clarisworks_render::{decode_picture, has_decoder, picture_png, RenderError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("report.cwk")?;
    let embedded = doc.pictures.iter().filter(|p| p.kind == PictureKind::Embedded);
    for (n, picture) in (1..).zip(embedded) {
        if !has_decoder(picture) {
            // A PICT file on disk starts with a 512-byte header the document does not store.
            let mut pict = vec![0u8; 512];
            pict.extend_from_slice(&picture.data);
            std::fs::write(format!("picture-{n}.pct"), pict)?;
            continue;
        }
        match picture_png(picture) {
            Ok(png) => std::fs::write(format!("picture-{n}.png"), png)?,
            Err(RenderError::UndecodablePicture) => eprintln!("picture {n} does not decode"),
            Err(other) => return Err(other.into()),
        }
    }
    if let Some(image) = doc.pictures.first().and_then(decode_picture) {
        println!("{}x{} RGBA, {} bytes", image.width, image.height, image.pixels.len());
    }
    Ok(())
}
```

`picture_png` is 8-bit RGBA PNG of every decoded pixel; `decode_picture` gives the
`RgbaImage` itself (`width`, `height`, `pixels`, plus the original `jpeg` bytes when there are
any, or the stored `pdf` of a QuickTime `'PDF '` picture, whose `pixels` are then a 1x1
stand-in; `picture_png` draws that page at 300 dpi instead, ADR 0047); `encode_png(&image)`
turns one into PNG; `bitmap_png(&bitmap)` encodes a painting bitmap. `picture_files` (above)
does all of this with the CLI's names.

### Walk the drawing objects

```rust,no_run
use clarisworks::{open, ObjectKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("flyer.cwk")?;
    for page in doc.layout() {
        for placed in &page.objects {
            let what = match &placed.object.kind {
                ObjectKind::TextFrame { zone_id, .. } => format!("text box (zone {zone_id})"),
                ObjectKind::Picture { .. } | ObjectKind::QuickTime { .. } => "picture".to_string(),
                ObjectKind::Group { zone_id } => format!("group (zone {zone_id})"),
                other => format!("{other:?}"),
            };
            println!("page {} at {:?}: {what}", page.number, placed.bounds);
        }
    }
    Ok(())
}
```

### Laid-out pages

```rust,no_run
use clarisworks::open;
use clarisworks_render::{build_pages, write_pdf_with_info, DocumentInfo, RenderItem};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = open("letter.cwk")?;
    let encoding = doc.encoding();
    let pages = build_pages(&doc, encoding)?;
    for (number, page) in (1..).zip(&pages) {
        let texts = page.items.iter().filter(|i| matches!(i, RenderItem::TextBlock(_))).count();
        println!("page {number}: {} items, {texts} text blocks", page.items.len());
    }
    let pdf = write_pdf_with_info(&pages, &DocumentInfo::for_pdf(&doc, encoding))?;
    std::fs::write("letter.pdf", pdf)?;
    Ok(())
}
```

## How these examples are checked

Every Rust block in this file is compiled by `cargo test` (as doctests of
`clarisworks-render`: `LibraryGuideExamples` in its `lib.rs` includes this file); they are
`no_run` because they read files you have. The crate-level examples in rustdoc run for real
against a tiny synthetic document, `crates/clarisworks/tests/fixtures/hello.cwk`. ADR 0036 has
the reasons.
