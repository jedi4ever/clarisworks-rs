//! The text a QuickDraw picture draws, as text (ADR 0068): the PICT's text opcodes
//! (`clarisworks::pict_text`) become a text block over the picture, and the picture's pixels
//! are drawn without them. The raster decoder can only draw such text with a built-in
//! bitmap face, so its words were not text at all (public `Family and Friends List`, whose
//! notes layout is a picture of text: words 0 of 121 found against AppleWorks's print).
//! A run that continues the line starts where the previous one ended in our font, as the
//! `LaserWriter` draws it.

use super::shapes::{bounds_rect, object_rotation};
use crate::fonts::{family_for_font_name, width_for_font_name, MacFont};
use crate::layout::TextMeasure;
use crate::model::{Rect, RenderItem, RgbaImage, TextBlock, TextLine, TextSegment};
use crate::pict::decode_pict;
use crate::style::{Rgb, TextStyle};
use clarisworks::{
    pict_text, Document, Encoding, ObjectKind, PictText, PictTextRun, Picture, PictureFormat, PlacedObject,
};

/// The text of a picture drawn by a placed picture object (not mirrored), when it has any.
#[must_use]
pub fn placed_picture_text<'a>(doc: &'a Document, placed: &PlacedObject) -> Option<(&'a Picture, PictText)> {
    let ObjectKind::Picture { data_offset } = placed.object.kind else {
        return None;
    };
    let picture = doc.pictures.iter().find(|p| Some(p.offset) == data_offset)?;
    if picture.format != PictureFormat::Pict || picture.quicktime.is_some() || placed.object.is_mirrored() {
        return None;
    }
    Some((picture, pict_text(&picture.data)?))
}

/// The picture's pixels without its text.
#[must_use]
pub fn pixels_without_text(text: &PictText) -> Option<RgbaImage> {
    decode_pict(&text.without_text)
}

/// The text of a placed picture as a block over it.
#[must_use]
pub fn picture_text_item(
    doc: &Document,
    placed: &PlacedObject,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Option<RenderItem> {
    let (picture, text) = placed_picture_text(doc, placed)?;
    let mut block = text_block(picture, &text, bounds_rect(placed), encoding, measure)?;
    block.rotation = object_rotation(placed);
    Some(RenderItem::TextBlock(block))
}

/// The runs placed in `rect`, the picture's frame scaled to it; runs on one baseline share
/// a line.
fn text_block(
    picture: &Picture,
    text: &PictText,
    rect: Rect,
    encoding: Encoding,
    measure: &dyn TextMeasure,
) -> Option<TextBlock> {
    let frame = picture.frame;
    let (width, height) = (picture.width(), picture.height());
    if width <= 0 || height <= 0 {
        return None;
    }
    let sx = rect.width / f32::from(i16::try_from(width).ok()?);
    let sy = rect.height / f32::from(i16::try_from(height).ok()?);
    let mut lines: Vec<TextLine> = Vec::new();
    for run in &text.runs {
        let style = run_style(run, sy);
        let string = encoding.decode(&run.text);
        let advance: f32 = string.chars().map(|c| measure.advance(&style, c)).sum();
        let baseline = rect.y + (run.v - f32::from(frame.top)) * sy;
        let previous_end = lines
            .last()
            .and_then(|l| l.segments.last())
            .map(|s| s.x + s.width);
        let x = match previous_end {
            Some(end) if run.continues => end,
            _ => rect.x + (run.h - f32::from(frame.left)) * sx,
        };
        let segment = TextSegment {
            x,
            width: advance,
            text: string,
            style,
            inline: None,
            field: None,
        };
        match lines.last_mut() {
            Some(line) if (line.baseline - baseline).abs() < 0.01 => line.segments.push(segment),
            _ => lines.push(TextLine {
                baseline,
                segments: vec![segment],
            }),
        }
    }
    Some(TextBlock {
        rect,
        lines,
        rotation: None,
    })
}

/// The run's font, face, size (scaled with the picture) and colour.
fn run_style(run: &PictTextRun, scale: f32) -> TextStyle {
    let name = run.font_name.clone().or_else(|| {
        u16::try_from(run.font_id)
            .ok()
            .and_then(crate::fonts::classic_font_name)
            .map(str::to_owned)
    });
    let size = if run.size == 0 { 12.0 } else { f32::from(run.size) };
    let channel = |value: u16| u8::try_from(value >> 8).unwrap_or(u8::MAX);
    let face = run.face;
    TextStyle {
        family: name
            .as_deref()
            .map_or(TextStyle::default().family, family_for_font_name),
        bold: face & 1 != 0,
        italic: face & 2 != 0,
        underline: face & 4 != 0,
        outline: face & 8 != 0,
        shadow: face & 16 != 0,
        size: (size * scale).max(1.0),
        color: Rgb {
            red: channel(run.color[0]),
            green: channel(run.color[1]),
            blue: channel(run.color[2]),
        },
        width: name.as_deref().map_or(1.0, width_for_font_name),
        mac_font: name.as_deref().and_then(MacFont::from_name),
        ..TextStyle::default()
    }
}
