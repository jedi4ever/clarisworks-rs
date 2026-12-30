//! Compares our CSV export of each spreadsheet and database with libmwaw's
//! `mwaw2csv` (`corpus/oracle-csv/<source>/<file>.csv`, from
//! `tools/corpus/make_csv_oracle.py`).

use crate::cell_compare::same;
use crate::csv::parse_csv;
use clarisworks::{parse, Document, DocumentKind, Encoding};
use std::path::Path;

/// The outcome for one table document.
pub struct TableResult {
    pub name: String,
    pub kind: String,
    /// Cells that are non-empty on at least one side.
    pub compared: usize,
    pub differing: usize,
    /// Cells only we export (libmwaw leaves zero formula results, unknown
    /// value kinds and similar empty); not counted as differences.
    pub extra: usize,
    /// We exported no table at all.
    pub missing: bool,
    /// The first differing cell: zero-based row, column, ours, libmwaw's.
    pub first_difference: Option<(usize, usize, String, String)>,
    /// The upstream issues when the differing cells are a reviewed libmwaw quirk.
    pub quirk: Option<String>,
}

impl TableResult {
    pub fn matches(&self) -> bool {
        !self.missing && self.differing == 0
    }
}

pub fn compare_all(root: &Path, names: &[String]) -> Vec<TableResult> {
    names
        .iter()
        .filter_map(|name| {
            let oracle = std::fs::read(root.join("oracle-csv").join(format!("{name}.csv"))).ok()?;
            let doc = std::fs::read(root.join("files").join(name))
                .ok()
                .and_then(|b| parse(&b).ok());
            Some(compare_file(
                name,
                doc.as_ref(),
                &String::from_utf8_lossy(&oracle),
            ))
        })
        .collect()
}

/// Our CSV of the document's own table, without the field-name line.
fn our_rows(doc: &Document) -> Option<Vec<Vec<String>>> {
    match doc.header.kind {
        DocumentKind::Spreadsheet => Some(parse_csv(&doc.main_spreadsheet()?.to_csv(Encoding::MacRoman))),
        DocumentKind::Database => {
            let mut rows = parse_csv(&doc.main_database()?.to_csv(Encoding::MacRoman));
            rows.remove(0);
            Some(rows)
        }
        _ => None,
    }
}

fn compare_file(name: &str, doc: Option<&Document>, oracle: &str) -> TableResult {
    let theirs: Vec<Vec<String>> = parse_csv(oracle).into_iter().skip(1).collect();
    let ours = doc.and_then(our_rows);
    let mut result = TableResult {
        name: name.to_string(),
        kind: doc.map_or("-".into(), |d| format!("{:?}", d.header.kind)),
        compared: 0,
        differing: 0,
        extra: 0,
        missing: ours.is_none(),
        first_difference: None,
        quirk: None,
    };
    let ours = ours.unwrap_or_default();
    let empty = Vec::new();
    for row in 0..ours.len().max(theirs.len()) {
        let (a, b) = (ours.get(row).unwrap_or(&empty), theirs.get(row).unwrap_or(&empty));
        for column in 0..a.len().max(b.len()) {
            let (x, y) = (cell(a, column), cell(b, column));
            if x.is_empty() && y.is_empty() {
                continue;
            }
            result.compared += 1;
            if y.is_empty() {
                result.extra += 1;
            } else if !same(x, y) {
                result.differing += 1;
                if result.first_difference.is_none() {
                    result.first_difference = Some((row, column, x.to_string(), y.to_string()));
                }
            }
        }
    }
    result
}

fn cell(row: &[String], column: usize) -> &str {
    row.get(column).map_or("", String::as_str)
}
