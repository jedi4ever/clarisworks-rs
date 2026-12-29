use super::*;

fn cell(text: &str, numeric: bool) -> GridCell {
    GridCell {
        text: text.into(),
        numeric,
        ..GridCell::default()
    }
}

fn grid(rows: &[&[(&str, bool)]], header_rows: usize) -> Grid {
    Grid {
        rows: rows
            .iter()
            .map(|row| row.iter().map(|(t, n)| cell(t, *n)).collect())
            .collect(),
        header_rows,
        ..Grid::default()
    }
}

#[test]
fn writes_a_database_with_field_names_as_header() {
    let table = pipe_table(&grid(
        &[
            &[("Name", false), ("Age", false)],
            &[("Ann", false), ("41", true)],
            &[("Bo|b", false), ("", false)],
        ],
        1,
    ))
    .unwrap();
    assert_eq!(
        table.markdown,
        "| Name | Age |\n| --- | ---: |\n| Ann | 41 |\n| Bo\\|b | |"
    );
    assert_eq!(table.truncated, None);
}

#[test]
fn heads_a_spreadsheet_with_column_letters() {
    let table = pipe_table(&grid(
        &[&[("Budget", false)], &[("", false), ("2*3\nx", false)]],
        0,
    ))
    .unwrap();
    assert_eq!(
        table.markdown,
        "| A | B |\n| --- | --- |\n| Budget | |\n| | 2\\*3<br>x |"
    );
}

#[test]
fn drops_empty_tables_and_empty_rows_around_the_data() {
    assert!(pipe_table(&grid(&[&[("", false)], &[(" ", false)]], 0)).is_none());
    let table = pipe_table(&grid(
        &[
            &[("", false)],
            &[("a", false)],
            &[("", false)],
            &[("b", false)],
            &[("", false)],
        ],
        0,
    ))
    .unwrap();
    assert_eq!(table.markdown, "| A |\n| --- |\n| a |\n| |\n| b |");
}

#[test]
fn caps_long_and_wide_tables_with_a_note() {
    let wide: Vec<GridCell> = (0..MAX_TABLE_COLUMNS + 3)
        .map(|i| cell(&i.to_string(), true))
        .collect();
    let mut rows = vec![wide];
    rows.extend((0..MAX_TABLE_ROWS + 4).map(|_| vec![cell("x", false)]));
    let table = pipe_table(&Grid {
        rows,
        ..Grid::default()
    })
    .unwrap();
    assert_eq!(table.markdown.lines().count(), MAX_TABLE_ROWS + 2);
    assert_eq!(
        table.truncated.as_deref(),
        Some("Table truncated: 5 more rows and 3 more columns not shown.")
    );
}
