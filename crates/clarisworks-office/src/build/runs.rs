//! The renderer's styled paragraphs as Word paragraphs: text runs keep their style, page
//! fields become Word fields, footnote marks become note references, and inline graphics
//! become pictures in the line (a picture as it is, anything else drawn as one picture).

use super::raster::{picture_of, raster_picture};
use super::spread::{exact_line_height, run_spacing};
use crate::docx::model::{FieldKind, Para, Picture, Piece};
use clarisworks_render::internals::inline_object::{InlineObject, OBJECT_CHARACTER};
use clarisworks_render::internals::layout::{lay_out_block, TextMeasure};
use clarisworks_render::internals::run_field::RunField;
use clarisworks_render::model::{Rect, RenderItem};
use clarisworks_render::style::{Paragraph, TextStyle};
use std::collections::HashMap;

/// Converts paragraphs with their context: the fonts for inline text boxes and the footnote
/// id of each note mark number.
pub struct RunConverter<'a> {
    /// Measures the text of inline graphics' text boxes.
    pub measure: &'a dyn TextMeasure,
    /// Footnote id (from 1) of each note mark number.
    pub notes: HashMap<usize, usize>,
}

impl RunConverter<'_> {
    /// `paragraph` as a Word paragraph (breaks, ruler and runs; sections are the caller's).
    #[must_use]
    pub fn paragraph(&self, paragraph: &Paragraph) -> Para {
        let mut runs = Vec::new();
        for run in &paragraph.runs {
            if let Some(object) = &run.inline {
                if let Some(picture) = self.inline_picture(object) {
                    runs.push(Piece::Picture(picture));
                }
                continue;
            }
            let style = run.style;
            match run.field {
                Some(RunField::PageNumber | RunField::SectionPage { .. }) => {
                    runs.push(Piece::Field(FieldKind::Page, style));
                }
                Some(RunField::PageCount) => runs.push(Piece::Field(FieldKind::Pages, style)),
                Some(RunField::NoteAnchor { number }) if self.notes.contains_key(&number) => {
                    runs.push(Piece::NoteRef(self.notes[&number], style));
                }
                _ => {
                    let text: String = run.text.chars().filter(|&c| c != OBJECT_CHARACTER).collect();
                    if !text.is_empty() {
                        let spread = TextStyle {
                            letter_spacing: run_spacing(&text, &style, self.measure),
                            ..style
                        };
                        runs.push(Piece::Text(text, spread));
                    }
                }
            }
        }
        let mut format = paragraph.format.clone();
        if let Some(height) = exact_line_height(paragraph, self.measure) {
            format.line_height = Some(height);
        }
        Para {
            format,
            runs,
            page_break_before: paragraph.page_break_before,
            column_break_before: paragraph.column_break_before,
            mark: Some(paragraph.mark_style.unwrap_or(paragraph.empty_style)),
            anchored: Vec::new(),
        }
    }

    /// An inline graphic as one picture: its only picture as it is, else everything it
    /// draws (shapes, pictures, text boxes laid out here) as one PNG.
    fn inline_picture(&self, object: &InlineObject) -> Option<Picture> {
        let (width, height) = (object.width, object.height);
        if let ([RenderItem::Image(image)], []) = (object.items.as_slice(), object.text_boxes.as_slice()) {
            let fills = image.rotation.is_none() && !image.mirrored;
            if fills && image.rect.x.abs() < 0.5 && image.rect.y.abs() < 0.5 {
                return picture_of(&image.image, width, height);
            }
        }
        let mut items = object.items.clone();
        for text_box in &object.text_boxes {
            let block = lay_out_block(text_box.rect, &text_box.paragraphs, self.measure);
            items.push(RenderItem::TextBlock(block));
        }
        let rect = Rect {
            x: 0.0,
            y: 0.0,
            width,
            height,
        };
        raster_picture(&items, rect)
    }
}

#[cfg(test)]
#[path = "runs_test.rs"]
mod tests;
