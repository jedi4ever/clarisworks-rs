//! `cwk images`: writes each picture as PNG (decoded with `oxideav-pict`)
//! or as the original QuickDraw PICT file; QuickTime JPEG records as `.jpg`.

use crate::args::ImageFormat;
use clarisworks::{Picture, PictureFormat, PictureKind, QuickTimeImage};
use clarisworks_render::RenderError;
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
        let (bytes, extension, note) = render_one(picture, format);
        let file_name = picture_name(stem, picture.kind, embedded, extension);
        rendered.push(RenderedImage {
            file_name,
            note,
            bytes,
        });
    }
    rendered
}

/// The bytes, extension and note for one picture: a `QTIM` JPEG as `.jpg`, a `'PDF '` record
/// as its stored `.pdf` (its page drawn as PNG with `--format png`), any other `QTIM` image as
/// its raw data (`.bin`), a PICT as PNG or `.pct`. A QuickTime codec without a decoder is never
/// drawn (it would come out black).
fn render_one(picture: &Picture, format: ImageFormat) -> (Vec<u8>, &'static str, String) {
    let is_pdf = picture.format == PictureFormat::QuickTimeRecord
        && picture.quicktime.as_ref().is_some_and(|q| q.codec == "PDF ");
    if format == ImageFormat::Png && is_pdf {
        if let Ok(png) = picture_png(picture) {
            return (png, "png", describe(picture));
        }
    }
    let undecoded =
        (picture.quicktime.as_ref()).filter(|_| is_pdf || !clarisworks_render::has_decoder(picture));
    let warning = |image: &QuickTimeImage| {
        format!(
            "{}; QuickTime '{}' image has no decoder, kept as stored",
            describe(picture),
            image.codec
        )
    };
    if picture.format == PictureFormat::QuickTimeRecord {
        let payload = picture.quicktime_payload().unwrap_or_default().to_vec();
        return match undecoded {
            None => (payload, "jpg", describe(picture)),
            // AppleWorks 6 also stores pasted PDF this way (2 private files).
            Some(_) if is_pdf => (payload, "pdf", format!("{}; the stored PDF", describe(picture))),
            Some(image) => (payload, "bin", warning(image)),
        };
    }
    if let Some(image) = undecoded {
        return (pict_file(&picture.data), "pct", warning(image));
    }
    if format == ImageFormat::Pict {
        return (pict_file(&picture.data), "pct", describe(picture));
    }
    match picture_png(picture) {
        Ok(png) => (png, "png", describe(picture)),
        Err(e) => (
            pict_file(&picture.data),
            "pct",
            format!("{}; could not decode: {e}", describe(picture)),
        ),
    }
}

fn describe(picture: &Picture) -> String {
    let container = match picture.format {
        PictureFormat::Pict => format!("PICT v{}", picture.version),
        PictureFormat::QuickTimeRecord => "QTIM record".to_string(),
    };
    let quicktime = picture.quicktime.as_ref().map_or_else(String::new, |q| {
        format!(", QuickTime '{}' {}x{}", q.codec, q.width, q.height)
    });
    format!(
        "{}x{}, {container}{quicktime} at 0x{:x}",
        picture.width(),
        picture.height(),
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

/// Any parsed picture (PICT or `QTIM` JPEG) as RGBA PNG ([`clarisworks_render::picture_png`]).
pub fn picture_png(picture: &Picture) -> Result<Vec<u8>, String> {
    clarisworks_render::picture_png(picture).map_err(png_message)
}

/// The note text for a failed PNG: the encoder's own message, as before ADR 0037.
pub fn png_message(error: RenderError) -> String {
    match error {
        RenderError::Png(message) => message,
        other => other.to_string(),
    }
}

#[cfg(test)]
#[path = "image_export_test.rs"]
mod tests;
