//! The document-summary lines of `cwk info` (title, author, keywords…).

use clarisworks::{Document, EncodingChoice};
use std::fmt::Write;

/// `summary: none`, or `summary:` and one indented line per field that is set.
pub fn summary_lines(doc: &Document) -> String {
    let Some(summary) = &doc.summary else {
        return "summary: none\n".to_string();
    };
    let encoding = EncodingChoice::Auto.resolve(doc);
    let mut out = String::from("summary:\n");
    for (name, value) in summary.fields() {
        if !value.is_empty() {
            let _ = writeln!(
                out,
                "  {name}: {}",
                encoding.decode(value).replace(['\r', '\n'], " ")
            );
        }
    }
    out
}
