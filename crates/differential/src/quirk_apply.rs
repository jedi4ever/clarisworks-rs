//! Marks the results the allowlist (`quirks.rs`) explains and lists its stale entries.

use crate::compare::Verdict;
use crate::corpus::FileResult;
use crate::quirks::{of, Check, Quirk};
use crate::tables::TableResult;

/// Sets `quirk` on every differing text whose difference is the reviewed one; returns the
/// stale entries (file not differing, or differing otherwise) as report lines.
pub fn apply_text(results: &mut [FileResult], quirks: &[Quirk]) -> Vec<String> {
    let entries = of(quirks, Check::Text);
    let mut stale = Vec::new();
    for (name, quirk) in &entries {
        let Some(result) = results.iter_mut().find(|r| r.name == *name) else {
            stale.push(format!("text {name}: not in the corpus"));
            continue;
        };
        if result.verdict != Verdict::Differs {
            stale.push(format!("text {name}: now {:?}", result.verdict));
        } else if result.difference != quirk.difference {
            stale.push(format!(
                "text {name}: words +{} -{}, reviewed +{} -{}",
                result.difference.0, result.difference.1, quirk.difference.0, quirk.difference.1
            ));
        } else {
            result.quirk = Some(quirk.issues.clone());
        }
    }
    stale.sort();
    stale
}

/// As [`apply_text`] for the CSV comparison (difference = differing cells).
pub fn apply_tables(results: &mut [TableResult], quirks: &[Quirk]) -> Vec<String> {
    let entries = of(quirks, Check::Csv);
    let mut stale = Vec::new();
    for (name, quirk) in &entries {
        let Some(result) = results.iter_mut().find(|r| r.name == *name) else {
            stale.push(format!("csv {name}: not in the corpus"));
            continue;
        };
        if result.matches() || result.missing || result.differing != quirk.difference.0 {
            stale.push(format!(
                "csv {name}: {} differing cells, reviewed {}",
                result.differing, quirk.difference.0
            ));
        } else {
            result.quirk = Some(quirk.issues.clone());
        }
    }
    stale.sort();
    stale
}

#[cfg(test)]
mod tests {
    use super::*;

    fn differing(name: &str, difference: (usize, usize)) -> FileResult {
        FileResult {
            name: name.into(),
            kind: "Spreadsheet".into(),
            verdict: Verdict::Differs,
            agreement: 0.5,
            difference,
            quirk: None,
        }
    }

    fn entry(name: &str, difference: (usize, usize)) -> Quirk {
        Quirk {
            check: Check::Text,
            name: name.into(),
            difference,
            issues: "L17".into(),
        }
    }

    #[test]
    fn only_the_reviewed_difference_counts_as_a_quirk() {
        let mut results = vec![differing("a", (7, 0)), differing("b", (8, 0))];
        let quirks = [entry("a", (7, 0)), entry("b", (7, 0)), entry("gone", (1, 0))];
        let stale = apply_text(&mut results, &quirks);
        assert_eq!(results[0].quirk.as_deref(), Some("L17"));
        assert_eq!(results[1].quirk, None);
        assert_eq!(
            stale,
            [
                "text b: words +8 -0, reviewed +7 -0",
                "text gone: not in the corpus"
            ]
        );
    }
}
