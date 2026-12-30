//! `docs/cli.md` is generated from the help text and must not drift from it (ADR 0033).
//! Regenerate with `make cli-docs` (`CWK_BLESS_CLI_DOCS=1 cargo test -p cwk-cli --test cli_doc_test`).

use std::fmt::Write;
use std::process::Command;

const COMMANDS: [&str; 12] = [
    "info",
    "text",
    "json",
    "pdf",
    "html",
    "md",
    "svg",
    "images",
    "table",
    "serve",
    "version",
    "self-update",
];

fn help(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn reference() -> String {
    let mut doc = String::from(
        "# `cwk` command reference\n\n\
<!-- Generated from the help text by `make cli-docs`; a test fails when it drifts. -->\n\n\
The same text is printed by `cwk --help`, `cwk help <command>` and `cwk <command> --help`.\n\
Exit codes: 0 success (and help), 1 the conversion failed, 2 a usage error.\n\n\
## `cwk --help`\n\n```text\n",
    );
    doc.push_str(&help(&["--help"]));
    doc.push_str("```\n");
    for name in COMMANDS {
        let _ = write!(
            doc,
            "\n## `cwk {name}`\n\n```text\n{}```\n",
            help(&["help", name])
        );
    }
    doc
}

#[test]
fn docs_cli_md_matches_the_help_text() {
    let path =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("tests run under cargo"))
            .join("../../docs/cli.md");
    let expected = reference();
    if std::env::var_os("CWK_BLESS_CLI_DOCS").is_some() {
        std::fs::write(&path, &expected).unwrap();
    }
    let actual = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        actual == expected,
        "docs/cli.md is out of date with the help text: run `make cli-docs`"
    );
}
