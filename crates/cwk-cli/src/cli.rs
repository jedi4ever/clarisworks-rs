//! What one `cwk` invocation does: help, version, a command, and how it can fail (ADR 0033).

use crate::help;

/// Why an invocation did not succeed.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// The command line was wrong (exit code 2); the full text for standard error.
    Usage(String),
    /// The command ran and failed (exit code 1); the message after `cwk: `.
    Runtime(String),
}

impl Failure {
    /// The process exit code.
    pub fn code(&self) -> u8 {
        match self {
            Failure::Usage(_) => 2,
            Failure::Runtime(_) => 1,
        }
    }

    /// The text for standard error.
    pub fn message(&self) -> String {
        match self {
            Failure::Usage(text) => text.clone(),
            Failure::Runtime(message) => format!("cwk: {message}\n"),
        }
    }
}

fn usage(message: &str, command: Option<&str>) -> Failure {
    Failure::Usage(help::usage_error(message, command))
}

/// Runs the arguments after the program name; `Ok` is the text for standard output.
pub fn dispatch(raw: &[String]) -> Result<String, Failure> {
    let Some((first, rest)) = raw.split_first() else {
        return Err(Failure::Usage(help::overview()));
    };
    let wants_help = rest.iter().any(|a| a == "--help" || a == "-h");
    match first.as_str() {
        "--help" | "-h" => Ok(help::overview()),
        "--version" | "-V" => Ok(help::version()),
        "help" => match rest.first() {
            None => Ok(help::overview()),
            Some(name) => help::find(name)
                .map(help::render)
                .ok_or_else(|| usage(&format!("unknown command '{name}'"), None)),
        },
        name => match help::find(name) {
            None => Err(usage(&format!("unknown command '{name}'"), None)),
            Some(command) if wants_help => Ok(help::render(command)),
            Some(command) if command.name == "version" => {
                crate::build_info::command(rest).map_err(|m| usage(&m, Some("version")))
            }
            Some(command) if command.name == "self-update" => crate::update::command(rest),
            Some(command) if command.name == "serve" => {
                let options = crate::serve::options(rest).map_err(|m| usage(&m, Some("serve")))?;
                crate::serve::run(&options).map_err(Failure::Runtime)
            }
            Some(command) => {
                let parsed = crate::args::parse(raw).map_err(|m| usage(&m, Some(command.name)))?;
                crate::commands::run(&parsed).map_err(Failure::Runtime)
            }
        },
    }
}
