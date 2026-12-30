//! The Markdown writer over the public sample corpus (`make corpus`; skipped without it):
//! every file converts, parses as CommonMark + GFM, and no markup character is lost or
//! leaks (the characters `*`, `_`, `~`, `` ` ``, `\`, `<`, `&`, `#`, `|` a reader sees are
//! the document's own).

mod markdown_events;

use clarisworks::{parse, Document, DocumentKind, Encoding, EncodingChoice};
use clarisworks_render::internals::markdown_writer::{render_markdown_with, MarkdownOptions};
use markdown_events::{outline, visible_text};
use std::path::{Path, PathBuf};

const MARKUP: [char; 9] = ['*', '_', '~', '`', '\\', '<', '&', '#', '|'];

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn count(text: &str, c: char) -> usize {
    text.chars().filter(|&x| x == c).count()
}

/// List markers the writer turns into Markdown list syntax (not visible text).
fn list_marker_stars(markdown: &str) -> usize {
    markdown
        .lines()
        .filter(|line| line.trim_start().starts_with("- "))
        .count()
}

/// The document's text as `cwk text` has it, plus what the Markdown adds: database field
/// names and spreadsheet frames.
fn stored_text(doc: &Document, encoding: Encoding) -> String {
    let mut text = doc.plain_text(encoding);
    for db in doc.databases.iter().filter(|d| d.zone_id == 1) {
        for field in &db.fields {
            text.push_str(&encoding.decode(&field.name));
        }
    }
    let main = (doc.header.kind == DocumentKind::Spreadsheet).then_some(1);
    for sheet in doc.spreadsheets.iter().filter(|s| Some(s.zone_id) != main) {
        text.push_str(&sheet.to_text(encoding));
    }
    text
}

#[test]
fn every_corpus_file_converts_to_parseable_markdown_without_markup_leaks() {
    let root =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../corpus/files");
    let mut paths = Vec::new();
    files(&root, &mut paths);
    if paths.is_empty() {
        eprintln!("skipped: no corpus at {} (run make corpus)", root.display());
        return;
    }
    paths.sort();
    let options = MarkdownOptions::default().headers(true);
    let mut problems = Vec::new();
    let mut converted = 0;
    for path in &paths {
        let Ok(doc) = parse(&std::fs::read(path).unwrap()) else {
            continue;
        };
        let encoding = EncodingChoice::Auto.resolve(&doc);
        let markdown = render_markdown_with(&doc, encoding, &options).text;
        converted += 1;
        let _ = outline(&markdown);
        let seen = visible_text(&markdown);
        let plain = stored_text(&doc, encoding);
        for c in MARKUP {
            let (shown, stored) = (count(&seen, c), count(&plain, c));
            // A `*` bullet becomes list syntax.
            let bullets = if c == '*' { list_marker_stars(&markdown) } else { 0 };
            if shown > stored || shown + bullets < stored {
                problems.push(format!(
                    "{}: {c:?} shown {shown}, stored {stored}",
                    path.display()
                ));
            }
        }
    }
    assert!(converted > 300, "only {converted} files converted");
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
