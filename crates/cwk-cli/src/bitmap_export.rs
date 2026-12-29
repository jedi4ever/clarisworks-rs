//! `cwk images` for the non-PICT images: painting bitmaps (always written as
//! PNG, there is no original file format to keep) and embedded EPS (written
//! byte for byte as `.eps`).

use crate::image_export::{write_all, RenderedImage, WrittenPicture};
use clarisworks::{Bitmap, PostScript};
use std::path::Path;

/// Writes `<stem>-bitmap-<n>.png` for every bitmap and `<stem>-eps-<n>.eps`
/// for every EPS program, numbered from 1 in file order.
pub fn export_bitmaps(
    bitmaps: &[Bitmap],
    postscript: &[PostScript],
    stem: &str,
    out_dir: &Path,
) -> Result<Vec<WrittenPicture>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    write_all(out_dir, render_bitmaps(bitmaps, postscript, stem)?)
}

/// The files [`export_bitmaps`] writes, in memory.
pub fn render_bitmaps(
    bitmaps: &[Bitmap],
    postscript: &[PostScript],
    stem: &str,
) -> Result<Vec<RenderedImage>, String> {
    let mut rendered = Vec::new();
    for (number, bitmap) in (1..).zip(bitmaps) {
        rendered.push(RenderedImage {
            file_name: format!("{stem}-bitmap-{number}.png"),
            note: describe_bitmap(bitmap),
            bytes: rgba_png(bitmap.width, bitmap.height, &bitmap.to_rgba())?,
        });
    }
    for (number, program) in (1..).zip(postscript) {
        rendered.push(RenderedImage {
            file_name: format!("{stem}-eps-{number}.eps"),
            note: describe_postscript(program),
            bytes: program.data.clone(),
        });
    }
    Ok(rendered)
}

pub fn describe_bitmap(bitmap: &Bitmap) -> String {
    format!(
        "{}x{}, {} bits per pixel, zone {} at 0x{:x}",
        bitmap.width, bitmap.height, bitmap.bits_per_pixel, bitmap.zone_id, bitmap.offset
    )
}

pub fn describe_postscript(program: &PostScript) -> String {
    match program.bounding_box() {
        Some([x0, y0, x1, y1]) => {
            format!("EPS, bounding box {x0} {y0} {x1} {y1}, at 0x{:x}", program.offset)
        }
        None => format!("EPS at 0x{:x}", program.offset),
    }
}

/// Encodes 8-bit RGBA rows (`width * height * 4` bytes) as a PNG file.
pub fn rgba_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(png)
}

#[cfg(test)]
#[path = "bitmap_export_test.rs"]
mod tests;
