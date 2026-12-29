//! Command-line parsing (no dependencies; the surface is small).

use clarisworks::EncodingChoice;

pub const USAGE: &str = "usage:
  cwk info   <file>
  cwk text   [--encoding auto|mac-roman|windows-1252|shift-jis] <file>
  cwk json   <file>
  cwk images [--out DIR] [--format png|pict] [--no-preview] <file>
  cwk svg    [--out DIR] [--encoding ...] <file>
  cwk table  [--encoding ...] [--out DIR] <file>
  cwk pdf    [--out FILE] [--encoding auto|mac-roman|windows-1252|shift-jis] <file>
  cwk html   [--out FILE] [--encoding auto|mac-roman|windows-1252|shift-jis] <file>
  cwk md     [--out FILE|DIR] [--encoding ...] [--images DIR|--no-images] [--embed]
             [--html-inline] [--no-heading-guess] [--headers] [--front-matter] <file>
  cwk serve  [--root DIR] [--host ADDR] [--port N] [--allow-any-host] [--encoding ...]
             [--workers N] [--cache-mb N]   (browse a folder in a browser)";

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Info,
    Text,
    Json,
    Images,
    /// One SVG per page (`--out` directory).
    Svg,
    /// Spreadsheets and databases as CSV.
    Table,
    /// Render to PDF.
    Pdf,
    /// Render to one self-contained HTML document.
    Html,
    /// Write Markdown (CommonMark + GFM) in reading order.
    Markdown,
}

/// How `cwk images` writes pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// Decoded to PNG; pictures that cannot be decoded fall back to PICT.
    Png,
    /// The original QuickDraw picture as a `.pct` file.
    Pict,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    pub action: Action,
    /// `auto` (the default) detects the encoding per document.
    pub encoding: EncodingChoice,
    pub path: String,
    /// Output directory for `images`, `svg` (default: the current directory) and `table`.
    pub out_dir: String,
    /// `--out` was given (`table` then writes files instead of printing).
    pub out_dir_given: bool,
    pub image_format: ImageFormat,
    pub include_preview: bool,
    /// Output file for `pdf` and `html` (default: `<stem>.pdf` / `<stem>.html` in the
    /// current directory).
    pub out_file: Option<String>,
    /// `cwk md` switches.
    pub md: crate::md_args::MdFlags,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (first, rest) = args.split_first().ok_or(USAGE)?;
    let action = match first.as_str() {
        "info" => Action::Info,
        "text" => Action::Text,
        "json" => Action::Json,
        "images" => Action::Images,
        "svg" => Action::Svg,
        "table" => Action::Table,
        "pdf" => Action::Pdf,
        "html" => Action::Html,
        "md" | "markdown" => Action::Markdown,
        other => return Err(format!("unknown command '{other}'\n{USAGE}")),
    };
    let mut command = Command {
        action,
        encoding: EncodingChoice::Auto,
        path: String::new(),
        out_dir: ".".into(),
        out_dir_given: false,
        image_format: ImageFormat::Png,
        include_preview: true,
        out_file: None,
        md: crate::md_args::MdFlags::default(),
    };
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        let mut value = |flag: &str| iter.next().cloned().ok_or(format!("{flag} needs a value"));
        match arg.as_str() {
            "--encoding" => {
                let name = value("--encoding")?;
                command.encoding =
                    EncodingChoice::from_name(&name).ok_or(format!("unknown encoding '{name}'"))?;
            }
            "--out" => {
                command.out_dir = value("--out")?;
                command.out_dir_given = true;
                command.out_file = Some(command.out_dir.clone());
            }
            "--format" => command.image_format = image_format(&value("--format")?)?,
            "--no-preview" => command.include_preview = false,
            flag if crate::md_args::apply(flag, &mut command.md, &mut value)? => {}
            _ if command.path.is_empty() && !arg.starts_with("--") => command.path.clone_from(arg),
            _ => return Err(format!("unexpected argument '{arg}'\n{USAGE}")),
        }
    }
    if command.path.is_empty() {
        return Err(USAGE.into());
    }
    Ok(command)
}

fn image_format(name: &str) -> Result<ImageFormat, String> {
    match name {
        "png" => Ok(ImageFormat::Png),
        "pict" | "pct" => Ok(ImageFormat::Pict),
        other => Err(format!("unknown image format '{other}' (png or pict)")),
    }
}

#[cfg(test)]
#[path = "args_test.rs"]
mod tests;
