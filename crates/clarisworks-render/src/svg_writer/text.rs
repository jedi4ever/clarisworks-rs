//! Text frames: the zone's text wrapped into the frame by an estimated
//! glyph width (half the font size), one font size per frame (its first
//! run). Linked frames (link index > 0, or further frames of the body)
//! continue where the previous frame of the same zone stopped.

use clarisworks::{Document, Encoding, Rect};
use std::collections::HashMap;
use std::fmt::Write;

const DEFAULT_SIZE: f32 = 12.0;
const GLYPH_WIDTH: f32 = 0.5;
const LINE_HEIGHT: f32 = 1.2;

struct ZoneText {
    size: f32,
    paragraphs: Vec<String>,
}

/// Per text zone: its paragraphs and how far linked frames have used them.
pub(crate) struct TextFlow {
    zones: HashMap<u16, ZoneText>,
    /// Remaining lines of a zone after its last drawn frame.
    remaining: HashMap<u16, Vec<String>>,
}

impl TextFlow {
    pub(crate) fn new(doc: &Document, encoding: Encoding) -> TextFlow {
        let zones = doc
            .text_frames
            .iter()
            .map(|frame| {
                let text: String = encoding
                    .decode(&frame.text)
                    .chars()
                    .filter(|&c| c == '\r' || c == '\t' || c == '\u{b}' || !c.is_control())
                    .collect();
                let paragraphs = text
                    .split(['\r', '\u{b}'])
                    .map(|p| p.replace('\t', "    "))
                    .collect();
                let size = frame
                    .runs
                    .first()
                    .map_or(DEFAULT_SIZE, |run| f32::from(run.size.max(4)));
                (frame.zone_id, ZoneText { size, paragraphs })
            })
            .collect();
        TextFlow {
            zones,
            remaining: HashMap::new(),
        }
    }

    /// Draws as much of zone `zone_id` as fits `b`.
    pub(crate) fn draw(&mut self, zone_id: u16, link_index: u16, b: Rect, out: &mut String) {
        let Some(zone) = self.zones.get(&zone_id) else {
            return;
        };
        let size = zone.size;
        let continues = link_index > 0 || zone_id == 1;
        let mut lines = match self.remaining.remove(&zone_id) {
            Some(rest) if continues => rest,
            _ => wrap(&zone.paragraphs, b.width(), size),
        };
        let fit = fitting_lines(b.height(), size).min(lines.len());
        let rest = lines.split_off(fit);
        self.remaining.insert(zone_id, rest);
        if lines.is_empty() {
            return;
        }
        let _ = writeln!(
            out,
            "<text font-family=\"Helvetica, Arial, sans-serif\" font-size=\"{size}\" fill=\"#000000\">"
        );
        for (index, line) in lines.iter().enumerate() {
            let y = b.top + size * (LINE_HEIGHT * index_f32(index) + 1.0);
            let _ = writeln!(
                out,
                "<tspan x=\"{}\" y=\"{y}\">{}</tspan>",
                b.left + 1.0,
                escape(line)
            );
        }
        out.push_str("</text>\n");
    }
}

// Line counts stay small; the float conversions are exact.
#[allow(clippy::cast_precision_loss)]
fn index_f32(index: usize) -> f32 {
    index as f32
}

/// How many lines fit `height`; at least one so tiny frames show something.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn fitting_lines(height: f32, size: f32) -> usize {
    ((height / (size * LINE_HEIGHT)).floor().max(1.0)) as usize
}

/// Greedy word wrap with an estimated glyph width.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn wrap(paragraphs: &[String], width: f32, size: f32) -> Vec<String> {
    let per_line = ((width / (size * GLYPH_WIDTH)).floor().max(1.0)) as usize;
    let mut lines = Vec::new();
    for paragraph in paragraphs {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            let needed = line.chars().count() + usize::from(!line.is_empty()) + word.chars().count();
            if !line.is_empty() && needed > per_line {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words_to_the_estimated_width() {
        let lines = wrap(&["aaa bbb ccc".into(), String::new()], 24.0, 6.0);
        assert_eq!(lines, ["aaa bbb", "ccc", ""]);
        assert_eq!(fitting_lines(1.0, 12.0), 1);
        assert_eq!(escape("a<b&"), "a&lt;b&amp;");
    }
}
