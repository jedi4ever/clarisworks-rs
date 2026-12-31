//! How one picture, bitmap, EPS program or library entry is written: a placeholder
//! `[label]`, an image `![label](file)` or a plain link.

use super::destination::link_destination;
use super::escape::escape_text;

pub fn placeholder(label: &str) -> String {
    escape_text(&format!("[{label}]"))
}

pub fn image(label: &str, destination: &str) -> String {
    format!("![{label}]({destination})")
}

/// `![label](file)` (or a plain link for files browsers do not show), else a placeholder.
pub fn link_or_placeholder(label: &str, file: Option<&Option<String>>, is_image: bool) -> String {
    let Some(Some(file)) = file else {
        return placeholder(label);
    };
    let destination = link_destination(file);
    let extension = std::path::Path::new(file).extension().and_then(|e| e.to_str());
    let shown = extension.is_some_and(|e| !e.eq_ignore_ascii_case("pct") && !e.eq_ignore_ascii_case("bin"));
    if is_image && shown {
        image(label, &destination)
    } else {
        format!("[{label}]({destination})")
    }
}
