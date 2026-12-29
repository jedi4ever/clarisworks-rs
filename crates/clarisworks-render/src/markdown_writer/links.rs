//! Links and bookmarks in the Markdown (ADR 0028): `[text](url)` for allowed URLs; with
//! raw HTML allowed (`--html-inline`), bookmarks as `<a id>` anchors and links to them as
//! `[text](#anchor)`. Anything else stays plain text.

use super::markers::Line;
use super::pieces::Inline;
use crate::links::{bookmark_anchor, marks_at, LinkTable, LinkTarget};
use clarisworks::{Document, TextFrame};

/// Link targets for the Markdown.
#[derive(Debug, Clone, Copy)]
pub struct MarkdownLinks<'a> {
    /// The document's link targets and bookmark names.
    pub table: &'a LinkTable,
    /// Bookmarks as `<a id>` anchors and links to them (raw HTML).
    pub html_anchors: bool,
}

impl MarkdownLinks<'_> {
    /// The link destination of link `mark`, when it may be written.
    #[must_use]
    pub fn destination(&self, mark: u32) -> Option<String> {
        match self.table.target(mark)? {
            // `safe_url` leaves no space, `<`, `>` or backslash; parentheses need `<…>`.
            LinkTarget::Url(url) if url.contains(['(', ')']) => Some(format!("<{url}>")),
            LinkTarget::Url(url) => Some(url.clone()),
            LinkTarget::Bookmark(bookmark) if self.html_anchors => {
                Some(format!("#{}", bookmark_anchor(*bookmark)))
            }
            LinkTarget::Bookmark(_) => None,
        }
    }

    /// The raw HTML anchor of bookmark `mark`, when raw HTML is allowed.
    #[must_use]
    pub fn anchor(&self, mark: u32) -> Option<String> {
        self.html_anchors
            .then(|| format!("<a id=\"{}\"></a>", bookmark_anchor(mark)))
    }
}

/// A link being written: its destination and where its text starts in the output.
pub(crate) struct OpenLink {
    destination: String,
    text_start: usize,
}

/// Starts link `mark` (unless one is open or it may not be written).
pub(crate) fn start_link(
    line: &mut Line,
    links: Option<&MarkdownLinks>,
    mark: u32,
    open: &mut Option<OpenLink>,
) {
    if open.is_some() {
        return;
    }
    if let Some(destination) = links.and_then(|l| l.destination(mark)) {
        line.open_with("[");
        *open = Some(OpenLink {
            destination,
            text_start: line.out.len(),
        });
    }
}

/// Ends the open link; a link whose text came out empty is dropped.
pub(crate) fn end_link(line: &mut Line, open: &mut Option<OpenLink>) {
    let Some(ended) = open.take() else {
        return;
    };
    line.close_with("");
    if line.out.len() == ended.text_start {
        line.out.truncate(ended.text_start - 1);
    } else {
        line.close_with(&format!("]({})", ended.destination));
    }
}

/// The link open in the paragraph being built.
#[derive(Default)]
pub struct MarkState {
    link: Option<u32>,
}

impl MarkState {
    /// At a mark edge (or the paragraph start): ends and starts links, places bookmarks that
    /// start here.
    pub fn update(&mut self, inlines: &mut Vec<Inline>, doc: &Document, frame: &TextFrame, offset: usize) {
        let here = marks_at(doc, frame, offset);
        if here.link != self.link {
            self.finish(inlines);
            if let Some(link) = here.link {
                inlines.push(Inline::LinkStart(link));
            }
            self.link = here.link;
        }
        let starts_here = here.bookmark.and_then(|mark| {
            let (_, start, _) = doc.marks.get(usize::try_from(mark).ok()?)?.text_range()?;
            (start == offset).then_some(mark)
        });
        if let Some(mark) = starts_here {
            inlines.push(Inline::Bookmark(mark));
        }
    }

    /// Ends the open link at the end of the paragraph.
    pub fn finish(&mut self, inlines: &mut Vec<Inline>) {
        if self.link.take().is_some() {
            inlines.push(Inline::LinkEnd);
        }
    }
}

#[cfg(test)]
#[path = "links_test.rs"]
mod tests;
