//! `cwk self-update` (alias `cwk update`, ADR 0055): asks GitHub for the latest release,
//! compares versions, downloads this platform's archive and `SHA256SUMS`, verifies the
//! archive and swaps the running binary for the one inside. `--check` only reports.

mod archive;
mod checksum;
mod http;
mod release;
mod replace;
mod semver;
#[cfg(test)]
mod test_archive;

use crate::build_info::{TARGET, VERSION};
use crate::cli::Failure;
use release::{Release, SUMS};
use semver::Version;
use std::fmt::Write;

/// The repository whose releases we install.
pub const REPOSITORY: &str = "jedi4ever/clarisworks-rs";
const API: &str = "https://api.github.com";
const MAX_METADATA: u64 = 1024 * 1024;

/// Runs `cwk self-update [--check]`.
pub fn command(args: &[String]) -> Result<String, Failure> {
    let mut check_only = false;
    for arg in args {
        match arg.as_str() {
            "--check" => check_only = true,
            other => {
                let message = if other.starts_with('-') {
                    format!("unknown option '{other}'")
                } else {
                    format!("unexpected argument '{other}'")
                };
                return Err(Failure::Usage(crate::help::usage_error(
                    &message,
                    Some("self-update"),
                )));
            }
        }
    }
    run(check_only).map_err(Failure::Runtime)
}

fn run(check_only: bool) -> Result<String, String> {
    let exe = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|e| format!("cannot find the running cwk: {e}"))?;
    let api = std::env::var("CWK_UPDATE_API").unwrap_or_else(|_| API.into());
    let api = api.trim_end_matches('/');
    http::allowed(api)?;
    let client = http::Client::new(api.starts_with("https://"))?;
    let release = latest(&client, api)?;
    let current = Version::parse(VERSION).ok_or("this cwk has no valid version")?;
    let newest = Version::parse(&release.tag)
        .ok_or_else(|| format!("latest release tag '{}' is not a version", release.tag))?;
    let mut out = format!("cwk {current} at {}\n", exe.display());
    if newest <= current {
        let _ = writeln!(out, "up to date (latest release {})", release.tag);
        return Ok(out);
    }
    if check_only {
        let _ = write!(
            out,
            "update available: {current} -> {newest} ({})\nrun 'cwk self-update' to install it\n",
            release.page
        );
        return Ok(out);
    }
    let image = std::env::var(replace::IMAGE_VARIABLE).ok();
    if let Some(reason) = replace::container_image(image.as_deref()).or_else(|| replace::managed_by(&exe)) {
        return Err(reason);
    }
    let asset = release
        .archive_for(TARGET)
        .map_err(|e| format!("{e}; download a build from {} or use cargo install", release.page))?;
    let sums = release.asset(SUMS).ok_or_else(|| {
        format!(
            "release {} has no {SUMS}; refusing an unverified update",
            release.tag
        )
    })?;
    eprintln!("cwk: downloading {}", asset.url);
    let archive = download(&client, &asset.url, archive::MAX_BYTES)?;
    let sums_text = download(&client, &sums.url, MAX_METADATA)?;
    let digest = checksum::verify(&archive, &asset.name, &String::from_utf8_lossy(&sums_text))?;
    let binary = archive::extract_cwk(&archive)?;
    replace::replace(&exe, &binary)?;
    let _ = write!(
        out,
        "verified {} (sha256 {digest}, from {SUMS})\nupdated {}: {current} -> {newest}\n",
        asset.name,
        exe.display()
    );
    Ok(out)
}

/// The latest published release; a clear message when there is none yet.
fn latest(client: &http::Client, api: &str) -> Result<Release, String> {
    let url = format!("{api}/repos/{REPOSITORY}/releases/latest");
    let fetched = client.get(&url, "application/vnd.github+json", MAX_METADATA)?;
    match fetched.status {
        200 => Release::from_json(&String::from_utf8_lossy(&fetched.body)),
        404 => Err(format!(
            "no cwk release has been published yet (https://github.com/{REPOSITORY}/releases); \
build from source: cargo install --locked --git https://github.com/{REPOSITORY} cwk-cli"
        )),
        status => Err(format!("{url}: HTTP {status}")),
    }
}

fn download(client: &http::Client, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let fetched = client.get(url, "application/octet-stream", limit)?;
    if fetched.status == 200 {
        Ok(fetched.body)
    } else {
        Err(format!("{url}: HTTP {}", fetched.status))
    }
}
