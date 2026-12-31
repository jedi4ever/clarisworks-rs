//! Writes a parsed document as CommonMark with GitHub extensions (pipe tables, footnotes,
//! strike-through), in reading order rather than page layout (ADR 0026,
//! `docs/specs/markdown.md`).
//!
//! The text frames come in the zone graph's reading order (the order `cwk text` uses: page
//! frames, the body, then the other frames; ADR 0014), each frame's paragraphs as blocks.
//! Headers and footers are left out unless asked for; footnotes become `[^n]` with their
//! definitions at the end. Spreadsheet and database documents are pipe tables. Pictures go
//! where an inline token shows them, page-anchored ones between the body paragraphs around
//! them, the others after the text; see [`MediaMode`]. A presentation is a `##` heading per
//! slide with its text boxes and notes. Links and bookmarks: ADR 0028.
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
mod library;
pub mod links;
pub mod lists;
mod markers;
mod media_text;
mod notes;
pub mod outline;
pub mod paragraphs;
pub mod pictures;
pub mod pieces;
pub mod placement;
mod slides;
pub mod tables;
mod writer;

pub use front_matter::FrontMatter;
pub use pictures::{MediaLinks, MediaMode};

use clarisworks::{Document, Encoding};

/// What the writer shows and how.
// Independent switches of the `cwk md` command line.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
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

impl MarkdownOptions {
    /// Underlined text as `<u>…</u>` (raw HTML) when `on`.
    #[must_use]
    pub fn html_inline(mut self, on: bool) -> Self {
        self.html_inline = on;
        self
    }

    /// Guess headings from short, bold, larger paragraphs when `on` (the default).
    #[must_use]
    pub fn guess_headings(mut self, on: bool) -> Self {
        self.guess_headings = on;
        self
    }

    /// Header text first and footer text after the body when `on`.
    #[must_use]
    pub fn headers(mut self, on: bool) -> Self {
        self.headers = on;
        self
    }

    /// YAML front matter at the top.
    #[must_use]
    pub fn front_matter(mut self, front_matter: FrontMatter) -> Self {
        self.front_matter = Some(front_matter);
        self
    }

    /// How pictures are written.
    #[must_use]
    pub fn media(mut self, media: MediaMode) -> Self {
        self.media = media;
        self
    }
}

/// The Markdown text and what could not be shown faithfully.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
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

#[cfg(test)]
pub(crate) mod test_doc;
