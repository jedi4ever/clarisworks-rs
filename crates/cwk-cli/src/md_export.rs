//! `cwk md`: the document as Markdown (`clarisworks_render::render_markdown_with`, ADR 0026), on
//! stdout or in a file; pictures written like `cwk images` and linked, embedded, or left
//! as placeholders.

use crate::args::{Command, ImageFormat};
use crate::bitmap_export::render_bitmaps;
use crate::image_export::{file_stem, render_pictures, write_all, RenderedImage};
use clarisworks::{Document, PictureKind};
use clarisworks_render::{render_markdown_with, FrontMatter, MarkdownOptions, MediaLinks, MediaMode};
use std::path::{Path, PathBuf};

/// Converts `doc`; returns the Markdown (no `--out`) or the message to print.
pub fn export_markdown(doc: &Document, command: &Command) -> Result<String, String> {
    let flags = &command.md;
    let stem = file_stem(Path::new(&command.path));
    let (markdown_path, image_dir) = targets(command, &stem);
    let media = if flags.embed {
        MediaMode::Embed
    } else if let Some(dir) = image_dir.filter(|_| !flags.no_images) {
        let prefix = link_prefix(markdown_path.as_deref(), &dir);
        MediaMode::Links(write_media(doc, &stem, &dir, &prefix)?)
    } else {
        MediaMode::Placeholders
    };
    let source = Path::new(&command.path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    let mut options = MarkdownOptions::default()
        .html_inline(flags.html_inline)
        .guess_headings(!flags.no_heading_guess)
        .headers(flags.headers)
        .media(media);
    if flags.front_matter {
        let front_matter = FrontMatter::new(stem.clone());
        options = options.front_matter(match source {
            Some(source) => front_matter.source(source),
            None => front_matter,
        });
    }
    let markdown = render_markdown_with(doc, command.encoding.resolve(doc), &options);
    for warning in &markdown.warnings {
        eprintln!("cwk: warning: {warning}");
    }
    let Some(path) = markdown_path else {
        return Ok(markdown.text);
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&path, &markdown.text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!(
        "wrote {} ({} bytes)\n",
        path.display(),
        markdown.text.len()
    ))
}

/// Where the Markdown goes (`None`: stdout) and where pictures go (`None`: no files).
/// `--out` names a directory when it exists as one, ends in `/`, or has no extension: the
/// Markdown is then `<dir>/<stem>.md` and the pictures go next to it.
fn targets(command: &Command, stem: &str) -> (Option<PathBuf>, Option<PathBuf>) {
    let images = command.md.images.as_ref().map(PathBuf::from);
    let Some(out) = &command.out_file else {
        return (None, images);
    };
    let path = PathBuf::from(out);
    let is_dir = path.is_dir() || out.ends_with('/') || path.extension().is_none();
    if is_dir {
        let file = path.join(format!("{stem}.md"));
        (Some(file), images.or(Some(path)))
    } else {
        (Some(path), images)
    }
}

/// The link prefix for files in `dir`, relative to the Markdown file's folder when inside it.
fn link_prefix(markdown: Option<&Path>, dir: &Path) -> String {
    let base = markdown.and_then(Path::parent).unwrap_or(Path::new(""));
    let relative = dir.strip_prefix(base).unwrap_or(dir);
    let parts: Vec<String> = relative
        .components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.is_empty() {
        String::new()
    } else if relative.is_absolute() {
        format!("{}/", relative.display())
    } else {
        format!("{}/", parts.join("/"))
    }
}

/// Writes the pictures, bitmaps and EPS as `cwk images` does; returns their links.
fn write_media(doc: &Document, stem: &str, dir: &Path, prefix: &str) -> Result<MediaLinks, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (links, files) = markdown_media(doc, stem, prefix)?;
    write_all(dir, files)?;
    Ok(links)
}

/// The pictures, bitmaps and EPS as `cwk images` renders them (full resolution), and the
/// Markdown links to them: `prefix` then the file name. A clip-art library's gallery shows
/// its entries' SVG files only (they hold its pictures, ADR 0073).
///
/// # Errors
///
/// A bitmap that cannot be encoded as PNG.
pub fn markdown_media(
    doc: &Document,
    stem: &str,
    prefix: &str,
) -> Result<(MediaLinks, Vec<RenderedImage>), String> {
    if doc.is_library() {
        return Ok(entry_media(doc, stem, prefix));
    }
    let pictures = render_pictures(&doc.pictures, stem, ImageFormat::Png, false);
    let mut names = pictures.iter().map(|p| format!("{prefix}{}", p.file_name));
    let picture_links = doc
        .pictures
        .iter()
        .map(|p| (p.kind != PictureKind::Preview).then(|| names.next()).flatten())
        .collect();
    let others = render_bitmaps(&doc.bitmaps, &doc.postscript, stem)?;
    let mut other_names = others.iter().map(|p| Some(format!("{prefix}{}", p.file_name)));
    let bitmaps = doc.bitmaps.iter().map(|_| other_names.next().flatten()).collect();
    let postscript = doc
        .postscript
        .iter()
        .map(|_| other_names.next().flatten())
        .collect();
    let links = MediaLinks::new(picture_links, bitmaps, postscript);
    Ok((links, pictures.into_iter().chain(others).collect()))
}

/// A library's entries as SVG files and the links to them.
fn entry_media(doc: &Document, stem: &str, prefix: &str) -> (MediaLinks, Vec<RenderedImage>) {
    let files: Vec<RenderedImage> = clarisworks_render::library_entry_files(doc, stem, doc.encoding())
        .into_iter()
        .map(|f| RenderedImage {
            file_name: f.name,
            note: f.note,
            bytes: f.bytes,
        })
        .collect();
    let links = files
        .iter()
        .map(|f| Some(format!("{prefix}{}", f.file_name)))
        .collect();
    (MediaLinks::default().entries(links), files)
}

#[cfg(test)]
mod tests {
    use super::link_prefix;
    use std::path::Path;

    #[test]
    fn links_relative_to_the_markdown_file() {
        assert_eq!(link_prefix(Some(Path::new("out/a.md")), Path::new("out")), "");
        assert_eq!(
            link_prefix(Some(Path::new("out/a.md")), Path::new("out/img")),
            "img/"
        );
        assert_eq!(link_prefix(None, Path::new("./pics")), "pics/");
        assert_eq!(link_prefix(Some(Path::new("a.md")), Path::new("pics")), "pics/");
    }
}
