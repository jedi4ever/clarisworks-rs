//! Build facts for `cwk version` (ADR 0055): the git commit, the build date and the target.
//!
//! Reproducible: the date is `SOURCE_DATE_EPOCH` when set, else the commit's own date, never
//! the clock. `CWK_GIT_COMMIT` (or CI's `GITHUB_SHA`) names the commit when there is no git
//! checkout; without either the commit is "unknown".

#[path = "src/civil_date.rs"]
mod civil_date;

use civil_date::civil_date;
use std::env;
use std::process::Command;

fn main() {
    for name in ["SOURCE_DATE_EPOCH", "CWK_GIT_COMMIT", "GITHUB_SHA"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let target = env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=CWK_BUILD_TARGET={target}");

    let commit = env::var("CWK_GIT_COMMIT")
        .or_else(|_| env::var("GITHUB_SHA"))
        .ok()
        .filter(|c| !c.is_empty())
        .or_else(|| git(&["rev-parse", "HEAD"]))
        .map_or_else(|| "unknown".into(), |c| c.chars().take(12).collect::<String>());
    println!("cargo:rustc-env=CWK_BUILD_COMMIT={commit}");

    let epoch = env::var("SOURCE_DATE_EPOCH")
        .ok()
        .or_else(|| git(&["log", "-1", "--format=%ct"]))
        .and_then(|s| s.trim().parse::<i64>().ok());
    let date = epoch.map_or_else(|| "unknown".into(), civil_date);
    println!("cargo:rustc-env=CWK_BUILD_DATE={date}");

    // Rebuild when HEAD moves: HEAD itself, and the branch it points at.
    let mut watched = vec![git(&["rev-parse", "--git-path", "HEAD"])];
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        watched.push(git(&["rev-parse", "--git-path", &branch]));
    }
    for path in watched.into_iter().flatten() {
        if std::path::Path::new(&path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

/// `git <args>` in the crate's directory, trimmed; `None` without git or a checkout.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (output.status.success() && !text.is_empty()).then(|| text.to_string())
}
