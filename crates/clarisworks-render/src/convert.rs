//! [`Converter`]: the options builder of the high-level flow (ADR 0038). Start from
//! [`crate::DocumentExt::convert`] or [`Converter::new`], set only what differs from the
//! defaults, then ask for a format.

use crate::{
    build, build_pages_with_options, render_html_with, render_markdown_with, render_pdf_with,
    render_svg_with, ConversionTime, HtmlImages, MarkdownDocument, MarkdownOptions, RenderError,
    RenderOptions, RenderPage,
};
use clarisworks::{Document, Encoding};

/// Converts one document with chosen options. The defaults: the detected encoding, empty date
/// and time fields, full-resolution HTML pictures, [`MarkdownOptions::default`].
///
/// ```
/// use clarisworks_render::{Converter, ConversionTime, HtmlImages};
///
/// let doc = clarisworks::open("../clarisworks/tests/fixtures/hello.cwk")?;
/// let now = ConversionTime { year: 2026, month: 7, day: 3, hour: 9, minute: 5, second: 0 };
/// let converter = Converter::new(&doc).encoding(clarisworks::Encoding::MacRoman).now(now);
/// let pdf = converter.pdf()?;
/// let screen = converter.clone().html_images(HtmlImages::FitToFrame).html()?;
/// assert!(pdf.starts_with(b"%PDF-") && screen.contains("Hello from ClarisWorks."));
/// assert_eq!(converter.page_count()?, 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Converter<'a> {
    doc: &'a Document,
    encoding: Option<Encoding>,
    options: RenderOptions,
    markdown: MarkdownOptions,
}

impl<'a> Converter<'a> {
    /// A converter for `doc` with the defaults.
    pub fn new(doc: &'a Document) -> Self {
        Converter {
            doc,
            encoding: None,
            options: RenderOptions::default(),
            markdown: MarkdownOptions::default(),
        }
    }

    /// Decode text with `encoding` instead of the detected one.
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = Some(encoding);
        self
    }

    /// Date and time fields in PDF and HTML show `now` (none by default: reproducible output).
    pub fn now(mut self, now: ConversionTime) -> Self {
        self.options.now = Some(now);
        self
    }

    /// How HTML encodes pictures; [`HtmlImages::FitToFrame`] only for on-screen display.
    pub fn html_images(mut self, images: HtmlImages) -> Self {
        self.options.images = images;
        self
    }

    /// All PDF and HTML options at once.
    pub fn render_options(mut self, options: RenderOptions) -> Self {
        self.options = options;
        self
    }

    /// The Markdown options (headings, headers and footers, front matter, pictures).
    pub fn markdown_options(mut self, options: MarkdownOptions) -> Self {
        self.markdown = options;
        self
    }

    /// The encoding the outputs use: the one set, else [`Document::encoding`].
    #[must_use]
    pub fn chosen_encoding(&self) -> Encoding {
        self.encoding.unwrap_or_else(|| self.doc.encoding())
    }

    /// The document as PDF bytes ([`crate::render_pdf_with`]).
    ///
    /// # Errors
    ///
    /// [`RenderError`] when a bundled font or the PDF library fails (not expected).
    pub fn pdf(&self) -> Result<Vec<u8>, RenderError> {
        render_pdf_with(self.doc, self.chosen_encoding(), &self.options)
    }

    /// The document as one self-contained HTML page ([`crate::render_html_with`]).
    ///
    /// # Errors
    ///
    /// As [`Converter::pdf`].
    pub fn html(&self) -> Result<String, RenderError> {
        render_html_with(self.doc, self.chosen_encoding(), &self.options)
    }

    /// The document as Markdown text.
    #[must_use]
    pub fn markdown(&self) -> String {
        self.markdown_document().text
    }

    /// The Markdown with what could not be shown faithfully ([`crate::render_markdown_with`]).
    #[must_use]
    pub fn markdown_document(&self) -> MarkdownDocument {
        render_markdown_with(self.doc, self.chosen_encoding(), &self.markdown)
    }

    /// One SVG document per laid-out page, with the date and time fields' moment
    /// ([`crate::render_svg_with`]).
    #[must_use]
    pub fn svg(&self) -> Vec<String> {
        render_svg_with(self.doc, self.chosen_encoding(), &self.options)
    }

    /// The laid-out pages, as the PDF and HTML draw them ([`crate::build_pages`]).
    ///
    /// # Errors
    ///
    /// As [`Converter::pdf`].
    pub fn pages(&self) -> Result<Vec<RenderPage>, RenderError> {
        build_pages_with_options(self.doc, self.chosen_encoding(), &self.options)
    }

    /// How many pages the PDF and HTML have (lays the document out).
    ///
    /// # Errors
    ///
    /// As [`Converter::pdf`].
    pub fn page_count(&self) -> Result<usize, RenderError> {
        Ok(self.pages()?.len())
    }

    /// What the layout could not show faithfully, as `cwk pdf` prints after `warning:`.
    #[must_use]
    pub fn warnings(&self) -> Vec<String> {
        build::reading_order(self.doc, self.chosen_encoding()).warnings
    }

    /// The body text in the chosen encoding ([`Document::plain_text`]).
    #[must_use]
    pub fn text(&self) -> String {
        self.doc.plain_text(self.chosen_encoding())
    }
}
