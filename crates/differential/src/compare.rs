//! How one file's text is compared with libmwaw's.

/// The outcome for one corpus file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// Same text after whitespace normalisation.
    Match,
    /// Our text appears whole inside libmwaw's, which also placed other
    /// frames (text boxes, headers) we do not position yet.
    Contained,
    /// Both produced text, but it differs.
    Differs,
    /// libmwaw found text, we found none.
    Missing,
    /// We could not parse the file at all.
    ParseError,
}

/// Removes all whitespace so layout choices do not count as differences:
/// tabs vs spaces, blank lines, and libmwaw's text generator, which writes
/// no line break between list paragraphs (see docs/DEAD-ENDS.md).
pub fn normalise(text: &str) -> String {
    text.split_whitespace().collect()
}

pub fn verdict(ours: Option<&str>, oracle: &str) -> Verdict {
    let Some(ours) = ours else {
        return Verdict::ParseError;
    };
    let (ours, oracle) = (normalise(ours), normalise(oracle));
    if ours == oracle {
        Verdict::Match
    } else if ours.is_empty() {
        Verdict::Missing
    } else if oracle.contains(&ours) {
        Verdict::Contained
    } else {
        Verdict::Differs
    }
}

/// Length of the common prefix as a share of the oracle, for triage.
/// Texts are far below 2^52 characters, so the float conversion is exact.
#[allow(clippy::cast_precision_loss)]
pub fn agreement(ours: &str, oracle: &str) -> f64 {
    let (ours, oracle) = (normalise(ours), normalise(oracle));
    if oracle.is_empty() {
        return 1.0;
    }
    let common = ours
        .chars()
        .zip(oracle.chars())
        .take_while(|(a, b)| a == b)
        .count();
    common as f64 / oracle.chars().count() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_whitespace_layout() {
        assert_eq!(verdict(Some("a\tb\n\nc"), "a b c\n"), Verdict::Match);
    }

    #[test]
    fn separates_missing_from_different_text() {
        assert_eq!(verdict(Some(""), "text"), Verdict::Missing);
        assert_eq!(verdict(Some("txet"), "text"), Verdict::Differs);
        assert_eq!(verdict(Some("body"), "frame body"), Verdict::Contained);
        assert_eq!(verdict(None, "text"), Verdict::ParseError);
    }

    #[test]
    fn measures_the_common_prefix() {
        assert_eq!(agreement("ab cd", "abxx"), 0.5);
        assert_eq!(agreement("", ""), 1.0);
    }
}
