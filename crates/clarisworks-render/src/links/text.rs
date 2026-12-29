//! Which marks cover a character of a text frame.

use clarisworks::{Document, MarkKind, TextFrame};

/// The marks over one character, as indexes into `Document::marks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextMarks {
    /// The URL or document link whose text holds the character (the first one listed).
    pub link: Option<u32>,
    /// The bookmark the character follows: the last one placed at or before it.
    pub bookmark: Option<u32>,
}

/// The marks over byte `offset` of `frame`. A link covers `start..end`. A bookmark covers
/// everything from its start to the next bookmark: it usually sits on an inline graphic
/// that draws nothing (corpus: the web page stationery), so its place is the first text
/// shown at or after it.
#[must_use]
pub fn marks_at(doc: &Document, frame: &TextFrame, offset: usize) -> TextMarks {
    let mut found = TextMarks::default();
    let mut bookmark_start = 0;
    for (index, mark) in doc.marks.iter().enumerate() {
        let Some((zone, start, end)) = mark.text_range() else {
            continue;
        };
        let Ok(index) = u32::try_from(index) else {
            break;
        };
        if zone != frame.zone_id {
            continue;
        }
        match mark.kind {
            MarkKind::Bookmark if start <= offset && (found.bookmark.is_none() || start > bookmark_start) => {
                found.bookmark = Some(index);
                bookmark_start = start;
            }
            MarkKind::Url { .. } | MarkKind::DocumentLink { .. }
                if found.link.is_none() && (start..end).contains(&offset) =>
            {
                found.link = Some(index);
            }
            _ => {}
        }
    }
    found
}

/// Byte positions of `frame` where a link starts or ends or a bookmark starts, ascending:
/// text has to be cut there so each piece lies under one set of marks.
#[must_use]
pub fn mark_edges(doc: &Document, frame: &TextFrame) -> Vec<usize> {
    let mut edges: Vec<usize> = doc
        .text_marks(frame.zone_id)
        .flat_map(|mark| {
            let (_, start, end) = mark.text_range().unwrap_or_default();
            match mark.kind {
                MarkKind::Bookmark => vec![start],
                _ => vec![start, end],
            }
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    edges
}
