//! List items: paragraphs that start with a bullet or a number.
//!
//! A list item is a paragraph whose ruler has a list label ([`ruler_list_label`]), or else a
//! paragraph whose text starts with a bullet character (`•`, `◦`, `▪`, `‣`, `·`, `–`,
//! `-`, `*`, `o`-like circles `○` `●`, squares `■` `□`, `➢`, `✓`, `❖`) or with 1–9 digits and
//! `.` or `)`, followed by a space or tab and some text. The marker and the white space
//! after it are removed; bullets become `-`, numbers keep their value and delimiter. The
//! nesting depth comes from the ruler's left indent, ranked inside each run of items.

use super::paragraphs::{Inline, MdParagraph};

const BULLETS: [char; 16] = [
    '•', '◦', '▪', '▫', '‣', '∙', '·', '–', '—', '-', '*', '○', '●', '■', '□', '➢',
];
const MORE_BULLETS: [char; 2] = ['✓', '❖'];
const MAX_DIGITS: usize = 9;

/// How a list item is marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListMarker {
    /// An unordered item (`-`).
    Bullet,
    /// A number and its delimiter (`.` or `)`).
    Ordered {
        /// The item's number.
        number: u32,
        /// The delimiter after the number.
        delimiter: char,
    },
}

impl ListMarker {
    /// The Markdown marker.
    #[must_use]
    pub fn text(self) -> String {
        match self {
            ListMarker::Bullet => "-".into(),
            ListMarker::Ordered { number, delimiter } => format!("{number}{delimiter}"),
        }
    }

    /// Whether an item with `other` continues the same Markdown list.
    #[must_use]
    pub fn same_list(self, other: ListMarker) -> bool {
        match (self, other) {
            (ListMarker::Bullet, ListMarker::Bullet) => true,
            (ListMarker::Ordered { delimiter: a, .. }, ListMarker::Ordered { delimiter: b, .. }) => a == b,
            _ => false,
        }
    }
}

/// The list label the paragraph's ruler gives (ClarisWorks 4–6 bullet and number styles,
/// `Ruler::list`): bullets, diamonds, checkboxes and leaders are `-` items; numbered styles
/// (numbers, letters, Roman, Harvard, legal) are `1.` items, which Markdown renders counted.
/// Markdown has no letter or Roman lists, so their labels become numbers.
#[must_use]
pub fn ruler_list_label(paragraph: &MdParagraph) -> Option<ListMarker> {
    use clarisworks::ListStyle;
    Some(match paragraph.list?.style {
        ListStyle::Diamond | ListStyle::Bullet | ListStyle::Checkbox | ListStyle::Leader => {
            ListMarker::Bullet
        }
        _ => ListMarker::Ordered {
            number: 1,
            delimiter: '.',
        },
    })
}

/// The marker a paragraph's text starts with and the length in bytes of the marker plus
/// the white space after it.
#[must_use]
pub fn detect_marker(text: &str) -> Option<(ListMarker, usize)> {
    let lead = text.len() - text.trim_start().len();
    let rest = &text[lead..];
    let first = rest.chars().next()?;
    let (marker, marker_len) = if BULLETS.contains(&first) || MORE_BULLETS.contains(&first) {
        (ListMarker::Bullet, first.len_utf8())
    } else {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let delimiter = rest[digits..].chars().next()?;
        if !(1..=MAX_DIGITS).contains(&digits) || !matches!(delimiter, '.' | ')') {
            return None;
        }
        let number = rest[..digits].parse().ok()?;
        (ListMarker::Ordered { number, delimiter }, digits + 1)
    };
    let after = &rest[marker_len..];
    let gap = after.len() - after.trim_start_matches([' ', '\t']).len();
    let content = after[gap..].trim();
    (gap > 0 && !content.is_empty()).then_some((marker, lead + marker_len + gap))
}

/// The list item a paragraph is, with the paragraph minus its marker.
#[must_use]
pub fn list_item(paragraph: &MdParagraph) -> Option<(ListMarker, MdParagraph)> {
    if let Some(marker) = ruler_list_label(paragraph) {
        return Some((marker, paragraph.clone()));
    }
    let first_line: String = paragraph.plain().split('\n').next()?.to_string();
    let (marker, strip) = detect_marker(&first_line)?;
    let mut rest = paragraph.clone();
    strip_prefix(&mut rest.inlines, strip);
    Some((marker, rest))
}

/// Removes the first `bytes` bytes of text from the pieces.
fn strip_prefix(inlines: &mut Vec<Inline>, mut bytes: usize) {
    let mut index = 0;
    while bytes > 0 && index < inlines.len() {
        if let Inline::Text { text, .. } = &mut inlines[index] {
            let cut = bytes.min(text.len());
            text.drain(..cut);
            bytes -= cut;
            if text.is_empty() {
                inlines.remove(index);
                continue;
            }
        }
        index += 1;
    }
}

/// Nesting depths for a run of items from their left indents: distinct indents ranked, and
/// never more than one level deeper than the item before.
#[must_use]
pub fn depths(indents: &[f32]) -> Vec<usize> {
    let mut levels: Vec<f32> = indents.to_vec();
    levels.sort_by(f32::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 1.0);
    let mut out: Vec<usize> = Vec::with_capacity(indents.len());
    for indent in indents {
        let rank = levels.iter().take_while(|l| **l < indent - 0.5).count();
        let limit = out.last().map_or(0, |d| d + 1);
        out.push(rank.min(limit));
    }
    out
}

#[cfg(test)]
#[path = "lists_test.rs"]
mod tests;
