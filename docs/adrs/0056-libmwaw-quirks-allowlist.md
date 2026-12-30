# 0056. Libmwaw quirks are an explicit, reviewed allowlist in the differential

Status: accepted (2026-12-30)

## Context

The text differential (ADR 0002's oracle, `make differential`) counts a spreadsheet or
database as matching only when its text equals libmwaw's. 44 of them differed. Classified
against AppleWorks's own prints (`docs/learnings/table-parity.md`): 2 were ours (picture ids
printed as text) plus one error spelling, 6 were a spelling difference (checkboxes), and the
remaining 36 differ only where libmwaw is wrong: it drops formula results of 0 (AppleWorks
prints them, L17), leaves flag-0xC/0xD database numbers empty (L6), writes empty-text results
as dates (L7), loses columns (L2), dates a day late (L13), errors as `nan` (L18). A raw count
that stays at "36 differ" hides that, and fixing "our" side to match would make our output
wrong. Excluding those files silently would hide a real regression in them later.

## Decision

1. **Raw and adjusted numbers.** The differential reports the raw match count as before and
   an adjusted one: matches plus the differing files whose whole difference is a reviewed
   libmwaw quirk. Both have a baseline (`reports/differential-baseline.txt`,
   `reports/differential-adjusted-baseline.txt`); the CSV report shows both too.
2. **An explicit allowlist with pinned differences.** `reports/libmwaw-quirks.tsv` lists each
   reviewed file with the check (`text` or `csv`), the exact difference it was reviewed for
   (words only ours / only libmwaw's as multisets, or differing cells), the upstream issue
   numbers and the reason. A file counts as a quirk only while its difference is exactly that.
   An entry whose file now matches, is missing, or differs by anything else is stale and fails
   the run until someone reviews it again.
3. **Review before listing.** An entry needs evidence that outranks both programs: what
   AppleWorks prints for the differing cells (emulator goldens), or, where the print does not
   show them, the value the file stores checked against its formula; and a row in
   `docs/learnings/upstream-issues.md`.
4. **Differences that are ours get fixed; spellings get aligned** when it costs nothing in
   AppleWorks's print (plain text spells database checkboxes `true`/`false` as libmwaw does;
   CSV keeps `TRUE`/`FALSE`).

## Consequences

- Text: 306 of 346 raw (from 298), 342 adjusted; the 4 others are drawings libmwaw prints a
  master page of twice (L10, "Contained"). CSV: 90 of 92 raw, 92 adjusted.
- A parser change that alters a listed file's words fails the run, even if it is an
  improvement: update the entry (new difference) after checking the print again.
- The allowlist is data, not code: reviewers see every exception and its reason in one file.
