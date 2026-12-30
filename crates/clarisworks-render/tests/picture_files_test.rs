//! Pictures kept as stored when nothing here decodes them (`picture_files`), EPS programs as
//! `.eps` files, and the same media in Markdown as links, `data:` URIs or placeholders.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{open_bytes, Bitmap, Document, PostScript};
use clarisworks_render::prelude::*;
use clarisworks_render::{MarkdownOptions, MediaLinks, MediaMode};
use support::pict::embedded;
use support::quicktime::{qtim_record, quicktime_pict, tiny_jpeg};

const EPS: &[u8] = b"%!PS-Adobe-2.0 EPSF-1.2\r%%BoundingBox: 0 -2 72 36\r%%EndComments\rshowpage\r";

/// A document of the given top-level parts, each followed by a zero word.
fn document(parts: &[Vec<u8>]) -> Document {
    let mut bytes = support::header(6, 0, 600);
    for part in parts {
        bytes.extend_from_slice(part);
        bytes.extend_from_slice(&[0, 0, 0, 0]);
    }
    open_bytes(&bytes).unwrap()
}

#[test]
fn pictures_without_a_decoder_are_kept_as_stored_and_say_why() {
    let doc = document(&[
        qtim_record(b"PDF ", b"%PDF-1.4 tiny"),
        qtim_record(b"rle ", b"RLE!"),
        embedded(&quicktime_pict(6, 4, b"rle ", b"pixels", false)),
    ]);
    let files = doc.picture_files("memo");
    let summary: Vec<(&str, &str, &str)> = files
        .iter()
        .map(|f| (f.name.as_str(), f.extension(), f.mime))
        .collect();
    assert_eq!(
        summary,
        [
            ("memo-picture-1.pdf", "pdf", "application/pdf"),
            ("memo-picture-2.bin", "bin", "application/octet-stream"),
            ("memo-picture-3.pct", "pct", "image/x-pict"),
        ]
    );
    assert_eq!(files[0].bytes, b"%PDF-1.4 tiny");
    assert!(files[0].note.ends_with("; the stored PDF"), "{}", files[0].note);
    assert_eq!(files[1].bytes, b"RLE!");
    assert!(
        files[1]
            .note
            .ends_with("QuickTime 'rle ' image has no decoder, kept as stored"),
        "{}",
        files[1].note
    );
    assert!(
        files[2].note.contains("QuickTime 'rle ' image has no decoder"),
        "{}",
        files[2].note
    );
    assert_eq!(
        &files[2].bytes[..512],
        &[0u8; 512][..],
        "PICT files get the 512-byte header"
    );
}

/// A PICT holding a QuickTime JPEG: a picture that decodes.
fn photo() -> Vec<u8> {
    embedded(&quicktime_pict(6, 4, b"jpeg", &tiny_jpeg(6, 4, 400), false))
}

fn with_media(mut doc: Document) -> Document {
    doc.postscript = vec![
        PostScript {
            offset: 0x40,
            data: EPS.to_vec(),
        },
        PostScript {
            offset: 0x80,
            data: b"%!PS-Adobe-3.0 EPSF-3.0\rshowpage\r".to_vec(),
        },
    ];
    let pixel = |width| Bitmap {
        offset: 0x100,
        zone_id: 4,
        width,
        height: 1,
        bits_per_pixel: 8,
        row_bytes: 1,
        palette: vec![[0, 0, 0]],
        pixels: vec![0],
    };
    // A 1 x 1 bitmap encodes; one without width is no PNG.
    doc.bitmaps = vec![pixel(1), pixel(0)];
    doc
}

#[test]
fn eps_programs_become_eps_files_and_bitmaps_that_do_not_encode_are_left_out() {
    let doc = with_media(document(&[photo()]));
    let files = doc.picture_files("art");
    let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "art-picture-1.png",
            "art-bitmap-1.png",
            "art-eps-1.eps",
            "art-eps-2.eps"
        ]
    );
    assert_eq!(files[2].bytes, EPS);
    assert_eq!(files[2].mime, "application/postscript");
    assert_eq!(files[2].note, "EPS, bounding box 0 -2 72 36, at 0x40");
    assert_eq!(files[3].note, "EPS at 0x80");
}

#[test]
fn markdown_links_media_to_their_files_and_embeds_what_decodes() {
    let doc = with_media(document(&[photo(), qtim_record(b"rle ", b"RLE!")]));
    let some = |name: &str| Some(name.to_string());
    let links = MediaLinks::new(
        vec![some("p1.png"), None],
        vec![some("b1.png"), None],
        vec![some("e1.eps"), None],
    );
    let linked = doc
        .convert()
        .markdown_options(MarkdownOptions::default().media(MediaMode::Links(links)))
        .markdown();
    for expected in [
        "![picture 1](p1.png)",
        "\\[picture 2\\]",
        "![bitmap 1](b1.png)",
        "[EPS 1](e1.eps)",
        "\\[EPS 2\\]",
    ] {
        assert!(linked.contains(expected), "{expected} in {linked}");
    }
    let embedded = doc
        .convert()
        .markdown_options(MarkdownOptions::default().media(MediaMode::Embed))
        .markdown_document();
    assert!(
        embedded.text.contains("![picture 1](data:image/png;base64,"),
        "{}",
        embedded.text
    );
    assert!(
        embedded.text.contains("![bitmap 1](data:image/png;base64,"),
        "{}",
        embedded.text
    );
    assert!(embedded.text.contains("\\[EPS 1\\]"), "{}", embedded.text);
    assert_eq!(
        embedded.warnings,
        ["picture 2 could not be decoded; shown as a placeholder"]
    );
}
