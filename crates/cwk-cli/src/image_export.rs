//! `cwk images`: writes each picture as PNG (decoded with `oxideav-pict`)
//! or as the original QuickDraw PICT file.

use crate::args::ImageFormat;
use crate::bitmap_export::rgba_png;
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

/// One picture rendered in memory, before it is written anywhere.
pub struct RenderedImage {
    pub file_name: String,
    pub note: String,
    pub bytes: Vec<u8>,
}

pub fn export(
    pictures: &[Picture],
    stem: &str,
    out_dir: &Path,
    format: ImageFormat,
    include_preview: bool,
) -> Result<Vec<WrittenPicture>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    write_all(out_dir, render_pictures(pictures, stem, format, include_preview))
}

/// Writes rendered images into `out_dir`.
pub fn write_all(out_dir: &Path, images: Vec<RenderedImage>) -> Result<Vec<WrittenPicture>, String> {
    let mut written = Vec::new();
    for image in images {
        let path = out_dir.join(&image.file_name);
        std::fs::write(path, &image.bytes).map_err(|e| format!("{}: {e}", image.file_name))?;
        written.push(WrittenPicture {
            file_name: image.file_name,
            note: image.note,
        });
    }
    Ok(written)
}

/// Every picture as PNG (or `.pct` when it cannot be decoded or `format` asks for PICT).
pub fn render_pictures(
    pictures: &[Picture],
    stem: &str,
    format: ImageFormat,
    include_preview: bool,
) -> Vec<RenderedImage> {
    let mut rendered = Vec::new();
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
        rendered.push(RenderedImage {
            file_name,
            note,
            bytes,
        });
    }
    rendered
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

/// Largest canvas a picture is decoded at its source resolution (pixels).
const MAX_SOURCE_PIXELS: u64 = 16_000_000;

/// Rasterises the picture (at its source resolution when its header has one,
/// `docs/format/pictures.md`) and encodes it as RGBA PNG.
pub fn to_png(pict: &[u8]) -> Result<Vec<u8>, String> {
    let pict = clarisworks::at_source_resolution(pict, MAX_SOURCE_PIXELS);
    let image = oxideav_pict::decode(&pict).map_err(|e| e.to_string())?;
    rgba_png(image.width(), image.height(), &image.to_rgba8())
}

#[cfg(test)]
#[path = "image_export_test.rs"]
mod tests;
