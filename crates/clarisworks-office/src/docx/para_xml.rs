//! Paragraphs: `w:pPr` from the renderer's [`ParagraphFormat`] (alignment, indents, spacing,
//! line height, tab stops), then the anchored objects and the runs.
//!
//! ClarisWorks and Word agree on the ruler's meaning: indents from the column's edges, the
//! first line relative to the left indent (negative: hanging), tab stops from the column's
//! left edge. A line height in points becomes an exact line rule; a multiple of the natural
//! line height becomes Word's "auto" multiple (240 = single).

use super::context::PartContext;
use super::drawing_xml::{anchored, inline_picture};
use super::model::{Para, Piece};
use super::run_xml::{field_run, note_reference, run_properties, text_runs};
use crate::units::twips;
use crate::xml::Xml;
use clarisworks_render::style::{Alignment, ParagraphFormat, TabAlignment};

/// Writes one paragraph; `section` is the `w:sectPr` of a section this paragraph ends.
pub fn paragraph(xml: &mut Xml, para: &Para, context: &mut PartContext, section: Option<&str>) {
    xml.open("w:p", &[]);
    paragraph_properties(xml, para, section);
    if para.column_break_before {
        xml.open("w:r", &[])
            .empty("w:br", &[("w:type", "column")])
            .close();
    }
    for object in &para.anchored {
        anchored(xml, object, context);
    }
    for piece in &para.runs {
        match piece {
            Piece::Text(text, style) => text_runs(xml, text, style),
            Piece::Field(kind, style) => field_run(xml, *kind, style),
            Piece::NoteRef(id, style) => note_reference(xml, *id, style),
            Piece::Picture(picture) => inline_picture(xml, picture, context),
        }
    }
    xml.close();
}

fn paragraph_properties(xml: &mut Xml, para: &Para, section: Option<&str>) {
    xml.open("w:pPr", &[]);
    if para.page_break_before {
        xml.empty("w:pageBreakBefore", &[]);
    }
    format_properties(xml, &para.format);
    if let Some(mark) = &para.mark {
        run_properties(xml, mark);
    }
    if let Some(section) = section {
        xml.raw(section);
    }
    xml.close();
}

/// Tabs, spacing, indents and alignment, in the order the schema wants them.
pub fn format_properties(xml: &mut Xml, format: &ParagraphFormat) {
    if !format.tabs.is_empty() {
        xml.open("w:tabs", &[]);
        for tab in &format.tabs {
            let kind = match tab.alignment {
                TabAlignment::Left => "left",
                TabAlignment::Center => "center",
                TabAlignment::Right => "right",
                TabAlignment::Decimal => "decimal",
            };
            let position = twips(tab.position);
            let mut attrs = vec![("w:val", kind), ("w:pos", position.as_str())];
            match tab.leader {
                Some('.' | '\u{2026}') => attrs.push(("w:leader", "dot")),
                Some('-') => attrs.push(("w:leader", "hyphen")),
                Some('_') => attrs.push(("w:leader", "underscore")),
                _ => {}
            }
            xml.empty("w:tab", &attrs);
        }
        xml.close();
    }
    let (line, rule) = match format.line_height {
        Some(height) => (twips(height), "exact"),
        None => (
            format!("{}", (format.line_spacing.max(0.1) * 240.0).round()),
            "auto",
        ),
    };
    xml.empty(
        "w:spacing",
        &[
            ("w:before", &twips(format.space_before.max(0.0))),
            ("w:after", &twips(format.space_after.max(0.0))),
            ("w:line", &line),
            ("w:lineRule", rule),
        ],
    );
    let first = format.first_line_indent;
    let (first_key, first_value) = if first < 0.0 {
        ("w:hanging", twips(-first))
    } else {
        ("w:firstLine", twips(first))
    };
    xml.empty(
        "w:ind",
        &[
            ("w:left", &twips(format.left_indent)),
            ("w:right", &twips(format.right_indent)),
            (first_key, &first_value),
        ],
    );
    let alignment = match format.alignment {
        Alignment::Left => "left",
        Alignment::Center => "center",
        Alignment::Right => "right",
        Alignment::Justify => "both",
    };
    xml.empty("w:jc", &[("w:val", alignment)]);
}

#[cfg(test)]
#[path = "para_xml_test.rs"]
mod tests;
