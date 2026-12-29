//! What each command prints.

use crate::args::{Action, Command};
use crate::image_export::{export, file_stem};
use clarisworks::{parse, Document};
use std::fmt::Write;
use std::path::Path;

pub fn run(command: &Command) -> Result<String, String> {
    let bytes = std::fs::read(&command.path).map_err(|e| format!("{}: {e}", command.path))?;
    let doc = parse(&bytes).map_err(|e| format!("{}: {e}", command.path))?;
    Ok(match command.action {
        Action::Info => info(&doc),
        Action::Text => format!("{}\n", doc.plain_text(command.encoding)),
        Action::Json => json(&doc)?,
        Action::Images => images(&doc, command)?,
        Action::Svg => svg(&doc, command)?,
    })
}

fn info(doc: &Document) -> String {
    let mut out = format!(
        "generation: {:?} (byte {})\nkind: {:?}\ntext frames: {}\n",
        doc.header.generation,
        doc.header.generation_byte,
        doc.header.kind,
        doc.text_frames.len()
    );
    for frame in &doc.text_frames {
        let _ = writeln!(
            out,
            "  zone {} {:?} at 0x{:x}: {} bytes, {} runs",
            frame.zone_id,
            frame.position,
            frame.offset,
            frame.text.len(),
            frame.runs.len()
        );
    }
    let _ = writeln!(out, "pictures: {}", doc.pictures.len());
    for picture in &doc.pictures {
        let _ = writeln!(
            out,
            "  {:?} {}x{} PICT v{} at 0x{:x}: {} bytes",
            picture.kind,
            picture.width(),
            picture.height(),
            picture.version,
            picture.offset,
            picture.data.len()
        );
    }
    out
}

fn images(doc: &Document, command: &Command) -> Result<String, String> {
    let out_dir = Path::new(&command.out_dir);
    let stem = file_stem(Path::new(&command.path));
    let written = export(
        &doc.pictures,
        &stem,
        out_dir,
        command.image_format,
        command.include_preview,
    )?;
    if written.is_empty() {
        return Ok("no pictures found\n".into());
    }
    let mut out = String::new();
    for picture in &written {
        let _ = writeln!(
            out,
            "wrote {} ({})",
            out_dir.join(&picture.file_name).display(),
            picture.note
        );
    }
    Ok(out)
}

fn svg(doc: &Document, command: &Command) -> Result<String, String> {
    let out_dir = Path::new(&command.out_dir);
    let stem = file_stem(Path::new(&command.path));
    let names = crate::svg::write_pages(doc, &stem, out_dir, command.encoding)?;
    let mut out = String::new();
    for name in names {
        let _ = writeln!(out, "wrote {}", out_dir.join(name).display());
    }
    Ok(out)
}

fn json(doc: &Document) -> Result<String, String> {
    serde_json::to_string_pretty(doc)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}
