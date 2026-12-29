//! Links and bookmarks in the HTML (ADR 0028): a linked segment is wrapped in
//! `<a href rel="noopener noreferrer">`, the first segment of a bookmark gets its `id`.
//!
//! Only targets the [`LinkTable`] resolved are written: allowed URLs ([`safe_url`]) and
//! bookmarks that some segment on the pages carries (a link to a bookmark that is not laid
//! out stays plain text).
//!
//! [`safe_url`]: crate::links::safe_url

use super::escape::escape;
use crate::links::{bookmark_anchor, LinkTable, LinkTarget};
use crate::model::{RenderItem, RenderPage, TextBlock};
use crate::style::TextStyle;
use std::collections::HashSet;

/// What the page writer needs to write links: the targets, the bookmarks laid out, and the
/// bookmark ids already written.
pub struct HtmlLinks<'a> {
    table: &'a LinkTable,
    laid_out: HashSet<u32>,
    written: HashSet<u32>,
}

impl<'a> HtmlLinks<'a> {
    /// Links of `table` for `pages`.
    #[must_use]
    pub fn new(table: &'a LinkTable, pages: &[RenderPage]) -> Self {
        let mut laid_out = HashSet::new();
        for page in pages {
            for item in &page.items {
                let blocks: Vec<&TextBlock> = match item {
                    RenderItem::TextBlock(block) => vec![block],
                    RenderItem::Table(table) => table.cells.iter().collect(),
                    _ => Vec::new(),
                };
                let marks = blocks
                    .into_iter()
                    .flat_map(|b| &b.lines)
                    .flat_map(|l| &l.segments)
                    .filter_map(|s| s.style.bookmark);
                laid_out.extend(marks);
            }
        }
        HtmlLinks {
            table,
            laid_out,
            written: HashSet::new(),
        }
    }

    /// The escaped `href` of a segment in `style`, when it links somewhere.
    #[must_use]
    pub fn href(&self, style: &TextStyle) -> Option<String> {
        match self.table.target(style.link?)? {
            LinkTarget::Url(url) => Some(escape(url)),
            LinkTarget::Bookmark(mark) if self.laid_out.contains(mark) => {
                Some(format!("#{}", bookmark_anchor(*mark)))
            }
            LinkTarget::Bookmark(_) => None,
        }
    }

    /// The `id` for a segment in `style`: its bookmark's anchor, the first time only.
    pub fn anchor_id(&mut self, style: &TextStyle) -> Option<String> {
        let mark = style.bookmark?;
        self.written.insert(mark).then(|| bookmark_anchor(mark))
    }
}
