//! `cwk images`: writes each picture as PNG (decoded with `oxideav-pict`)
//! or as the original QuickDraw PICT file.

use crate::args::ImageFormat;
use clarisworks::{Picture, PictureKind};
use std::path::Path;

/// One file written by [`export`].
pub struct WrittenPicture {
    pub file_name: String,
    pub note: String,
}

/// A PICT file on disk starts with a 512-byte header that applications
/// ignore; ClarisWorks stores the picture without it.
const PICT_FILE_HEADER: usize = 512;

pub fn export(
    pictures: &[Picture],
    stem: &str,
    out_dir: &Path,
    format: ImageFormat,
    include_preview: bool,
) -> Result<Vec<WrittenPicture>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let mut written = Vec::new();
    let mut embedded = 0;
    for picture in pictures {
        if picture.kind == PictureKind::Preview && !include_preview {
            continue;
        }
        if picture.kind == PictureKind::Embedded {
            embedded += 1;
        }
        let png = if format == ImageFormat::Png {
            Some(to_png(&picture.data))
        } else {
            None
        };
        let (bytes, extension, note) = match png {
            Some(Ok(png)) => (png, "png", describe(picture)),
            Some(Err(e)) => (
                pict_file(&picture.data),
                "pct",
                format!("{}; could not decode: {e}", describe(picture)),
            ),
            None => (pict_file(&picture.data), "pct", describe(picture)),
        };
        let file_name = picture_name(stem, picture.kind, embedded, extension);
        std::fs::write(out_dir.join(&file_name), bytes).map_err(|e| format!("{file_name}: {e}"))?;
        written.push(WrittenPicture { file_name, note });
    }
    Ok(written)
}

fn describe(picture: &Picture) -> String {
    format!(
        "{}x{}, PICT v{} at 0x{:x}",
        picture.width(),
        picture.height(),
        picture.version,
        picture.offset
    )
}

/// The document's file name without its extension.
pub fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map_or_else(|| "document".into(), |s| s.to_string_lossy().into_owned())
}

/// `<stem>-preview.<ext>` or `<stem>-picture-<n>.<ext>`.
pub fn picture_name(stem: &str, kind: PictureKind, number: usize, extension: &str) -> String {
    match kind {
        PictureKind::Preview => format!("{stem}-preview.{extension}"),
        PictureKind::Embedded => format!("{stem}-picture-{number}.{extension}"),
    }
}

pub fn pict_file(data: &[u8]) -> Vec<u8> {
    let mut file = vec![0u8; PICT_FILE_HEADER];
    file.extend_from_slice(data);
    file
}

/// Rasterises the picture onto its frame and encodes it as RGBA PNG.
pub fn to_png(pict: &[u8]) -> Result<Vec<u8>, String> {
    let image = oxideav_pict::decode(pict).map_err(|e| e.to_string())?;
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&image.to_rgba8())
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(png)
}

#[cfg(test)]
#[path = "image_export_test.rs"]
mod tests;
