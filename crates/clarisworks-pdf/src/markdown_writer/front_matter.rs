//! Optional YAML front matter: title, kind and generation, plus the source file name.
//!
//! The title comes from the document summary when the parser reads one
//! ([`summary_title`] is the hook), else from the caller (the file name).

use clarisworks::{Document, DocumentKind, Generation};
use std::fmt::Write;

/// What the caller knows about the document beyond the parsed model.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrontMatter {
    /// Title when the document has none of its own (normally the file name without extension).
    pub title: String,
    /// The source file name, if it should be recorded.
    pub source: Option<String>,
}

/// HOOK(document summary): the title and author stored in the document; `None` until the
/// parser reads the summary (`DSUM`).
#[must_use]
pub fn summary_title(doc: &Document) -> (Option<String>, Option<String>) {
    let _ = doc;
    (None, None)
}

/// The front matter block, `---` lines included.
#[must_use]
pub fn front_matter(doc: &Document, info: &FrontMatter) -> String {
    let (title, author) = summary_title(doc);
    let mut lines = vec!["---".to_string()];
    lines.push(format!(
        "title: {}",
        yaml_string(title.as_deref().unwrap_or(&info.title))
    ));
    if let Some(author) = author {
        lines.push(format!("author: {}", yaml_string(&author)));
    }
    lines.push(format!("kind: {}", kind_name(doc.header.kind)));
    lines.push(format!("generation: {}", generation_name(doc.header.generation)));
    if let Some(source) = &info.source {
        lines.push(format!("source: {}", yaml_string(source)));
    }
    lines.push("---".into());
    lines.join("\n")
}

/// A double-quoted YAML scalar.
fn yaml_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn kind_name(kind: DocumentKind) -> String {
    match kind {
        DocumentKind::Drawing => "drawing".into(),
        DocumentKind::WordProcessing => "word-processing".into(),
        DocumentKind::Spreadsheet => "spreadsheet".into(),
        DocumentKind::Database => "database".into(),
        DocumentKind::Painting => "painting".into(),
        DocumentKind::Presentation => "presentation".into(),
        DocumentKind::Unknown(byte) => format!("unknown-{byte}"),
    }
}

fn generation_name(generation: Generation) -> &'static str {
    match generation {
        Generation::ClarisWorks1 => "ClarisWorks 1",
        Generation::ClarisWorks2To3 => "ClarisWorks 2-3",
        Generation::ClarisWorks4 => "ClarisWorks 4",
        Generation::ClarisWorks5 => "ClarisWorks 5",
        Generation::AppleWorks6 => "AppleWorks 6",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_yaml_strings() {
        assert_eq!(yaml_string("A \"b\" \\ c\n"), "\"A \\\"b\\\" \\\\ c\\n\"");
        assert_eq!(yaml_string("Brief: 1"), "\"Brief: 1\"");
    }
}
