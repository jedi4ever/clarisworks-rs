# 0007. Text encoding is chosen by the caller

Status: accepted (2026-12-29); extended by 0010 (detection, `auto` default)

## Context

ClarisWorks does not store the text encoding. Mac files are mostly Mac Roman, Windows files Windows-1252, Japanese files Shift-JIS; libmwaw guesses and gets Japanese wrong.

## Decision

The model keeps raw text bytes. Rendering takes an `Encoding` (default Mac Roman). Automatic detection (font names, byte statistics) is a separate, later feature.

## Consequences

No silent mojibake: the raw bytes are always available in JSON, and the caller can re-render.
