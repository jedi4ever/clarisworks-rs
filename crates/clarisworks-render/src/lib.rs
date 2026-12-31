//! Lays parsed ClarisWorks documents out on pages and writes them as PDF, HTML, SVG or
//! Markdown, in pure Rust (ADRs 0016, 0018, 0026). Developer guide: `docs/library.md`.
//!
//! # Quick start
//!
//! Open a file (safely, under the default [`clarisworks::Limits`]), then ask the document for
//! what you need: one call per format, through the [`DocumentExt`] methods the [`prelude`]
//! brings in (ADR 0038).
//!
//! ```
//! use clarisworks_render::prelude::*;
//!
//! let doc = open("../clarisworks/tests/fixtures/hello.cwk")?;
//! println!("{:?} from {:?}, {} page(s)", doc.kind(), doc.generation(), doc.page_count()?);
//! assert!(doc.text().starts_with("Hello from ClarisWorks."));
//!
//! let pdf: Vec<u8> = doc.to_pdf()?;
//! let html: String = doc.to_html()?;
//! let markdown: String = doc.to_markdown();
//! let svg_pages: Vec<String> = doc.to_svg();
//! assert!(pdf.starts_with(b"%PDF-") && html.contains("Hello from ClarisWorks."));
//! assert!(markdown.starts_with("Hello from ClarisWorks.") && svg_pages.len() == 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Options go through a small builder, [`Converter`], only when you need them: the text
//! encoding (detected by default), the moment date and time fields show ([`ConversionTime`];
//! none by default, so output is reproducible), how HTML encodes pictures ([`HtmlImages`]),
//! the [`MarkdownOptions`]:
//!
//! ```
//! use clarisworks_render::prelude::*;
//! use clarisworks_render::{ConversionTime, MarkdownOptions, MediaMode};
//!
//! let doc = open("../clarisworks/tests/fixtures/hello.cwk")?;
//! let now = ConversionTime { year: 2026, month: 7, day: 3, hour: 9, minute: 5, second: 0 };
//! let pdf = doc.convert().encoding(Encoding::MacRoman).now(now).pdf()?;
//! let markdown = doc.convert().markdown_options(MarkdownOptions::default().media(MediaMode::Embed)).markdown();
//! assert!(pdf.starts_with(b"%PDF-") && markdown.starts_with("Hello"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Pictures as files with names and extensions: [`DocumentExt::picture_files`]; tables as
//! CSV: [`clarisworks::Document::tables`]. The parser crate is re-exported as [`clarisworks`],
//! so this crate is the only dependency you need.
//!
//! # Low-level layer
//!
//! Underneath are plain functions, one per format, each with a `_with` form for options
//! (ADR 0037): [`render_pdf`], [`render_html`], [`render_markdown`], [`render_svg`]; picture
//! helpers [`decode_picture`], [`picture_png`], [`encode_png`], [`bitmap_png`]; and the two
//! stages with a model in between: [`build_pages`] turns a document into [`RenderPage`]s of
//! absolutely placed items, [`write_pdf`] / [`write_html`] draw them. Everything else is in
//! the unstable, undocumented `internals` module.

#![warn(missing_docs)]

mod alignment;
mod colour_font;
mod convert;
mod document_ext;
mod entry_points;
mod error;
mod html_writer;
#[doc(hidden)]
pub mod internals;
mod library_files;
pub mod model;
mod page_breaks;
mod pdf_writer;
mod picture_files;
mod png_export;
mod render_options;
mod shape_model;
mod shape_paint;
pub mod style;
mod svg_writer;
mod text_spread;
mod viewer_facts;

use internals::{build, fonts, inline_object, layout, links, markdown_writer, metadata, pict, run_field};

pub use build::field_clock::ConversionTime;
pub use clarisworks;
pub use convert::Converter;
pub use document_ext::{prelude, DocumentExt};
pub use entry_points::{
    build_pages, build_pages_with_options, render_html, render_html_with, render_pdf, render_pdf_with,
    write_pdf, write_pdf_with_info,
};
pub use error::RenderError;
pub use html_writer::{
    write_html, write_html_titled, write_html_with, write_html_with_info, HtmlImages,
    HTML_CONTENT_SECURITY_POLICY,
};
pub use library_files::{library_entry_files, library_entry_svg};
pub use links::safe_url;
pub use markdown_writer::{
    render_markdown, render_markdown_with, FrontMatter, MarkdownDocument, MarkdownOptions, MediaLinks,
    MediaMode,
};
pub use metadata::{DocumentInfo, PrintScale};
pub use model::{RenderItem, RenderPage, RgbaImage};
pub use pict::decode_picture;
pub use picture_files::{has_decoder, picture_files, OutputFile};
pub use png_export::{bitmap_png, encode_png, picture_png};
pub use render_options::RenderOptions;
pub use svg_writer::{render_svg, render_svg_with, write_svg, write_svg_page};
pub use viewer_facts::{viewer_info_json, viewer_summary_json};

/// The examples of `docs/library.md`, compiled by `cargo test --doc` (ADR 0036).
#[cfg(doctest)]
#[doc = include_str!("../../../docs/library.md")]
pub struct LibraryGuideExamples;
