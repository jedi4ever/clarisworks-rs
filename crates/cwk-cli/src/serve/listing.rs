//! The documents under the root: `.cwk`/`.cws`/`.cwd` files, plus files whose first bytes
//! are a ClarisWorks header (many Mac files have no extension). Header probes are cached.

use super::paths::resolve_inside;
use clarisworks::parse_header;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::UNIX_EPOCH;

/// Extensions always listed (lower case).
pub const DOCUMENT_EXTENSIONS: [&str; 3] = ["cwk", "cws", "cwd"];
/// Bytes read to recognise a header and label it (the kind byte is at most at offset 278).
const PROBE_BYTES: usize = 512;
/// Folders deeper than this are not walked.
const MAX_DEPTH: usize = 32;
/// Directory entries looked at per listing, at most.
const MAX_ENTRIES: usize = 200_000;

/// One listed document: its path relative to the root (with `/`) and a short label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub label: String,
}

#[derive(Debug, Clone)]
struct Probe {
    version: (u128, u64),
    header: bool,
    label: String,
}

/// The served root and the header probes made so far.
pub struct Catalogue {
    root: PathBuf,
    probes: Mutex<HashMap<PathBuf, Probe>>,
}

impl Catalogue {
    /// `root` must be canonical.
    #[must_use]
    pub fn new(root: PathBuf) -> Catalogue {
        Catalogue {
            root,
            probes: Mutex::new(HashMap::new()),
        }
    }

    /// Every document, sorted case-insensitively.
    #[must_use]
    pub fn documents(&self) -> Vec<Entry> {
        let mut found = Vec::new();
        let mut budget = MAX_ENTRIES;
        self.walk(&self.root.clone(), "", 0, &mut budget, &mut found);
        found.sort_by(|a, b| (a.path.to_lowercase(), &a.path).cmp(&(b.path.to_lowercase(), &b.path)));
        found
    }

    /// The real path of the document `relative` names, if it is one and inside the root.
    #[must_use]
    pub fn document(&self, relative: &str) -> Option<PathBuf> {
        if relative.split('/').any(|part| part.starts_with('.')) {
            return None;
        }
        let real = resolve_inside(&self.root, relative)?;
        let name = relative.rsplit('/').next()?;
        self.entry(name, &real).map(|_| real)
    }

    fn walk(&self, dir: &Path, prefix: &str, depth: usize, budget: &mut usize, found: &mut Vec<Entry>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if *budget == 0 {
                return;
            }
            *budget -= 1;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let Ok(kind) = entry.file_type() else { continue };
            if name.starts_with('.') {
                continue;
            }
            let relative = format!("{prefix}{name}");
            if kind.is_dir() {
                if depth < MAX_DEPTH {
                    self.walk(&entry.path(), &format!("{relative}/"), depth + 1, budget, found);
                }
                continue;
            }
            // Regular files, and symlinks that resolve to a file inside the root.
            let Some(real) = resolve_inside(&self.root, &relative) else {
                continue;
            };
            if let Some(label) = self.entry(&name, &real) {
                found.push(Entry {
                    path: relative,
                    label,
                });
            }
        }
    }

    /// The label if `name` / `real` is a document, else `None`.
    fn entry(&self, name: &str, real: &Path) -> Option<String> {
        let by_extension = has_document_extension(name);
        let probe = self.probe(real)?;
        (by_extension || probe.header).then_some(probe.label)
    }

    fn probe(&self, real: &Path) -> Option<Probe> {
        let metadata = std::fs::metadata(real).ok()?;
        let modified = metadata
            .modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos();
        let version = (modified, metadata.len());
        let mut probes = self.probes.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(probe) = probes.get(real).filter(|p| p.version == version) {
            return Some(probe.clone());
        }
        let probe = probe_file(real, version);
        probes.insert(real.to_path_buf(), probe.clone());
        Some(probe)
    }
}

/// True for names ending in a document extension (any case).
#[must_use]
pub fn has_document_extension(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        DOCUMENT_EXTENSIONS
            .iter()
            .any(|known| ext.eq_ignore_ascii_case(known))
    })
}

fn probe_file(real: &Path, version: (u128, u64)) -> Probe {
    let mut prefix = Vec::with_capacity(PROBE_BYTES);
    if let Ok(file) = std::fs::File::open(real) {
        let _ = file.take(PROBE_BYTES as u64).read_to_end(&mut prefix);
    }
    // A clip-art library has `CWLi` where documents have `BOBO` (ADR 0073).
    let header = matches!(prefix.get(4..8), Some(b"BOBO" | b"CWLi"));
    let library = clarisworks::probe_kind(&prefix) == Some(clarisworks::FileKind::Library);
    let label = match parse_header(&prefix) {
        Ok(header) if library => format!("{:?} \u{b7} clip-art library", header.generation),
        Ok(header) => format!("{:?} \u{b7} {:?}", header.generation, header.kind),
        Err(_) => "no ClarisWorks header".into(),
    };
    Probe {
        version,
        header,
        label,
    }
}

#[cfg(test)]
#[path = "listing_test.rs"]
mod tests;
