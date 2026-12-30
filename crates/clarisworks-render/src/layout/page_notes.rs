//! Footnotes at the bottom of the page of their mark: each page keeps the lines of the notes
//! whose marks landed on it, under a short rule, and the body above gives up their height.
//! A note longer than the room left continues at the bottom of the next page.

use super::line_break::{break_paragraph, BrokenLine};
use super::place::to_text_line;
use super::TextMeasure;
use crate::model::{Rect, RenderItem, ShapeGeometry, ShapeItem, TextBlock, TextLine};
use crate::run_field::RunField;
use crate::style::{Paragraph, Rgb};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Space the separator rule takes above a page's notes.
pub const SEPARATOR_SPACE: f32 = 9.0;
/// The rule's length as a share of the notes' width.
const SEPARATOR_SHARE: f32 = 1.0 / 3.0;

/// The notes still to place and the lines each page holds.
pub struct PageNotes<'a> {
    notes: HashMap<usize, Vec<Paragraph>>,
    placed: HashSet<usize>,
    pages: BTreeMap<usize, Vec<BrokenLine>>,
    width: f32,
    /// Room for notes on a page they continue on.
    page_height: f32,
    measure: &'a dyn TextMeasure,
}

impl<'a> PageNotes<'a> {
    /// Notes by mark number, laid out as wide as `area`, whose height bounds the notes of
    /// one page.
    #[must_use]
    pub fn new(notes: Vec<(usize, Vec<Paragraph>)>, area: Rect, measure: &'a dyn TextMeasure) -> Self {
        PageNotes {
            notes: notes.into_iter().collect(),
            placed: HashSet::new(),
            pages: BTreeMap::new(),
            width: area.width,
            page_height: area.height,
            measure,
        }
    }

    /// Height the notes on `page` take, the separator included (0 without notes).
    #[must_use]
    pub fn height(&self, page: usize) -> f32 {
        self.pages.get(&page).map_or(0.0, |lines| stack_height(lines))
    }

    /// The pages holding notes.
    #[must_use]
    pub fn pages(&self) -> Vec<usize> {
        self.pages.keys().copied().collect()
    }

    /// Extra height `page` needs when the notes of `marks` (not placed yet) join it.
    #[must_use]
    pub fn extra(&self, page: usize, marks: &[usize]) -> f32 {
        let lines = self.lines_of(marks);
        if lines.is_empty() {
            return 0.0;
        }
        let mut all = self.pages.get(&page).cloned().unwrap_or_default();
        let before = self.height(page);
        all.extend(lines);
        stack_height(&all) - before
    }

    /// Puts the notes of `marks` on `page`, which has `room` points for notes below the
    /// mark's line; lines past the room continue on the next pages.
    pub fn add(&mut self, page: usize, marks: &[usize], room: f32) {
        let lines = self.lines_of(marks);
        self.placed.extend(marks.iter().copied());
        if lines.is_empty() {
            return;
        }
        self.pages.entry(page).or_default().extend(lines);
        let (mut page, mut room) = (page, room);
        loop {
            let held = self.pages.entry(page).or_default();
            let mut carried = Vec::new();
            while held.len() > 1 && stack_height(held) > room {
                if let Some(line) = held.pop() {
                    carried.insert(0, line);
                }
            }
            if carried.is_empty() {
                break;
            }
            page += 1;
            room = self.page_height;
            let next = self.pages.entry(page).or_default();
            carried.append(next);
            *next = carried;
        }
    }

    /// The separator and the note lines of every page, with their bottom at `area`'s.
    #[must_use]
    pub fn items(&self, area: Rect) -> Vec<(usize, RenderItem)> {
        let mut items = Vec::new();
        for (&page, lines) in &self.pages {
            let top = area.bottom() - stack_height(lines);
            let rule_y = top + SEPARATOR_SPACE / 2.0;
            items.push((page, RenderItem::Shape(separator(area.x, rule_y, area.width))));
            let mut y = top + SEPARATOR_SPACE;
            let mut placed: Vec<TextLine> = Vec::new();
            for line in lines {
                placed.push(to_text_line(line, area.x, y));
                y += line.height();
            }
            let rect = Rect {
                y: top,
                height: area.bottom() - top,
                ..area
            };
            items.push((
                page,
                RenderItem::TextBlock(TextBlock {
                    rect,
                    lines: placed,
                    rotation: None,
                }),
            ));
        }
        items
    }

    fn lines_of(&self, marks: &[usize]) -> Vec<BrokenLine> {
        marks
            .iter()
            .filter(|number| !self.placed.contains(number))
            .filter_map(|number| self.notes.get(number))
            .flatten()
            .flat_map(|paragraph| break_paragraph(paragraph, self.width, self.measure))
            .collect()
    }
}

/// The footnote numbers marked on a line.
#[must_use]
pub fn note_marks(line: &BrokenLine) -> Vec<usize> {
    line.segments
        .iter()
        .filter_map(|segment| match segment.field {
            Some(RunField::NoteAnchor { number }) => Some(number),
            _ => None,
        })
        .collect()
}

fn stack_height(lines: &[BrokenLine]) -> f32 {
    if lines.is_empty() {
        return 0.0;
    }
    SEPARATOR_SPACE + lines.iter().map(BrokenLine::height).sum::<f32>()
}

fn separator(x: f32, y: f32, width: f32) -> ShapeItem {
    ShapeItem {
        geometry: ShapeGeometry::Line {
            from: (x, y),
            to: (x + width * SEPARATOR_SHARE, y),
        },
        fill: None,
        stroke: Some(Rgb::BLACK),
        stroke_width: 0.5,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    }
}

#[cfg(test)]
#[path = "page_notes_test.rs"]
mod tests;
