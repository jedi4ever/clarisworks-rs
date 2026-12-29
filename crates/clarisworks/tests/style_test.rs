mod support;

use clarisworks::{parse, Alignment, FontEncoding, LineSpacing, Rgb, TabAlignment};
use support::rulers::{ruler_record, RulerSpec};
use support::styles::{
    document_start, font_name_record, style_record, style_zone_and_end_table, tagged_list, PageSpec,
};
use support::{text_frame, Run, TextFrameSpec};

fn body_frame(generation: u8, paragraphs: Vec<(u32, i16)>) -> Vec<u8> {
    let mut spec = TextFrameSpec::main(generation, vec![b"One\rTwo\0"]);
    spec.paragraphs = paragraphs;
    spec.runs = vec![Run {
        start: 0,
        font: 1,
        face: 0,
        size: 12,
    }];
    spec.colors = vec![6];
    text_frame(&spec)
}

#[test]
fn reads_page_size_margins_and_doc_info_for_every_generation() {
    for generation in [1u8, 2, 4, 5, 6] {
        let mut spec = PageSpec::letter(generation);
        spec.header_id = 2;
        spec.footer_id = 3;
        spec.pages = (1, 4);
        let mut bytes = document_start(&spec);
        bytes.extend_from_slice(&body_frame(generation, vec![]));
        let page = parse(&bytes).unwrap().page.expect("page setup");
        assert_eq!((page.width_pt, page.height_pt), (612.0, 792.0), "v{generation}");
        let m = page.margins;
        assert_eq!((m.top, m.left, m.bottom, m.right), (72.0, 54.0, 36.0, 18.0));
        assert_eq!((page.header_zone, page.footer_zone), (Some(2), Some(3)));
        assert_eq!((page.pages_across, page.pages_down), (Some(1), Some(4)));
        let print = page.print.expect("print record");
        assert_eq!((print.paper.bottom, print.paper.right), (774, 594));
        assert_eq!(print.vertical_dpi, 72);
    }
}

#[test]
fn a_file_without_doc_header_has_no_page_setup() {
    let bytes = support::document(5, &[body_frame(5, vec![])]);
    let doc = parse(&bytes).unwrap();
    assert!(doc.page.is_none());
    assert!(doc.fonts.is_empty() && doc.rulers.is_empty());
}

#[test]
fn colours_come_from_the_default_palette() {
    let bytes = support::document(5, &[body_frame(5, vec![])]);
    let run = parse(&bytes).unwrap().text_frames[0].runs[0];
    assert_eq!(run.color, Some(Rgb { r: 0xdd, g: 0, b: 0 }));
}

fn style_lists(generation: u8) -> Vec<Vec<u8>> {
    let centered = ruler_record(
        generation,
        &RulerSpec {
            align_and_spacing: if generation == 6 { 0x2000 } else { 0x4000 } | (2 << 3),
            indents: [18, 36, -4],
            space_before: 6,
            space_after: 12,
            tabs: vec![(72, if generation == 6 { 0x40 } else { 0x80 } | 1)],
        },
    );
    let plain = ruler_record(
        generation,
        &RulerSpec {
            align_and_spacing: 0,
            indents: [0; 3],
            space_before: 0,
            space_after: 0,
            tabs: vec![],
        },
    );
    let ruler_size = u16::try_from(plain.len()).unwrap();
    vec![
        tagged_list(*b"STYL", 28, &[&style_record(0, 0), &style_record(1, -1)]),
        tagged_list(*b"RULR", ruler_size, &[&plain, &centered]),
        tagged_list(*b"LKUP", 2, &[&[0, 0], &[0, 1]]),
        tagged_list(*b"NAME", 36, &[b"\0\0\x07Default"]),
        tagged_list(
            *b"FNTM",
            68,
            &[
                &font_name_record(21, 2, b"Helvetica"),
                &font_name_record(3, 2, b"Geneva"),
            ],
        ),
    ]
}

#[test]
fn reads_fonts_rulers_and_styles_from_the_style_zone() {
    for generation in [4u8, 5, 6] {
        let mut bytes = document_start(&PageSpec::letter(generation));
        bytes.extend_from_slice(&body_frame(generation, vec![(0, 0), (4, 1)]));
        let at = bytes.len();
        bytes.extend_from_slice(&style_zone_and_end_table(
            generation,
            at,
            &style_lists(generation),
        ));
        let doc = parse(&bytes).unwrap();
        assert_eq!(doc.fonts.len(), 2, "v{generation}");
        assert_eq!((doc.fonts[1].id, doc.fonts[1].script), (3, 2));
        assert_eq!(doc.font_name(1), Some(&b"Geneva"[..]));
        assert_eq!(doc.font_name(7), None);
        assert_eq!(doc.font_encoding_hint(0), Some(FontEncoding::Roman));
        assert_eq!(doc.font_encoding_hint(7), None);
        assert_eq!(doc.rulers.len(), 2);
        let ruler = &doc.rulers[1];
        assert_eq!(ruler.alignment, Alignment::Center);
        assert_eq!(
            (ruler.first_line_indent, ruler.left_indent, ruler.right_indent),
            (18.0, 36.0, -4.0)
        );
        assert_eq!(ruler.line_spacing, Some(LineSpacing::Proportional(2.0)));
        assert_eq!((ruler.space_before, ruler.space_after), (6.0, 12.0));
        assert_eq!(ruler.tabs.len(), 1);
        assert_eq!(
            (ruler.tabs[0].position, ruler.tabs[0].alignment),
            (72.0, TabAlignment::Right)
        );
        assert_eq!(ruler.tabs[0].leader, Some(b'.'));
        let frame = doc.main_text_frame().unwrap();
        let ids: Vec<_> = frame.paragraphs.iter().map(|p| p.ruler_id).collect();
        assert_eq!(ids, vec![Some(0), Some(1)]);
        assert_eq!(doc.paragraph_ruler(&frame.paragraphs[1]), Some(ruler));
        assert_eq!(doc.styles.style_name(0), Some(&b"Default"[..]));
        assert_eq!(doc.styles.style_name(1), None);
    }
}

#[test]
fn reads_v1_and_v2_rulers_before_the_print_info_and_mac_font_numbers() {
    for generation in [1u8, 2] {
        let mut spec = PageSpec::letter(generation);
        let right = RulerSpec {
            align_and_spacing: 0x8000,
            indents: [0, 10, 0],
            space_before: 3,
            space_after: 0,
            tabs: vec![],
        };
        spec.rulers = vec![ruler_record(generation, &right), ruler_record(generation, &right)];
        let mut bytes = document_start(&spec);
        bytes.extend_from_slice(&body_frame(generation, vec![(0, 1)]));
        let doc = parse(&bytes).unwrap();
        assert_eq!(doc.rulers.len(), 2, "v{generation}");
        assert_eq!(doc.rulers[1].alignment, Alignment::Right);
        assert_eq!(
            doc.rulers[1].space_before,
            if generation == 1 { 0.0 } else { 3.0 }
        );
        assert_eq!(doc.main_text_frame().unwrap().paragraphs[0].ruler_id, Some(1));
        assert_eq!(doc.font_name(21), Some(&b"Helvetica"[..]));
        assert_eq!(doc.font_name(1), Some(&b"Geneva"[..]));
        assert_eq!(doc.font_encoding_hint(23), Some(FontEncoding::Symbol));
        assert_eq!(doc.font_encoding_hint(0x4101), Some(FontEncoding::Japanese));
    }
}

#[test]
fn truncating_a_styled_file_at_every_length_never_panics() {
    let mut bytes = document_start(&PageSpec::letter(6));
    bytes.extend_from_slice(&body_frame(6, vec![(0, 1)]));
    let at = bytes.len();
    bytes.extend_from_slice(&style_zone_and_end_table(6, at, &style_lists(6)));
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
    let mut spec = PageSpec::letter(2);
    spec.rulers = vec![ruler_record(
        2,
        &RulerSpec {
            align_and_spacing: 0,
            indents: [0; 3],
            space_before: 0,
            space_after: 0,
            tabs: vec![(1, 0)],
        },
    )];
    let bytes = document_start(&spec);
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}
