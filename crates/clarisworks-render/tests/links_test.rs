//! Links and bookmarks in the PDF and HTML writers (ADR 0028): link annotations, named
//! destinations, the outline, `<a href>` and `id` anchors, and the URL allow-list.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Document, Encoding, Mark, MarkAnchor, MarkKind};
use clarisworks_render::{render_html, render_pdf};
use lopdf::Object;
use support::{document, text_frame, Run, TextFrameSpec};

fn mark(id: u16, name: &[u8], kind: MarkKind, start: u32, end: u32) -> Mark {
    Mark {
        offset: 0,
        id,
        name: name.to_vec(),
        kind,
        anchor: MarkAnchor::Text {
            zone_id: 1,
            start,
            end,
        },
    }
}

fn url(id: u16, target: &str, start: u32, end: u32) -> Mark {
    let target = target.as_bytes().to_vec();
    mark(id, b"link", MarkKind::Url { target }, start, end)
}

/// "Top\rVisit Claris\rEvil one\rData one\rBack to top": a bookmark on "Top", a URL link,
/// two refused URLs and a link back to the bookmark.
fn doc() -> Document {
    let mut chunk = b"Top\rVisit Claris\rEvil one\rData one\rBack to top".to_vec();
    chunk.push(0);
    let frame = text_frame(&TextFrameSpec::main(5, vec![&chunk]));
    let mut doc = parse(&document(5, &[frame])).unwrap();
    doc.marks = vec![
        mark(10, b"Top <b>", MarkKind::Bookmark, 0, 1),
        url(11, "http://www.claris.com/", 4, 16),
        url(12, "javascript:alert(1)", 17, 25),
        url(13, "data:text/html,<script>x</script>", 26, 34),
        mark(14, b"Back", MarkKind::DocumentLink { bookmark: Some(10) }, 35, 46),
    ];
    doc
}

#[test]
fn html_links_allowed_urls_and_bookmarks_and_drops_the_rest() {
    let html = render_html(&doc(), Encoding::MacRoman).unwrap();
    assert!(
        html.contains("<a href=\"http://www.claris.com/\" rel=\"noopener noreferrer\"><span"),
        "{html}"
    );
    assert!(html.contains("<span id=\"bookmark-0\" class=\"t"), "{html}");
    assert!(html.contains("<a href=\"#bookmark-0\" rel=\"noopener noreferrer\">"));
    assert_eq!(html.matches("<a href").count(), 2, "{html}");
    for refused in ["javascript", "data:text", "<script"] {
        assert!(!html.contains(refused), "{refused} in {html}");
    }
}

fn dict<'a>(pdf: &'a lopdf::Document, object: &'a Object) -> &'a lopdf::Dictionary {
    match object {
        Object::Reference(id) => pdf.get_dictionary(*id).unwrap(),
        Object::Dictionary(dict) => dict,
        other => panic!("not a dictionary: {other:?}"),
    }
}

#[test]
fn pdf_has_link_annotations_named_destinations_and_an_outline() {
    let bytes = render_pdf(&doc(), Encoding::MacRoman).unwrap();
    let pdf = lopdf::Document::load_mem(&bytes).unwrap();
    let page = *pdf.get_pages().values().next().unwrap();
    let annots = pdf.get_page_annotations(page).unwrap();
    assert_eq!(annots.len(), 2, "one URL link, one link to the bookmark");
    let uris: Vec<String> = annots
        .iter()
        .filter_map(|a| a.get(b"A").ok())
        .filter_map(|action| dict(&pdf, action).get(b"URI").ok())
        .map(|uri| String::from_utf8_lossy(uri.as_str().unwrap()).into_owned())
        .collect();
    assert_eq!(uris, ["http://www.claris.com/"]);
    let rect = annots[0].get(b"Rect").unwrap().as_array().unwrap();
    let height = rect[3].as_float().unwrap() - rect[1].as_float().unwrap();
    assert!(height > 5.0 && height < 30.0, "line-sized rectangle: {rect:?}");
    assert!(annots
        .iter()
        .any(|a| a.get(b"Dest").is_ok() || a.get(b"A").is_ok_and(|x| dict(&pdf, x).get(b"D").is_ok())));
    let catalog = pdf.catalog().unwrap();
    let outlines = dict(&pdf, catalog.get(b"Outlines").unwrap());
    let first = dict(&pdf, outlines.get(b"First").unwrap());
    let title = first.get(b"Title").unwrap().as_str().unwrap();
    assert!(String::from_utf8_lossy(title).contains("Top"), "{title:?}");
    let raw = String::from_utf8_lossy(&bytes);
    assert!(raw.contains("bookmark-0"), "named destination");
    assert!(!raw.contains("javascript") && !raw.contains("data:text"));
}

#[test]
fn documents_without_marks_have_no_annotations_or_outline() {
    let mut doc = doc();
    doc.marks.clear();
    let bytes = render_pdf(&doc, Encoding::MacRoman).unwrap();
    let pdf = lopdf::Document::load_mem(&bytes).unwrap();
    let page = *pdf.get_pages().values().next().unwrap();
    assert_eq!(pdf.get_page_annotations(page).unwrap_or_default().len(), 0);
    assert!(pdf.catalog().unwrap().get(b"Outlines").is_err());
}

fn title(item: &lopdf::Dictionary) -> String {
    String::from_utf8_lossy(item.get(b"Title").unwrap().as_str().unwrap()).into_owned()
}

#[test]
fn without_bookmarks_the_outline_lists_the_headings_nested_by_level() {
    let mut chunk = b"Big Title\rOne.\rTwo.\rThree.\rSmall Head\rFour.\rFive.\rSix.".to_vec();
    chunk.push(0);
    let run = |start, face, size| Run {
        start,
        font: 0,
        face,
        size,
    };
    let frame = text_frame(&TextFrameSpec {
        runs: vec![run(0, 1, 24), run(10, 0, 12), run(27, 1, 18), run(38, 0, 12)],
        ..TextFrameSpec::main(5, vec![&chunk])
    });
    let doc = parse(&document(5, &[frame])).unwrap();
    let bytes = render_pdf(&doc, Encoding::MacRoman).unwrap();
    let pdf = lopdf::Document::load_mem(&bytes).unwrap();
    let outlines = dict(&pdf, pdf.catalog().unwrap().get(b"Outlines").unwrap());
    let first = dict(&pdf, outlines.get(b"First").unwrap());
    assert_eq!(title(first), "Big Title");
    assert!(first.get(b"Next").is_err(), "one top-level heading");
    let child = dict(&pdf, first.get(b"First").unwrap());
    assert_eq!(title(child), "Small Head");
}
