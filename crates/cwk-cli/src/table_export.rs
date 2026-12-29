//! `cwk table`: spreadsheets and databases as CSV, printed or written to files.

use crate::args::Command;
use crate::image_export::file_stem;
use clarisworks::{Document, DocumentKind, Encoding};
use std::fmt::Write;
use std::path::Path;

/// One table's CSV and the file name it gets under `--out`.
pub struct TableCsv {
    pub file_name: String,
    pub csv: String,
}

/// Prints the document's own table (or the first one found), or with
/// `--out` writes every table to `<stem>-sheet<zone>.csv` / `<stem>-db<zone>.csv`.
pub fn tables(doc: &Document, command: &Command) -> Result<String, String> {
    let stem = file_stem(Path::new(&command.path));
    let all = all_tables(doc, &stem, command.encoding.resolve(doc));
    if !command.out_dir_given {
        return main_table(doc, all).ok_or_else(|| "no spreadsheet or database found".into());
    }
    let out_dir = Path::new(&command.out_dir);
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let mut out = String::new();
    for table in &all {
        let path = out_dir.join(&table.file_name);
        std::fs::write(&path, &table.csv).map_err(|e| format!("{}: {e}", path.display()))?;
        let _ = writeln!(out, "wrote {}", path.display());
    }
    if all.is_empty() {
        out.push_str("no spreadsheet or database found\n");
    }
    Ok(out)
}

/// Every spreadsheet, then every database, as CSV.
pub fn all_tables(doc: &Document, stem: &str, encoding: Encoding) -> Vec<TableCsv> {
    let sheets = doc.spreadsheets.iter().map(|sheet| TableCsv {
        file_name: format!("{stem}-sheet{}.csv", sheet.zone_id),
        csv: sheet.to_csv(encoding),
    });
    let databases = doc.databases.iter().map(|db| TableCsv {
        file_name: format!("{stem}-db{}.csv", db.zone_id),
        csv: db.to_csv(encoding),
    });
    sheets.chain(databases).collect()
}

/// The table a spreadsheet or database document is about, else the first.
fn main_table(doc: &Document, all: Vec<TableCsv>) -> Option<String> {
    let preferred = match doc.header.kind {
        DocumentKind::Spreadsheet => doc.spreadsheets.iter().position(|s| s.zone_id == 1),
        DocumentKind::Database => doc
            .databases
            .iter()
            .position(|d| d.zone_id == 1)
            .map(|i| i + doc.spreadsheets.len()),
        _ => None,
    };
    let index = preferred.unwrap_or(0);
    all.into_iter().nth(index).map(|table| table.csv)
}
