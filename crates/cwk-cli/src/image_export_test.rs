use super::*;
use clarisworks::{Frame, Picture, PictureKind};

fn picture(kind: PictureKind, data: Vec<u8>) -> Picture {
    Picture {
        offset: 0x40,
        kind,
        version: 2,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 2,
            right: 3,
        },
        data,
    }
}

/// A real 3x2 PICT made by the decoder crate's own encoder, without the
/// 512-byte file header (ClarisWorks stores pictures without it).
fn red_pict() -> Vec<u8> {
    let rgba = [255u8, 0, 0, 255].repeat(6);
    let file = oxideav_pict::encode_rgba8(3, 2, &rgba, &oxideav_pict::EncodeOptions::default()).unwrap();
    file[512..].to_vec()
}

#[test]
fn names_pictures_after_the_document() {
    assert_eq!(file_stem(Path::new("dir/My Letter.cwk")), "My Letter");
    assert_eq!(
        picture_name("doc", PictureKind::Preview, 0, "png"),
        "doc-preview.png"
    );
    assert_eq!(
        picture_name("doc", PictureKind::Embedded, 2, "pct"),
        "doc-picture-2.pct"
    );
}

#[test]
fn pict_files_get_the_512_byte_file_header() {
    let file = pict_file(&[1, 2, 3]);
    assert_eq!(file.len(), 515);
    assert!(file[..512].iter().all(|b| *b == 0));
    assert_eq!(&file[512..], &[1, 2, 3]);
}

#[test]
fn converts_decodable_pictures_to_png() {
    let png = to_png(&red_pict()).expect("png");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn falls_back_to_pict_when_decoding_fails() {
    let dir = std::env::temp_dir().join(format!("cwk-export-{}", std::process::id()));
    let pictures = vec![
        picture(PictureKind::Embedded, red_pict()),
        picture(PictureKind::Embedded, vec![0; 20]),
    ];
    let written = export(&pictures, "doc", &dir, ImageFormat::Png, true).unwrap();
    let names: Vec<_> = written.iter().map(|w| w.file_name.as_str()).collect();
    assert_eq!(names, ["doc-picture-1.png", "doc-picture-2.pct"]);
    assert!(written[1].note.contains("could not decode"));
    assert!(dir.join("doc-picture-2.pct").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn skips_the_preview_when_asked() {
    let dir = std::env::temp_dir().join(format!("cwk-export-np-{}", std::process::id()));
    let pictures = vec![picture(PictureKind::Preview, red_pict())];
    assert!(export(&pictures, "doc", &dir, ImageFormat::Pict, false)
        .unwrap()
        .is_empty());
}

/// Extended version 2 header: frame 2 x 2 at 72 dpi, source rectangle 4 x 4 at 144 dpi,
/// one red `PaintRect` in the source rectangle's bottom-right quarter.
fn double_resolution_pict() -> Vec<u8> {
    let mut data = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0x00, 0x11, 0x02, 0xff, 0x0c, 0x00];
    data.extend_from_slice(&[0xff, 0xfe, 0, 0, 0, 0x90, 0, 0, 0, 0x90, 0, 0]);
    data.extend_from_slice(&[0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 0, 0]);
    data.extend_from_slice(&[
        0x00, 0x1a, 0xff, 0xff, 0, 0, 0, 0, 0x00, 0x31, 0, 2, 0, 2, 0, 4, 0, 4,
    ]);
    data.extend_from_slice(&[0x00, 0xff]);
    data
}

#[test]
fn exports_extended_pictures_at_their_source_resolution() {
    let png = to_png(&double_resolution_pict()).expect("png");
    // IHDR width and height
    assert_eq!(&png[16..24], &[0, 0, 0, 4, 0, 0, 0, 4]);
}
