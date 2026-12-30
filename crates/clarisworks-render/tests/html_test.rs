//! End to end: synthetic ClarisWorks files to HTML, checked against the layout model.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::model::RenderItem;
use clarisworks_render::{build_pages, render_html, write_html, HTML_CONTENT_SECURITY_POLICY};
use support::pict::{embedded, pict_v2};
use support::{document, text_frame, Run, TextFrameSpec};

fn body(text: &[u8], runs: Vec<Run>) -> Vec<u8> {
    let mut chunk = text.to_vec();
    chunk.push(0);
    let spec = TextFrameSpec {
        runs,
        ..TextFrameSpec::main(6, vec![&chunk])
    };
    text_frame(&spec)
}

/// "Dear <reader> & friends" with "friends" bold 18 pt, a second paragraph and a picture.
fn letter() -> Vec<u8> {
    let bold = Run {
        start: 17,
        font: 0,
        face: 1,
        size: 18,
    };
    let text = b"Dear <reader> & friends\rSecond paragraph\r";
    let mut file = document(6, &[body(text, vec![bold])]);
    file.extend_from_slice(&embedded(&pict_v2(40, 20)));
    file
}

#[test]
fn every_segment_of_the_layout_is_a_span_at_its_place() {
    let doc = parse(&letter()).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let html = write_html(&pages);
    assert_eq!(render_html(&doc, Encoding::MacRoman).unwrap(), html);
    assert!(html.contains(HTML_CONTENT_SECURITY_POLICY));
    assert_eq!(html.matches("<section class=\"page\"").count(), pages.len());

    let mut segments = 0;
    let mut last_at = 0;
    for item in &pages[0].items {
        let RenderItem::TextBlock(block) = item else {
            continue;
        };
        for line in &block.lines {
            for segment in &line.segments {
                let size = segment.style.size;
                let place = format!(
                    "left:{}pt;top:{}pt;font-size:{}pt",
                    trim(segment.x),
                    trim(line.baseline - size),
                    trim(size)
                );
                let at = html[last_at..]
                    .find(&place)
                    .unwrap_or_else(|| panic!("{place} in order in\n{html}"));
                last_at += at;
                segments += 1;
            }
        }
    }
    assert!(segments >= 3, "{segments} segments");
    assert!(html.contains("Dear &lt;reader&gt; &amp; "), "{html}");
    assert!(html.contains("<span class=\"t serif b\""), "bold run: {html}");
    assert!(html.contains(">Second paragraph</span>"));
    assert!(!html.contains("<reader>"));
    // The synthetic PICT is drawn as an image or, if the decoder declines it, as the grey
    // placeholder outline: either way exactly one picture.
    let images = html.matches("src=\"data:image/png;base64,").count();
    let placeholders = html.matches("<rect ").count();
    assert_eq!(images + placeholders, 1, "{html}");
}

/// The writer's number format, for the expected strings.
fn trim(value: f32) -> String {
    let text = format!("{:.2}", (f64::from(value) * 100.0).round() / 100.0);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[test]
fn text_outside_the_pdf_fonts_stays_real_text_in_html() {
    let doc = parse(&document(6, &[body(b"\x93\xfa\x96\x7b ok", vec![])])).unwrap();
    let html = render_html(&doc, Encoding::ShiftJis).unwrap();
    assert!(html.contains(">日本 ok</span>"), "{html}");
}

#[test]
fn hostile_text_cannot_leave_the_text_node() {
    let attack = b"</span></section><script>alert(1)</script><img src=x onerror=alert(2)>\"'";
    let doc = parse(&document(6, &[body(attack, vec![])])).unwrap();
    let html = render_html(&doc, Encoding::MacRoman).unwrap();
    for forbidden in ["<script", "<img src=x", "onerror=alert(2)>"] {
        assert!(!html.contains(forbidden), "{forbidden} in {html}");
    }
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

#[test]
fn truncated_documents_still_render() {
    let file = letter();
    for len in 0..=file.len() {
        if let Ok(doc) = parse(&file[..len]) {
            let html = render_html(&doc, Encoding::MacRoman).unwrap();
            assert!(html.ends_with("</body></html>\n"));
        }
    }
}

#[test]
fn a_page_that_shows_part_of_itself_cuts_its_items_in_a_full_page_box() {
    use clarisworks_render::model::{PageSize, Rect, RenderPage};
    let page = RenderPage {
        size: PageSize {
            width: 612.0,
            height: 792.0,
        },
        items: vec![],
        clip: Some(Rect {
            x: 36.0,
            y: 36.0,
            width: 540.0,
            height: 720.0,
        }),
    };
    let html = write_html(&[page]);
    assert!(
        html.contains("<div class=\"pc\" style=\"clip-path:inset(36pt 36pt 36pt 36pt)\"></div></section>")
    );
}

#[test]
fn a_reduced_page_is_its_sheet_with_the_content_scaled_onto_it_as_in_the_pdf() {
    let doc = parse(&letter()).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let mut info = clarisworks_render::DocumentInfo::default();
    info.print_scale = Some(clarisworks_render::PrintScale(0.5));
    let html = clarisworks_render::write_html_with_info(
        &pages,
        "t",
        &info,
        clarisworks_render::HtmlImages::Original,
    );
    let size = pages[0].size;
    assert!(
        html.contains(&format!(
            "style=\"width:{}pt;height:{}pt\"><div class=\"sc\"",
            size.width / 2.0,
            size.height / 2.0
        )),
        "{html}"
    );
    assert!(html.contains(";transform:scale(0.5)\">"), "{html}");
    assert!(
        !write_html(&pages).contains("class=\"sc\""),
        "unscaled pages have no wrapper"
    );
}
