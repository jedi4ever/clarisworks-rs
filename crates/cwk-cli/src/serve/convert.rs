//! One conversion step of one document, in process: parse under [`Limits`], then render.

use super::document_html::document_html;
use super::markdown_bundle::markdown_bundle;
pub use super::tab_facts::{content_type, empty_tabs};
use crate::args::ImageFormat;
use crate::bitmap_export::render_bitmaps;
use crate::commands::{info, json};
use crate::image_export::{file_stem, render_pictures};
use crate::table_export::all_tables;
use clarisworks::{parse_with, Document, EncodingChoice, Limits};
use clarisworks_render::render_markdown;
use clarisworks_render::HtmlImages;
use std::path::Path;

/// What a tab (or a download) needs computed. Encodings are names from [`super::args::ENCODINGS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Info,
    Text(&'static str),
    Tables(&'static str),
    Pictures,
    Pdf(&'static str),
    Json,
    /// The document HTML with pictures shrunk for the screen.
    Document(&'static str),
    /// `cwk md` with picture placeholders (the markdown tab and its `/md` download).
    Markdown(&'static str),
    /// The Markdown linking its full-resolution pictures in `pictures/` (the markdown tab's
    /// preview and the `.zip` download), with the pictures as assets.
    MarkdownBundle(&'static str),
    /// The document HTML with full-resolution pictures (the download).
    DocumentFull(&'static str),
    /// The tabs with nothing to show, space-separated (see [`empty_tabs`]).
    EmptyTabs,
}

/// A file a step produced (picture, CSV, PDF).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub content_type: &'static str,
    pub note: String,
    pub bytes: Vec<u8>,
}

/// The result of a step: its text, its files, and what went wrong (shown like stderr).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepOutput {
    pub text: String,
    pub assets: Vec<Asset>,
    pub problems: Vec<String>,
    pub failed: bool,
}

impl StepOutput {
    /// A failed step with one message.
    #[must_use]
    pub fn failure(message: impl Into<String>) -> StepOutput {
        StepOutput {
            problems: vec![message.into()],
            failed: true,
            ..StepOutput::default()
        }
    }

    /// Bytes held (for the cache's size cap).
    #[must_use]
    pub fn bytes(&self) -> usize {
        let assets: usize = self
            .assets
            .iter()
            .map(|a| a.bytes.len() + a.name.len() + a.note.len())
            .sum();
        let problems: usize = self.problems.iter().map(String::len).sum();
        self.text.len() + assets + problems + 64
    }

    /// The asset called `name`.
    #[must_use]
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

/// Name of the PDF asset.
pub const PDF_NAME: &str = "document.pdf";

/// Reads, parses (untrusted: [`Limits::default`]) and converts `path`.
#[must_use]
pub fn convert(path: &Path, step: Step) -> StepOutput {
    open_document(path)
        .and_then(|doc| run_step(&doc, &file_stem(path), step))
        .unwrap_or_else(StepOutput::failure)
}

/// Reads and parses `path` as untrusted input ([`Limits::default`], size checked first).
///
/// # Errors
///
/// Too large, unreadable or not a document, as the page shows it.
pub fn open_document(path: &Path) -> Result<Document, String> {
    let limits = Limits::default();
    let too_big = std::fs::metadata(path).map(|m| m.len() > limits.max_file_bytes as u64);
    if too_big.unwrap_or(false) {
        return Err(format!("larger than {} bytes; not parsed", limits.max_file_bytes));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read the file: {e}"))?;
    parse_with(&bytes, &limits).map_err(|e| format!("cannot parse: {e}"))
}

fn resolve(doc: &Document, name: &str) -> clarisworks::Encoding {
    EncodingChoice::from_name(name).unwrap_or_default().resolve(doc)
}

fn text(text: String) -> StepOutput {
    StepOutput {
        text,
        ..StepOutput::default()
    }
}

fn run_step(doc: &Document, base_name: &str, step: Step) -> Result<StepOutput, String> {
    Ok(match step {
        Step::Info => text(info(doc)),
        Step::Json => text(json(doc)?),
        Step::Text(encoding) => text(doc.plain_text(resolve(doc, encoding))),
        Step::Document(encoding) => text(document_html(
            doc,
            resolve(doc, encoding),
            HtmlImages::FitToFrame,
        )?),
        Step::DocumentFull(encoding) => {
            text(document_html(doc, resolve(doc, encoding), HtmlImages::Original)?)
        }
        Step::Tables(encoding) => tables(doc, base_name, encoding),
        Step::Pictures => pictures(doc, base_name)?,
        Step::Pdf(encoding) => pdf(doc, encoding)?,
        Step::Markdown(encoding) => text(render_markdown(doc, resolve(doc, encoding))),
        Step::MarkdownBundle(encoding) => markdown_bundle(doc, base_name, resolve(doc, encoding))?,
        Step::EmptyTabs => text(empty_tabs(doc)),
    })
}

fn tables(doc: &Document, stem: &str, encoding: &str) -> StepOutput {
    let assets = all_tables(doc, stem, resolve(doc, encoding))
        .into_iter()
        .map(|table| Asset {
            name: table.file_name,
            content_type: "text/csv; charset=utf-8",
            note: String::new(),
            bytes: table.csv.into_bytes(),
        })
        .collect();
    StepOutput {
        assets,
        ..StepOutput::default()
    }
}

fn pictures(doc: &Document, stem: &str) -> Result<StepOutput, String> {
    let mut images = render_pictures(&doc.pictures, stem, ImageFormat::Auto, true);
    images.extend(render_bitmaps(&doc.bitmaps, &doc.postscript, stem)?);
    let assets = images
        .into_iter()
        .map(|image| Asset {
            content_type: content_type(&image.file_name),
            name: image.file_name,
            note: image.note,
            bytes: image.bytes,
        })
        .collect();
    Ok(StepOutput {
        assets,
        ..StepOutput::default()
    })
}

fn pdf(doc: &Document, encoding: &str) -> Result<StepOutput, String> {
    let encoding = resolve(doc, encoding);
    let options = crate::clock::render_options()?;
    let pdf = clarisworks_render::render_pdf_with(doc, encoding, &options).map_err(|e| e.to_string())?;
    let warnings = clarisworks_render::Converter::new(doc)
        .encoding(encoding)
        .warnings();
    let asset = Asset {
        name: PDF_NAME.into(),
        content_type: "application/pdf",
        note: String::new(),
        bytes: pdf,
    };
    let problems = warnings.into_iter().map(|w| format!("warning: {w}")).collect();
    Ok(StepOutput {
        assets: vec![asset],
        problems,
        ..StepOutput::default()
    })
}
