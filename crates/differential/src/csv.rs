//! A small CSV reader for comparing table exports: quoted fields, doubled
//! quotes, line breaks inside quotes.

/// Splits CSV text into rows of fields.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            (true, '"') => quoted = false,
            (false, '"') => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut field)),
            (false, '\n') => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            (false, '\r') => {}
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
    use super::parse_csv;

    #[test]
    fn reads_quotes_commas_and_embedded_line_breaks() {
        let rows = parse_csv("a,\"b,c\"\n\"say \"\"hi\"\"\",\"x\ny\"\n");
        assert_eq!(rows, vec![vec!["a", "b,c"], vec!["say \"hi\"", "x\ny"]]);
        assert_eq!(parse_csv("1,2"), vec![vec!["1", "2"]]);
    }
}
