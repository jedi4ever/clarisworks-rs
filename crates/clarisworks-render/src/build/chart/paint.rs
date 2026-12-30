//! Drawing helpers shared by the chart parts: the chart's place on the page, shapes painted
//! with a stored line and fill style, and single lines of text.

use crate::build::run_style::run_style;
use crate::build::shapes::pdf_rgb;
use crate::layout::TextMeasure;
use crate::model::{
    PatternFill, Rect, RenderItem, ShapeGeometry, ShapeItem, TextBlock, TextLine, TextSegment,
};
use crate::style::{FontFamily, Rgb, TextStyle};
use clarisworks::{Chart, ChartText, Document, Encoding, GraphicStyle};

/// One chart being drawn: its document, decoded fields and top-left corner on the page.
pub struct ChartFrame<'a> {
    /// The document (styles, fonts).
    pub doc: &'a Document,
    /// The chart's fields.
    pub chart: &'a Chart,
    /// The chart's top-left corner in page points.
    pub origin: (f32, f32),
    /// Measures label widths.
    pub measure: &'a dyn TextMeasure,
    /// The document's text encoding.
    pub encoding: Encoding,
}

impl ChartFrame<'_> {
    /// A box stored in chart points, on the page.
    #[must_use]
    pub fn rect(&self, stored: clarisworks::Rect) -> Rect {
        Rect {
            x: self.origin.0 + stored.left,
            y: self.origin.1 + stored.top,
            width: stored.width(),
            height: stored.height(),
        }
    }

    /// The text style of a chart part: the font of its character style, at the part's own
    /// size and colour.
    #[must_use]
    pub fn text_style(&self, text: &ChartText) -> TextStyle {
        let base = text.font.as_ref().map_or_else(
            || TextStyle {
                family: FontFamily::Sans,
                ..TextStyle::default()
            },
            |font| run_style(self.doc, font),
        );
        TextStyle {
            size: f32::from(text.size.max(1)),
            color: text.color.map_or(Rgb::BLACK, pdf_rgb),
            rise: 0.0,
            ..base
        }
    }

    /// The width of `text` in `style`.
    #[must_use]
    pub fn width(&self, text: &str, style: &TextStyle) -> f32 {
        text.chars().map(|c| self.measure.advance(style, c)).sum()
    }

    /// One line of text whose `align` point is `x`, on `baseline`.
    #[must_use]
    pub fn text(&self, text: &str, style: &TextStyle, x: f32, baseline: f32, align: Align) -> RenderItem {
        let width = self.width(text, style);
        let left = match align {
            Align::Left => x,
            Align::Centre => x - width / 2.0,
            Align::Right => x - width,
        };
        RenderItem::TextBlock(TextBlock {
            rect: Rect {
                x: left,
                y: baseline - style.size,
                width,
                height: style.size * 1.3,
            },
            lines: vec![TextLine {
                baseline,
                segments: vec![TextSegment {
                    x: left,
                    width,
                    text: text.to_string(),
                    style: *style,
                    inline: None,
                    field: None,
                }],
            }],
            rotation: None,
        })
    }
}

/// Which point of a text line is placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Its start.
    Left,
    /// Its middle.
    Centre,
    /// Its end.
    Right,
}

/// `geometry` painted with a stored style: its fill (two-colour patterns tiled), and its
/// line when it has one. `None` when it paints nothing.
#[must_use]
pub fn styled(geometry: ShapeGeometry, style: &GraphicStyle) -> Option<RenderItem> {
    let fill = style
        .has_fill()
        .then(|| style.fill_paint())
        .flatten()
        .map(pdf_rgb);
    let stroke = style
        .has_line()
        .then(|| style.line_paint())
        .flatten()
        .map(pdf_rgb);
    if fill.is_none() && stroke.is_none() {
        return None;
    }
    let pattern = |rows: Option<[u8; 8]>, colour: Option<clarisworks::Rgb>| {
        Some(PatternFill {
            rows: rows?,
            foreground: pdf_rgb(colour?),
            background: Rgb::WHITE,
        })
    };
    Some(RenderItem::Shape(ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width: style.line_width,
        gradient: None,
        fill_pattern: fill.and_then(|_| pattern(style.fill_pattern_rows(), style.fill_color)),
        stroke_pattern: stroke.and_then(|_| pattern(style.line_pattern_rows(), style.line_color)),
        rotation: None,
    }))
}

/// A plain shape: `fill` and a `stroke` line of `width` points.
#[must_use]
pub fn plain(geometry: ShapeGeometry, fill: Option<Rgb>, stroke: Option<Rgb>, width: f32) -> RenderItem {
    RenderItem::Shape(ShapeItem {
        geometry,
        fill,
        stroke,
        stroke_width: width,
        gradient: None,
        fill_pattern: None,
        stroke_pattern: None,
        rotation: None,
    })
}

/// A straight black line.
#[must_use]
pub fn line(from: (f32, f32), to: (f32, f32)) -> RenderItem {
    plain(ShapeGeometry::Line { from, to }, None, Some(Rgb::BLACK), 1.0)
}
