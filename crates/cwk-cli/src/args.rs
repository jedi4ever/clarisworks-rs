//! Command-line parsing (no dependencies; the surface is small, ADR 0033). The help text is
//! in `help`; errors here are usage errors (exit code 2).

use clarisworks::EncodingChoice;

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
    /// Write a Word document.
    Docx,
    /// Write an Excel workbook of the spreadsheets and databases.
    Xlsx,
}

/// How `cwk images` writes pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// The default: PNG for pictures that decode (PICT that does not falls back to `.pct`);
    /// stored JPEG and PDF data kept as they are.
    Auto,
    /// `--format png`: as [`ImageFormat::Auto`], and PDF pictures drawn as PNG (ADR 0047).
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
    /// `--slide-notes`: a presentation's notes page after each slide (`pdf`, `html`, `svg`).
    pub slide_notes: bool,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (first, rest) = args.split_first().ok_or("missing <command>")?;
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
        "docx" => Action::Docx,
        "xlsx" => Action::Xlsx,
        other => return Err(format!("unknown command '{other}'")),
    };
    let mut command = Command {
        action,
        encoding: EncodingChoice::Auto,
        path: String::new(),
        out_dir: ".".into(),
        out_dir_given: false,
        image_format: ImageFormat::Auto,
        include_preview: true,
        out_file: None,
        md: crate::md_args::MdFlags::default(),
        slide_notes: false,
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
            "--slide-notes" => command.slide_notes = true,
            flag if crate::md_args::apply(flag, &mut command.md, &mut value)? => {}
            _ if command.path.is_empty() && !arg.starts_with("--") => command.path.clone_from(arg),
            _ if arg.starts_with('-') => return Err(format!("unknown option '{arg}'")),
            _ => return Err(format!("unexpected argument '{arg}'")),
        }
    }
    if command.path.is_empty() {
        return Err("missing <file>".into());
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

#[cfg(test)]
#[path = "args_compat_test.rs"]
mod compat_tests;
