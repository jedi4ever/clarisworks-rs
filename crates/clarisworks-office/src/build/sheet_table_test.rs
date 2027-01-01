use super::*;
use crate::docx::model::Piece;
use clarisworks_render::model::{TextLine, TextSegment};
use clarisworks_render::style::Alignment;
use clarisworks_render::style::TextStyle;

fn block(x: f32, y: f32, width: f32, words: &[(f32, &str)]) -> TextBlock {
    TextBlock {
        rect: Rect {
            x,
            y,
            width,
            height: 14.0,
        },
        lines: vec![TextLine {
            baseline: y + 11.0,
            segments: words
                .iter()
                .map(|(at, text)| TextSegment {
                    x: *at,
                    width: 6.0 * f32::from(u8::try_from(text.len()).unwrap()),
                    text: (*text).into(),
                    style: TextStyle::default(),
                    inline: None,
                    field: None,
                })
                .collect(),
        }],
        rotation: None,
    }
}

fn table(cells: Vec<TextBlock>) -> TableItem {
    TableItem {
        rect: Rect {
            x: 50.0,
            y: 100.0,
            width: 200.0,
            height: 28.0,
        },
        column_widths: vec![100.0, 100.0],
        row_heights: vec![14.0, 14.0],
        cells,
        clips: Vec::new(),
        grid: true,
    }
}

fn alignment(table: &Table, row: usize, column: usize) -> Alignment {
    table.rows[row].cells[column].paragraphs[0].format.alignment
}

#[test]
fn cells_land_in_their_row_and_column_aligned_as_drawn() {
    let item = table(vec![
        block(50.0, 100.0, 100.0, &[(52.0, "left")]),
        block(150.0, 100.0, 100.0, &[(220.0, "right")]),
        block(50.0, 114.0, 100.0, &[(82.0, "mid"), (100.0, "dle")]),
        block(400.0, 400.0, 10.0, &[(400.0, "outside")]),
    ]);
    let found = floating_table(&item).unwrap();
    assert_eq!(found.position, Some((50.0, 100.0)));
    assert_eq!(found.rows.len(), 2);
    assert_eq!(found.rows[0].height, Some(14.0));
    assert_eq!(alignment(&found, 0, 0), Alignment::Left);
    assert_eq!(alignment(&found, 0, 1), Alignment::Right);
    assert_eq!(alignment(&found, 1, 0), Alignment::Center);
    assert_eq!(found.rows[1].cells[1].paragraphs.len(), 0);
    let Piece::Text(text, _) = &found.rows[1].cells[0].paragraphs[0].runs[1] else {
        panic!("text expected");
    };
    assert_eq!(text, " dle");
}

#[test]
fn an_empty_grid_is_no_table() {
    let mut item = table(Vec::new());
    item.row_heights.clear();
    assert!(floating_table(&item).is_none());
    assert_eq!(slot(&[10.0, 10.0], 15.0), Some(1));
    assert_eq!(slot(&[10.0], -5.0), None);
}

fn spill_table(cells: Vec<TextBlock>) -> TableItem {
    TableItem {
        rect: Rect {
            x: 50.0,
            y: 100.0,
            width: 240.0,
            height: 14.0,
        },
        column_widths: vec![40.0, 100.0, 100.0],
        row_heights: vec![14.0],
        cells,
        clips: Vec::new(),
        grid: false,
    }
}

fn text_of(cell: &Cell) -> String {
    cell.paragraphs
        .iter()
        .flat_map(|p| &p.runs)
        .filter_map(|piece| match piece {
            Piece::Text(text, _) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn right_aligned_text_with_room_to_its_left_stays_in_its_own_column() {
    // Invoice (public stationery): "Extended" right-aligned in the last column; layout gives
    // it the empty cells to its left as room, so its block starts at the first column.
    let item = spill_table(vec![block(50.0, 100.0, 240.0, &[(242.0, "Extended")])]);
    let found = floating_table(&item).unwrap();
    let cells = &found.rows[0].cells;
    assert_eq!(cells.len(), 3, "{cells:?}");
    assert_eq!(text_of(&cells[2]), "Extended", "{cells:?}");
    assert!(cells[0].paragraphs.is_empty() && cells[1].paragraphs.is_empty());
    assert_eq!(cells[2].span, 1);
    assert_eq!(alignment(&found, 0, 2), Alignment::Right);
}

#[test]
fn text_wider_than_its_column_spans_the_empty_cells_it_runs_over() {
    // Invoice: "Paul Brandfeldt" starts in a narrow column and runs over the empty ones.
    let item = spill_table(vec![block(50.0, 100.0, 240.0, &[(52.0, "Paul Brandfeldt")])]);
    let found = floating_table(&item).unwrap();
    let cells = &found.rows[0].cells;
    assert_eq!(cells.len(), 2, "the covered column is merged: {cells:?}");
    assert_eq!(cells[0].span, 2);
    assert_eq!(text_of(&cells[0]), "Paul Brandfeldt");
    assert_eq!(alignment(&found, 0, 0), Alignment::Left);
    assert_eq!(cells[1].span, 1);
}

#[test]
fn a_span_stops_at_a_cell_with_text() {
    let item = spill_table(vec![
        block(50.0, 100.0, 240.0, &[(52.0, "Paul Brandfeldt")]),
        block(90.0, 100.0, 100.0, &[(92.0, "x")]),
    ]);
    let found = floating_table(&item).unwrap();
    let cells = &found.rows[0].cells;
    assert_eq!(cells.len(), 3, "{cells:?}");
    assert_eq!(cells[0].span, 1);
    assert_eq!(text_of(&cells[1]), "x");
}

#[test]
fn text_wider_than_the_whole_row_stays_left_on_one_line() {
    // Financial Statement Analysis (public stationery): a note in column A runs past the last
    // column; our PDF clips it at the band's edge, Word must neither wrap it (the exact row
    // height would hide the second line) nor right-align it.
    let note = "[ ] You enter your historical information from previous year balance sheets";
    let item = spill_table(vec![block(50.0, 100.0, 240.0, &[(55.0, note)])]);
    let found = floating_table(&item).unwrap();
    let cell = &found.rows[0].cells[0];
    assert_eq!(cell.span, 3);
    let format = &cell.paragraphs[0].format;
    assert_eq!(format.alignment, Alignment::Left);
    assert!(format.right_indent < -200.0, "runs past the table: {format:?}");
    assert!(format.left_indent.abs() < f32::EPSILON);
}

#[test]
fn right_aligned_text_wider_than_its_room_runs_out_to_the_left() {
    let item = spill_table(vec![block(
        190.0,
        100.0,
        100.0,
        &[(150.0, "Twenty-three chars wide")],
    )]);
    let found = floating_table(&item).unwrap();
    let cells = &found.rows[0].cells;
    let cell = cells.iter().find(|c| !c.paragraphs.is_empty()).unwrap();
    let format = &cell.paragraphs[0].format;
    assert_eq!(format.alignment, Alignment::Right, "{cells:?}");
    assert!(format.left_indent < -40.0, "{format:?}");
    assert!(format.right_indent.abs() < f32::EPSILON);
}

#[test]
fn text_that_fits_gets_no_indents() {
    let item = spill_table(vec![block(50.0, 100.0, 240.0, &[(52.0, "Paul Brandfeldt")])]);
    let found = floating_table(&item).unwrap();
    let format = &found.rows[0].cells[0].paragraphs[0].format;
    assert!(format.left_indent.abs() < f32::EPSILON && format.right_indent.abs() < f32::EPSILON);
}
