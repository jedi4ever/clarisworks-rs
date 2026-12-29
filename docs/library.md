# Using clarisworks-rs as a library

The command line ([cli.md](cli.md)) and the web viewer ([web-viewer.md](web-viewer.md)) are
thin layers over two Rust crates you can use directly. This guide shows how to add them, the
flow from bytes to output, the shape of the document model, and short recipes. For
JavaScript, see [javascript.md](javascript.md). Every item named here has rustdoc: run
`cargo doc --no-deps --open -p clarisworks -p clarisworks-render`.

> [!NOTE]
> The crates are 0.x and not on crates.io. The API follows the parser, so names and fields
> may change between versions; pin a git revision. Changes are listed in
> [CHANGELOG.md](../CHANGELOG.md).

## Which crate

| You want | Use | Brings in |
| --- | --- | --- |
| Text, tables, pictures, the document model, JSON (serde) | `clarisworks` | `encoding_rs`, `serde` |
| Pages laid out, PDF, HTML, SVG, Markdown, pictures as pixels or PNG | `clarisworks-render` (plus `clarisworks`) | `krilla`, fonts (about 4 MB), PICT/JPEG decoders, `png` |
| A browser or Node | `clarisworks-wasm` (see [javascript.md](javascript.md)) | `wasm-bindgen` |

`clarisworks` never draws anything and stays small; `clarisworks-render` holds the layout and
the writers, and bundles the Liberation fonts (SIL OFL, see `NOTICE`).

## Add to Cargo.toml

Nothing is published to a registry, so depend on the git repository (it is private: cargo
needs access through your git credentials, e.g. `CARGO_NET_GIT_FETCH_WITH_CLI=true`):

```toml
[dependencies]
clarisworks = { git = "https://github.com/jedi4ever/clarisworks-rs", rev = "<commit>" }
clarisworks-render = { git = "https://github.com/jedi4ever/clarisworks-rs", rev = "<commit>" }
```

The workspace needs Rust 1.95 or later (`rust-version` in `Cargo.toml`). Neither crate has
cargo features; the wasm crate has one (`pdf`, below).

## The flow

```text
bytes ─ parse_with(bytes, &Limits::default()) ─▶ Document
          Document ─ plain_text(encoding) ─▶ String
          Document ─ spreadsheets / databases ─ to_csv(encoding) ─▶ CSV
          Document ─ pictures ─ data / quicktime_payload() / decode_picture() / picture_png() ─▶ files, pixels, PNG
          Document ─ render_pdf_with / render_html_with / render_markdown_with ─▶ PDF, HTML, Markdown
          Document ─ render_svg ─▶ one SVG per page
```

```rust,no_run
use clarisworks::{parse_with, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("letter.cwk")?;
    let doc = parse_with(&bytes, &Limits::default())?;
    let encoding = doc.detect_encoding();
    println!("{:?} {:?}", doc.header.generation, doc.header.kind);
    println!("{}", doc.plain_text(encoding));
    std::fs::write("letter.pdf", clarisworks_render::render_pdf(&doc, encoding)?)?;
    Ok(())
}
```

## The document model

`Document` ([document.rs](../crates/clarisworks/src/document.rs)) is plain data: public
fields, everything in file order, raw text bytes kept as stored. It derives `serde::Serialize`
(that is what `cwk json` prints).

| Field or method | What it holds |
| --- | --- |
| `header: Header` | `generation` (`Generation::ClarisWorks1` … `AppleWorks6`), `generation_byte`, `kind` (`DocumentKind::WordProcessing`, `Drawing`, `Spreadsheet`, `Database`, `Painting`, `Presentation`) |
| `text_frames: Vec<TextFrame>` | `zone_id`, `position` (`FramePosition::Main` body, `Header`, `Footer`, `Footnote`, `Frame` text box, `Table` cell), `text` bytes, `runs: Vec<CharRun>` (font, size, `Face`, colour), `paragraphs` (ruler references), `tokens` (footnotes, page numbers, fields), `sections` |
| `main_text_frame()` | the body frame (zone 1) |
| `plain_text(encoding)` | the body in reading order with headers, footers and footnotes, as `cwk text` |
| `rulers`, `styles`, `fonts` | paragraph formats (`Ruler`: alignment, indents, tabs, list labels), named styles, the font table (`Document::font_name`) |
| `spreadsheets`, `databases` | `Spreadsheet` (`cells`, `rows()`, `to_csv`, column widths, row heights) and `Database` (`fields`, `records`, `to_csv`); `main_spreadsheet()` / `main_database()` give the document's own |
| `pictures: Vec<Picture>` | `kind` (`Embedded` or the saved `Preview`), `format` (PICT or a QuickTime `QTIM` record), `frame`, `data`, `quicktime` (codec and size) |
| `bitmaps`, `postscript` | painting bitmaps (`Bitmap::to_rgba`) and embedded EPS programs |
| `graphics: Vec<GraphicsZone>` | drawing objects: `GraphicObject { bounds, kind: ObjectKind, style, z_order, rotation, .. }` |
| `layout()` | `Vec<PageLayout>`: the graphics placed on pages (`PlacedObject`), as `render_svg` / `cwk svg` draw them |
| `page: Option<PageSetup>` | paper size, margins, header/footer zones, print record |
| `marks: Vec<Mark>` | bookmarks and links (`MarkKind::Bookmark`, `Url`, `DocumentLink`) and where they sit |
| `summary: Option<DocumentSummary>` | title, author, description, keywords, category, version (raw bytes) |

Sources: [header.rs](../crates/clarisworks/src/header.rs),
[text_frame.rs](../crates/clarisworks/src/text_frame.rs),
[table/](../crates/clarisworks/src/table/), [picture/](../crates/clarisworks/src/picture/),
[graphics/](../crates/clarisworks/src/graphics/), [marks/](../crates/clarisworks/src/marks/).
The byte layouts behind the fields are in [format/](format/).

## Encodings

ClarisWorks never records the text encoding. `Encoding` is `MacRoman` (default; Mac files),
`Windows1252` (ClarisWorks for Windows) or `ShiftJis`. `Document::detect_encoding` looks at the
text and picks one; `EncodingChoice::from_name("auto" | "mac-roman" | "windows-1252" |
"shift-jis")` parses the names the CLI and JavaScript use, and `resolve(&doc)` turns `auto`
into a detection. Symbol, Zapf Dingbats and Wingdings runs are mapped per font
(`font_encoding`), whatever the document encoding.

## Safety with untrusted files

- `parse_with(bytes, &Limits::default())` is the entry point for files you did not create.
  `parse` applies no limits and is meant for trusted input. The defaults
  ([limits.rs](../crates/clarisworks/src/limits.rs), ADR 0017): file 512 MiB, 4096 text frames,
  16 MiB of text in total, 4096 pictures, 262144 graphic objects, 2^28 pixels per QuickTime
  image, 4096 marks. `Limits` is `non_exhaustive`: start from `Limits::default()` and change
  fields.
- No `unsafe` anywhere (`unsafe_code = "forbid"` for the workspace). Every read is
  bounds-checked; a structure that does not validate is skipped, never guessed.
- Bad input must not panic. The parser is fuzzed with cargo-fuzz ([fuzzing.md](fuzzing.md))
  and every crash found became a regression test. A panic is a bug: please report it with the
  file.
- Output is safe to show: HTML has no script and carries `HTML_CONTENT_SECURITY_POLICY`
  (send it as a header too); only `http`, `https` and `mailto` links become links in any
  writer.

## Errors

| Call | Error | When |
| --- | --- | --- |
| `parse_header`, `parse` | `ParseError` (`Truncated`, `NotClarisWorks`, `UnknownGeneration`) | the header is unusable; damaged zones further on are skipped, not errors |
| `parse_with` | `LimitedParseError::Parse(ParseError)` or `::Limit(LimitExceeded { kind, limit, reached })` | as `parse`, or a cap in `Limits` was passed |
| `render_pdf*`, `render_html*`, `build_pages*` | `RenderError` (`Fonts`, `Pdf`) | a bundled font fails to load or the PDF library rejects content (not expected in practice) |
| `picture_png`, `encode_png`, `bitmap_png` | `RenderError` (`UndecodablePicture`, `Png`) | the picture does not decode (or its QuickTime codec has no decoder), or the pixel buffer does not match the size |

All implement `std::error::Error` and `Display`, so `?` into `Box<dyn Error>` works.
Rendering problems that are not fatal (a picture that cannot be decoded) are warnings:
`MarkdownDocument::warnings`, `build::reading_order(..).warnings`.

## Date and time fields, reproducible output

AppleWorks date and time fields show the current moment. The renderers take it from
`RenderOptions::now: Option<ConversionTime>`; the default `None` leaves the fields empty, so
library output is reproducible unless you pass a clock. Plain text and Markdown always leave
them empty (as libmwaw does). The CLI fills `now` from the system clock, or from `CWK_NOW`
(`2026-07-03T09:05:00`) for reproducible runs (ADR 0024).

## Pictures in HTML

`RenderOptions::images` is `HtmlImages::Original` by default: stored JPEG bytes as they are,
else a PNG of every decoded pixel. `HtmlImages::FitToFrame` shrinks each picture to at most
two pixels per point of its frame: much smaller pages, for showing on a screen only. Never use
it for anything a user saves or downloads; the CLI and every download keep full resolution.

## Recipes

### Extract the text

```rust,no_run
use clarisworks::{parse_with, Encoding, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("letter.cwk")?, &Limits::default())?;
    let detected = doc.plain_text(doc.detect_encoding());
    let windows = doc.plain_text(Encoding::Windows1252); // or force one
    println!("{detected}\n---\n{windows}");
    Ok(())
}
```

### Tell the kind and version without parsing everything

```rust,no_run
use clarisworks::{parse_header, probe};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("unknown.bin")?;
    if probe(&bytes) {
        let header = parse_header(&bytes)?; // reads the first 279 bytes at most
        println!("{:?}, {:?}", header.generation, header.kind);
    }
    Ok(())
}
```

### Export every picture as stored

```rust,no_run
use clarisworks::{parse_with, Limits, PictureFormat, PictureKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("report.cwk")?, &Limits::default())?;
    let embedded = doc.pictures.iter().filter(|p| p.kind == PictureKind::Embedded);
    for (n, picture) in embedded.enumerate() {
        let jpeg = picture.quicktime.as_ref().is_some_and(|q| q.is_jpeg());
        if picture.format == PictureFormat::QuickTimeRecord && jpeg {
            std::fs::write(format!("picture-{}.jpg", n + 1), picture.quicktime_payload().unwrap_or_default())?;
        } else {
            // A PICT file on disk starts with a 512-byte header the document does not store.
            let mut pict = vec![0u8; 512];
            pict.extend_from_slice(&picture.data);
            std::fs::write(format!("picture-{}.pct", n + 1), pict)?;
        }
    }
    Ok(())
}
```

For pixels or PNG instead, see the next recipe.

### Pictures as PNG

```rust,no_run
use clarisworks::{parse_with, Limits, PictureKind};
use clarisworks_render::{bitmap_png, decode_picture, picture_png, RenderError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("report.cwk")?, &Limits::default())?;
    let embedded = doc.pictures.iter().filter(|p| p.kind == PictureKind::Embedded);
    for (n, picture) in embedded.enumerate() {
        match picture_png(picture) {
            Ok(png) => std::fs::write(format!("picture-{}.png", n + 1), png)?,
            Err(RenderError::UndecodablePicture) => eprintln!("picture {} has no decoder", n + 1),
            Err(other) => return Err(other.into()),
        }
    }
    for (n, bitmap) in doc.bitmaps.iter().enumerate() {
        std::fs::write(format!("bitmap-{}.png", n + 1), bitmap_png(bitmap)?)?;
    }
    if let Some(image) = doc.pictures.first().and_then(decode_picture) {
        println!("{}x{} RGBA, {} bytes", image.width, image.height, image.pixels.len());
    }
    Ok(())
}
```

`picture_png` is what `cwk images` writes: 8-bit RGBA PNG of every decoded pixel.
`decode_picture` gives the `RgbaImage` itself (`width`, `height`, `pixels`, plus the original
`jpeg` bytes when there are any); `encode_png(&image)` turns one into PNG. A picture whose
QuickTime codec has no decoder is `UndecodablePicture`, never a black image: keep it as
stored (previous recipe).

### Spreadsheet or database to CSV

```rust,no_run
use clarisworks::{parse_with, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("budget.cwk")?, &Limits::default())?;
    let encoding = doc.detect_encoding();
    if let Some(sheet) = doc.main_spreadsheet() {
        std::fs::write("budget.csv", sheet.to_csv(encoding))?;
        for row in sheet.rows().take(3) {
            let shown: Vec<String> = row.iter().map(|c| c.map_or(String::new(), |c| c.shown_text(encoding))).collect();
            println!("{}", shown.join(" | "));
        }
    }
    for db in &doc.databases {
        std::fs::write(format!("db{}.csv", db.zone_id), db.to_csv(encoding))?;
    }
    Ok(())
}
```

### PDF with a fixed clock

```rust,no_run
use clarisworks::{parse_with, Limits};
use clarisworks_render::{render_pdf_with, ConversionTime, RenderOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("letter.cwk")?, &Limits::default())?;
    let now = ConversionTime { year: 2026, month: 7, day: 3, hour: 9, minute: 5, second: 0 };
    let options = RenderOptions { now: Some(now), ..RenderOptions::default() };
    std::fs::write("letter.pdf", render_pdf_with(&doc, doc.detect_encoding(), &options)?)?;
    Ok(())
}
```

### HTML for a web page

```rust,no_run
use clarisworks::{parse_with, Limits};
use clarisworks_render::{render_html_with, HtmlImages, RenderOptions, HTML_CONTENT_SECURITY_POLICY};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("letter.cwk")?, &Limits::default())?;
    // Full resolution for a file people keep; FitToFrame only for an on-screen preview.
    let options = RenderOptions { images: HtmlImages::Original, ..RenderOptions::default() };
    let html = render_html_with(&doc, doc.detect_encoding(), &options)?;
    std::fs::write("letter.html", html)?;
    println!("serve it with Content-Security-Policy: {HTML_CONTENT_SECURITY_POLICY}");
    Ok(())
}
```

### Markdown with the pictures inside

```rust,no_run
use clarisworks::{parse_with, Limits};
use clarisworks_render::{render_markdown_with, MarkdownOptions, MediaMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("letter.cwk")?, &Limits::default())?;
    let options = MarkdownOptions { media: MediaMode::Embed, ..MarkdownOptions::default() };
    let markdown = render_markdown_with(&doc, doc.detect_encoding(), &options);
    std::fs::write("letter.md", markdown.text)?;
    for warning in markdown.warnings {
        eprintln!("warning: {warning}");
    }
    Ok(())
}
```

`MediaMode::Placeholders` (the default, `\[picture N\]`) writes no pictures;
`MediaMode::Links(MediaLinks { .. })` links to files you wrote yourself. `render_markdown(&doc,
encoding)` is the short form with the default options (text only). Both are at the crate root
next to `render_pdf` and `render_html`; the `markdown_writer::` paths still work
(`write_markdown` is the deprecated old name of `render_markdown_with`).

### SVG pages

```rust,no_run
use clarisworks::{parse_with, Limits};
use clarisworks_render::render_svg;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("flyer.cwk")?, &Limits::default())?;
    for (number, svg) in (1..).zip(render_svg(&doc, doc.detect_encoding())) {
        std::fs::write(format!("flyer-page-{number}.svg"), svg)?;
    }
    Ok(())
}
```

One SVG document per page of `doc.layout()`, in points, exactly what `cwk svg` writes: the
drawing objects with their line and fill, text frames with estimated wrapping, pictures as
embedded PNG, other zones as labelled placeholders. It is a quick view of the objects; for the
laid-out page with real fonts use `render_pdf` or `render_html`.

### Walk the drawing objects

```rust,no_run
use clarisworks::{parse_with, Limits, ObjectKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_with(&std::fs::read("flyer.cwk")?, &Limits::default())?;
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

### Tighter limits for a server

```rust,no_run
use clarisworks::{parse_with, LimitedParseError, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut limits = Limits::default();
    limits.max_file_bytes = 20 << 20; // 20 MiB
    match parse_with(&std::fs::read("upload.cwk")?, &limits) {
        Ok(doc) => println!("{} text frames", doc.text_frames.len()),
        Err(LimitedParseError::Limit(cap)) => eprintln!("refused: {cap}"),
        Err(LimitedParseError::Parse(err)) => eprintln!("not a ClarisWorks file: {err}"),
    }
    Ok(())
}
```

## How these examples are checked

Every Rust block in this file is compiled by `cargo test` (as doctests of
`clarisworks-render`: `LibraryGuideExamples` in its `lib.rs` includes this file); they are `no_run` because they read files you
have. The crate-level examples in rustdoc run for real against a tiny synthetic document,
`crates/clarisworks/tests/fixtures/hello.cwk`. ADR 0036 has the reasons.
