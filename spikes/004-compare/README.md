# Spike 004: compare AppleWorks's printed pages with `cwk pdf`

Question: do AppleWorks's own printed pages make a usable page-by-page oracle for our
renderer, and what do they show?

## What worked

- `tools/emulator/print_docs.sh` printed 341 of the 349 public corpus files (1,973 pages):
  42 min for the first pass with 8 emulators, 16 min for the second (one file per boot);
  ghostscript gives a 150 dpi PNG and a word list with positions and fonts per page.
- `compare.sh` renders the same files with `cwk pdf` and scores every page pair: page counts
  (AppleWorks, ours, stored page grid), a full-page layout difference (tools/visual's
  darkness map) and the share of AppleWorks's words found in order on our page.
- The results separate the kinds cleanly: word processing agrees (148 of 151 page counts,
  97 % of words in place); drawings with several pages, spreadsheets and databases do not
  (tables in `docs/learnings/emulator.md`).

## What did not

- 8 files gave no PostScript (not diagnosed yet).
- Landscape pages come out as turned portrait media; the score tries both rotations.
- Some pages are huge (database lists): pages over 40 Mpixel are flagged, not scored.

## Surprises

- The page grid stored in the file matches AppleWorks's printed page count for 301 of 341
  documents; our page count matches for 260.
- AppleWorks 6.0.4 opens ClarisWorks 4/5 files with a "previous version" alert and prints
  them fine.

## Private set

Run on the machine that holds it, outputs kept there; only counts leave it.

## Verdict: VALIDATED

Recommendation: use the `compare_report.py` lists to drive renderer work (multi-page
drawings, spreadsheet pagination, database print layout). The emulator stays off CI: it needs
the Apple software cache.
