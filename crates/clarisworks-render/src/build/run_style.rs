//! The text style of a character run and of a byte of a text frame.

#[path = "missing_font.rs"]
mod missing_font;

use super::hooks;
use super::run_font::run_font_name;
use crate::fonts::{width_for_font_name, MacFont};
use crate::links::marks_at;
use crate::style::TextStyle;
use clarisworks::{CharRun, Document, TextFrame};

/// Text size when a run stores 0.
const DEFAULT_SIZE: f32 = 12.0;

/// The style of the run covering byte `offset` (the last run starting at or before it),
/// with the link and bookmark over that byte.
pub(super) fn style_at(doc: &Document, frame: &TextFrame, offset: usize) -> TextStyle {
    let style = frame
        .runs
        .iter()
        .take_while(|run| run.start as usize <= offset)
        .last()
        .map_or_else(TextStyle::default, |run| run_style(doc, run));
    let marks = marks_at(doc, frame, offset);
    TextStyle {
        link: marks.link,
        bookmark: marks.bookmark,
        ..style
    }
}

/// Face bits, size, family and colour of one character run.
#[must_use]
pub fn run_style(doc: &Document, run: &CharRun) -> TextStyle {
    let size = if run.size == 0 {
        DEFAULT_SIZE
    } else {
        f32::from(run.size)
    };
    let (rise, scale) = script_shift(run.face.0);
    let name = run_font_name(doc, run);
    let stand_in = name.as_deref().and_then(|n| missing_font::stand_in(doc, n));
    TextStyle {
        family: stand_in.map_or_else(
            || hooks::font_family(doc, run),
            |_| crate::style::FontFamily::Sans,
        ),
        bold: run.face.bold(),
        italic: run.face.italic(),
        underline: run.underline(),
        strike_through: run.strike_through(),
        double_underline: run.double_underline(),
        outline: run.face.outline(),
        shadow: run.face.shadow(),
        letter_spacing: letter_spacing(run.face),
        // QuickDraw draws whole point sizes and moves the pen by whole points.
        size: (size * scale).round().max(1.0),
        color: hooks::run_color(doc, run),
        width: run_width(doc, run),
        mac_font: name.as_deref().and_then(MacFont::from_name).or(stand_in),
        rise: (size * rise).round(),
        link: None,
        bookmark: None,
    }
}

/// The baseline shift (fraction of the size, up positive) and size scale of the face's
/// script bits (libmwaw `ClarisWksStyleManager::readFontAndPos`: 0x100 up 20 %, 0x200 down 20 %
/// at full size; 0x400 up 33 %, 0x800 down 33 % at 58 %; a later bit wins).
fn script_shift(face: u16) -> (f32, f32) {
    if face & 0x800 != 0 {
        (-0.33, 0.58)
    } else if face & 0x400 != 0 {
        (0.33, 0.58)
    } else if face & 0x200 != 0 {
        (-0.2, 1.0)
    } else if face & 0x100 != 0 {
        (0.2, 1.0)
    } else {
        (0.0, 1.0)
    }
}

/// Points between letters for the condense (-1) and extend (+1) face bits (libmwaw
/// `readFontAndPos`: letter spacing -1 / +1); both set cancel out.
fn letter_spacing(face: clarisworks::Face) -> f32 {
    f32::from(i8::from(face.extended()) - i8::from(face.condensed()))
}

/// Horizontal glyph scale for the run's font name (narrow designs; 1 otherwise).
fn run_width(doc: &Document, run: &CharRun) -> f32 {
    run_font_name(doc, run).map_or(1.0, |name| width_for_font_name(&name))
}
