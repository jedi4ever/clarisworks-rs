//! Walks `corpus/files/<source>/<file>` and its `corpus/oracle/` twin.

use crate::compare::{agreement, verdict, Verdict};
use crate::quirks::word_difference;
use clarisworks::{parse, Encoding};
use std::path::Path;

pub struct FileResult {
    /// `<source>/<file name>`.
    pub name: String,
    pub kind: String,
    pub verdict: Verdict,
    pub agreement: f64,
    /// Words only in our text and only in libmwaw's.
    pub difference: (usize, usize),
    /// The upstream issues when the difference is a reviewed libmwaw quirk.
    pub quirk: Option<String>,
}

pub fn compare_all(root: &Path) -> Result<Vec<FileResult>, String> {
    let files = root.join("files");
    let sources = read_dir_sorted(&files)?;
    let mut results = Vec::new();
    for source in sources.iter().filter(|p| p.is_dir()) {
        for file in read_dir_sorted(source)?.iter().filter(|p| p.is_file()) {
            let relative = file.strip_prefix(&files).map_err(|e| e.to_string())?;
            let oracle_path = root.join("oracle").join(format!("{}.txt", relative.display()));
            let Ok(oracle) = std::fs::read(&oracle_path) else {
                continue;
            };
            results.push(compare_file(
                file,
                &relative.display().to_string(),
                &String::from_utf8_lossy(&oracle),
            ));
        }
    }
    if results.is_empty() {
        return Err(format!(
            "no corpus under {} (run tools/corpus/fetch_corpus.py)",
            root.display()
        ));
    }
    Ok(results)
}

fn compare_file(path: &Path, name: &str, oracle: &str) -> FileResult {
    let parsed = std::fs::read(path).ok().and_then(|bytes| parse(&bytes).ok());
    let ours = parsed.as_ref().map(|doc| doc.plain_text(Encoding::MacRoman));
    FileResult {
        name: name.to_string(),
        kind: parsed.map_or("-".into(), |doc| format!("{:?}", doc.header.kind)),
        verdict: verdict(ours.as_deref(), oracle),
        agreement: agreement(ours.as_deref().unwrap_or(""), oracle),
        difference: word_difference(ours.as_deref().unwrap_or(""), oracle),
        quirk: None,
    }
}

/// Every corpus file as `<source>/<file name>`, sorted.
pub fn file_names(root: &Path) -> Result<Vec<String>, String> {
    let files = root.join("files");
    let mut names = Vec::new();
    for source in read_dir_sorted(&files)?.iter().filter(|p| p.is_dir()) {
        for file in read_dir_sorted(source)?.iter().filter(|p| p.is_file()) {
            let relative = file.strip_prefix(&files).map_err(|e| e.to_string())?;
            names.push(relative.display().to_string());
        }
    }
    Ok(names)
}

fn read_dir_sorted(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    Ok(paths)
}
