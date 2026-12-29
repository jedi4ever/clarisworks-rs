//! Escaping document text so Markdown shows it literally (CommonMark backslash escapes).
//!
//! Inline: every character that can start inline markup (backslash, `*`, `_`, backtick,
//! `[`, `]`, `<`, `~`, `|`) and an `&` that could start an entity (before a letter, digit or
//! `#`). Line start: block markers (`#`, `>`, `-`, `+`, `=`, and an ordered-list number
//! `1.` / `1)`), applied once per output line.

/// `text` with inline markup characters escaped.
#[must_use]
pub fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    for (index, &c) in chars.iter().enumerate() {
        match c {
            '\\' | '*' | '_' | '`' | '[' | ']' | '<' | '~' | '|' => out.push('\\'),
            '&' if starts_entity(&chars[index + 1..]) => out.push('\\'),
            _ => {}
        }
        out.push(c);
    }
    out
}

/// Whether the text after an `&` could start an entity (`copy;`, `#169;`). Text is written
/// in pieces, so an `&` at the end of a piece counts too: the next piece may continue it.
fn starts_entity(rest: &[char]) -> bool {
    rest.first()
        .is_none_or(|c| c.is_ascii_alphanumeric() || *c == '#')
}

/// Longest ordered-list number CommonMark accepts.
const MAX_LIST_DIGITS: usize = 9;

/// `line` (already inline-escaped) with a block marker at its start escaped.
#[must_use]
pub fn escape_line_start(line: &str) -> String {
    let Some(first) = line.chars().next() else {
        return String::new();
    };
    if matches!(first, '#' | '>' | '-' | '+' | '=') {
        return format!("\\{line}");
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let after = line[digits..].chars().next();
    if (1..=MAX_LIST_DIGITS).contains(&digits) && matches!(after, Some('.' | ')')) {
        return format!("{}\\{}", &line[..digits], &line[digits..]);
    }
    line.to_string()
}

/// A table cell: trimmed, inline-escaped, `|` escaped, line breaks as `<br>`.
#[must_use]
pub fn escape_cell(text: &str) -> String {
    let lines: Vec<String> = text
        .trim()
        .split(['\n', '\r'])
        .map(|line| escape_text(line.trim()))
        .collect();
    lines.join("<br>")
}

/// Heading text: inline-escaped, and every `#` escaped (a trailing `#` would close it).
#[must_use]
pub fn escape_heading(text: &str) -> String {
    escape_text(text).replace('#', "\\#")
}

#[cfg(test)]
#[path = "escape_test.rs"]
mod tests;
