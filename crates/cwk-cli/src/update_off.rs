//! `cwk self-update` in a build without the `self-update` feature (no networking code).

use crate::cli::Failure;

/// Explains how to update instead.
pub fn command(_args: &[String]) -> Result<String, Failure> {
    Err(Failure::Runtime(
        "this cwk was built without the self-update feature; install a new release with \
scripts/install.sh or rebuild it (docs/install.md)"
            .into(),
    ))
}
