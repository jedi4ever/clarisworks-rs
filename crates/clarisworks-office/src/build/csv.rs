//! Reads back the CSV the parser writes (`Database::to_csv`): RFC 4180 quoting, one record
//! per line, so the DOCX table shows exactly the values `cwk csv` does.

/// The rows of `text`.
#[must_use]
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match (quoted, ch) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (true, '"') => quoted = false,
            (false, '"') => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut field)),
            (false, '\r') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            (_, c) => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_fields_with_commas_quotes_and_line_breaks() {
        let rows = parse_csv("Name,Note\r\n\"Smith, J\",\"said \"\"hi\"\"\nthen\"\nlast,\n");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1], ["Smith, J", "said \"hi\"\nthen"]);
        assert_eq!(rows[2], ["last", ""]);
        assert_eq!(parse_csv("a,b"), [["a", "b"]]);
        assert_eq!(parse_csv("").len(), 0);
    }
}
