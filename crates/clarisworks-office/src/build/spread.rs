//! Letter spacing that makes a laid-out segment as wide in Word as in our PDF (ADR 0078): the
//! renderer spreads each segment's glyphs to the width layout gave it (whole-point QuickDraw
//! advances, ADR 0040/0049). Word and `OnlyOffice` lay the DOCX out with the same metrics
//! (Times New Roman, Arial and Courier New are metric-compatible with the bundled Liberation
//! faces), so the same share per glyph, as `w:spacing`, ends each line where the PDF's ends.
//! The share is rounded down to Word's twentieth of a point, so a line never grows past its
//! width and wraps.

use clarisworks_render::internals::fonts::FontSet;
use clarisworks_render::internals::layout::TextMeasure;
use clarisworks_render::model::TextSegment;
use clarisworks_render::style::{Paragraph, TextStyle};
use std::sync::OnceLock;

/// The bundled fonts, parsed once.
fn fonts() -> Option<&'static FontSet> {
    static FONTS: OnceLock<Option<FontSet>> = OnceLock::new();
    FONTS.get_or_init(FontSet::bundled).as_ref()
}

/// Points after every glyph of `segment` so its text fills `segment.width` (its own letter
/// spacing when it has no width or the fonts are missing), rounded down to 1/20 point.
#[must_use]
pub fn letter_spacing(segment: &TextSegment) -> f32 {
    let style = &segment.style;
    let Some(fonts) = fonts() else {
        return style.letter_spacing;
    };
    if segment.width <= 0.0 || !segment.width.is_finite() {
        return style.letter_spacing;
    }
    let face = fonts.face(style);
    let (mut natural, mut count) = (0.0, 0u16);
    for ch in segment.text.chars() {
        natural += face.advance(face.glyph(ch).unwrap_or(0));
        count = count.saturating_add(1);
    }
    if count == 0 {
        return style.letter_spacing;
    }
    let share = (segment.width - natural * style.size * style.width) / f32::from(count);
    (share * 20.0).floor() / 20.0
}

/// The letter spacing that makes `text` in `style` as wide in Word as `measure` (our layout's
/// whole-point Mac advances) makes it: for runs Word lays out itself (flowing paragraphs), so
/// its line breaks fall where ours do.
#[must_use]
pub fn run_spacing(text: &str, style: &TextStyle, measure: &dyn TextMeasure) -> f32 {
    // Tabs and breaks take no spacing in Word and have no glyph to spread.
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let width = text.chars().map(|ch| measure.advance(style, ch)).sum();
    letter_spacing(&TextSegment {
        x: 0.0,
        width,
        text,
        style: *style,
        inline: None,
        field: None,
    })
}

/// The exact line height our layout gives `paragraph`'s lines when its ruler says "single"
/// or a multiple of it: the largest run's Mac line height (ascent, descent, leading) times
/// the multiple. Word's own single spacing uses the Windows faces' taller line gap, so without
/// this a page of text runs longer in Word. `None` (Word's own) when the ruler gives points
/// already or an inline picture could be taller than the text.
#[must_use]
pub fn exact_line_height(paragraph: &Paragraph, measure: &dyn TextMeasure) -> Option<f32> {
    if paragraph.format.line_height.is_some() || paragraph.runs.iter().any(|run| run.inline.is_some()) {
        return None;
    }
    let line = |style: &TextStyle| {
        let metrics = measure.metrics(style);
        metrics.ascent + metrics.descent + metrics.leading
    };
    let tallest = paragraph
        .runs
        .iter()
        .map(|run| line(&run.style))
        .fold(0.0, f32::max);
    let tallest = if tallest > 0.0 {
        tallest
    } else {
        line(&paragraph.mark_style.unwrap_or(paragraph.empty_style))
    };
    Some(tallest * paragraph.format.line_spacing.max(0.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(text: &str, width: f32) -> TextSegment {
        TextSegment {
            x: 0.0,
            width,
            text: text.into(),
            style: TextStyle::default(),
            inline: None,
            field: None,
        }
    }

    #[test]
    fn the_spread_fills_the_width_rounded_down() {
        let natural = segment("Hello", 0.0);
        assert!(
            letter_spacing(&natural).abs() < f32::EPSILON,
            "no width: the style's spacing"
        );
        let face = fonts().unwrap().face(&natural.style);
        let width: f32 = "Hello"
            .chars()
            .map(|c| face.advance(face.glyph(c).unwrap()))
            .sum::<f32>()
            * 12.0;
        let spread = letter_spacing(&segment("Hello", width + 1.0));
        assert!(
            (spread - 0.2).abs() < 1e-4,
            "one point over five glyphs: {spread}"
        );
        let spread = letter_spacing(&segment("Hello", width + 0.33));
        assert!(
            (spread - 0.05).abs() < 1e-4,
            "0.066 rounds down to 0.05: {spread}"
        );
        assert!(
            letter_spacing(&segment("Hello", width - 1.0)) < 0.0,
            "narrower: condensed"
        );
    }

    #[test]
    fn a_run_is_spread_to_our_layouts_advances() {
        let fonts = fonts().unwrap();
        let style = TextStyle::default();
        let ours: f32 = "Word".chars().map(|c| fonts.advance(&style, c)).sum();
        let natural = letter_spacing(&segment("Word", ours));
        assert!((run_spacing("Word", &style, fonts) - natural).abs() < 1e-6);
        assert!(run_spacing("", &style, fonts).abs() < f32::EPSILON);
    }

    #[test]
    fn single_spacing_becomes_our_line_height() {
        use clarisworks_render::style::{ParagraphFormat, StyledText};
        let fonts = fonts().unwrap();
        let small = TextStyle::default();
        let big = TextStyle { size: 24.0, ..small };
        let mut paragraph = Paragraph {
            runs: vec![StyledText::plain("a", small), StyledText::plain("B", big)],
            format: ParagraphFormat {
                line_spacing: 1.5,
                ..ParagraphFormat::default()
            },
            ..Paragraph::default()
        };
        let m = fonts.metrics(&big);
        let expected = (m.ascent + m.descent + m.leading) * 1.5;
        assert!((exact_line_height(&paragraph, fonts).unwrap() - expected).abs() < 1e-4);
        paragraph.format.line_height = Some(14.0);
        assert_eq!(
            exact_line_height(&paragraph, fonts),
            None,
            "points stay the ruler's"
        );
    }
}
