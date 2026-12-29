//! Paragraph pieces as inline Markdown: bold `**`, italic `*`, strike-through `~~`,
//! underline `<u>` (opt-in), footnote references `[^n]`, pictures, hard line breaks.
//!
//! Runs that differ only in size (or in faces Markdown cannot show) merge, and no empty
//! marker pair is ever written; where markers go is `markers.rs`.

use super::links::{end_link, start_link, MarkdownLinks};
use super::markers::{Line, Marker};
use super::paragraphs::{Face, Inline};
use std::collections::HashMap;

/// Footnote numbers in citation order.
#[derive(Debug, Default)]
pub struct NoteNumbers {
    numbers: HashMap<u16, usize>,
    /// Zones in number order.
    pub cited: Vec<u16>,
}

impl NoteNumbers {
    /// The number of the note in `zone_id`, numbering it on first citation.
    pub fn number(&mut self, zone_id: u16) -> usize {
        let next = self.cited.len() + 1;
        *self.numbers.entry(zone_id).or_insert_with(|| {
            self.cited.push(zone_id);
            next
        })
    }
}

/// What rendering needs besides the pieces.
pub struct InlineContext<'a> {
    /// Underline as `<u>` (otherwise underline is not shown).
    pub html_underline: bool,
    /// Zones of footnote frames that have text (other anchors show nothing).
    pub note_zones: &'a [u16],
    /// Footnote numbers handed out so far.
    pub notes: &'a mut NoteNumbers,
    /// The Markdown for picture `index` of `Document::pictures` (`None`: nothing).
    pub picture: &'a mut dyn FnMut(usize) -> Option<String>,
    /// Link targets (`None`: links are written as plain text).
    pub links: Option<MarkdownLinks<'a>>,
}

fn markers(face: Face, html_underline: bool) -> Vec<Marker> {
    let flags = [
        (face.bold, Marker::Bold),
        (face.italic, Marker::Italic),
        (face.strike, Marker::Strike),
        (face.underline && html_underline, Marker::Underline),
    ];
    flags.iter().filter(|(on, _)| *on).map(|(_, m)| *m).collect()
}

/// The pieces as one paragraph of inline Markdown (lines joined by hard breaks `\`).
#[must_use]
pub fn render_inlines(inlines: &[Inline], context: &mut InlineContext) -> String {
    let mut line = Line::new();
    let mut open_link = None;
    for inline in inlines {
        match inline {
            Inline::Text { text, face, .. } => {
                let wanted = markers(*face, context.html_underline);
                for (index, part) in text.split(['\n', '\r']).enumerate() {
                    if index > 0 {
                        hard_break(&mut line);
                    }
                    line.text(part, &wanted);
                }
            }
            Inline::LineBreak => hard_break(&mut line),
            Inline::NoteRef(zone) if context.note_zones.contains(zone) => {
                let number = context.notes.number(*zone);
                line.markup(&format!("[^{number}]"));
            }
            Inline::NoteRef(_) => {}
            Inline::Pictures(pictures) => {
                for &index in pictures {
                    if let Some(markdown) = (context.picture)(index) {
                        line.markup(&markdown);
                    }
                }
            }
            Inline::LinkStart(mark) => start_link(&mut line, context.links.as_ref(), *mark, &mut open_link),
            Inline::LinkEnd => end_link(&mut line, &mut open_link),
            Inline::Bookmark(mark) => {
                if let Some(anchor) = context.links.and_then(|l| l.anchor(*mark)) {
                    line.markup(&anchor);
                }
            }
        }
    }
    end_link(&mut line, &mut open_link);
    line.close_all();
    let mut out = line.out;
    while out.ends_with("\\\n") {
        out.truncate(out.len() - 2);
    }
    out
}

/// Ends the line with a hard break (only after visible text: a blank line would end the
/// paragraph).
fn hard_break(line: &mut Line) {
    if line.at_line_start {
        return;
    }
    line.close_all();
    line.out.push_str("\\\n");
    line.at_line_start = true;
}

#[cfg(test)]
#[path = "inline_test.rs"]
mod tests;
