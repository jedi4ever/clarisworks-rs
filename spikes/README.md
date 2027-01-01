# Spikes

Throwaway experiments that answer one feasibility question each. Every spike has a README
with its question, what was tried, the evidence and a verdict (VALIDATED, PARTIAL or
INVALIDATED). Code that survives a spike moves to `tools/`.

| Spike | Question | Verdict |
|---|---|---|
| [001-emulator-boots](001-emulator-boots/README.md) | Does Mac OS 9 boot headless in Docker? | VALIDATED |
| [002-files-in-and-out](002-files-in-and-out/README.md) | Can documents go in and output come out, with type/creator? | VALIDATED |
| [003-automated-print](003-automated-print/README.md) | Can AppleWorks print every page to a file without a human? | VALIDATED |
| [004-compare](004-compare/README.md) | How do AppleWorks's own pages compare with `cwk pdf`? | VALIDATED |
| [005-docx-rs](005-docx-rs/README.md) | Can `docx-rs` write the five hard DOCX cases (ADR 0078)? | INVALIDATED (own writer) |
