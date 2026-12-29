//! The table hook: spreadsheet and database documents as paginated `RenderItem::Table`s.

#[path = "../../clarisworks/tests/support/mod.rs"]
mod support;

use clarisworks::{parse, Encoding};
use clarisworks_render::build_pages;
use clarisworks_render::model::{RenderItem, RenderPage, TableItem};
use support::table::{extended, pascal, sheet_cell_v5, spreadsheet_document, stored};
use support::table_db::{database_document, db_number, db_text};

fn tables(page: &RenderPage) -> Vec<&TableItem> {
    page.items
        .iter()
        .filter_map(|item| match item {
            RenderItem::Table(table) => Some(table),
            _ => None,
        })
        .collect()
}

fn cell_texts(table: &TableItem) -> Vec<String> {
    table
        .cells
        .iter()
        .map(|cell| {
            cell.lines
                .iter()
                .flat_map(|l| l.segments.iter().map(|s| s.text.as_str()))
                .collect()
        })
        .collect()
}

#[test]
fn a_spreadsheet_becomes_a_grid_that_continues_on_the_next_page() {
    let mut cells = vec![stored(0, 0, sheet_cell_v5(3, &pascal(b"Item")))];
    for row in 1..120u16 {
        cells.push(stored(1, row, sheet_cell_v5(2, &extended(i64::from(row) * 10))));
    }
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(pages.len() >= 2, "{} pages", pages.len());
    let first = tables(&pages[0]);
    assert_eq!(first.len(), 1);
    let table = first[0];
    assert!(table.grid);
    assert_eq!(table.column_widths.len(), 2);
    assert!(table.column_widths.iter().all(|w| *w > 0.0 && *w <= 200.0));
    assert_eq!((table.rect.x, table.rect.y), (72.0, 72.0));
    assert!(table.rect.bottom() <= 792.0 - 72.0 + 0.01);
    let texts = cell_texts(table);
    assert_eq!(texts[0], "Item");
    assert!(texts.contains(&"10".to_string()), "{texts:?}");
    // Numbers are right-aligned in their column.
    let ten = &table.cells[texts.iter().position(|t| t == "10").unwrap()];
    let segment = &ten.lines[0].segments[0];
    assert!((segment.x + segment.width - ten.rect.right()).abs() < 4.0);
    let rows: usize = pages.iter().flat_map(tables).map(|t| t.row_heights.len()).sum();
    assert_eq!(rows, 120);
    assert!(cell_texts(tables(&pages[1])[0]).contains(&"1190".to_string()) || pages.len() > 2);
}

#[test]
fn a_database_shows_field_names_above_its_records_on_every_page() {
    let fields: [(&[u8], u8); 2] = [(b"Name", 0), (b"Age", 1)];
    let mut cells = Vec::new();
    for record in 0..80u16 {
        cells.push(stored(0, record, db_text(5, b"Ann")));
        cells.push(stored(1, record, db_number(5, 42)));
    }
    let doc = parse(&database_document(5, &fields, &cells)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(pages.len() >= 2);
    for page in &pages {
        let texts = cell_texts(tables(page)[0]);
        assert_eq!(&texts[..2], ["Name", "Age"]);
        assert!(tables(page)[0].cells[0].lines[0].segments[0].style.bold);
    }
    let records: usize = pages
        .iter()
        .flat_map(tables)
        .map(|t| t.row_heights.len() - 1)
        .sum();
    assert_eq!(records, 80);
}

#[test]
fn wide_tables_continue_across_pages() {
    let cells: Vec<_> = (0..40u16)
        .map(|column| stored(column, 0, sheet_cell_v5(3, &pascal(b"A wide heading text"))))
        .collect();
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    assert!(pages.len() >= 2);
    let columns: usize = pages.iter().flat_map(tables).map(|t| t.column_widths.len()).sum();
    assert_eq!(columns, 40);
    for table in pages.iter().flat_map(tables) {
        assert!(table.rect.right() <= 612.0 - 72.0 + 0.01);
    }
}

#[test]
fn long_text_spills_into_empty_cells_to_its_right() {
    let cells = vec![
        stored(
            0,
            0,
            sheet_cell_v5(3, &pascal(b"A title that is much longer than its column")),
        ),
        stored(0, 1, sheet_cell_v5(3, &pascal(b"x"))),
        stored(2, 1, sheet_cell_v5(2, &extended(5))),
    ];
    let doc = parse(&spreadsheet_document(5, &cells)).unwrap();
    let pages = build_pages(&doc, Encoding::MacRoman).unwrap();
    let table = tables(&pages[0])[0];
    assert!(table.column_widths[0] < 60.0, "{:?}", table.column_widths);
    let title = &table.cells[0];
    assert!(
        title.rect.width > table.column_widths[0] * 2.0,
        "{:?}",
        title.rect
    );
    assert_eq!(
        cell_texts(table)[0],
        "A title that is much longer than its column"
    );
}

#[test]
fn truncated_tables_never_panic() {
    let cells = vec![
        stored(0, 0, sheet_cell_v5(3, &pascal(b"x"))),
        stored(3, 2, sheet_cell_v5(2, &extended(5))),
    ];
    let file = spreadsheet_document(5, &cells);
    for len in 0..=file.len() {
        if let Ok(doc) = parse(&file[..len]) {
            let _ = build_pages(&doc, Encoding::MacRoman).unwrap();
        }
    }
}
