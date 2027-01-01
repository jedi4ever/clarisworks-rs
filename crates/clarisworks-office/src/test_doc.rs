//! Synthetic documents for the unit tests: a parsed header-only file with frames, cells and
//! records added in code.

use clarisworks::{
    parse, Cell, CellFormat, CellValue, CharRun, Database, DatabaseField, Document, DocumentKind, Face,
    FieldKind, FramePosition, Spreadsheet, TextFrame, Token, TokenKind,
};

/// Word processing, drawing, spreadsheet and database kind bytes.
pub const WORD_PROCESSING: u8 = 1;
/// Drawing kind byte.
pub const DRAWING: u8 = 0;
/// Spreadsheet kind byte.
pub const SPREADSHEET: u8 = 2;
/// Database kind byte.
pub const DATABASE: u8 = 3;

/// An empty document of `kind_byte` saved by AppleWorks 5.
pub fn empty_document(kind_byte: u8) -> Document {
    let mut bytes = vec![0u8; 300];
    bytes[0] = 5;
    bytes[4..8].copy_from_slice(b"BOBO");
    bytes[278] = kind_byte;
    let mut doc = parse(&bytes).expect("header-only file");
    doc.header.kind = match kind_byte {
        WORD_PROCESSING => DocumentKind::WordProcessing,
        SPREADSHEET => DocumentKind::Spreadsheet,
        DATABASE => DocumentKind::Database,
        _ => DocumentKind::Drawing,
    };
    doc
}

/// A run at `start` with `face` bits and `size`.
pub fn run(start: u32, face: u16, size: u8) -> CharRun {
    CharRun {
        start,
        font_id: 0,
        face: Face(face),
        size,
        color: None,
        line_face: 0,
        style: None,
    }
}

/// A text frame.
pub fn frame(zone_id: u16, position: FramePosition, text: &[u8], tokens: Vec<(u32, TokenKind)>) -> TextFrame {
    TextFrame {
        offset: 0,
        zone_id,
        position,
        linkable: false,
        text: text.to_vec(),
        runs: vec![run(0, 0, 12)],
        tokens: tokens
            .into_iter()
            .map(|(position, kind)| Token {
                position,
                kind,
                offset: 0,
            })
            .collect(),
        paragraphs: Vec::new(),
        sections: Vec::new(),
        stored_columns: Vec::new(),
    }
}

/// A word-processing document whose body is `text`.
pub fn body_document(text: &[u8], tokens: Vec<(u32, TokenKind)>) -> Document {
    let mut doc = empty_document(WORD_PROCESSING);
    doc.text_frames.push(frame(1, FramePosition::Main, text, tokens));
    doc
}

/// A number cell.
pub fn number(row: u32, column: u32, value: f64, format: CellFormat) -> Cell {
    cell(
        row,
        column,
        CellValue::Number {
            value,
            raw: Vec::new(),
        },
        format,
    )
}

/// A cell holding `value`.
pub fn cell(row: u32, column: u32, value: CellValue, format: CellFormat) -> Cell {
    Cell {
        row,
        column,
        value,
        offset: 0,
        style: None,
        format,
        font: Some(run(0, 1, 10)),
    }
}

/// A spreadsheet document (zone 1) holding `cells` (sorted by row, then column).
pub fn sheet_document(cells: Vec<Cell>) -> Document {
    let mut doc = empty_document(SPREADSHEET);
    doc.spreadsheets.push(Spreadsheet {
        offset: 0,
        zone_id: 1,
        max_column: 3,
        max_row: 3,
        cells,
        column_widths: vec![80, 40],
        row_heights: vec![(0, 20)],
        print: None,
        row_breaks: Vec::new(),
    });
    doc
}

/// A database field.
pub fn field(name: &str, kind: FieldKind) -> DatabaseField {
    DatabaseField {
        name: name.as_bytes().to_vec(),
        kind,
        result_kind: 1,
        default_kind: 0,
        formula_tokens: Vec::new(),
        formula: None,
        formula_text: None,
        choices: Vec::new(),
    }
}

/// A database document (zone 1) with `fields` and `records`.
pub fn database_document(fields: Vec<DatabaseField>, records: Vec<Vec<CellValue>>) -> Document {
    let mut doc = empty_document(DATABASE);
    doc.databases.push(Database {
        zone_id: 1,
        fields,
        records,
        ..Database::default()
    });
    doc
}
