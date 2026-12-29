mod support;

use clarisworks::{palette_color, parse, Generation};
use support::table::{pascal, sheet_cell_v5, spreadsheet_document, stored};
use support::table_styles::{sheet_with_styles, with_column_widths};

#[test]
fn cells_keep_their_style_and_resolve_its_fill() {
    let doc = parse(&sheet_with_styles()).unwrap();
    let sheet = doc.main_spreadsheet().unwrap();
    let styles: Vec<Option<i16>> = sheet.cells.iter().map(|c| c.style).collect();
    assert_eq!(styles, vec![Some(7), Some(1)]);
    assert_eq!(doc.styles.graphics.len(), 2);
    assert_eq!(doc.cell_fill(1), palette_color(Generation::AppleWorks6, 6));
    assert_eq!(doc.cell_fill(0), None, "style without a graphic style");
    assert_eq!(doc.cell_fill(7), None, "unknown lookup id");
}

#[test]
fn truncated_styled_sheets_never_panic() {
    let bytes = sheet_with_styles();
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len]);
    }
}

#[test]
fn reads_the_256_column_widths_after_the_zone_header_in_points() {
    for (generation, at) in [(5u8, 76usize), (6, 72)] {
        let sheet = spreadsheet_document(generation, &[stored(0, 0, sheet_cell_v5(3, &pascal(b"x")))]);
        let doc = parse(&with_column_widths(sheet, at, 50)).unwrap();
        let widths = &doc.main_spreadsheet().unwrap().column_widths;
        assert_eq!(widths.len(), 256, "v{generation}");
        assert_eq!((widths[0], widths[1], widths[2]), (72, 100, 72), "v{generation}");
    }
}
