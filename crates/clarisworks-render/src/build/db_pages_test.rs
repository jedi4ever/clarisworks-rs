use super::*;
use clarisworks::LayoutPart;

fn layout(parts: &[(PartKind, u16)]) -> DatabaseLayout {
    DatabaseLayout {
        name: b"L".to_vec(),
        graphics_zone: 2,
        columns: 1,
        parts: parts
            .iter()
            .map(|&(kind, height)| LayoutPart { kind, key: 0, height })
            .collect(),
    }
}

const CONTENT: Rect = Rect {
    x: 36.0,
    y: 36.0,
    width: 540.0,
    height: 720.0,
};

fn no_key(_: u8, _: usize) -> String {
    String::new()
}

fn pages(bands: &[Band]) -> usize {
    bands.iter().map(|b| b.page + 1).max().unwrap_or(0)
}

#[test]
fn stacks_bodies_under_the_header_and_breaks_pages_by_body_height() {
    // Header 100 + 3 bodies of 209 = 727 > 720: two bodies per page.
    let form = layout(&[(PartKind::Header, 100), (PartKind::Body, 209)]);
    let bands = layout_bands(&form, &[4, 2, 0, 1, 3], &no_key, CONTENT);
    assert_eq!(pages(&bands), 3);
    let first_page: Vec<_> = bands.iter().filter(|b| b.page == 0).collect();
    assert_eq!(first_page[0].kind, PartKind::Header);
    assert_eq!(first_page[0].shift, 36.0);
    // The body's layout top is 100; the first record prints right under the header.
    assert_eq!((first_page[1].record, first_page[1].shift), (Some(4), 36.0));
    assert_eq!(
        (first_page[2].record, first_page[2].shift),
        (Some(2), 36.0 + 209.0)
    );
    assert_eq!(first_page.len(), 4 - 1);
}

#[test]
fn prints_the_footer_at_the_bottom_and_the_grand_summary_after_the_records() {
    let report = layout(&[
        (PartKind::Header, 50),
        (PartKind::Body, 20),
        (PartKind::TrailingGrandSummary, 30),
        (PartKind::Footer, 20),
    ]);
    let bands = layout_bands(&report, &[0, 1], &no_key, CONTENT);
    let footer = bands.iter().find(|b| b.kind == PartKind::Footer).unwrap();
    // Footer layout top 100, printed at 36 + 720 - 20.
    assert_eq!(footer.shift, 736.0 - 100.0);
    let summary = bands
        .iter()
        .find(|b| b.kind == PartKind::TrailingGrandSummary)
        .unwrap();
    // After the header (36 + 50) and two bodies; the summary's layout top is 70.
    assert_eq!(summary.shift, 36.0 + 50.0 + 40.0 - 70.0);
}

#[test]
fn a_page_holds_one_body_even_when_it_runs_past_the_bottom() {
    let slide = layout(&[
        (PartKind::Header, 122),
        (PartKind::Body, 314),
        (PartKind::Footer, 290),
    ]);
    let bands = layout_bands(&slide, &[0, 1, 2], &no_key, CONTENT);
    assert_eq!(pages(&bands), 3);
}

#[test]
fn a_header_taller_than_the_page_prints_the_first_page_only() {
    let intro = layout(&[(PartKind::Header, 1018), (PartKind::Body, 619)]);
    let bands = layout_bands(&intro, &[0, 1, 2], &no_key, CONTENT);
    assert_eq!(bands.len(), 1);
    let no_body = layout(&[(PartKind::Header, 500), (PartKind::Body, 0)]);
    assert_eq!(layout_bands(&no_body, &[0, 1], &no_key, CONTENT).len(), 1);
}

#[test]
fn prints_a_sub_summary_after_each_group_of_the_sort_field() {
    let report = layout(&[
        (PartKind::Header, 50),
        (PartKind::Body, 20),
        (PartKind::TrailingSubSummary, 30),
    ]);
    let category = |_: u8, record: usize| {
        if record < 2 {
            "a".to_string()
        } else {
            "b".to_string()
        }
    };
    let bands = layout_bands(&report, &[0, 1, 2], &category, CONTENT);
    let kinds: Vec<_> = bands.iter().map(|b| (b.kind, b.group)).collect();
    assert_eq!(
        kinds,
        vec![
            (PartKind::Header, None),
            (PartKind::Body, None),
            (PartKind::Body, None),
            (PartKind::TrailingSubSummary, Some((0, 2))),
            (PartKind::Body, None),
            (PartKind::TrailingSubSummary, Some((2, 3))),
        ]
    );
    // The second sub-summary sits after three bodies and one sub-summary; its top is 70.
    assert_eq!(bands[5].shift, 36.0 + 50.0 + 60.0 + 30.0 - 70.0);
}
