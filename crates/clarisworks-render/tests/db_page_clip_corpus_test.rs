//! A printed database page is cut to the printer's imageable area (ADR 0063), on public
//! `notsort.db` (`make corpus`; skipped when absent) with a value or a setting changed:
//! its print record has a vertical resolution of 0, so the area comes from the horizontal
//! one (30 pt left, 31 pt top of the US Letter page), and its name column starts at x 9,
//! left of the area.

use clarisworks::{parse, CellValue, Document, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{Rect, RenderItem, RenderPage};

fn notsort() -> Option<Document> {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files/dexvert/notsort.db");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: {} not found (run make corpus)", path.display());
        return None;
    };
    Some(parse(&bytes).expect("notsort.db parses"))
}

fn first_page(doc: &Document) -> RenderPage {
    build_pages(doc, Encoding::MacRoman).expect("builds").remove(0)
}

/// The text of each line of a text item (a block, or a clipped block's cells).
fn lines(item: &RenderItem) -> Vec<String> {
    let blocks: Vec<_> = match item {
        RenderItem::TextBlock(block) => vec![block],
        RenderItem::Table(table) => table.cells.iter().collect(),
        _ => Vec::new(),
    };
    let segments =
        |line: &clarisworks_render::model::TextLine| line.segments.iter().map(|s| s.text.as_str()).collect();
    blocks.into_iter().flat_map(|b| &b.lines).map(segments).collect()
}

fn item_starting<'a>(page: &'a RenderPage, text: &str) -> &'a RenderItem {
    page.items
        .iter()
        .find(|item| lines(item).first().is_some_and(|l| l.starts_with(text)))
        .unwrap_or_else(|| panic!("an item starting with {text:?}"))
}

fn name_column(doc: &Document) -> Vec<String> {
    first_page(doc)
        .items
        .iter()
        .filter_map(|item| lines(item).first().cloned())
        .filter(|text| {
            std::path::Path::new(text)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("mov"))
        })
        .collect()
}

#[test]
fn a_long_value_left_of_the_area_is_cut_at_the_area_and_at_its_box_bottom() {
    let Some(mut doc) = notsort() else { return };
    let db = &mut doc.databases[0];
    let row = db
        .records
        .iter()
        .position(|r| r[0] == CellValue::Text(b"dolphin.mov".to_vec()));
    db.records[row.expect("the dolphin record")][0] =
        CellValue::Text(b"dolphin jumping high in the air.mov".to_vec());
    let page = first_page(&doc);
    let RenderItem::Table(table) = item_starting(&page, "dolphin") else {
        panic!("a clipped value");
    };
    // Both lines are kept; the field's clip (its box, 74 + 14 tall, widened sideways) loses
    // what lies left of the area, so the value prints cut at x 30 and below y 88.
    assert_eq!(
        lines(&RenderItem::Table(table.clone())),
        ["dolphin jumping high in ", "the air.mov"]
    );
    let cell = table.cells[0].rect;
    assert_eq!((cell.x, cell.y + cell.height), (9.0, 88.0));
    let clip = table.clips[0];
    assert_eq!(
        clip,
        Rect {
            x: 30.0,
            y: 38.0,
            width: 132.0,
            height: 50.0
        }
    );
}

#[test]
fn without_a_print_record_nothing_is_cut_to_an_area() {
    let Some(mut doc) = notsort() else { return };
    // With the record, the "Name" heading (x 29) crosses the area's left side and is cut.
    let page = first_page(&doc);
    let RenderItem::Table(table) = item_starting(&page, "Name") else {
        panic!("the heading cut to the area");
    };
    assert_eq!(table.clips[0].x, 30.0);
    doc.page.as_mut().expect("a page setup").print = None;
    let page = first_page(&doc);
    let RenderItem::TextBlock(block) = item_starting(&page, "Name") else {
        panic!("the heading whole");
    };
    assert_eq!(block.rect.x, 29.0);
    let RenderItem::TextBlock(name) = item_starting(&page, "dolphin.mov") else {
        panic!("the name whole");
    };
    assert_eq!(name.rect.x, 9.0);
}

#[test]
fn without_a_record_list_records_print_in_table_order() {
    let Some(mut doc) = notsort() else { return };
    assert_eq!(name_column(&doc)[..2], ["dolphin.mov", "theflip.mov"]);
    let db = &mut doc.databases[0];
    let first: Vec<String> = db.records[..2]
        .iter()
        .map(|r| match &r[0] {
            CellValue::Text(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            other => panic!("a name, not {other:?}"),
        })
        .collect();
    db.record_order.clear();
    assert_eq!(name_column(&doc)[..2], first[..]);
}

#[test]
fn a_field_without_its_layout_entry_prints_its_frame_only() {
    let Some(mut doc) = notsort() else { return };
    let shapes = |page: &RenderPage| {
        page.items
            .iter()
            .filter(|i| matches!(i, RenderItem::Shape(_)))
            .count()
    };
    let before = first_page(&doc);
    assert_eq!(name_column(&doc)[0], "dolphin.mov");
    let db = &mut doc.databases[0];
    db.layout_fields.retain(|field| field.field != 0);
    let after = first_page(&doc);
    assert_eq!(
        name_column(&doc),
        Vec::<String>::new(),
        "no names without the name field's entry"
    );
    assert_eq!(shapes(&after), shapes(&before), "every field keeps its frame");
    assert!(lines(item_starting(&after, "Dolphin jumping"))[0].starts_with("Dolphin jumping in the air"));
}
