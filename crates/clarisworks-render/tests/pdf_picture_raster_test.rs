//! QuickTime `'PDF '` pictures are drawn as pixels outside the PDF writer: HTML (both image
//! modes), Markdown media, SVG and PNG files show page 1 of the stored PDF (ADR 0047).

mod pdf_support;

use clarisworks::{Frame, Picture, PictureFormat, PictureKind, QuickTimeImage};
use clarisworks_render::model::{ImageItem, PageSize, Rect, RenderItem, RenderPage};
use clarisworks_render::{decode_picture, picture_png, write_html_with, HtmlImages};
use pdf_support::square_pdf;

/// A QTIM record holding `pdf`, as AppleWorks 6 stores a pasted PDF.
fn pdf_picture(pdf: &[u8]) -> Picture {
    let mut data = b"QTIM\0\x01\0\x01PDF ".to_vec();
    data.extend_from_slice(&u32::try_from(pdf.len()).unwrap().to_be_bytes());
    data.extend_from_slice(pdf);
    Picture {
        offset: 0x40,
        kind: PictureKind::Embedded,
        format: PictureFormat::QuickTimeRecord,
        version: 0,
        frame: Frame {
            top: 0,
            left: 0,
            bottom: 0,
            right: 0,
        },
        quicktime: Some(QuickTimeImage {
            codec: "PDF ".into(),
            width: 0,
            height: 0,
            depth: None,
            payload: 16..16 + pdf.len(),
        }),
        data,
    }
}

/// (width, height, RGBA pixels) of a PNG file.
fn png_pixels(png: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    let rgba = pixels
        .chunks(channels)
        .flat_map(|p| {
            if channels == 4 {
                [p[0], p[1], p[2], p[3]]
            } else {
                [p[0], p[1], p[2], 255]
            }
        })
        .collect();
    (info.width, info.height, rgba)
}

fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let digits: Vec<u8> = text.bytes().filter(|&c| c != b'=').map(value).collect();
    let mut out = Vec::new();
    for group in digits.chunks(4) {
        let bits = group
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, &d)| acc | u32::from(d) << (18 - 6 * i));
        out.extend_from_slice(&bits.to_be_bytes()[1..group.len()]);
    }
    out
}

/// The single picture of an HTML page, decoded.
fn html_picture(html: &str) -> (u32, u32, Vec<u8>) {
    let start = html.find("src=\"data:image/png;base64,").expect("a PNG data URI") + 27;
    let end = start + html[start..].find('"').unwrap();
    png_pixels(&unbase64(&html[start..end]))
}

/// Asserts a portrait raster of the `/Rotate 270` square page: red at the bottom right.
fn assert_rotated_square(width: u32, height: u32, rgba: &[u8]) {
    let pixel = |x: u32, y: u32| &rgba[((y * width + x) * 4) as usize..][..4];
    assert!(height > width, "{width}x{height}");
    let red = pixel(width - 2, height - 2);
    assert!(red[0] > 200 && red[2] < 50, "{red:?}");
    let blue = pixel(1, 1);
    assert!(blue[0] < 50 && blue[2] > 200, "{blue:?}");
}

fn page_with(picture: &Picture) -> RenderPage {
    let image = decode_picture(picture).expect("the PDF picture loads");
    let rect = Rect {
        x: 10.0,
        y: 10.0,
        width: 100.0,
        height: 200.0,
    };
    RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![RenderItem::Image(ImageItem {
            rect,
            image,
            rotation: None,
            mirrored: false,
        })],
        clip: None,
    }
}

#[test]
fn html_shows_the_pdf_page_at_two_pixels_per_frame_point_on_screen() {
    let pages = [page_with(&pdf_picture(&square_pdf(40, 20, "/Rotate 270")))];
    let (width, height, rgba) = html_picture(&write_html_with(&pages, "t", HtmlImages::FitToFrame));
    assert_eq!((width, height), (200, 400));
    assert_rotated_square(width, height, &rgba);
}

#[test]
fn html_keeps_the_pdf_page_at_300_dpi_by_default() {
    let pages = [page_with(&pdf_picture(&square_pdf(40, 20, "/Rotate 270")))];
    let (width, height, rgba) = html_picture(&write_html_with(&pages, "t", HtmlImages::Original));
    assert_eq!((width, height), (83, 166));
    assert_rotated_square(width, height, &rgba);
}

#[test]
fn png_files_and_svg_pictures_are_the_pdf_page_at_full_resolution() {
    let png = picture_png(&pdf_picture(&square_pdf(40, 20, "/Rotate 270"))).expect("a PNG");
    let (width, height, rgba) = png_pixels(&png);
    assert_eq!((width, height), (83, 166));
    assert_rotated_square(width, height, &rgba);
}

#[test]
fn a_damaged_pdf_keeps_the_grey_stand_in() {
    let mut broken = square_pdf(40, 20, "");
    broken.truncate(30);
    let picture = pdf_picture(&broken);
    assert!(picture_png(&picture).is_err());
    if let Some(image) = decode_picture(&picture) {
        let pages = [RenderPage {
            size: PageSize {
                width: 100.0,
                height: 100.0,
            },
            items: vec![RenderItem::Image(ImageItem {
                rect: Rect::default(),
                image,
                rotation: None,
                mirrored: false,
            })],
            clip: None,
        }];
        let (width, height, _) = html_picture(&write_html_with(&pages, "t", HtmlImages::Original));
        assert_eq!((width, height), (1, 1));
    }
}
