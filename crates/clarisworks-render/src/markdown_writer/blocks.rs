//! Paragraphs as Markdown blocks: headings `#`, list items `-` / `1.`, plain paragraphs.
//!
//! Empty paragraphs (ClarisWorks spacing) write nothing: blocks are separated by one blank
//! line. A run of list items is one block; nested items are indented by their parents'
//! marker widths, as CommonMark needs.

use super::headings::{level_from_style_name, HeadingGuess};
use super::inline::{render_inlines, InlineContext};
use super::lists::{depths, list_item, ListMarker};
use super::paragraphs::{Face, Inline, MdParagraph};

/// One classified paragraph.
enum Kind {
    Heading(u8),
    Item(ListMarker, MdParagraph),
    Plain,
}

fn kind(paragraph: &MdParagraph, guess: Option<&HeadingGuess>) -> Kind {
    let named = paragraph.style_name.as_deref().and_then(level_from_style_name);
    if let Some(level) = named.or_else(|| guess.and_then(|g| g.level(paragraph))) {
        return Kind::Heading(level);
    }
    match list_item(paragraph) {
        Some((marker, rest)) => Kind::Item(marker, rest),
        None => Kind::Plain,
    }
}

/// The blocks of consecutive paragraphs (one text frame).
#[must_use]
pub fn render_paragraphs(
    paragraphs: &[MdParagraph],
    guess: Option<&HeadingGuess>,
    context: &mut InlineContext,
) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut items: Vec<(ListMarker, MdParagraph)> = Vec::new();
    for paragraph in paragraphs {
        if is_blank(paragraph) {
            flush_list(&mut items, &mut blocks, context);
            continue;
        }
        match kind(paragraph, guess) {
            Kind::Item(marker, rest) => items.push((marker, rest)),
            Kind::Heading(level) => {
                flush_list(&mut items, &mut blocks, context);
                blocks.extend(heading(paragraph, level, context));
            }
            Kind::Plain => {
                flush_list(&mut items, &mut blocks, context);
                let text = render_inlines(&paragraph.inlines, context);
                if !text.is_empty() {
                    blocks.push(text);
                }
            }
        }
    }
    flush_list(&mut items, &mut blocks, context);
    blocks
}

fn is_blank(paragraph: &MdParagraph) -> bool {
    paragraph.plain().trim().is_empty()
        && !paragraph
            .inlines
            .iter()
            .any(|i| matches!(i, Inline::Pictures(_) | Inline::NoteRef(_) | Inline::Bookmark(_)))
}

/// `# text` on one line; bold is implied, so it is dropped.
fn heading(paragraph: &MdParagraph, level: u8, context: &mut InlineContext) -> Option<String> {
    let inlines: Vec<Inline> = paragraph
        .inlines
        .iter()
        .map(|inline| match inline {
            Inline::LineBreak => Inline::Text {
                text: " ".into(),
                face: Face::default(),
                size: 0.0,
            },
            Inline::Text { text, face, size } => Inline::Text {
                text: text.clone(),
                face: Face { bold: false, ..*face },
                size: *size,
            },
            other => other.clone(),
        })
        .collect();
    let text = render_inlines(&inlines, context);
    if text.is_empty() {
        return None;
    }
    let text = text.replace("\\#", "#").replace('#', "\\#");
    Some(format!("{} {text}", "#".repeat(usize::from(level))))
}

fn flush_list(
    items: &mut Vec<(ListMarker, MdParagraph)>,
    blocks: &mut Vec<String>,
    context: &mut InlineContext,
) {
    if items.is_empty() {
        return;
    }
    let indents: Vec<f32> = items.iter().map(|(_, p)| p.format.left_indent).collect();
    let mut lines: Vec<String> = Vec::new();
    // Content widths of the items the current one nests in.
    let mut parents: Vec<usize> = Vec::new();
    let mut previous: Option<(usize, ListMarker)> = None;
    for ((marker, paragraph), depth) in items.drain(..).zip(depths(&indents)) {
        parents.truncate(depth);
        let new_list = previous.is_some_and(|(d, m)| d == depth && !m.same_list(marker));
        if new_list && depth == 0 {
            blocks.push(lines.join("\n"));
            lines.clear();
        }
        let prefix = " ".repeat(parents.iter().sum());
        let text = marker.text();
        let rendered = render_inlines(&paragraph.inlines, context);
        let hang = " ".repeat(text.len() + 1);
        for (index, line) in rendered.split('\n').enumerate() {
            lines.push(if index == 0 {
                format!("{prefix}{text} {line}")
            } else {
                format!("{prefix}{hang}{line}")
            });
        }
        parents.push(text.len() + 1);
        previous = Some((depth, marker));
    }
    blocks.push(lines.join("\n"));
}

#[cfg(test)]
#[path = "blocks_test.rs"]
mod tests;
