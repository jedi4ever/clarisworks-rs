//! `cwk table`: spreadsheets and databases as CSV, printed or written to files.

use crate::args::Command;
use crate::image_export::file_stem;
use clarisworks::{Document, Encoding};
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
    let encoding = command.encoding.resolve(doc);
    if !command.out_dir_given {
        let main = doc.main_table().map(|table| table.to_csv(encoding));
        return main.ok_or_else(|| "no spreadsheet or database found".into());
    }
    let all = all_tables(doc, &stem, encoding);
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

/// Every spreadsheet, then every database, as CSV ([`Document::tables`]).
pub fn all_tables(doc: &Document, stem: &str, encoding: Encoding) -> Vec<TableCsv> {
    (doc.tables().iter())
        .map(|table| TableCsv {
            file_name: table.file_name(stem),
            csv: table.to_csv(encoding),
        })
        .collect()
}
