//! Files the user asked the app to open (double-click, File > Open, the command line, macOS
//! "open with"). The page never names a path: it gets an id and a display name for each
//! granted file and may read each one once (ADR 0043, threat model).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

/// The largest file the viewer reads, as `Limits::default()` in the parser (512 MiB).
pub const MAX_FILE_BYTES: u64 = 512 * 1024 * 1024;

/// A granted file as the page sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenedDocument {
    /// What `read_opened` takes.
    pub id: u32,
    /// The file name (no folder), shown in the sidebar and used for save names.
    pub name: String,
}

#[derive(Default)]
struct Grants {
    next_id: u32,
    unlisted: Vec<u32>,
    paths: BTreeMap<u32, PathBuf>,
}

/// The granted files, shared by the event handlers and the commands.
#[derive(Default)]
pub struct OpenedDocuments {
    grants: Mutex<Grants>,
}

impl OpenedDocuments {
    /// Grants the page one read of `path` if it is a regular file; returns whether it did.
    pub fn grant(&self, path: &Path) -> bool {
        let Ok(path) = path.canonicalize() else {
            return false;
        };
        if !path.is_file() {
            return false;
        }
        let mut grants = self.lock();
        grants.next_id += 1;
        let id = grants.next_id;
        grants.unlisted.push(id);
        grants.paths.insert(id, path);
        true
    }

    /// The files granted since the last call (each listed once).
    pub fn take(&self) -> Vec<OpenedDocument> {
        let mut grants = self.lock();
        let ids = std::mem::take(&mut grants.unlisted);
        ids.into_iter()
            .filter_map(|id| {
                let name = grants.paths.get(&id)?.file_name()?.to_string_lossy().into_owned();
                Some(OpenedDocument { id, name })
            })
            .collect()
    }

    /// Whether any file is granted and not yet read.
    pub fn has_unread(&self) -> bool {
        !self.lock().paths.is_empty()
    }

    /// The bytes of granted file `id`; the grant is used up, read or not.
    ///
    /// # Errors
    /// An unknown or used id, a file over [`MAX_FILE_BYTES`], or the I/O error.
    pub fn read(&self, id: u32) -> Result<Vec<u8>, String> {
        let path = self
            .lock()
            .paths
            .remove(&id)
            .ok_or_else(|| format!("no open request {id}"))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let size = std::fs::metadata(&path)
            .map_err(|e| format!("{name}: {e}"))?
            .len();
        if size > MAX_FILE_BYTES {
            return Err(format!(
                "{name}: {size} bytes, more than the {MAX_FILE_BYTES} the viewer reads"
            ));
        }
        std::fs::read(&path).map_err(|e| format!("{name}: {e}"))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Grants> {
        // A panic while holding the lock cannot leave the maps inconsistent: keep going.
        self.grants
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "documents_test.rs"]
mod tests;
