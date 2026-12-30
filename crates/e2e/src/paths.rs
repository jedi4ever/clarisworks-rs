//! Repository paths, resolved at run time (a compile-time path would point into the
//! pre-push hook's deleted temporary worktree).

use std::path::PathBuf;

/// The repository root (two levels above this crate's manifest).
///
/// # Panics
///
/// When cargo did not set `CARGO_MANIFEST_DIR` (the tests always run under cargo).
#[must_use]
pub fn repo_root() -> PathBuf {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by cargo");
    let root = PathBuf::from(manifest).join("../..");
    // chromedriver refuses non-canonical upload paths (`..`).
    root.canonicalize().unwrap_or(root)
}

/// `web/dist`, the built static viewer (`make web`).
#[must_use]
pub fn dist() -> PathBuf {
    repo_root().join("web/dist")
}

/// A committed synthetic fixture under `crates/clarisworks/tests/fixtures`.
#[must_use]
pub fn fixture(name: &str) -> PathBuf {
    repo_root().join("crates/clarisworks/tests/fixtures").join(name)
}

/// A public corpus file (`make corpus`), when it is present.
#[must_use]
pub fn corpus_file(relative: &str) -> Option<PathBuf> {
    let path = repo_root().join("corpus/files").join(relative);
    path.is_file().then_some(path)
}

/// The `cwk` binary: `CWK_BIN`, else `cwk` in the nearest folder above this test binary
/// that has one (`target/debug/deps/<test>` or `target/debug/build/e2e/<hash>/out/<test>`
/// → `target/debug/cwk`, built by `make e2e`).
#[must_use]
pub fn cwk_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("CWK_BIN") {
        return Some(PathBuf::from(path));
    }
    let exe = std::env::current_exe().ok()?;
    let name = if cfg!(windows) { "cwk.exe" } else { "cwk" };
    exe.ancestors()
        .skip(1)
        .take(6)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

/// A fresh scratch directory under the system temp dir (`TMPDIR`), removed by the caller.
///
/// # Panics
///
/// When the directory cannot be created.
#[must_use]
pub fn scratch_dir(test: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("cwk-e2e-{test}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the scratch dir");
    dir
}
