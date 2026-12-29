//! Which paragraphs are headings, and of which level.
//!
//! 1. A named style whose name says heading: a word starting with `heading`, `title`,
//!    `titre`, `titel`, `titulo`/`título`, `titolo`, `kop`, `überschrift`, `rubrik`, or
//!    containing `見出し`; `header` counts only with a level digit (`Header 1`), since the
//!    plain `Header` style is the page header. The first number in the name is the level
//!    (clamped to 1–6); without one, title words give level 1 and the others level 2.
//! 2. Optionally, a guess: a short (≤ 80 characters), one-line paragraph whose visible text
//!    is all bold, set at least 2 pt larger than the body text (the size most characters
//!    have), with a letter in it and not ending in `.`, `,` or `;`. Larger sizes get lower
//!    levels. If more than a third of the paragraphs qualify, the document is a flyer or a
//!    form, not structured text, and nothing is guessed.

use super::paragraphs::{Inline, MdParagraph};
use std::collections::HashMap;

const TITLE_WORDS: [&str; 6] = ["title", "titre", "titel", "titulo", "título", "titolo"];
const HEADING_WORDS: [&str; 4] = ["heading", "kop", "überschrift", "rubrik"];
/// Longest paragraph the guess takes for a heading, in characters.
const MAX_HEADING_CHARS: usize = 80;
/// How much larger than the body text a guessed heading must be, in points.
const MIN_SIZE_STEP: f32 = 2.0;

/// The heading level a style name implies.
#[must_use]
pub fn level_from_style_name(name: &str) -> Option<u8> {
    let lower = name.to_lowercase();
    let digit = lower
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| !part.is_empty())
        .and_then(|part| part.parse::<u32>().ok())
        .map(|n| u8::try_from(n.clamp(1, 6)).unwrap_or(6));
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).collect();
    let starts = |list: &[&str]| words.iter().any(|w| list.iter().any(|k| is_word(w, k)));
    if starts(&TITLE_WORDS) {
        return Some(digit.unwrap_or(1));
    }
    if starts(&HEADING_WORDS) || lower.contains("見出し") {
        return Some(digit.unwrap_or(2));
    }
    let header_with_digit = words.iter().any(|w| is_word(w, "header")) && digit.is_some();
    header_with_digit.then(|| digit.unwrap_or(1))
}

/// `word` is `keyword`, its plural, or `keyword` followed by digits (`Heading2`).
fn is_word(word: &str, keyword: &str) -> bool {
    word.strip_prefix(keyword)
        .is_some_and(|rest| rest == "s" || rest.chars().all(|c| c.is_ascii_digit()))
}

/// Heading sizes guessed for one document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HeadingGuess {
    /// Candidate sizes, largest first; a heading's level is its size's rank.
    sizes: Vec<f32>,
    body_size: f32,
}

impl HeadingGuess {
    /// Looks at every paragraph of the document once.
    #[must_use]
    pub fn new(paragraphs: &[&MdParagraph]) -> HeadingGuess {
        let Some(body_size) = body_size(paragraphs) else {
            return HeadingGuess::default();
        };
        let mut guess = HeadingGuess {
            sizes: Vec::new(),
            body_size,
        };
        let filled = paragraphs.iter().filter(|p| !p.plain().trim().is_empty()).count();
        let mut sizes: Vec<f32> = paragraphs.iter().filter_map(|p| guess.candidate(p)).collect();
        if sizes.len() * 3 > filled {
            return HeadingGuess::default();
        }
        sizes.sort_by(|a, b| b.total_cmp(a));
        sizes.dedup();
        guess.sizes = sizes;
        guess
    }

    /// The guessed level of `paragraph`.
    #[must_use]
    pub fn level(&self, paragraph: &MdParagraph) -> Option<u8> {
        let size = self.candidate(paragraph)?;
        let rank = self.sizes.iter().position(|s| (s - size).abs() < f32::EPSILON)?;
        Some(u8::try_from(rank + 1).unwrap_or(6).min(6))
    }

    /// The size of a paragraph that looks like a heading.
    fn candidate(&self, paragraph: &MdParagraph) -> Option<f32> {
        if self.body_size <= 0.0 || paragraph.inlines.contains(&Inline::LineBreak) {
            return None;
        }
        let text = paragraph.plain();
        let text = text.trim();
        let chars = text.chars().count();
        let ends_like_prose = text.ends_with(['.', ',', ';']);
        if chars == 0
            || chars > MAX_HEADING_CHARS
            || ends_like_prose
            || !text.chars().any(char::is_alphabetic)
        {
            return None;
        }
        let mut size: f32 = 0.0;
        for inline in &paragraph.inlines {
            if let Inline::Text { text, face, size: s } = inline {
                if text.trim().is_empty() {
                    continue;
                }
                if !face.bold {
                    return None;
                }
                size = size.max(rounded(*s));
            }
        }
        (size >= self.body_size + MIN_SIZE_STEP).then_some(size)
    }
}

fn rounded(size: f32) -> f32 {
    (size * 2.0).round() / 2.0
}

/// The size most visible characters have.
fn body_size(paragraphs: &[&MdParagraph]) -> Option<f32> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for inline in paragraphs.iter().flat_map(|p| &p.inlines) {
        if let Inline::Text { text, size, .. } = inline {
            let visible = text.chars().filter(|c| !c.is_whitespace()).count();
            // Sizes are small positive numbers (points), so the cast keeps them.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let key = (rounded(*size) * 2.0) as u32;
            *counts.entry(key).or_default() += visible;
        }
    }
    let (key, _) = counts
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .max_by_key(|(key, n)| (*n, std::cmp::Reverse(*key)))?;
    #[allow(clippy::cast_precision_loss)]
    Some(key as f32 / 2.0)
}

#[cfg(test)]
#[path = "headings_test.rs"]
mod tests;
