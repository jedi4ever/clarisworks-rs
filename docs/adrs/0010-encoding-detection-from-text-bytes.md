# 0010. Detect the encoding from the text bytes; `auto` is the default

Status: accepted (2026-12-29); extends 0007

## Context

ADR 0007 left the encoding to the caller. Callers rarely know it, and Japanese files render as
mojibake in Mac Roman. The corpus shows no reliable header hint: files saved by ClarisWorks
for Windows still hold Mac Roman text (`docs/format/text-encoding.md`).

## Decision

- `Document::detect_encoding()` picks Shift-JIS, Windows-1252 or Mac Roman from the text bytes
  and field names only (rules in `docs/format/text-encoding.md`). No new dependency:
  `encoding_rs` already decodes all three.
- `EncodingChoice { Auto, Fixed(Encoding) }`; `cwk text --encoding auto` is the default, and
  the WASM `plainText` accepts `auto`. The model still keeps raw bytes (0007 holds).
- The differential keeps comparing text in Mac Roman, because libmwaw's oracle is Mac Roman;
  a separate check pins which files are detected as non-Mac-Roman
  (`reports/encodings-expected.txt`).

## Consequences

The two Japanese corpus files decode correctly by default; no Mac Roman file changes. The
Windows-1252 rule is tested only on synthetic text (no corpus file needs it), so it is kept
conservative: ties go to Mac Roman.
