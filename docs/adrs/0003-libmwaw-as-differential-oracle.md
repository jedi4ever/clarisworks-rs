# 0003. libmwaw output is the test oracle

Status: accepted (2026-12-29)

## Context

Without a spec, correctness can only be judged against another implementation or the original application.

## Decision

`crates/differential` compares our plain text with `mwaw2text` for every corpus file and fails below a committed baseline (`reports/differential-baseline.txt`). Whitespace is ignored in the comparison (see DEAD-ENDS: list paragraphs). Verdicts: Match, Contained (our body text appears inside libmwaw's, which also prints frames we do not place yet), Differs, Missing, ParseError.

## Consequences

Regressions are caught automatically. libmwaw's own quirks become visible as differences and are documented rather than copied blindly. Later: the original application (ClarisWorks 5 in an emulator) as a second oracle for layout.
