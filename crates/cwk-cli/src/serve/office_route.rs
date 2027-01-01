//! `/office?p=…&format=docx|xlsx&enc=…`: the document as a Word or Excel download (ADR 0078),
//! made on request with `clarisworks-office` (the file parsed under the default limits).

use super::http::Response;
use super::routes::{disposition, App, Params};
use clarisworks::{parse_with, EncodingChoice, Limits};
use clarisworks_office::OfficeOptions;
use std::path::Path;

const DOCX_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

impl App {
    /// The DOCX or XLSX of the document at `path` as an attachment; 404 for another format,
    /// 500 with the reason when the export fails (XLSX of a document without tables).
    pub(super) fn office(&self, params: &Params, path: &Path) -> Response {
        let format = params.get("format").map_or("", String::as_str);
        if format != "docx" && format != "xlsx" {
            return Response::status(404);
        }
        let made = std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| parse_with(&bytes, &Limits::default()).map_err(|e| e.to_string()))
            .and_then(|doc| {
                let choice = EncodingChoice::from_name(self.encoding(params)).unwrap_or(EncodingChoice::Auto);
                let mut options = OfficeOptions::default().encoding(choice.resolve(&doc));
                if let Some(now) = crate::clock::render_options().ok().and_then(|o| o.now) {
                    options = options.now(now);
                }
                if format == "docx" {
                    clarisworks_office::docx(&doc, &options).map_err(|e| e.to_string())
                } else {
                    clarisworks_office::xlsx(&doc, &options)
                        .map(|(bytes, _)| bytes)
                        .map_err(|e| e.to_string())
                }
            });
        let stem = path
            .file_stem()
            .map_or("document".into(), |s| s.to_string_lossy());
        match made {
            Ok(bytes) => {
                let kind = if format == "docx" { DOCX_TYPE } else { XLSX_TYPE };
                Response::new(200, kind, bytes).with_header(
                    "Content-Disposition",
                    &disposition(&format!("{stem}.{format}"), true),
                )
            }
            Err(reason) => Response::text(500, &format!("{format}: {reason}\n")),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::serve::routes::tests::{fixture, get, LETTER};

    #[test]
    fn docx_downloads_and_xlsx_needs_tables() {
        let (_root, app) = fixture("office-route");
        let (status, _, docx) = get(&app, &format!("/office?{LETTER}&format=docx"));
        assert_eq!(status, 200);
        assert!(docx.body.starts_with(b"PK"));
        assert!(docx
            .headers
            .iter()
            .any(|(k, v)| k == "Content-Disposition" && v.contains(".docx")));
        assert_eq!(get(&app, &format!("/office?{LETTER}&format=xlsx")).0, 500);
        assert_eq!(get(&app, "/office?p=Sheets%2FBudget&format=xlsx").0, 200);
        assert_eq!(get(&app, &format!("/office?{LETTER}&format=odt")).0, 404);
        assert_eq!(get(&app, "/office?p=nope.cwk&format=docx").0, 404);
    }
}
