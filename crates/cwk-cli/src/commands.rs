//! What each command prints.

use crate::args::{Action, Command};
use crate::bitmap_export::{describe_bitmap, describe_postscript, export_bitmaps};
use crate::html_export::export_html;
use crate::image_export::{export, file_stem};
use crate::md_export::export_markdown;
use crate::office_export::{export_docx, export_xlsx};
use crate::pdf_export::export_pdf;
use crate::table_export::tables;
use clarisworks::{font_encoding, parse, Document, Encoding, FontEncoding};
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
        Action::Svg => svg(&doc, command)?,
        Action::Table => tables(&doc, command)?,
        Action::Pdf => export_pdf(&doc, command)?,
        Action::Html => export_html(&doc, command)?,
        Action::Markdown => export_markdown(&doc, command)?,
        Action::Docx => export_docx(&doc, command)?,
        Action::Xlsx => export_xlsx(&doc, command)?,
    })
}

/// The `cwk info` report.
pub fn info(doc: &Document) -> String {
    let mut out = format!(
        "generation: {:?} (byte {})\nkind: {:?}\n",
        doc.header.generation, doc.header.generation_byte, doc.header.kind,
    );
    out.push_str(&crate::origin_info::origin_lines(doc));
    let _ = writeln!(out, "text frames: {}", doc.text_frames.len());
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
    out.push_str(&page_and_styles(doc));
    out.push_str(&crate::summary_info::summary_lines(doc));
    let _ = writeln!(out, "pictures: {}", doc.pictures.len());
    for picture in &doc.pictures {
        let _ = writeln!(
            out,
            "  {:?} {}x{} {} at 0x{:x}: {} bytes{}",
            picture.kind,
            picture.width(),
            picture.height(),
            match picture.format {
                clarisworks::PictureFormat::Pict => format!("PICT v{}", picture.version),
                clarisworks::PictureFormat::QuickTimeRecord => "QTIM".to_string(),
            },
            picture.offset,
            picture.data.len(),
            picture.quicktime.as_ref().map_or_else(String::new, |q| format!(
                ", QuickTime '{}' {}x{}",
                q.codec, q.width, q.height
            ))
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
    out.push_str(&crate::library_info::library_lines(doc, doc.encoding()));
    out
}

/// Page size, margins, header/footer zones, fonts, ruler and style counts.
fn page_and_styles(doc: &Document) -> String {
    let mut out = String::new();
    match &doc.page {
        Some(page) => {
            let m = page.margins;
            let _ = writeln!(
                out,
                "page: {} x {} pt, margins top {} left {} bottom {} right {}",
                page.width_pt, page.height_pt, m.top, m.left, m.bottom, m.right
            );
            let zone = |id: Option<u16>| id.map_or("none".to_string(), |id| format!("zone {id}"));
            let count = |n: Option<u16>| n.map_or("?".to_string(), |n| n.to_string());
            let _ = writeln!(
                out,
                "  header: {}, footer: {}, pages: {} across x {} down",
                zone(page.header_zone),
                zone(page.footer_zone),
                count(page.pages_across),
                count(page.pages_down)
            );
            let (paper_width, paper_height) = page.paper_size();
            if (paper_width - page.width_pt).abs() > 0.5 || (paper_height - page.height_pt).abs() > 0.5 {
                let _ = writeln!(
                    out,
                    "  printed on: {paper_width} x {paper_height} pt (print record)"
                );
            }
        }
        None => out.push_str("page: unknown\n"),
    }
    let _ = writeln!(out, "fonts: {}", doc.fonts.len());
    for (index, font) in doc.fonts.iter().enumerate() {
        let encoding = font_encoding(font.id, Some(&font.name));
        let name = match encoding {
            FontEncoding::Japanese => Encoding::ShiftJis.decode(&font.name),
            _ => Encoding::MacRoman.decode(&font.name),
        };
        let note = match encoding {
            FontEncoding::Roman => String::new(),
            other => format!(", {other:?} encoding"),
        };
        let _ = writeln!(
            out,
            "  {index}: {name} (font number {}, script {}{note})",
            font.id, font.script
        );
    }
    let named = doc.styles.names.len();
    let _ = writeln!(out, "rulers: {}\nnamed styles: {named}", doc.rulers.len());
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
    let entries = clarisworks_render::library_entry_files(doc, &stem, command.encoding.resolve(doc));
    let entries = entries.into_iter().map(|f| crate::image_export::RenderedImage {
        file_name: f.name,
        note: f.note,
        bytes: f.bytes,
    });
    written.extend(crate::image_export::write_all(out_dir, entries.collect())?);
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
    let encoding = command.encoding.resolve(doc);
    let names = crate::svg_export::write_pages(doc, &stem, out_dir, encoding, command.slide_notes)?;
    let mut out = String::new();
    for name in names {
        let _ = writeln!(out, "wrote {}", out_dir.join(name).display());
    }
    Ok(out)
}

/// The `cwk json` output.
pub fn json(doc: &Document) -> Result<String, String> {
    serde_json::to_string_pretty(doc)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}
