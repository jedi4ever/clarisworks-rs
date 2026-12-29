//! `cwk images` for the non-PICT images: painting bitmaps (always written as
//! PNG, there is no original file format to keep) and embedded EPS (written
//! byte for byte as `.eps`).

use crate::image_export::WrittenPicture;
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
    let mut written = Vec::new();
    for (number, bitmap) in (1..).zip(bitmaps) {
        let file_name = format!("{stem}-bitmap-{number}.png");
        let png = rgba_png(bitmap.width, bitmap.height, &bitmap.to_rgba())?;
        write(out_dir, &file_name, &png)?;
        written.push(WrittenPicture {
            file_name,
            note: describe_bitmap(bitmap),
        });
    }
    for (number, program) in (1..).zip(postscript) {
        let file_name = format!("{stem}-eps-{number}.eps");
        write(out_dir, &file_name, &program.data)?;
        written.push(WrittenPicture {
            file_name,
            note: describe_postscript(program),
        });
    }
    Ok(written)
}

fn write(out_dir: &Path, file_name: &str, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(out_dir.join(file_name), bytes).map_err(|e| format!("{file_name}: {e}"))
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
