//! Command-line parsing (no dependencies; the surface is small).

use clarisworks::Encoding;

pub const USAGE: &str = "usage: cwk <info|text|json> [--encoding mac-roman|windows-1252|shift-jis] <file>";

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Info,
    Text,
    Json,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub action: Action,
    pub encoding: Encoding,
    pub path: String,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (first, rest) = args.split_first().ok_or(USAGE)?;
    let action = match first.as_str() {
        "info" => Action::Info,
        "text" => Action::Text,
        "json" => Action::Json,
        other => return Err(format!("unknown command '{other}'\n{USAGE}")),
    };
    let mut encoding = Encoding::MacRoman;
    let mut path = None;
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        if arg == "--encoding" {
            let name = iter.next().ok_or("--encoding needs a value")?;
            encoding = Encoding::from_name(name).ok_or(format!("unknown encoding '{name}'"))?;
        } else if path.replace(arg.clone()).is_some() {
            return Err(format!("unexpected argument '{arg}'\n{USAGE}"));
        }
    }
    let path = path.ok_or(USAGE)?;
    Ok(Command {
        action,
        encoding,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parses_a_command_with_an_encoding() {
        let command = parse(&strings(&["text", "--encoding", "sjis", "a.cwk"])).unwrap();
        assert_eq!(
            command,
            Command {
                action: Action::Text,
                encoding: Encoding::ShiftJis,
                path: "a.cwk".into()
            }
        );
    }

    #[test]
    fn rejects_missing_files_and_unknown_commands() {
        assert!(parse(&strings(&["text"])).is_err());
        assert!(parse(&strings(&["print", "a.cwk"])).is_err());
        assert!(parse(&strings(&["info", "a.cwk", "b.cwk"])).is_err());
    }
}
