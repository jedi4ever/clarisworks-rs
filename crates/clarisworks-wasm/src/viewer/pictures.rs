//! The pictures tab's files: what `cwk images --bitmaps` writes, in memory and at full
//! resolution. PICT and decodable QuickTime pictures become PNG, `QTIM` JPEG records stay
//! JPEG, anything without a decoder is kept as stored (`.pct`, `.pdf`, `.bin`), painting
//! bitmaps become PNG and EPS programs are kept byte for byte. Names match the CLI's.

use super::NamedFile;
use clarisworks::{Bitmap, Document, Picture, PictureFormat, PictureKind, PostScript};
use clarisworks_render::pict::DECODED_QUICKTIME_CODECS;
use clarisworks_render::{bitmap_png, picture_png};

/// ClarisWorks stores a PICT without the 512-byte file header applications skip.
const PICT_FILE_HEADER: usize = 512;

/// Every picture, the preview, every bitmap and every EPS program, in that order.
pub fn picture_files(doc: &Document, stem: &str) -> Vec<NamedFile> {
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
        files.push(NamedFile {
            name: format!("{stem}-eps-{number}.eps"),
            mime: "application/postscript",
            note: describe_postscript(program),
            bytes: program.data.clone(),
        });
    }
    files
}

fn picture_file(picture: &Picture, name: &str) -> NamedFile {
    let note = describe(picture);
    let file = |extension: &str, mime, note, bytes| NamedFile {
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
            Some(image) if image.codec == "PDF " => {
                file("pdf", "application/pdf", no_decoder(&image.codec), payload)
            }
            _ => file(
                "bin",
                "application/octet-stream",
                no_decoder(&codec.unwrap_or_default()),
                payload,
            ),
        };
    }
    if let Some(codec) = codec.filter(|c| !DECODED_QUICKTIME_CODECS.contains(&c.as_str())) {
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

fn bitmap_file(bitmap: &Bitmap, name: String) -> Option<NamedFile> {
    let note = format!(
        "{}x{}, {} bits per pixel, zone {} at 0x{:x}",
        bitmap.width, bitmap.height, bitmap.bits_per_pixel, bitmap.zone_id, bitmap.offset
    );
    let bytes = bitmap_png(bitmap).ok()?;
    Some(NamedFile {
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
