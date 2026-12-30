//! Writes [`RenderPage`]s as a PDF with `krilla` (ADR 0016). Layout is already done; this
//! module only draws: glyph runs with subset TrueType fonts, images and paths.

mod embedded_pdf;
mod gradient;
mod links;
mod outline;
mod pattern;
mod shape;
pub(crate) mod text;

use crate::fonts::{font_index, FontSet, BUNDLED_FONTS};
use crate::metadata::DocumentInfo;
use crate::model::{ImageItem, RenderItem, RenderPage};
use crate::style::TextStyle;
use crate::RenderError;
use krilla::geom::{Size, Transform};
use krilla::image::Image;
use krilla::page::PageSettings;
use krilla::surface::Surface;
use krilla::text::Font;

/// krilla font objects, created on first use so unused faces are never embedded.
pub struct KrillaFonts {
    fonts: Vec<Option<Font>>,
}

impl KrillaFonts {
    fn new() -> Self {
        KrillaFonts {
            fonts: vec![None; BUNDLED_FONTS.len()],
        }
    }

    /// The font that draws `style`.
    fn get(&mut self, style: &TextStyle) -> Option<Font> {
        let index = font_index(style.family, style.bold, style.italic);
        if self.fonts[index].is_none() {
            self.fonts[index] = Font::new(BUNDLED_FONTS[index].data.into(), 0);
        }
        self.fonts[index].clone()
    }
}

/// Serialises `pages` to PDF bytes, with `info` as the document metadata.
///
/// # Errors
///
/// [`RenderError::Pdf`] when krilla rejects the document (e.g. a page with no size).
pub fn write_pdf(pages: &[RenderPage], fonts: &FontSet, info: &DocumentInfo) -> Result<Vec<u8>, RenderError> {
    let mut document = krilla::Document::new();
    document.set_metadata(info.to_krilla());
    let mut krilla_fonts = KrillaFonts::new();
    // Reduce or Enlarge: the page is drawn scaled onto the physical sheet (ADR 0039).
    let scale = info.print_scale.map_or(1.0, |s| s.0);
    let destinations = links::scaled(links::destinations(pages), scale);
    for page in pages {
        let settings = PageSettings::from_wh(page.size.width * scale, page.size.height * scale)
            .ok_or_else(|| RenderError::Pdf(format!("invalid page size {:?}", page.size)))?;
        let mut pdf_page = document.start_page_with(settings);
        let mut surface = pdf_page.surface();
        if info.print_scale.is_some() {
            surface.push_transform(&Transform::from_scale(scale, scale));
        }
        let clip = page.clip.and_then(|r| {
            let mut path = krilla::geom::PathBuilder::new();
            path.push_rect(krilla::geom::Rect::from_xywh(r.x, r.y, r.width, r.height)?);
            path.finish()
        });
        if let Some(path) = &clip {
            surface.push_clip_path(path, &krilla::paint::FillRule::NonZero);
        }
        for item in &page.items {
            draw_item(&mut surface, item, fonts, &mut krilla_fonts);
        }
        if clip.is_some() {
            surface.pop();
        }
        if info.print_scale.is_some() {
            surface.pop();
        }
        surface.finish();
        for annotation in links::annotations(page, &info.links, &destinations, scale) {
            pdf_page.add_annotation(annotation);
        }
        pdf_page.finish();
    }
    for (&mark, &place) in &destinations {
        // `None` only for a name registered twice, and each bookmark has one name.
        let _ = document.register_named_destination(links::destination(mark, place));
    }
    let outline = outline::outline(&info.links, &destinations)
        .or_else(|| outline::heading_outline(&info.headings, pages.len()));
    if let Some(outline) = outline {
        document.set_outline(outline);
    }
    document.finish().map_err(|e| RenderError::Pdf(format!("{e:?}")))
}

fn draw_item(surface: &mut Surface, item: &RenderItem, fonts: &FontSet, krilla_fonts: &mut KrillaFonts) {
    match item {
        RenderItem::TextBlock(block) => text::draw_text_block(surface, block, fonts, krilla_fonts),
        RenderItem::Image(image) => draw_image(surface, image),
        RenderItem::Shape(shape) => shape::draw_shape(surface, shape),
        RenderItem::Table(table) => {
            shape::draw_table_grid(surface, table);
            for (index, cell) in table.cells.iter().enumerate() {
                let clip = table.clips.get(index).and_then(|r| {
                    let mut path = krilla::geom::PathBuilder::new();
                    path.push_rect(krilla::geom::Rect::from_xywh(r.x, r.y, r.width, r.height)?);
                    path.finish()
                });
                if let Some(path) = &clip {
                    surface.push_clip_path(path, &krilla::paint::FillRule::NonZero);
                }
                text::draw_text_block(surface, cell, fonts, krilla_fonts);
                if clip.is_some() {
                    surface.pop();
                }
            }
        }
    }
}

/// An image, turned about its rotation's centre and mirrored inside its rectangle when the
/// item says so.
fn draw_image(surface: &mut Surface, item: &ImageItem) {
    let mut pushed = 0;
    if let Some(rotation) = &item.rotation {
        surface.push_transform(&pattern::rotation_transform(rotation));
        pushed += 1;
    }
    if item.mirrored {
        let axis = 2.0 * item.rect.x + item.rect.width;
        surface.push_transform(&Transform::from_row(-1.0, 0.0, 0.0, 1.0, axis, 0.0));
        pushed += 1;
    }
    draw_upright_image(surface, item);
    for _ in 0..pushed {
        surface.pop();
    }
}

fn draw_upright_image(surface: &mut Surface, item: &ImageItem) {
    let Some(size) = Size::from_wh(item.rect.width, item.rect.height) else {
        return;
    };
    if let Some(document) = item
        .image
        .pdf
        .as_deref()
        .and_then(|data| embedded_pdf::embeddable(data))
    {
        embedded_pdf::draw_pdf_picture(surface, &document, item.rect.x, item.rect.y, size);
        return;
    }
    // A JPEG goes in as it is (DCTDecode); the pixels when krilla refuses it.
    let jpeg = item
        .image
        .jpeg
        .clone()
        .and_then(|data| Image::from_jpeg(data.into(), true).ok());
    let image = jpeg
        .unwrap_or_else(|| Image::from_rgba8(item.image.pixels.clone(), item.image.width, item.image.height));
    surface.push_transform(&Transform::from_translate(item.rect.x, item.rect.y));
    surface.draw_image(image, size);
    surface.pop();
}
