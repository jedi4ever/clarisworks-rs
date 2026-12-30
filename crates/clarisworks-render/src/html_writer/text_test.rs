use super::*;
use crate::model::TextLine;
use crate::style::TextStyle;

fn segment(text: &str, style: TextStyle) -> TextSegment {
    TextSegment {
        x: 72.0,
        // No laid-out width: no spread, so the strings below show only what they test.
        width: 0.0,
        text: text.into(),
        style,
        inline: None,
        field: None,
    }
}

#[test]
fn places_a_segment_by_its_baseline() {
    let mut out = String::new();
    write_segment(&mut out, &segment("Hello", TextStyle::default()), 84.5);
    assert_eq!(
        out,
        "<span class=\"t serif\" style=\"left:72pt;top:72.5pt;font-size:12pt\">Hello</span>"
    );
}

#[test]
fn a_raised_segment_sits_above_its_baseline() {
    let mut out = String::new();
    let style = TextStyle {
        size: 7.0,
        rise: 4.0,
        ..TextStyle::default()
    };
    write_segment(&mut out, &segment("2", style), 84.0);
    assert!(out.contains("top:73pt;font-size:7pt"), "{out}");
}

#[test]
fn writes_face_colour_and_decorations() {
    let style = TextStyle {
        family: FontFamily::Sans,
        bold: true,
        italic: true,
        underline: true,
        strike_through: true,
        size: 18.0,
        color: Rgb {
            red: 255,
            green: 0,
            blue: 16,
        },
        width: 0.82,
        mac_font: None,
        ..TextStyle::default()
    };
    let mut out = String::new();
    write_segment(&mut out, &segment("x", style), 100.0);
    assert!(out.contains("transform:scaleX(0.82)"), "{out}");
    assert!(out.starts_with("<span class=\"t sans b i\""), "{out}");
    assert!(out.contains("top:82pt;font-size:18pt;color:#ff0010"), "{out}");
    assert!(out.contains("text-decoration:underline line-through"), "{out}");
    // The PDF's bars: 0.05 em thick, the underline's top 0.12 em below the baseline.
    assert!(
        out.contains("text-decoration-thickness:0.9pt;text-underline-offset:2.16pt"),
        "{out}"
    );
}

#[test]
fn escapes_text_and_skips_empty_segments() {
    let mut out = String::new();
    write_segment(
        &mut out,
        &segment("<img src=x onerror=alert(1)>", TextStyle::default()),
        20.0,
    );
    assert!(out.contains("&lt;img src=x onerror=alert(1)&gt;"), "{out}");
    assert!(!out.contains("<img"));
    let mut empty = String::new();
    write_segment(&mut empty, &segment("\u{0}", TextStyle::default()), 20.0);
    assert_eq!(empty, "");
}

#[test]
fn survives_nonsense_sizes_and_positions() {
    let style = TextStyle {
        size: f32::NAN,
        ..TextStyle::default()
    };
    let mut out = String::new();
    let mut odd = segment("a", style);
    odd.x = f32::INFINITY;
    write_segment(&mut out, &odd, f32::NEG_INFINITY);
    assert!(out.contains("left:0pt;top:0pt;font-size:12pt"), "{out}");
}

#[test]
fn writes_every_line_of_a_block() {
    let line = |baseline: f32, text: &str| TextLine {
        baseline,
        segments: vec![segment(text, TextStyle::default())],
    };
    let block = TextBlock {
        lines: vec![line(20.0, "one"), line(34.0, "two")],
        ..TextBlock::default()
    };
    let mut out = String::new();
    write_text_block(&mut out, &block, "tb");
    assert!(out.starts_with("<div class=\"tb\">") && out.ends_with("</div>"));
    assert_eq!(out.matches("<span").count(), 2);
    assert!(out.contains("top:22pt") && out.contains(">two<"), "{out}");
}

#[test]
fn writes_double_underlines_letter_spacing_and_hollow_letters() {
    let style = TextStyle {
        underline: true,
        double_underline: true,
        letter_spacing: -1.0,
        ..TextStyle::default()
    };
    let mut out = String::new();
    write_segment(&mut out, &segment("Tight", style), 84.0);
    assert!(
        out.contains(";text-decoration:underline;text-decoration-style:double"),
        "{out}"
    );
    assert!(out.contains(";letter-spacing:-1pt"), "{out}");
    let shadowed = TextStyle {
        shadow: true,
        ..TextStyle::default()
    };
    let mut out = String::new();
    write_segment(&mut out, &segment("Shade", shadowed), 84.0);
    assert!(
        out.contains(";-webkit-text-stroke:0.48pt #000000;color:#ffffff"),
        "{out}"
    );
    assert!(out.contains(";text-shadow:1pt 1pt #000000"), "{out}");
}

#[test]
fn letter_spacing_spreads_the_glyphs_to_the_laid_out_width_as_in_the_pdf() {
    let fonts = crate::text_spread::shared_fonts().expect("fonts");
    let style = TextStyle {
        width: 0.5,
        ..TextStyle::default()
    };
    let natural: f32 = "ab"
        .chars()
        .map(|c| fonts.face(&style).char_advance(c) * 6.0)
        .sum();
    let mut wide = segment("ab", style);
    // Two points more than the squeezed glyphs: one per glyph as drawn, two before the squeeze.
    wide.width = natural + 2.0;
    let mut out = String::new();
    write_segment(&mut out, &wide, 100.0);
    assert!(out.contains(";letter-spacing:2pt"), "{out}");
}
