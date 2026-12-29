//! A spreadsheet or a database, whichever the document holds: what [`Document::tables`]
//! lists for CSV export (ADR 0038).

use crate::{Database, Document, DocumentKind, Encoding, Spreadsheet};

/// One table of a document. Both kinds export as CSV with the names `cwk table --out` uses.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Table<'a> {
    /// A spreadsheet (the document's own or a spreadsheet frame).
    Spreadsheet(&'a Spreadsheet),
    /// A database.
    Database(&'a Database),
}

impl Table<'_> {
    /// The zone that holds the table (1 for the document's own).
    #[must_use]
    pub fn zone_id(&self) -> u16 {
        match self {
            Table::Spreadsheet(sheet) => sheet.zone_id,
            Table::Database(db) => db.zone_id,
        }
    }

    /// The cells as CSV, text decoded with `encoding` (usually [`Document::encoding`]).
    #[must_use]
    pub fn to_csv(&self, encoding: Encoding) -> String {
        match self {
            Table::Spreadsheet(sheet) => sheet.to_csv(encoding),
            Table::Database(db) => db.to_csv(encoding),
        }
    }

    /// `<stem>-sheet<zone>.csv` or `<stem>-db<zone>.csv`, as `cwk table --out` writes.
    #[must_use]
    pub fn file_name(&self, stem: &str) -> String {
        match self {
            Table::Spreadsheet(sheet) => format!("{stem}-sheet{}.csv", sheet.zone_id),
            Table::Database(db) => format!("{stem}-db{}.csv", db.zone_id),
        }
    }
}

impl Document {
    /// Every spreadsheet, then every database, in file order.
    ///
    /// ```
    /// let doc = clarisworks::open("tests/fixtures/hello.cwk")?;
    /// for table in doc.tables() {
    ///     std::fs::write(table.file_name("hello"), table.to_csv(doc.encoding()))?;
    /// }
    /// assert!(doc.tables().is_empty()); // a letter has none
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn tables(&self) -> Vec<Table<'_>> {
        let sheets = self.spreadsheets.iter().map(Table::Spreadsheet);
        sheets.chain(self.databases.iter().map(Table::Database)).collect()
    }

    /// The table the document is about: the document's own spreadsheet or database (zone 1)
    /// for those kinds, else the first table; what `cwk table` prints.
    #[must_use]
    pub fn main_table(&self) -> Option<Table<'_>> {
        let preferred = match self.header.kind {
            DocumentKind::Spreadsheet => self.spreadsheets.iter().position(|s| s.zone_id == 1),
            DocumentKind::Database => {
                (self.databases.iter().position(|d| d.zone_id == 1)).map(|i| i + self.spreadsheets.len())
            }
            _ => None,
        };
        self.tables().into_iter().nth(preferred.unwrap_or(0))
    }

    /// True when the document holds at least one spreadsheet or database.
    #[must_use]
    pub fn has_tables(&self) -> bool {
        !self.spreadsheets.is_empty() || !self.databases.is_empty()
    }
}
