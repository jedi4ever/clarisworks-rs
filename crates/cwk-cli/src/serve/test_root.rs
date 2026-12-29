//! A temporary served root for tests (removed on drop), with a sibling folder outside it.

use std::path::{Path, PathBuf};

/// The synthetic file builders of the parser's own tests.
#[path = "../../../clarisworks/tests/support/mod.rs"]
pub mod support;

pub struct TestRoot {
    base: PathBuf,
    root: PathBuf,
}

impl TestRoot {
    pub fn new(name: &str) -> TestRoot {
        let base = std::env::temp_dir().join(format!("cwk-serve-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("root")).unwrap();
        std::fs::create_dir_all(base.join("outside")).unwrap();
        let root = std::fs::canonicalize(base.join("root")).unwrap();
        TestRoot { base, root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn file(&self, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    pub fn outside_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = std::fs::canonicalize(self.base.join("outside"))
            .unwrap()
            .join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}
