//! `cwk --help` / `-h` / `help` print the usage on stdout and succeed.

use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cwk"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_flags_print_the_usage_and_succeed() {
    for flag in ["--help", "-h", "help"] {
        let output = run(&[flag]);
        assert!(output.status.success(), "{flag}: {output:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.starts_with("usage:"), "{flag}: {stdout}");
        assert!(stdout.contains("cwk serve"), "{flag}: {stdout}");
    }
}

#[test]
fn no_arguments_still_fail_with_the_usage() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage:"));
}
