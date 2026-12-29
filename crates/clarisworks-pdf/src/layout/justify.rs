//! Justified lines: the slack of a full line is shared by its spaces.
//!
//! Only the spaces after the line's last tab stretch, so tab-aligned columns stay put. Each
//! segment is split after its spaces so every word can start further right.

use super::line_break::BrokenLine;
use super::TextMeasure;
use crate::model::TextSegment;

const EPSILON: f32 = 0.01;

/// Stretches `line` to `available` points (both relative to the line's indent).
pub fn justify(line: &mut BrokenLine, available: f32, measure: &dyn TextMeasure) {
    let slack = available - line.content_width;
    let segments = &line.segments;
    if slack <= EPSILON || segments.is_empty() {
        return;
    }
    let region = (1..segments.len())
        .rev()
        .find(|&i| segments[i].x > segments[i - 1].x + segments[i - 1].width + EPSILON)
        .unwrap_or(0);
    let words: Vec<TextSegment> = segments[region..]
        .iter()
        .flat_map(|s| split_words(s, measure))
        .collect();
    let gaps = gap_count(&words);
    if gaps == 0 {
        return;
    }
    #[allow(clippy::cast_precision_loss)] // a line holds far fewer than 2^24 spaces
    let extra = slack / gaps as f32;
    let mut spaces_before = 0.0;
    let mut stretched = Vec::with_capacity(words.len());
    for mut word in words {
        word.x += extra * spaces_before;
        spaces_before += word.text.chars().filter(|c| *c == ' ').map(|_| 1.0).sum::<f32>();
        stretched.push(word);
    }
    line.segments.truncate(region);
    line.segments.extend(stretched);
    line.content_width = available;
}

/// Spaces that have a word after them.
fn gap_count(words: &[TextSegment]) -> usize {
    let last_content = words.iter().rposition(|w| w.text.chars().any(|c| c != ' '));
    last_content.map_or(0, |last| {
        words[..last]
            .iter()
            .map(|w| w.text.chars().filter(|c| *c == ' ').count())
            .sum()
    })
}

/// Pieces of `segment` that each end after a run of spaces.
fn split_words(segment: &TextSegment, measure: &dyn TextMeasure) -> Vec<TextSegment> {
    if segment.inline.is_some() || segment.field.is_some() {
        return vec![segment.clone()];
    }
    let mut pieces: Vec<TextSegment> = Vec::new();
    let mut x = segment.x;
    let mut after_space = false;
    for c in segment.text.chars() {
        if after_space && c != ' ' || pieces.is_empty() {
            pieces.push(TextSegment {
                x,
                width: 0.0,
                text: String::new(),
                style: segment.style,
                inline: None,
                field: None,
            });
        }
        let advance = measure.advance(&segment.style, c);
        let piece = pieces.last_mut().expect("a piece was just opened");
        piece.text.push(c);
        piece.width += advance;
        x += advance;
        after_space = c == ' ';
    }
    pieces
}
