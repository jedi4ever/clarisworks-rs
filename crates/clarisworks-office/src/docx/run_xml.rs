//! Runs: character formatting (`w:rPr`) from the renderer's [`TextStyle`], text with tabs and
//! line breaks, page fields and footnote references.
//!
//! Fonts: the DOCX names the metric-compatible standard face our PDF draws with (Times New
//! Roman, Arial, Courier New for the bundled Liberation families, ADR 0078), so Word and
//! `OnlyOffice` lay lines out with the widths our PDF uses. Superscript and subscript keep their
//! exact rise (`w:position`) and size instead of Word's automatic `vertAlign` shrink.

use super::model::FieldKind;
use crate::units::{half_points, hex, twips};
use crate::xml::Xml;
use clarisworks_render::style::{FontFamily, Rgb, TextStyle};

/// The font name a family is written with.
#[must_use]
pub fn font_name(family: FontFamily) -> &'static str {
    match family {
        FontFamily::Serif => "Times New Roman",
        FontFamily::Sans => "Arial",
        FontFamily::Mono => "Courier New",
    }
}

/// Writes `w:rPr` for `style`.
pub fn run_properties(xml: &mut Xml, style: &TextStyle) {
    xml.open("w:rPr", &[]);
    let font = font_name(style.family);
    xml.empty(
        "w:rFonts",
        &[
            ("w:ascii", font),
            ("w:hAnsi", font),
            ("w:cs", font),
            ("w:eastAsia", font),
        ],
    );
    if style.bold {
        xml.empty("w:b", &[]);
    }
    if style.italic {
        xml.empty("w:i", &[]);
    }
    if style.strike_through {
        xml.empty("w:strike", &[]);
    }
    if style.outline {
        xml.empty("w:outline", &[]);
    }
    if style.shadow {
        xml.empty("w:shadow", &[]);
    }
    if style.color != Rgb::BLACK {
        xml.empty("w:color", &[("w:val", &hex(style.color))]);
    }
    if style.letter_spacing.abs() > 0.01 {
        xml.empty("w:spacing", &[("w:val", &twips(style.letter_spacing))]);
    }
    if (style.width - 1.0).abs() > 0.005 {
        let percent = (style.width * 100.0).round().clamp(1.0, 600.0);
        xml.empty("w:w", &[("w:val", &format!("{percent}"))]);
    }
    if style.rise.abs() > 0.01 {
        xml.empty("w:position", &[("w:val", &half_points_signed(style.rise))]);
    }
    let size = half_points(style.size);
    xml.empty("w:sz", &[("w:val", &size)]);
    xml.empty("w:szCs", &[("w:val", &size)]);
    if style.underline {
        let kind = if style.double_underline {
            "double"
        } else {
            "single"
        };
        xml.empty("w:u", &[("w:val", kind)]);
    }
    xml.close();
}

/// Writes runs of `text` in `style`: tabs become `w:tab`, line feeds `w:br`.
pub fn text_runs(xml: &mut Xml, text: &str, style: &TextStyle) {
    xml.open("w:r", &[]);
    run_properties(xml, style);
    let mut chunk = String::new();
    for ch in text.chars() {
        match ch {
            '\t' | '\n' | '\r' => {
                flush(xml, &mut chunk);
                xml.empty(if ch == '\t' { "w:tab" } else { "w:br" }, &[]);
            }
            _ => chunk.push(ch),
        }
    }
    flush(xml, &mut chunk);
    xml.close();
}

/// A page-number or page-count field, showing `1` until Word updates it.
pub fn field_run(xml: &mut Xml, kind: FieldKind, style: &TextStyle) {
    let instruction = match kind {
        FieldKind::Page => " PAGE ",
        FieldKind::Pages => " NUMPAGES ",
    };
    xml.open("w:fldSimple", &[("w:instr", instruction)]);
    xml.open("w:r", &[]);
    run_properties(xml, style);
    xml.text_element("w:t", &[], "1");
    xml.close().close();
}

/// A footnote reference mark (superscript, as Word draws its own).
pub fn note_reference(xml: &mut Xml, id: usize, style: &TextStyle) {
    xml.open("w:r", &[]);
    let mut mark = *style;
    mark.rise = 0.0;
    run_properties(xml, &mark);
    xml.empty("w:footnoteReference", &[("w:id", &id.to_string())]);
    xml.close();
}

fn flush(xml: &mut Xml, chunk: &mut String) {
    if !chunk.is_empty() {
        xml.text_element("w:t", &[("xml:space", "preserve")], chunk);
        chunk.clear();
    }
}

fn half_points_signed(points: f32) -> String {
    let value = (f64::from(points) * 2.0).round();
    // A rise of a few points is far inside i32.
    #[allow(clippy::cast_possible_truncation)]
    let whole = value.clamp(-3000.0, 3000.0) as i32;
    whole.to_string()
}

#[cfg(test)]
#[path = "run_xml_test.rs"]
mod tests;
