//! Footnote definitions: `[^n]: text`, further paragraphs indented by four spaces, in
//! citation order; notes no anchor cites follow as plain paragraphs (a definition nobody
//! references would not show).

use super::blocks::render_paragraphs;
use super::inline::InlineContext;
use super::paragraphs::MdParagraph;

/// Definitions for the cited notes; `notes(zone)` gives a note frame's paragraphs.
#[must_use]
pub fn definitions(context: &mut InlineContext, notes: &dyn Fn(u16) -> Vec<MdParagraph>) -> Vec<String> {
    let mut out = Vec::new();
    let mut written = 0;
    // Notes may cite notes, which numbers them as they are written.
    while written < context.notes.cited.len() {
        let zone = context.notes.cited[written];
        written += 1;
        let blocks = render_paragraphs(&notes(zone), None, context);
        out.push(definition(written, &blocks));
    }
    out
}

/// One `[^n]:` definition from rendered blocks.
#[must_use]
pub fn definition(number: usize, blocks: &[String]) -> String {
    let mut lines = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            lines.push(String::new());
        }
        for (line_index, line) in block.split('\n').enumerate() {
            if index == 0 && line_index == 0 {
                lines.push(format!("[^{number}]: {line}"));
            } else {
                lines.push(format!("    {line}"));
            }
        }
    }
    if lines.is_empty() {
        lines.push(format!("[^{number}]:"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::definition;

    #[test]
    fn indents_later_lines_and_paragraphs() {
        let blocks = ["First\\\nline".to_string(), "Second.".to_string()];
        assert_eq!(definition(2, &blocks), "[^2]: First\\\n    line\n\n    Second.");
    }
}
