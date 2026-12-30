//! The help text (ADR 0033): `cwk --help`, `cwk help <command>`, `cwk <command> --help`.
//! Every command's text is data in `inspect`, `convert`, `extract`, `browse` and `program`; this module
//! lays it out. `docs/cli.md` is generated from the output (`make cli-docs`).

mod browse;
mod convert;
mod extract;
mod inspect;
mod program;

use std::fmt::Write;

/// One command's help.
pub struct CommandHelp {
    pub name: &'static str,
    /// Other names the command answers to.
    pub aliases: &'static [&'static str],
    /// One line for the overview.
    pub summary: &'static str,
    /// Two or three lines on what it does.
    pub about: &'static str,
    /// The usage line after `cwk `.
    pub usage: &'static str,
    /// `(argument, meaning)`.
    pub arguments: &'static [(&'static str, &'static str)],
    /// `(option, meaning)`; a meaning may span lines (`\n`).
    pub options: &'static [(&'static str, &'static str)],
    /// What is written where.
    pub output: &'static str,
    /// `(command line, what it does)`.
    pub examples: &'static [(&'static str, &'static str)],
}

/// The `<file>` argument most commands take.
pub const FILE: (&str, &str) = (
    "<file>",
    "A ClarisWorks or AppleWorks document (.cwk, .cws, or none)",
);

/// `--encoding`, shared by every command that decodes text.
pub const ENCODING: (&str, &str) = (
    "--encoding NAME",
    "Text encoding: auto, mac-roman, windows-1252 or shift-jis\n(default: auto, detected per document)",
);

pub const SLIDE_NOTES: (&str, &str) = (
    "--slide-notes",
    "Presentations: each slide's notes page after it (AppleWorks prints\nthe slides only)",
);

const HELP: (&str, &str) = ("-h, --help", "Print this help");

/// The overview's groups, in order.
const GROUPS: [(&str, &[&CommandHelp]); 5] = [
    ("Inspect", &[&inspect::INFO, &inspect::TEXT, &inspect::JSON]),
    (
        "Convert",
        &[&convert::PDF, &convert::HTML, &convert::MD, &convert::SVG],
    ),
    ("Extract", &[&extract::IMAGES, &extract::TABLE]),
    ("Browse", &[&browse::SERVE]),
    ("Program", &[&program::VERSION, &program::SELF_UPDATE]),
];

/// The command called `name` (or an alias of it).
pub fn find(name: &str) -> Option<&'static CommandHelp> {
    GROUPS
        .iter()
        .flat_map(|(_, commands)| commands.iter().copied())
        .find(|c| c.name == name || c.aliases.contains(&name))
}

/// `cwk --version`.
pub fn version() -> String {
    format!(
        "cwk {}\nLicense: {}\n",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_LICENSE")
    )
}

/// `cwk --help`.
pub fn overview() -> String {
    let mut out = format!(
        "cwk {}: open ClarisWorks and AppleWorks documents as text, JSON, CSV, pictures,\n\
PDF, HTML or Markdown, or browse a folder of them.\n\n\
Usage: cwk <command> [options] <file>\n       cwk serve [options]\n       cwk version | self-update\n",
        env!("CARGO_PKG_VERSION")
    );
    let width = GROUPS
        .iter()
        .flat_map(|(_, commands)| commands.iter().map(|c| c.name.len()))
        .max()
        .unwrap_or(0);
    for (group, commands) in GROUPS {
        let rows: Vec<(&str, &str)> = commands.iter().map(|c| (c.name, c.summary)).collect();
        section(&mut out, group, &rows, width);
    }
    let options = [HELP, ("-V, --version", "Print the version")];
    section(&mut out, "Options", &options, 0);
    section(
        &mut out,
        "Examples",
        &[
            ("cwk info letter.cwk", "What the document holds"),
            ("cwk pdf letter.cwk", "Write letter.pdf"),
            (
                "cwk md --out export/ letter.cwk",
                "Write export/letter.md and its pictures",
            ),
            ("cwk table budget.cws > budget.csv", "A spreadsheet as CSV"),
            (
                "cwk serve --root old-docs",
                "Browse a folder at http://127.0.0.1:8640/",
            ),
            ("cwk self-update", "Install the latest release"),
        ],
        0,
    );
    out.push_str(
        "\nRun 'cwk help <command>' (or 'cwk <command> --help') for its options.\n\
Exit codes: 0 success, 1 the conversion failed, 2 a usage error.\n",
    );
    out
}

/// `cwk help <command>`.
pub fn render(help: &CommandHelp) -> String {
    let mut out = format!(
        "cwk {}: {}\n\n{}\n\nUsage: cwk {}\n",
        help.name, help.summary, help.about, help.usage
    );
    if !help.aliases.is_empty() {
        let _ = writeln!(out, "Also: cwk {}", help.aliases.join(", cwk "));
    }
    if !help.arguments.is_empty() {
        section(&mut out, "Arguments", help.arguments, 0);
    }
    let options: Vec<(String, &str)> = help
        .options
        .iter()
        .chain([&HELP])
        .map(|&(flag, meaning)| (option_column(flag), meaning))
        .collect();
    section(&mut out, "Options", &options, 0);
    let _ = write!(out, "\nOutput:\n{}\n", indent(help.output, 2));
    section(&mut out, "Examples", help.examples, 0);
    out
}

/// A usage error: the message and where to find the help.
pub fn usage_error(message: &str, command: Option<&str>) -> String {
    match command.and_then(find) {
        Some(help) => format!(
            "cwk: {message}\n\nUsage: cwk {}\nRun 'cwk {} --help' for more.\n",
            help.usage, help.name
        ),
        None => format!("cwk: {message}\n\nRun 'cwk --help' for the list of commands.\n"),
    }
}

/// A titled two-column section; continuation lines line up under the meaning. The left
/// column is at least `width` wide (so the overview's groups line up).
fn section<S: AsRef<str>>(out: &mut String, title: &str, rows: &[(S, &str)], width: usize) {
    let width = rows
        .iter()
        .map(|(left, _)| left.as_ref().len())
        .fold(width, usize::max);
    let _ = writeln!(out, "\n{title}:");
    for (left, right) in rows {
        let mut lines = right.lines();
        let left = left.as_ref();
        let _ = writeln!(out, "  {left:width$}  {}", lines.next().unwrap_or(""));
        for line in lines {
            let _ = writeln!(out, "  {:width$}  {line}", "");
        }
    }
}

/// Long-only options line up after the short ones (`-h, --help` / `    --out`), as in cargo.
fn option_column(flag: &str) -> String {
    if flag.starts_with("--") || !flag.starts_with('-') {
        format!("    {flag}")
    } else {
        flag.to_string()
    }
}

fn indent(text: &str, by: usize) -> String {
    text.lines()
        .map(|line| format!("{:by$}{line}", ""))
        .collect::<Vec<_>>()
        .join("\n")
}
