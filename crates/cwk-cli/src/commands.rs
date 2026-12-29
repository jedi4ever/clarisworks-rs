//! What each command prints.

use crate::args::{Action, Command};
use crate::bitmap_export::{describe_bitmap, describe_postscript, export_bitmaps};
use crate::image_export::{export, file_stem};
use crate::pdf_export::export_pdf;
use crate::table_export::tables;
use clarisworks::{parse, Document};
use std::fmt::Write;
use std::path::Path;

pub fn run(command: &Command) -> Result<String, String> {
    let bytes = std::fs::read(&command.path).map_err(|e| format!("{}: {e}", command.path))?;
    let doc = parse(&bytes).map_err(|e| format!("{}: {e}", command.path))?;
    Ok(match command.action {
        Action::Info => info(&doc),
        Action::Text => format!("{}\n", doc.plain_text(command.encoding.resolve(&doc))),
        Action::Json => json(&doc)?,
        Action::Images => images(&doc, command)?,
        Action::Table => tables(&doc, command)?,
        Action::Pdf => export_pdf(&doc, command)?,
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
    let _ = writeln!(
        out,
        "spreadsheets: {}\ndatabases: {}",
        doc.spreadsheets.len(),
        doc.databases.len()
    );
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
    let _ = writeln!(out, "bitmaps: {}", doc.bitmaps.len());
    for bitmap in &doc.bitmaps {
        let _ = writeln!(out, "  {}", describe_bitmap(bitmap));
    }
    let _ = writeln!(out, "postscript: {}", doc.postscript.len());
    for program in &doc.postscript {
        let _ = writeln!(
            out,
            "  {}: {} bytes",
            describe_postscript(program),
            program.data.len()
        );
    }
    out
}

fn images(doc: &Document, command: &Command) -> Result<String, String> {
    let out_dir = Path::new(&command.out_dir);
    let stem = file_stem(Path::new(&command.path));
    let mut written = export(
        &doc.pictures,
        &stem,
        out_dir,
        command.image_format,
        command.include_preview,
    )?;
    written.extend(export_bitmaps(&doc.bitmaps, &doc.postscript, &stem, out_dir)?);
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

fn json(doc: &Document) -> Result<String, String> {
    serde_json::to_string_pretty(doc)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}
