//! List labels at the start of paragraphs whose ruler has one (`Ruler::list`): bullets as
//! stored, numbers counted per level over consecutive list paragraphs of one frame. A
//! paragraph without a label ends the list; a shallower level restarts the deeper ones.
//! Plain text keeps libmwaw's output, which has no labels (`docs/format/styles.md`).

use super::ruler_format::ruler_at;
use crate::style::{Paragraph, StyledText};
use clarisworks::{Document, TextFrame};

/// The item numbers of the list being laid out, one per level.
#[derive(Debug, Default)]
pub struct ListCounter {
    numbers: Vec<u32>,
}

impl ListCounter {
    /// The label of the paragraph starting at byte `start` of `frame`, counting it.
    pub fn next_label(&mut self, doc: &Document, frame: &TextFrame, start: usize) -> Option<String> {
        let Some(list) = ruler_at(&doc.rulers, frame, start).and_then(|ruler| ruler.list) else {
            self.numbers.clear();
            return None;
        };
        let level = usize::from(list.level.max(1));
        self.numbers.resize(level, 0);
        self.numbers[level - 1] += 1;
        Some(list.text(&self.numbers))
    }
}

/// Puts `label` and a space in front of the paragraph, in the style of its first run.
pub fn prepend_label(paragraph: &mut Paragraph, label: &str) {
    let style = paragraph
        .runs
        .first()
        .map_or(paragraph.empty_style, |run| run.style);
    paragraph
        .runs
        .insert(0, StyledText::plain(format!("{label} "), style));
}
