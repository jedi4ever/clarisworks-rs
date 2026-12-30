//! The viewer's pages (ADR 0060): the document laid out once per encoding and kept, so the
//! document tab's screen HTML, the page count and every page thumbnail of the grid and the
//! info pane share one layout. Pages are drawn one at a time, when the page asks for them.

use super::OpenedDocument;
use clarisworks::Encoding;
use clarisworks_render::{write_html_with_info, write_svg_page, DocumentInfo, HtmlImages, RenderPage};

/// The laid-out pages for one encoding (the last one asked for).
pub struct Layout {
    encoding: Encoding,
    pages: Vec<RenderPage>,
}

impl OpenedDocument {
    /// Runs `with` on the pages for `encoding`, laying the document out first unless the kept
    /// layout is for that encoding.
    fn with_pages<T>(
        &self,
        encoding: &str,
        with: impl FnOnce(&[RenderPage], Encoding) -> T,
    ) -> Result<T, String> {
        let chosen = self.encoding(encoding)?;
        let mut slot = self.layout.borrow_mut();
        let fresh = match slot.take() {
            Some(layout) if layout.encoding == chosen => layout,
            _ => Layout {
                encoding: chosen,
                pages: self.converter(encoding)?.pages().map_err(|e| e.to_string())?,
            },
        };
        let out = with(&fresh.pages, chosen);
        *slot = Some(fresh);
        Ok(out)
    }

    /// How many pages the document tab, the PDF and the grid show.
    ///
    /// # Errors
    ///
    /// An unknown encoding name or the layout's message.
    pub fn page_count(&self, encoding: &str) -> Result<usize, String> {
        self.with_pages(encoding, |pages, _| pages.len())
    }

    /// Page `page` (from 1) as an SVG document for the screen: the `cwk svg` page with its
    /// pictures shrunk to their frames ([`HtmlImages::FitToFrame`]), for thumbnails.
    ///
    /// # Errors
    ///
    /// An unknown encoding name, the layout's message, or a page out of range.
    pub fn page_svg(&self, encoding: &str, page: usize) -> Result<String, String> {
        let scale = self.print_scale();
        self.with_pages(encoding, |pages, _| {
            let count = pages.len();
            (page.checked_sub(1).and_then(|index| pages.get(index)))
                .map(|one| write_svg_page(one, scale, HtmlImages::FitToFrame))
                .ok_or(format!("no page {page}: the document has {count} page(s)"))
        })?
    }

    /// The document tab's HTML: pictures shrunk to their frames, from the kept layout.
    pub(super) fn screen_html(&self, encoding: &str) -> Result<String, String> {
        self.with_pages(encoding, |pages, chosen| {
            let info = DocumentInfo::from_document(&self.doc, chosen);
            write_html_with_info(pages, "ClarisWorks document", &info, HtmlImages::FitToFrame)
        })
    }

    /// Page Setup's Reduce or Enlarge (1 when not set), as every writer applies it.
    fn print_scale(&self) -> f32 {
        (self.doc.page.as_ref())
            .and_then(|page| page.print.as_ref()?.print_scale())
            .unwrap_or(1.0)
    }
}
