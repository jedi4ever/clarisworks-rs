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
