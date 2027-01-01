//! The XLSX writer (`rust_xlsxwriter`): one worksheet per spreadsheet (the document's own
//! first, then spreadsheet frames) and per database, with the document properties and a
//! fixed creation time (the conversion moment, else 1980-01-01) so output is reproducible.

mod formats;
mod formulas;
mod sheets;
mod values;

use crate::{OfficeError, OfficeOptions};
use clarisworks::Document;
use clarisworks_render::DocumentInfo;
use rust_xlsxwriter::{DocProperties, ExcelDateTime, Workbook, XlsxError};
use std::collections::BTreeMap;

/// What an XLSX export wrote and what it could not keep.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct XlsxReport {
    /// Worksheets written.
    pub sheets: usize,
    /// Cells written.
    pub cells: usize,
    /// Formulas met (spreadsheet formulas and database calculation fields).
    pub formulas: usize,
    /// Formulas written as Excel formulas (the others keep their saved result).
    pub formulas_translated: usize,
    /// Why the other formulas stayed values, with counts.
    pub untranslated: BTreeMap<String, usize>,
}

/// The workbook of `doc` and its report.
///
/// # Errors
///
/// [`OfficeError::NoTables`] without spreadsheets and databases, [`OfficeError::Package`]
/// when the writer fails.
pub fn write_xlsx(doc: &Document, options: &OfficeOptions) -> Result<(Vec<u8>, XlsxReport), OfficeError> {
    if !crate::has_tables(doc) {
        return Err(OfficeError::NoTables);
    }
    workbook(doc, options).map_err(|e| OfficeError::Package(e.to_string()))
}

fn workbook(doc: &Document, options: &OfficeOptions) -> Result<(Vec<u8>, XlsxReport), XlsxError> {
    let encoding = options.encoding_for(doc);
    let mut book = Workbook::new();
    book.set_properties(&properties(doc, options)?);
    let mut report = XlsxReport::default();
    let mut spreadsheets: Vec<_> = doc.spreadsheets.iter().collect();
    spreadsheets.sort_by_key(|s| s.zone_id != 1);
    for (index, sheet) in spreadsheets.iter().enumerate() {
        let name = if sheet.zone_id == 1 {
            "Spreadsheet".to_string()
        } else {
            format!("Sheet {}", index + 1)
        };
        let worksheet = book.add_worksheet();
        worksheet.set_name(name)?;
        sheets::write_spreadsheet(worksheet, doc, sheet, encoding, &mut report)?;
        report.sheets += 1;
    }
    let mut databases: Vec<_> = doc.databases.iter().collect();
    databases.sort_by_key(|d| d.zone_id != 1);
    for (index, database) in databases.iter().enumerate() {
        let name = if index == 0 {
            "Database".to_string()
        } else {
            format!("Database {}", index + 1)
        };
        let worksheet = book.add_worksheet();
        worksheet.set_name(name)?;
        sheets::write_database(worksheet, doc, database, encoding, &mut report)?;
        report.sheets += 1;
    }
    Ok((book.save_to_buffer()?, report))
}

fn properties(doc: &Document, options: &OfficeOptions) -> Result<DocProperties, XlsxError> {
    let info = DocumentInfo::from_document(doc, options.encoding_for(doc));
    let created = match options.now {
        Some(t) => {
            let year = u16::try_from(t.year.clamp(1900, 9999)).unwrap_or(1980);
            ExcelDateTime::from_ymd(year, t.month, t.day)?.and_hms(u16::from(t.hour), t.minute, t.second)?
        }
        None => ExcelDateTime::from_ymd(1980, 1, 1)?,
    };
    let mut properties = DocProperties::new().set_creation_datetime(&created);
    if let Some(title) = info.title {
        properties = properties.set_title(title);
    }
    if let Some(author) = info.author {
        properties = properties.set_author(author);
    }
    if let Some(category) = info.category {
        properties = properties.set_subject(category);
    }
    if let Some(keywords) = info.keywords {
        properties = properties.set_keywords(keywords);
    }
    if let Some(description) = info.description {
        properties = properties.set_comment(description);
    }
    Ok(properties)
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
