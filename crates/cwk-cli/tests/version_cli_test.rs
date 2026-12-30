//! `cwk version` (ADR 0055): version, commit, build date, target and features, as text or
//! JSON; `--version` keeps its short form.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version_names_the_build() {
    let output = run(&["version"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.starts_with(&format!("cwk {}\n", env!("CARGO_PKG_VERSION"))),
        "{text}"
    );
    for label in ["commit:", "built:", "target:", "features:", "license:"] {
        assert!(text.contains(label), "{label} missing in\n{text}");
    }
    let features = if cfg!(feature = "self-update") {
        "self-update"
    } else {
        "none"
    };
    assert!(text.contains(&format!("features: {features}\n")), "{text}");
}

#[test]
fn version_json_is_one_object() {
    let output = run(&["version", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["name"], "cwk");
    assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        value["target"].as_str().is_some_and(|t| t.contains('-')),
        "{value}"
    );
    for key in ["commit", "build_date", "license"] {
        assert!(value[key].is_string(), "{key} in {value}");
    }
    assert!(value["features"].is_array(), "{value}");
}

#[test]
fn version_rejects_unknown_options() {
    let output = run(&["version", "--yaml"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("cwk version --help"));
}
