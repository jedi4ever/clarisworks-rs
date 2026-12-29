//! Link destinations for picture files (re-exported from the pictures module).

/// A link destination: `%` written `%25` (browsers decode it), then as is when plain, else
/// in `<…>` with `<`, `>` and `\` escaped.
#[must_use]
pub fn link_destination(file: &str) -> String {
    let file = file.replace('%', "%25");
    let plain = !file.is_empty()
        && file
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./~%+".contains(c));
    if plain {
        return file;
    }
    let mut out = String::from("<");
    for c in file.chars() {
        if matches!(c, '<' | '>' | '\\') {
            out.push('\\');
        }
        out.push(if c == '\n' || c == '\r' { ' ' } else { c });
    }
    out.push('>');
    out
}
