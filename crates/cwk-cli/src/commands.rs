//! What each command prints.

use crate::args::{Action, Command};
use clarisworks::{parse, Document};
use std::fmt::Write;

pub fn run(command: &Command) -> Result<String, String> {
    let bytes = std::fs::read(&command.path).map_err(|e| format!("{}: {e}", command.path))?;
    let doc = parse(&bytes).map_err(|e| format!("{}: {e}", command.path))?;
    Ok(match command.action {
        Action::Info => info(&doc),
        Action::Text => format!("{}\n", doc.plain_text(command.encoding)),
        Action::Json => json(&doc)?,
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
    out
}

fn json(doc: &Document) -> Result<String, String> {
    serde_json::to_string_pretty(doc)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}
