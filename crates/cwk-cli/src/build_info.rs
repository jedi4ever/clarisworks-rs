//! `cwk version`: what this binary is (ADR 0055). The commit, date and target come from
//! `build.rs`; `--version` keeps its short two lines (ADR 0033).

use std::fmt::Write;

/// The package version, as in `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The first 12 hex digits of the commit built, or "unknown".
pub const COMMIT: &str = env!("CWK_BUILD_COMMIT");
/// `YYYY-MM-DD` from `SOURCE_DATE_EPOCH` or the commit date, or "unknown".
pub const DATE: &str = env!("CWK_BUILD_DATE");
/// The Rust target triple the binary was built for.
pub const TARGET: &str = env!("CWK_BUILD_TARGET");

/// The cargo features compiled in.
pub fn features() -> Vec<&'static str> {
    let mut on = Vec::new();
    if cfg!(feature = "self-update") {
        on.push("self-update");
    }
    on
}

/// Runs `cwk version [--json]`.
pub fn command(args: &[String]) -> Result<String, String> {
    let mut as_json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => as_json = true,
            other if other.starts_with('-') => return Err(format!("unknown option '{other}'")),
            other => return Err(format!("unexpected argument '{other}'")),
        }
    }
    Ok(if as_json { json() } else { text() })
}

/// The human-readable report.
pub fn text() -> String {
    let features = features();
    let mut out = format!("cwk {VERSION}\n");
    let _ = writeln!(out, "commit:   {COMMIT}");
    let _ = writeln!(out, "built:    {DATE}");
    let _ = writeln!(out, "target:   {TARGET}");
    let shown = if features.is_empty() {
        "none".to_string()
    } else {
        features.join(", ")
    };
    let _ = writeln!(out, "features: {shown}");
    let _ = writeln!(out, "license:  {}", env!("CARGO_PKG_LICENSE"));
    out
}

/// The same facts as one JSON object.
pub fn json() -> String {
    let value = serde_json::json!({
        "name": "cwk",
        "version": VERSION,
        "commit": COMMIT,
        "build_date": DATE,
        "target": TARGET,
        "features": features(),
        "license": env!("CARGO_PKG_LICENSE"),
    });
    format!("{value:#}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_names_every_fact() {
        let out = text();
        assert!(out.starts_with(&format!("cwk {VERSION}\n")));
        for label in ["commit:", "built:", "target:", "features:", "license:  MIT"] {
            assert!(out.contains(label), "{label} missing in\n{out}");
        }
        assert!(out.contains(TARGET));
    }

    #[test]
    fn json_is_machine_readable() {
        let value: serde_json::Value = serde_json::from_str(&json()).unwrap();
        assert_eq!(value["version"], VERSION);
        assert_eq!(value["target"], TARGET);
        assert_eq!(value["commit"], COMMIT);
        assert!(value["features"].is_array());
    }

    #[test]
    fn the_build_date_is_a_date_or_unknown() {
        let ok = DATE == "unknown"
            || (DATE.len() == 10 && DATE.as_bytes()[4] == b'-' && DATE.as_bytes()[7] == b'-');
        assert!(ok, "{DATE}");
    }

    #[test]
    fn unknown_options_are_errors() {
        assert!(command(&["--yaml".into()]).is_err());
        assert!(command(&["extra".into()]).is_err());
        assert!(command(&["--json".into()]).unwrap().starts_with('{'));
    }
}
