//! Bookmarks and links for the writers (ADR 0028): which mark covers a character, where
//! each link goes, and which URLs may be written at all.
//!
//! The text layout carries a mark index ([`crate::style::TextStyle::link`] and
//! [`crate::style::TextStyle::bookmark`], indexes into `Document::marks`); a [`LinkTable`]
//! turns an index into a target. A URL is kept only when [`safe_url`] accepts it: the
//! document is untrusted, so only `http`, `https` and `mailto` URLs become links, and
//! everything else stays plain text in every writer.

mod text;
mod url;

pub use text::{mark_edges, marks_at, TextMarks};
pub use url::safe_url;

use clarisworks::{Document, Encoding, MarkKind};

/// Where a link goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// An allowed URL ([`safe_url`]).
    Url(String),
    /// The bookmark at this index of `Document::marks`.
    Bookmark(u32),
}

/// Link targets and bookmark names of one document, by mark index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkTable {
    targets: Vec<Option<LinkTarget>>,
    names: Vec<String>,
}

impl LinkTable {
    /// The targets of `doc`'s marks: URL links whose URL is allowed, and links to a
    /// bookmark of the same document that is placed in text.
    #[must_use]
    pub fn from_document(doc: &Document, encoding: Encoding) -> Self {
        let targets = doc
            .marks
            .iter()
            .map(|mark| match &mark.kind {
                MarkKind::Url { target } => safe_url(&encoding.decode(target)).map(LinkTarget::Url),
                MarkKind::DocumentLink { bookmark: Some(id) } => doc
                    .marks
                    .iter()
                    .position(|m| m.id == *id && m.kind == MarkKind::Bookmark && m.text_range().is_some())
                    .and_then(|index| u32::try_from(index).ok())
                    .map(LinkTarget::Bookmark),
                _ => None,
            })
            .collect();
        let names = doc
            .marks
            .iter()
            .map(|mark| clean_name(&encoding.decode(&mark.name)))
            .collect();
        LinkTable { targets, names }
    }

    /// Where the link with mark index `mark` goes; `None` for bookmarks, links to other
    /// files and refused URLs.
    #[must_use]
    pub fn target(&self, mark: u32) -> Option<&LinkTarget> {
        self.targets.get(usize::try_from(mark).ok()?)?.as_ref()
    }

    /// The name of mark `mark` (control characters dropped, trimmed).
    #[must_use]
    pub fn name(&self, mark: u32) -> Option<&str> {
        self.names.get(usize::try_from(mark).ok()?).map(String::as_str)
    }

    /// Whether the table holds no link target.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.targets.iter().all(Option::is_none)
    }
}

/// The fragment identifier of the bookmark with mark index `mark` (HTML `id`, Markdown
/// anchors, PDF named destinations).
#[must_use]
pub fn bookmark_anchor(mark: u32) -> String {
    format!("bookmark-{mark}")
}

fn clean_name(name: &str) -> String {
    let kept: String = name.chars().filter(|c| !c.is_control()).collect();
    kept.trim().to_string()
}

#[cfg(test)]
#[path = "links_test.rs"]
mod tests;
