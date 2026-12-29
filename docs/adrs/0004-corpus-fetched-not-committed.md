# 0004. The sample corpus is fetched, not committed

Status: accepted (2026-12-29)

## Context

The 349 sample files come from third parties (teacurran/appleworks-parser test files, the dexvert sample collection, the ClarisWorks 5 stationery bundled with Infinite Mac). Their licensing is unclear.

## Decision

`tools/corpus/fetch_corpus.py` downloads them into the ignored `corpus/` directory; `make_oracle.py` writes libmwaw's text next to them. Unit tests use synthetic files built in `crates/clarisworks/tests/support/`.

## Consequences

`make check` runs without the corpus; the differential and coverage reports need `make corpus oracle` first. Reports in `reports/` name files but contain no file content beyond short diff context.
