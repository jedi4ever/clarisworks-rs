//! The reviewed allowlist of libmwaw quirks (`reports/libmwaw-quirks.tsv`): files whose text
//! or CSV differs from libmwaw's only where libmwaw is wrong, as AppleWorks's own print shows
//! (`docs/learnings/table-parity.md`, `docs/learnings/upstream-issues.md`). Each entry pins
//! the difference it was reviewed for (words only ours / only libmwaw's, or differing cells),
//! so a file counts as a quirk only while its difference stays exactly that; any other
//! difference makes the entry stale and fails the run until someone reviews it again.
//!
//! Lines: `check<TAB>file<TAB>difference<TAB>issues<TAB>reason`, `#` starts a comment;
//! `check` is `text` (difference `+ours -libmwaw` words) or `csv` (differing cells).

use std::collections::HashMap;

/// Which comparison an entry covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Text,
    Csv,
}

/// One reviewed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quirk {
    pub check: Check,
    pub name: String,
    /// Words only ours and only libmwaw's (text), or differing cells and 0 (CSV).
    pub difference: (usize, usize),
    /// The upstream issue numbers, e.g. `L6 L17`.
    pub issues: String,
}

/// Reads the allowlist; a missing file is an empty list, a malformed line an error.
pub fn read(path: &str) -> Result<Vec<Quirk>, String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(Vec::new());
    };
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| parse_line(line).ok_or_else(|| format!("{path}: malformed line: {line}")))
        .collect()
}

fn parse_line(line: &str) -> Option<Quirk> {
    let fields: Vec<&str> = line.split('\t').collect();
    let [check, name, difference, issues, reason] = fields[..] else {
        return None;
    };
    if reason.trim().is_empty() {
        return None;
    }
    let (check, difference) = match check {
        "text" => {
            let (ours, theirs) = difference.split_once(' ')?;
            let ours = ours.strip_prefix('+')?.parse().ok()?;
            (Check::Text, (ours, theirs.strip_prefix('-')?.parse().ok()?))
        }
        "csv" => (Check::Csv, (difference.parse().ok()?, 0)),
        _ => return None,
    };
    Some(Quirk {
        check,
        name: name.to_string(),
        difference,
        issues: issues.to_string(),
    })
}

/// The entries of one check by file name.
pub fn of(quirks: &[Quirk], check: Check) -> HashMap<&str, &Quirk> {
    quirks
        .iter()
        .filter(|q| q.check == check)
        .map(|q| (q.name.as_str(), q))
        .collect()
}

/// Words (whitespace separated) only in `ours` and only in `oracle`, counted as multisets.
pub fn word_difference(ours: &str, oracle: &str) -> (usize, usize) {
    let mut counts: HashMap<&str, isize> = HashMap::new();
    for word in ours.split_whitespace() {
        *counts.entry(word).or_default() += 1;
    }
    for word in oracle.split_whitespace() {
        *counts.entry(word).or_default() -= 1;
    }
    let only_ours = counts
        .values()
        .filter(|n| **n > 0)
        .map(|n| n.unsigned_abs())
        .sum();
    let only_theirs = counts
        .values()
        .filter(|n| **n < 0)
        .map(|n| n.unsigned_abs())
        .sum();
    (only_ours, only_theirs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_text_and_csv_entries_and_rejects_entries_without_a_reason() {
        let text = parse_line("text\ta/b\t+7 -0\tL17\tzero results").unwrap();
        assert_eq!((text.check, text.difference), (Check::Text, (7, 0)));
        let csv = parse_line("csv\ta/b\t21\tL7\tempty results").unwrap();
        assert_eq!(
            (csv.check, csv.difference, csv.issues.as_str()),
            (Check::Csv, (21, 0), "L7")
        );
        assert_eq!(parse_line("text\ta/b\t+7 -0\tL17\t "), None);
        assert_eq!(parse_line("text\ta/b\t7\tL17\tx"), None);
    }

    #[test]
    fn counts_words_as_multisets() {
        assert_eq!(word_difference("0 a 0 b", "a b"), (2, 0));
        assert_eq!(word_difference("TRUE a", "true a a"), (1, 2));
    }
}
