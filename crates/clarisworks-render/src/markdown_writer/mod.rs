//! Writes a parsed document as CommonMark with GitHub extensions (pipe tables, footnotes,
//! strike-through), in reading order rather than page layout (ADR 0026,
//! `docs/specs/markdown.md`).
//!
//! The text frames come in the zone graph's reading order (the order `cwk text` uses: page
//! frames, the body, then the other frames; ADR 0014), each frame's paragraphs as blocks.
//! Headers and footers are left out unless asked for; footnotes become `[^n]` with their
//! definitions at the end. Spreadsheet and database documents are pipe tables. Pictures go
//! where an inline token shows them, page-anchored ones between the body paragraphs around
//! them, the others after the text; see [`MediaMode`]. Links and bookmarks: ADR 0028.
//!
//! The entry points are re-exported at the crate root: [`crate::render_markdown`] and
//! [`crate::render_markdown_with`].
//!
//! ```no_run
//! let bytes = std::fs::read("letter.cwk").unwrap();
//! let doc = clarisworks::parse(&bytes).unwrap();
//! let markdown = clarisworks_render::render_markdown(&doc, clarisworks::Encoding::MacRoman);
//! std::fs::write("letter.md", markdown).unwrap();
//! ```

mod blocks;
mod destination;
pub mod escape;
mod front_matter;
pub mod headings;
pub mod inline;
pub mod links;
pub mod lists;
mod markers;
mod notes;
pub mod outline;
pub mod paragraphs;
pub mod pictures;
pub mod pieces;
pub mod placement;
pub mod tables;
mod writer;

pub use front_matter::FrontMatter;
pub use pictures::{MediaLinks, MediaMode};

use clarisworks::{Document, Encoding};

/// What the writer shows and how.
// Independent switches of the `cwk md` command line.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownOptions {
    /// Underlined text as `<u>…</u>` (raw HTML); otherwise underline is not shown.
    pub html_inline: bool,
    /// Guess headings from short, bold, larger paragraphs (named heading styles always count).
    pub guess_headings: bool,
    /// Write header text first and footer text after the body.
    pub headers: bool,
    /// YAML front matter at the top.
    pub front_matter: Option<FrontMatter>,
    /// How pictures are written (placeholders by default).
    pub media: MediaMode,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        MarkdownOptions {
            html_inline: false,
            guess_headings: true,
            headers: false,
            front_matter: None,
            media: MediaMode::Placeholders,
        }
    }
}

/// The Markdown text and what could not be shown faithfully.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkdownDocument {
    /// The Markdown text.
    pub text: String,
    /// What could not be shown faithfully (e.g. pictures that could not be decoded).
    pub warnings: Vec<String>,
}

/// Writes `doc` as Markdown with the default options (placeholders for pictures).
#[must_use]
pub fn render_markdown(doc: &Document, encoding: Encoding) -> String {
    render_markdown_with(doc, encoding, &MarkdownOptions::default()).text
}

/// [`render_markdown`] with `options`, and the warnings (what could not be shown).
#[must_use]
pub fn render_markdown_with(
    doc: &Document,
    encoding: Encoding,
    options: &MarkdownOptions,
) -> MarkdownDocument {
    writer::write(doc, encoding, options)
}

/// The old name of [`render_markdown_with`].
#[deprecated(
    since = "0.1.0",
    note = "renamed `render_markdown_with`, at the crate root (ADR 0037)"
)]
#[must_use]
pub fn write_markdown(doc: &Document, encoding: Encoding, options: &MarkdownOptions) -> MarkdownDocument {
    render_markdown_with(doc, encoding, options)
}

#[cfg(test)]
pub(crate) mod test_doc;
