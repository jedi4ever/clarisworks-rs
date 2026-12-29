//! `cwk serve` options.

use clarisworks::EncodingChoice;
use std::path::PathBuf;

/// Usage of `cwk serve`.
pub const SERVE_USAGE: &str = "  cwk serve  [--root DIR] [--host ADDR] [--port N] [--allow-any-host]
             [--encoding auto|mac-roman|windows-1252|shift-jis] [--workers N] [--cache-mb N]";

/// How `cwk serve` runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeOptions {
    /// Folder served; nothing outside it is reachable. Default: the current directory.
    pub root: PathBuf,
    /// Address to bind. Default `127.0.0.1`.
    pub host: String,
    /// Port. Default 8640; 0 picks a free one.
    pub port: u16,
    /// Allow `0.0.0.0` / `::` (every interface).
    pub allow_any_host: bool,
    /// Default encoding name (`auto` detects per document).
    pub encoding: &'static str,
    /// Worker threads (requests handled at once). Default 4.
    pub workers: usize,
    /// Conversion cache size in MiB. Default 256.
    pub cache_mb: usize,
}

/// The encoding names the viewer offers, `auto` first.
pub const ENCODINGS: [&str; 4] = ["auto", "mac-roman", "windows-1252", "shift-jis"];

/// Parses the arguments after `serve`.
///
/// # Errors
///
/// A message for an unknown flag, a missing or bad value.
pub fn parse_options(args: &[String]) -> Result<ServeOptions, String> {
    let mut options = ServeOptions {
        root: PathBuf::from("."),
        host: "127.0.0.1".into(),
        port: 8640,
        allow_any_host: false,
        encoding: "auto",
        workers: 4,
        cache_mb: 256,
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |flag: &str| iter.next().cloned().ok_or(format!("{flag} needs a value"));
        match arg.as_str() {
            "--root" => options.root = PathBuf::from(value("--root")?),
            "--host" => options.host = value("--host")?,
            "--port" => options.port = number(&value("--port")?, "--port")?,
            "--allow-any-host" => options.allow_any_host = true,
            "--encoding" => options.encoding = encoding_name(&value("--encoding")?)?,
            "--workers" => options.workers = number(&value("--workers")?, "--workers")?,
            "--cache-mb" => options.cache_mb = number(&value("--cache-mb")?, "--cache-mb")?,
            other => return Err(format!("unexpected argument '{other}'\nusage:\n{SERVE_USAGE}")),
        }
    }
    if !(1..=64).contains(&options.workers) {
        return Err("--workers must be between 1 and 64".into());
    }
    Ok(options)
}

fn number<T: std::str::FromStr>(text: &str, flag: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("{flag}: '{text}' is not a valid number"))
}

/// The canonical name for an encoding (`auto` or one [`EncodingChoice`] knows).
///
/// # Errors
///
/// A message naming the unknown encoding.
pub fn encoding_name(name: &str) -> Result<&'static str, String> {
    let wanted = EncodingChoice::from_name(name).ok_or(format!("unknown encoding '{name}'"))?;
    ENCODINGS
        .into_iter()
        .find(|known| EncodingChoice::from_name(known) == Some(wanted))
        .ok_or(format!("unknown encoding '{name}'"))
}

/// True for the addresses that mean every interface.
#[must_use]
pub fn is_any_host(host: &str) -> bool {
    matches!(
        host.trim(),
        "" | "0.0.0.0" | "::" | "[::]" | "0:0:0:0:0:0:0:0" | "*"
    )
}

/// Why the options cannot be used, if they cannot.
///
/// # Errors
///
/// Binding every interface without `--allow-any-host`, or a root that is not a folder.
pub fn check(options: &ServeOptions) -> Result<(), String> {
    if is_any_host(&options.host) && !options.allow_any_host {
        return Err(format!(
            "refusing to bind '{}' (every interface) without --allow-any-host; \
there is no login, bind a private address",
            options.host
        ));
    }
    if !options.root.is_dir() {
        return Err("--root must be an existing folder".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "args_test.rs"]
mod tests;
