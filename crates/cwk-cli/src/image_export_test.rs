use super::*;
use clarisworks::{Frame, Picture, PictureFormat, PictureKind, QuickTimeImage};

#[path = "../../clarisworks-render/tests/pdf_support/mod.rs"]
mod pdf_support;

fn picture(kind: PictureKind, data: Vec<u8>) -> Picture {
    Picture {
        offset: 0x40,
        kind,
        format: PictureFormat::Pict,
        version: 2,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 2,
            right: 3,
        },
        quicktime: None,
        data,
    }
}

/// A `QTIM` record of `codec` holding `payload`.
fn qtim(codec: &str, payload: &[u8]) -> Picture {
    let mut data = b"QTIM\0\x01\0\x01".to_vec();
    data.extend_from_slice(codec.as_bytes());
    data.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_be_bytes());
    data.extend_from_slice(payload);
    let mut qtim = picture(PictureKind::Embedded, data);
    qtim.format = PictureFormat::QuickTimeRecord;
    qtim.version = 0;
    qtim.quicktime = Some(QuickTimeImage {
        codec: codec.into(),
        width: 3,
        height: 2,
        depth: None,
        payload: 16..16 + payload.len(),
    });
    qtim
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
    let png = picture_png(&picture(PictureKind::Embedded, red_pict())).expect("png");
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
    let png = picture_png(&picture(PictureKind::Embedded, double_resolution_pict())).expect("png");
    // IHDR width and height
    assert_eq!(&png[16..24], &[0, 0, 0, 4, 0, 0, 0, 4]);
}

#[test]
fn writes_qtim_jpegs_as_they_are() {
    let jpeg = b"\xff\xd8 not decoded here \xff\xd9";
    for format in [ImageFormat::Png, ImageFormat::Pict] {
        let images = render_pictures(&[qtim("JPG ", jpeg)], "doc", format, true);
        assert_eq!(images[0].file_name, "doc-picture-1.jpg");
        assert_eq!(images[0].bytes, jpeg);
        assert!(images[0].note.contains("QuickTime 'JPG '"), "{}", images[0].note);
    }
}

#[test]
fn keeps_images_of_unknown_codecs_with_a_warning() {
    let images = render_pictures(&[qtim("rle ", &[1, 2, 3])], "doc", ImageFormat::Png, true);
    assert_eq!(
        (images[0].file_name.as_str(), &images[0].bytes[..]),
        ("doc-picture-1.bin", &[1, 2, 3][..])
    );
    assert!(images[0].note.contains("no decoder"), "{}", images[0].note);
    let mut pict = picture(PictureKind::Embedded, red_pict());
    pict.quicktime = qtim("rle ", &[]).quicktime;
    let images = render_pictures(&[pict], "doc", ImageFormat::Png, true);
    assert_eq!(images[0].file_name, "doc-picture-1.pct", "never a black PNG");
    assert!(images[0].note.contains("no decoder"), "{}", images[0].note);
}

#[test]
fn writes_qtim_pdf_data_as_pdf_files() {
    let images = render_pictures(&[qtim("PDF ", b"%PDF-1.3")], "doc", ImageFormat::Png, true);
    assert_eq!(
        (images[0].file_name.as_str(), &images[0].bytes[..]),
        ("doc-picture-1.pdf", &b"%PDF-1.3"[..]),
        "a PDF that does not draw is kept as stored"
    );
}

#[test]
fn keeps_a_qtim_pdf_by_default_and_draws_it_as_png_when_asked() {
    let pdf = pdf_support::square_pdf(40, 20, "/Rotate 270");
    let stored = render_pictures(&[qtim("PDF ", &pdf)], "doc", ImageFormat::Auto, true);
    assert_eq!(
        (stored[0].file_name.as_str(), &stored[0].bytes),
        ("doc-picture-1.pdf", &pdf)
    );
    let drawn = render_pictures(&[qtim("PDF ", &pdf)], "doc", ImageFormat::Png, true);
    assert_eq!(drawn[0].file_name, "doc-picture-1.png");
    assert!(drawn[0].bytes.starts_with(b"\x89PNG"));
    assert!(!drawn[0].note.contains("no decoder"), "{}", drawn[0].note);
}
