//! Conventional help (ADR 0033): `cwk --help`, `cwk help <command>`, `cwk <command> --help`,
//! `--version`, and exit codes (0 help, 1 runtime failure, 2 usage error).

use std::process::{Command, Output};

/// Every command with the options its help must describe.
const COMMANDS: [(&str, &[&str]); 12] = [
    ("info", &[]),
    ("text", &["--encoding"]),
    ("json", &[]),
    ("images", &["--out", "--format", "--no-preview"]),
    ("table", &["--out", "--encoding"]),
    ("pdf", &["--out", "--encoding", "CWK_NOW"]),
    ("html", &["--out", "--encoding", "CWK_NOW"]),
    (
        "md",
        &[
            "--out",
            "--encoding",
            "--images",
            "--no-images",
            "--embed",
            "--html-inline",
            "--no-heading-guess",
            "--headers",
            "--front-matter",
        ],
    ),
    ("svg", &["--out", "--encoding"]),
    (
        "serve",
        &[
            "--root",
            "--host",
            "--port",
            "--allow-any-host",
            "--encoding",
            "--workers",
            "--cache-mb",
        ],
    ),
    ("version", &["--json"]),
    ("self-update", &["--check", "SHA256SUMS"]),
];

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn overview_lists_every_command_by_group_and_succeeds() {
    for flag in ["--help", "-h", "help"] {
        let output = run(&[flag]);
        assert_eq!(output.status.code(), Some(0), "{flag}: {output:?}");
        assert_eq!(output.stderr, b"", "{flag}");
        let text = stdout(&output);
        for line in [
            "Usage: cwk <command> [options] <file>",
            "Inspect:",
            "Convert:",
            "Extract:",
            "Browse:",
            "Program:",
            "-h, --help",
            "-V, --version",
            "Examples:",
            "cwk help <command>",
        ] {
            assert!(text.contains(line), "{flag}: missing {line:?} in\n{text}");
        }
        for (name, _) in COMMANDS {
            let listed = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{name} ")));
            assert!(listed, "{flag}: {name} not listed in\n{text}");
        }
    }
}

#[test]
fn every_command_has_the_same_help_three_ways() {
    for (name, options) in COMMANDS {
        let help = run(&["help", name]);
        assert_eq!(help.status.code(), Some(0), "{name}: {help:?}");
        let text = stdout(&help);
        for line in [
            format!("Usage: cwk {name}"),
            "Examples:".into(),
            "-h, --help".into(),
        ] {
            assert!(text.contains(&line), "{name}: missing {line:?} in\n{text}");
        }
        for option in options {
            assert!(text.contains(option), "{name}: {option} not described in\n{text}");
        }
        for form in [
            vec![name, "--help"],
            vec![name, "-h"],
            vec![name, "a.cwk", "--help"],
        ] {
            let other = run(&form);
            assert_eq!(other.status.code(), Some(0), "{form:?}");
            assert_eq!(stdout(&other), text, "{form:?}");
        }
    }
}

#[test]
fn the_markdown_alias_shows_the_md_help() {
    assert_eq!(stdout(&run(&["help", "markdown"])), stdout(&run(&["help", "md"])));
    assert_eq!(
        stdout(&run(&["markdown", "--help"])),
        stdout(&run(&["help", "md"]))
    );
}

#[test]
fn version_flags_print_the_package_version() {
    for flag in ["--version", "-V"] {
        let output = run(&[flag]);
        assert_eq!(output.status.code(), Some(0));
        let expected = format!(
            "cwk {}\nLicense: {}\n",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_LICENSE")
        );
        assert_eq!(stdout(&output), expected);
    }
}

/// A usage error: exit 2, nothing on stdout, the message and a pointer to the help.
fn assert_usage_error(args: &[&str], message: &str, hint: &str) {
    let output = run(args);
    assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    assert_eq!(output.stdout, b"", "{args:?}");
    let text = stderr(&output);
    assert!(text.contains(message), "{args:?}: {text}");
    assert!(text.contains(hint), "{args:?}: {text}");
    assert!(text.lines().count() <= 4, "{args:?}: error too long:\n{text}");
}

#[test]
fn unknown_commands_and_options_are_usage_errors() {
    assert_usage_error(&["print", "a.cwk"], "unknown command 'print'", "cwk --help");
    assert_usage_error(&["--bogus"], "unknown command '--bogus'", "cwk --help");
    assert_usage_error(&["help", "print"], "unknown command 'print'", "cwk --help");
    assert_usage_error(
        &["pdf", "--bogus", "a.cwk"],
        "unknown option '--bogus'",
        "cwk pdf --help",
    );
    assert_usage_error(
        &["info", "a.cwk", "b.cwk"],
        "unexpected argument 'b.cwk'",
        "cwk info --help",
    );
    assert_usage_error(&["pdf"], "missing <file>", "cwk pdf --help");
    assert_usage_error(
        &["text", "--encoding", "klingon", "a.cwk"],
        "unknown encoding",
        "cwk text --help",
    );
    assert_usage_error(
        &["serve", "--bogus"],
        "unknown option '--bogus'",
        "cwk serve --help",
    );
}

#[test]
fn no_arguments_show_the_overview_as_a_usage_error() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, b"");
    assert!(stderr(&output).contains("Usage: cwk <command>"));
}

#[test]
fn a_file_that_cannot_be_read_is_a_runtime_failure() {
    let output = run(&["info", "/nonexistent/letter.cwk"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(stderr(&output).starts_with("cwk: /nonexistent/letter.cwk"));
}
