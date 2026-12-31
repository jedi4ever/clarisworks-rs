//! Pictures as files (ADR 0038): what `cwk images --bitmaps` writes and the web viewer
//! offers, in memory and at full resolution. PICT and decodable QuickTime pictures become
//! PNG, `QTIM` JPEG records stay JPEG, `'PDF '` records stay PDF, anything without a decoder
//! is kept as stored (`.pct`, `.bin`), painting bitmaps become PNG and EPS programs are kept byte for byte.

use crate::pict::DECODED_QUICKTIME_CODECS;
use crate::{bitmap_png, picture_png};
use clarisworks::{Bitmap, Document, Picture, PictureFormat, PictureKind, PostScript};

/// ClarisWorks stores a PICT without the 512-byte file header applications skip.
const PICT_FILE_HEADER: usize = 512;

/// A file made from the document, ready to write: name, MIME type, a one-line note, bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutputFile {
    /// The file name, `<stem>-picture-<n>.png`, `<stem>-preview.jpg`, `<stem>-bitmap-<n>.png`, …
    pub name: String,
    /// The MIME type (`image/png`, `image/jpeg`, `image/x-pict`, …).
    pub mime: &'static str,
    /// Size, format and offset, and why a picture was kept as stored.
    pub note: String,
    /// The file's bytes.
    pub bytes: Vec<u8>,
}

impl OutputFile {
    /// The extension of [`OutputFile::name`] (`png`, `jpg`, `pct`, `pdf`, `bin`, `eps`).
    #[must_use]
    pub fn extension(&self) -> &str {
        self.name.rsplit_once('.').map_or("", |(_, extension)| extension)
    }
}

/// True when this crate can decode `picture`'s pixels: a PICT (unless it wraps a QuickTime
/// codec without a decoder) or a `QTIM` JPEG record. Others are never decoded (they would
/// come out black); keep their bytes as stored. `'PDF '` records are false too: files keep
/// the stored PDF, while pages draw it (vectors in PDF, `crate::picture_png` pixels
/// elsewhere, ADR 0047).
#[must_use]
pub fn has_decoder(picture: &Picture) -> bool {
    match (picture.format, picture.quicktime.as_ref()) {
        (PictureFormat::QuickTimeRecord, image) => image.is_some_and(clarisworks::QuickTimeImage::is_jpeg),
        (PictureFormat::Pict, Some(image)) => DECODED_QUICKTIME_CODECS.contains(&image.codec.as_str()),
        (PictureFormat::Pict, None) => true,
    }
}

/// Every picture (embedded ones numbered from 1, the saved preview as `-preview`), every
/// painting bitmap and every EPS program of `doc`, in that order, as files named after
/// `stem`, then a clip-art library's entries as SVG ([`crate::library_entry_files`]). A
/// bitmap that does not encode is left out.
#[must_use]
pub fn picture_files(doc: &Document, stem: &str) -> Vec<OutputFile> {
    let mut files = Vec::new();
    let mut embedded = 0;
    for picture in &doc.pictures {
        let name = if picture.kind == PictureKind::Preview {
            format!("{stem}-preview")
        } else {
            embedded += 1;
            format!("{stem}-picture-{embedded}")
        };
        files.push(picture_file(picture, &name));
    }
    for (number, bitmap) in (1..).zip(&doc.bitmaps) {
        if let Some(file) = bitmap_file(bitmap, format!("{stem}-bitmap-{number}.png")) {
            files.push(file);
        }
    }
    for (number, program) in (1..).zip(&doc.postscript) {
        files.push(OutputFile {
            name: format!("{stem}-eps-{number}.eps"),
            mime: "application/postscript",
            note: describe_postscript(program),
            bytes: program.data.clone(),
        });
    }
    files.extend(crate::library_entry_files(doc, stem, doc.encoding()));
    files
}

fn picture_file(picture: &Picture, name: &str) -> OutputFile {
    let note = describe(picture);
    let file = |extension: &str, mime, note, bytes| OutputFile {
        name: format!("{name}.{extension}"),
        mime,
        note,
        bytes,
    };
    let codec = picture.quicktime.as_ref().map(|q| q.codec.clone());
    let no_decoder =
        |codec: &str| format!("{note}; QuickTime '{codec}' image has no decoder, kept as stored");
    if picture.format == PictureFormat::QuickTimeRecord {
        let payload = picture.quicktime_payload().unwrap_or_default().to_vec();
        return match picture.quicktime.as_ref() {
            Some(image) if image.is_jpeg() => file("jpg", "image/jpeg", note, payload),
            Some(image) if image.codec == "PDF " => file(
                "pdf",
                "application/pdf",
                format!("{note}; the stored PDF"),
                payload,
            ),
            _ => file(
                "bin",
                "application/octet-stream",
                no_decoder(&codec.unwrap_or_default()),
                payload,
            ),
        };
    }
    if !has_decoder(picture) {
        let codec = codec.unwrap_or_default();
        return file(
            "pct",
            "image/x-pict",
            no_decoder(&codec),
            pict_file(&picture.data),
        );
    }
    match picture_png(picture).ok() {
        Some(png) => file("png", "image/png", note, png),
        None => file(
            "pct",
            "image/x-pict",
            format!("{note}; could not decode"),
            pict_file(&picture.data),
        ),
    }
}

fn bitmap_file(bitmap: &Bitmap, name: String) -> Option<OutputFile> {
    let note = format!(
        "{}x{}, {} bits per pixel, zone {} at 0x{:x}",
        bitmap.width, bitmap.height, bitmap.bits_per_pixel, bitmap.zone_id, bitmap.offset
    );
    let bytes = bitmap_png(bitmap).ok()?;
    Some(OutputFile {
        name,
        mime: "image/png",
        note,
        bytes,
    })
}

fn describe(picture: &Picture) -> String {
    let container = match picture.format {
        PictureFormat::Pict => format!("PICT v{}", picture.version),
        PictureFormat::QuickTimeRecord => "QTIM record".to_string(),
    };
    let quicktime = picture.quicktime.as_ref().map_or_else(String::new, |q| {
        format!(", QuickTime '{}' {}x{}", q.codec, q.width, q.height)
    });
    let (width, height, offset) = (picture.width(), picture.height(), picture.offset);
    format!("{width}x{height}, {container}{quicktime} at 0x{offset:x}")
}

fn describe_postscript(program: &PostScript) -> String {
    match program.bounding_box() {
        Some([x0, y0, x1, y1]) => format!("EPS, bounding box {x0} {y0} {x1} {y1}, at 0x{:x}", program.offset),
        None => format!("EPS at 0x{:x}", program.offset),
    }
}

fn pict_file(data: &[u8]) -> Vec<u8> {
    let mut file = vec![0u8; PICT_FILE_HEADER];
    file.extend_from_slice(data);
    file
}

#[cfg(test)]
mod tests {
    use super::pict_file;

    #[test]
    fn pict_files_get_the_512_byte_file_header() {
        assert_eq!(pict_file(&[7]).len(), 513);
    }
}
