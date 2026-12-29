//! CSV (as `cwk table` writes it: RFC 4180 quoting) back to rows, and rows as an HTML table.

use super::html::esc;
use std::fmt::Write;

/// At most `max_rows` rows of `text`, and whether more followed.
#[must_use]
pub fn parse_csv(text: &str, max_rows: usize) -> (Vec<Vec<String>>, bool) {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            (true, '"') => quoted = false,
            (false, '"') if cell.is_empty() => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\r') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                if rows.len() > max_rows {
                    rows.truncate(max_rows);
                    return (rows, true);
                }
            }
            (_, c) => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    let more = rows.len() > max_rows;
    rows.truncate(max_rows);
    (rows, more)
}

/// A CSV document as an HTML table, at most `max_rows` rows.
#[must_use]
pub fn csv_table(text: &str, max_rows: usize) -> String {
    let (rows, more) = parse_csv(text, max_rows);
    let mut out = String::from("<table class=\"csv\">");
    for row in rows {
        out.push_str("<tr>");
        for cell in row {
            let _ = write!(out, "<td>{}</td>", esc(&cell));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    if more {
        let _ = write!(out, "<p class=\"meta\">First {max_rows} rows shown.</p>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_cells() {
        let (rows, more) = parse_csv("a,\"b,c\",\"say \"\"hi\"\"\"\r\n1,,3\n", 10);
        assert_eq!(rows, vec![vec!["a", "b,c", "say \"hi\""], vec!["1", "", "3"]]);
        assert!(!more);
    }

    #[test]
    fn stops_after_max_rows() {
        let (rows, more) = parse_csv("1\n2\n3\n", 2);
        assert_eq!(rows.len(), 2);
        assert!(more);
    }

    #[test]
    fn cells_are_escaped() {
        let html = csv_table("<b>,x\n", 5);
        assert!(html.contains("<td>&lt;b&gt;</td><td>x</td>"));
    }
}
