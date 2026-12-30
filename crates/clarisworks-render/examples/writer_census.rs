//! Counts, per document, the layout-model features whose drawing can differ between the
//! writers (PDF, HTML, SVG): one JSON line per file with the item kinds and the features the
//! HTML and SVG writers draw differently from the PDF writer (`docs/learnings/writer-parity.md`).
//! The writer-parity tool (`tools/parity/`) joins these counts with its page comparison to
//! name the cause of a mismatch.
//!
//! `cargo run --release -p clarisworks-render --example writer_census -- FILE...`

use clarisworks::{parse_with, Limits};
use clarisworks_render::internals::fonts::{FontSet, NOTDEF};
use clarisworks_render::model::{RenderItem, RenderPage, ShapeItem, TextBlock};
use clarisworks_render::{build_pages, DocumentInfo};
use std::collections::BTreeMap;

/// Feature counts of one document, by name.
type Counts = BTreeMap<&'static str, u64>;

fn main() {
    let fonts = FontSet::bundled().expect("bundled fonts parse");
    for path in std::env::args().skip(1) {
        let line = match census(&path, &fonts) {
            Ok(counts) => {
                let fields: Vec<String> = counts.iter().map(|(k, v)| format!("\"{k}\": {v}")).collect();
                format!("{{{}}}", fields.join(", "))
            }
            Err(error) => format!("{{\"error\": \"{}\"}}", error.replace(['"', '\\'], "'")),
        };
        println!("{line}");
    }
}

fn census(path: &str, fonts: &FontSet) -> Result<Counts, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let doc = parse_with(&bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let encoding = doc.detect_encoding();
    let pages = build_pages(&doc, encoding).map_err(|e| e.to_string())?;
    let mut counts = Counts::new();
    let info = DocumentInfo::for_pdf(&doc, encoding);
    let scaled = info.print_scale.is_some_and(|s| (s.0 - 1.0).abs() > 1e-3);
    *counts.entry("print_scale").or_default() += u64::from(scaled);
    *counts.entry("pages").or_default() += pages.len() as u64;
    for page in &pages {
        count_page(page, fonts, &mut counts);
    }
    Ok(counts)
}

fn add(counts: &mut Counts, key: &'static str, when: bool) {
    if when {
        *counts.entry(key).or_default() += 1;
    }
}

fn count_page(page: &RenderPage, fonts: &FontSet, counts: &mut Counts) {
    for item in &page.items {
        match item {
            RenderItem::TextBlock(block) => {
                add(counts, "text_blocks", true);
                count_block(block, fonts, counts);
            }
            RenderItem::Image(image) => {
                add(counts, "images", true);
                add(counts, "pdf_pictures", image.image.pdf.is_some());
                add(counts, "jpeg_pictures", image.image.jpeg.is_some());
                // Fewer pixels than points: browsers smooth the enlargement, PDF viewers may not.
                #[allow(clippy::cast_precision_loss)] // pixel counts are far below 2^24
                let enlarged = (image.image.width as f32) < image.rect.width * 0.99;
                add(counts, "enlarged_images", enlarged);
            }
            RenderItem::Shape(shape) => {
                add(counts, "shapes", true);
                count_shape(shape, counts);
            }
            RenderItem::Table(table) => {
                add(counts, "tables", true);
                add(counts, "table_grids", table.grid);
                add(counts, "clipped_cells", !table.clips.is_empty());
                for cell in &table.cells {
                    count_block(cell, fonts, counts);
                }
            }
        }
    }
}

fn count_shape(shape: &ShapeItem, counts: &mut Counts) {
    let stroked = shape.stroke.is_some();
    add(counts, "hairlines", stroked && shape.stroke_width < 0.25);
    add(
        counts,
        "thin_lines",
        stroked && (0.25..1.0).contains(&shape.stroke_width),
    );
    add(counts, "gradients", shape.gradient.is_some());
    add(
        counts,
        "pattern_fills",
        shape.fill_pattern.is_some() && shape.fill.is_some(),
    );
    add(counts, "pattern_lines", shape.stroke_pattern.is_some() && stroked);
    add(counts, "rotated_shapes", shape.rotation.is_some());
}

fn count_block(block: &TextBlock, fonts: &FontSet, counts: &mut Counts) {
    add(counts, "rotated_text", block.rotation.is_some());
    for segment in block.lines.iter().flat_map(|line| &line.segments) {
        if segment.text.is_empty() {
            continue;
        }
        let style = &segment.style;
        add(counts, "segments", true);
        add(counts, "outline", style.outline && !style.shadow);
        add(counts, "shadow", style.shadow);
        add(counts, "underline", style.underline && !style.double_underline);
        add(counts, "double_underline", style.double_underline);
        add(counts, "strike_through", style.strike_through);
        add(counts, "letter_spacing", style.letter_spacing != 0.0);
        add(counts, "squeezed", (style.width - 1.0).abs() > f32::EPSILON);
        add(counts, "raised", style.rise != 0.0);
        add(counts, "fields", segment.field.is_some());
        let face = fonts.face(style);
        let glyphs: Vec<u16> = segment
            .text
            .chars()
            .map(|ch| face.glyph(ch).unwrap_or(NOTDEF))
            .collect();
        add(counts, "notdef_segments", glyphs.contains(&NOTDEF));
        // The PDF spreads each segment to the width layout gave it; a writer that draws the
        // natural advances ends this far off.
        let natural: f32 = glyphs.iter().map(|&g| face.advance(g)).sum::<f32>() * style.size * style.width;
        #[allow(clippy::cast_precision_loss)] // a segment holds far fewer than 2^24 glyphs
        let spacing = style.letter_spacing * glyphs.len() as f32;
        let off = (segment.width - natural - spacing).abs();
        add(counts, "spread_over_1pt", segment.width > 0.0 && off > 1.0);
        add(counts, "spread_over_3pt", segment.width > 0.0 && off > 3.0);
    }
}
