use super::*;
use clarisworks_render::model::{TextLine, TextSegment};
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
